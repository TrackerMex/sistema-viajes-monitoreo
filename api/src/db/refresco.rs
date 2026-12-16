//! Convivencia R15–R17. El historial de importación solo lo consulta el refresco.
use sqlx::{Connection, MySqlConnection, PgExecutor, mysql::MySqlConnectOptions};

use crate::domain::ciclo::{self, AlertaCiclo};
use crate::importador::catalogo::TABLAS;

pub(crate) async fn comprobar_permisos(origen: &MySqlConnectOptions) -> Result<(), AlertaCiclo> {
    let mut maria = MySqlConnection::connect_with(origen)
        .await
        .map_err(|_| AlertaCiclo::ConexionMaria)?;
    let lineas: Vec<String> = sqlx::query_scalar("SHOW GRANTS FOR CURRENT_USER()")
        .fetch_all(&mut maria)
        .await
        .map_err(|_| AlertaCiclo::ConexionMaria)?;
    if !ciclo::solo_lectura(&lineas) {
        return Err(AlertaCiclo::PermisosMaria);
    }
    Ok(())
}

/// Compara los dos últimos éxitos, incluso si entre ellos hubo un intento
/// incremental fallido. No salen de PostgreSQL los valores ni las claves.
pub(crate) async fn aumentos(
    pool: impl PgExecutor<'_>,
) -> Result<Vec<(&'static str, i64)>, sqlx::Error> {
    let filas: Vec<(String, i64)> = sqlx::query_as(
        "WITH ultimas AS (
            SELECT id,resumen FROM importador_corridas WHERE codigo_salida=0 ORDER BY id DESC LIMIT 2
         ), conteos AS (
            SELECT correccion->>'tabla' AS tabla,
              sum((correccion->>'filas')::bigint)
                FILTER (WHERE id=(SELECT max(id) FROM ultimas)) AS actual,
              sum((correccion->>'filas')::bigint)
                FILTER (WHERE id=(SELECT min(id) FROM ultimas)) AS anterior
            FROM ultimas, jsonb_array_elements(resumen->'correcciones') AS correccion
            WHERE correccion->>'regla'='huerfana_omitida'
            GROUP BY correccion->>'tabla'
         )
         SELECT tabla, actual::bigint FROM conteos WHERE actual > COALESCE(anterior,0) ORDER BY tabla"
    )
    .fetch_all(pool)
    .await?;
    // El nombre de tabla que llega a las alertas siempre sale del catálogo.
    Ok(filas
        .into_iter()
        .filter_map(|(tabla, n)| TABLAS.into_iter().find(|&t| t == tabla).map(|t| (t, n)))
        .collect())
}

pub(crate) async fn purgar(pool: impl PgExecutor<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM importador_corridas WHERE iniciada_at < now() - interval '30 days'
         AND id IS DISTINCT FROM (SELECT id FROM importador_corridas
                                  WHERE codigo_salida=0 ORDER BY id DESC LIMIT 1)",
    )
    .execute(pool)
    .await?;
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use sqlx::PgPool;
    #[sqlx::test(migrator = "crate::db::MIGRATOR")]
    async fn r16_r17_preserva_el_ultimo_exito_y_compara_omisiones_solo_del_catalogo(
        pool: PgPool,
    ) -> Result<(), sqlx::Error> {
        let insertar =
            "INSERT INTO importador_corridas (modo,iniciada_at,terminada_at,codigo_salida,resumen)
                      VALUES ('completo',now()-interval '31 days',now(),$1,$2::jsonb)";
        let anterior =
            r#"{"correcciones":[{"tabla":"viajes","regla":"huerfana_omitida","filas":1}]}"#;
        sqlx::query(insertar)
            .bind(0_i16)
            .bind(anterior)
            .execute(&pool)
            .await?;
        sqlx::query(insertar)
            .bind(2_i16)
            .bind("{}")
            .execute(&pool)
            .await?;
        assert!(aumentos(&pool).await?.is_empty());
        purgar(&pool).await?;
        let codigos: Vec<i16> = sqlx::query_scalar("SELECT codigo_salida FROM importador_corridas")
            .fetch_all(&pool)
            .await?;
        assert_eq!(codigos, [0]);
        let actual = r#"{"correcciones":[
        {"tabla":"viajes","regla":"huerfana_omitida","filas":1},
        {"tabla":"viajes","regla":"huerfana_omitida","filas":2},
        {"tabla":"viajes","regla":"otra","filas":7},
        {"tabla":"persona@example.invalid","regla":"huerfana_omitida","filas":7}
        ]}"#;
        sqlx::query(insertar)
            .bind(2_i16)
            .bind(actual)
            .execute(&pool)
            .await?;
        sqlx::query(insertar)
            .bind(0_i16)
            .bind(actual)
            .execute(&pool)
            .await?;
        assert_eq!(aumentos(&pool).await?, [("viajes", 3)]);
        Ok(())
    }
}

//! migracion-lectura-viajes, R24: la migración `0005_lectura_viajes.sql`
//! deja un índice en toda clave foránea (su primera columna es la de la
//! clave), con el nombre de producción en las 4 de `0003` que faltaban, y
//! quita `idx_viaje_tramos_viaje_numero`, que repite a `uq_viaje_tramo`.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use sqlx::PgPool;

/// Índices de las claves foráneas de `0003` que producción ya tenía, con su
/// tabla y su primera columna.
const INDICES_DE_PRODUCCION: &[(&str, &str, &str)] = &[
    ("idx_despachos_created_by", "despachos", "created_by"),
    (
        "idx_origen_destino_cliente",
        "despacho_origen_destino",
        "cliente_id",
    ),
    ("fk_viajes_created_by", "viajes", "created_by_usuario_id"),
    ("idx_informes_cliente", "informes_guardados", "cliente_id"),
];

/// Claves foráneas cuya primera columna no es la primera de ningún índice
/// válido de su tabla: `tabla.restricción (columna)`.
async fn foraneas_sin_indice(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT format('%s.%s (%s)', c.conrelid::regclass, c.conname, a.attname) \
           FROM pg_constraint c \
           JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = c.conkey[1] \
          WHERE c.contype = 'f' \
            AND c.connamespace = 'public'::regnamespace \
            AND NOT EXISTS ( \
                SELECT 1 FROM pg_index i \
                 WHERE i.indrelid = c.conrelid \
                   AND i.indisvalid \
                   AND i.indkey[0] = c.conkey[1]) \
          ORDER BY 1",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_toda_clave_foranea_tiene_un_indice_que_empieza_por_su_columna(pool: PgPool) {
    let faltan = foraneas_sin_indice(&pool).await;
    assert!(
        faltan.is_empty(),
        "claves foráneas sin índice que empiece por su columna: {faltan:?}"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_las_4_de_0003_llevan_el_nombre_de_produccion(pool: PgPool) {
    for (nombre, tabla, columna) in INDICES_DE_PRODUCCION {
        let primera: Option<String> = sqlx::query_scalar(
            "SELECT a.attname::text FROM pg_index i \
               JOIN pg_class ic ON ic.oid = i.indexrelid \
               JOIN pg_attribute a ON a.attrelid = i.indrelid AND a.attnum = i.indkey[0] \
              WHERE ic.relname = $1 AND i.indrelid = format('public.%I', $2::text)::regclass",
        )
        .bind(nombre)
        .bind(tabla)
        .fetch_optional(&pool)
        .await
        .unwrap();
        assert_eq!(primera.as_deref(), Some(*columna), "{nombre} en {tabla}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_no_queda_el_indice_que_repite_a_uq_viaje_tramo(pool: PgPool) {
    let repetido: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pg_class WHERE relname = 'idx_viaje_tramos_viaje_numero')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!repetido, "idx_viaje_tramos_viaje_numero sigue en la base");
    let unica: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'uq_viaje_tramo')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(unica, "uq_viaje_tramo debe seguir");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_r25_el_intervalo_del_dia_usa_el_fin_de_viajes_vigentes(pool: PgPool) {
    let definicion: String = sqlx::query_scalar(
        "SELECT indexdef FROM pg_indexes WHERE schemaname = 'public' AND tablename = 'viajes'
         AND indexname = 'idx_viajes_fin'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        definicion.contains("(fecha_fin) WHERE (eliminado_at IS NULL)"),
        "{definicion}"
    );
}

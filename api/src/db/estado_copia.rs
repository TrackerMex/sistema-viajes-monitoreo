//! La función autorizada devuelve únicamente la marca del último éxito.
use crate::db::sesion::TransaccionDeUsuario;
use sqlx::PgPool;

pub async fn para_usuario(
    tx: &mut TransaccionDeUsuario,
) -> Result<(bool, Option<String>, Option<f64>), sqlx::Error> {
    sqlx::query_as(
        r#"SELECT encendida, to_char(marca, 'YYYY-MM-DD"T"HH24:MI:SSTZH:TZM'),
        extract(epoch FROM marca)::float8 FROM capacidad_escritura
        CROSS JOIN tracker_ultimo_refresco() AS ultimo(marca) WHERE unica"#,
    )
    .fetch_one(tx.conexion())
    .await
}

pub async fn para_servicio(pool: &PgPool) -> Result<(bool, Option<f64>), sqlx::Error> {
    sqlx::query_as("SELECT encendida, extract(epoch FROM tracker_ultimo_refresco())::float8 FROM capacidad_escritura WHERE unica").fetch_one(pool).await
}

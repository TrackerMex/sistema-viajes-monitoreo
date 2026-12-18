//! INFRASTRUCTURE: consultas de la ventana de corte y su captura (0023).
//! Solo el rol dueño las opera: `tracker_app` y `tracker_servicio` no tienen
//! privilegios sobre estas tablas (migracion-corte, R31–R33).

use serde_json::Value;
use sqlx::PgPool;

/// Una captura de `corte_cambios` tal como quedó en la ventana.
#[derive(Debug, Clone)]
pub struct Captura {
    pub tabla: String,
    /// Imagen de la fila que identifica la clave (para DELETE, la anterior).
    pub clave: Value,
    pub accion: String,
    /// Imagen nueva de la fila; `None` en DELETE.
    pub despues: Option<Value>,
}

/// Crea una ventana en `estado` dado y devuelve su id.
pub async fn crear_ventana(
    pool: &PgPool,
    ambiente: &str,
    version: &str,
    responsable: &str,
    suplente: &str,
    estado: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO corte_ventanas (ambiente, version, responsable, suplente, estado) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(ambiente)
    .bind(version)
    .bind(responsable)
    .bind(suplente)
    .bind(estado)
    .fetch_one(pool)
    .await
}

/// Cambia el estado de una ventana (preparada → activa → cerrada/vuelta).
pub async fn cambiar_estado(
    pool: &PgPool,
    ventana_id: i64,
    estado: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE corte_ventanas SET estado = $2 WHERE id = $1")
        .bind(ventana_id)
        .bind(estado)
        .execute(pool)
        .await?;
    Ok(())
}

/// Capturas de una ventana en el orden en que se confirmaron.
pub async fn capturas(pool: &PgPool, ventana_id: i64) -> Result<Vec<Captura>, sqlx::Error> {
    let filas = sqlx::query(
        "SELECT tabla, clave, accion, despues FROM corte_cambios \
         WHERE ventana_id = $1 ORDER BY id",
    )
    .bind(ventana_id)
    .fetch_all(pool)
    .await?;
    use sqlx::Row;
    Ok(filas
        .into_iter()
        .map(|f| Captura {
            tabla: f.get("tabla"),
            clave: f.get("clave"),
            accion: f.get("accion"),
            despues: f.get("despues"),
        })
        .collect())
}

/// Recibo de reversa de una ventana: `(destino, huella)` si ya se aplicó.
pub async fn recibo(
    pool: &PgPool,
    ventana_id: i64,
) -> Result<Option<(String, String)>, sqlx::Error> {
    sqlx::query_as("SELECT destino, huella FROM corte_recibos_reversa WHERE ventana_id = $1")
        .bind(ventana_id)
        .fetch_optional(pool)
        .await
}

/// Guarda el recibo único de la ventana aplicada. Si ya existe, no lo toca.
pub async fn guardar_recibo(
    pool: &PgPool,
    ventana_id: i64,
    destino: &str,
    huella: &str,
    operaciones: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO corte_recibos_reversa (ventana_id, destino, huella, operaciones) \
         VALUES ($1, $2, $3, $4) ON CONFLICT (ventana_id) DO NOTHING",
    )
    .bind(ventana_id)
    .bind(destino)
    .bind(huella)
    .bind(operaciones)
    .execute(pool)
    .await?;
    Ok(())
}

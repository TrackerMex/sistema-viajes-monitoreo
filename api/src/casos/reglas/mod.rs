// Motor de reglas (motor-reglas): el job de evaluación (R4–R8) y los casos
// de sesión de la parte 2 (listar, resumen, decidir y editar reglas).

pub mod actualizar_regla;
pub mod aprobar_accion;
pub mod descartar_accion;
pub mod editar_accion;
pub mod evaluar_reglas;
pub mod listar_acciones;
pub mod listar_alertas;
pub mod listar_reglas;
pub mod resumen_alertas;

pub use actualizar_regla::{EdicionRegla, actualizar_regla};
pub use aprobar_accion::aprobar_accion;
pub use descartar_accion::descartar_accion;
pub use editar_accion::editar_accion;
pub use evaluar_reglas::{ResultadoPasada, evaluar_reglas, pasada_periodica};
pub use listar_acciones::{FiltrosDeAcciones, listar_acciones};
pub use listar_alertas::{FiltrosDeAlertas, listar_alertas};
pub use listar_reglas::listar_reglas;
pub use resumen_alertas::{ResumenViaje, resumen_alertas};

/// Publica un evento del motor por `NOTIFY` tras confirmar su transacción
/// (R17): cada réplica lo relay a sus suscriptores SSE. Un fallo aquí no
/// revierte lo confirmado: la web recarga al (re)conectar.
pub(crate) async fn emitir(
    pool: &sqlx::PgPool,
    tipo: &str,
    alerta_id: Option<i64>,
    accion_id: Option<i64>,
    viaje_id: Option<i64>,
    lote_id: Option<i64>,
) {
    let carga = serde_json::json!({
        "tipo": tipo,
        "alerta_id": alerta_id,
        "accion_id": accion_id,
        "viaje_id": viaje_id,
        "lote_id": lote_id,
    })
    .to_string();
    if let Err(error) = crate::db::eventos::notificar(pool, &carga).await {
        tracing::warn!(%error, "no se pudo publicar el evento del motor");
    }
}

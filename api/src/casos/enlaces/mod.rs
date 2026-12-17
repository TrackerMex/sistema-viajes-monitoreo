//! El enlace público de un viaje, visto por quien lo comparte
//! (enlace-publico-seguimiento, R1–R6 y R19). Un caso de uso por archivo.
//!
//! El recibo de un envío guarda solo el id del enlace: el token nunca sale de
//! su columna. Un reintento vuelve a leer el enlace y arma la misma URL; si
//! mientras tanto se apagó, responde 409 en vez de recuperarlo o crear otro.

pub mod actualizar_enlace;
pub mod crear_enlace;
pub mod revocar_enlace;
pub mod ver_enlace;

use serde_json::{Value, json};
use sqlx::PgPool;

use crate::db::enlaces::{self as db, Enlace};
use crate::db::fase;
use crate::db::recibos::{self, Recibo};
use crate::db::sesion::{TransaccionDeUsuario, transaccion_de_usuario};
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::AppError;

/// Comprueba que el usuario puede compartir el viaje y devuelve su cliente.
/// Uno ajeno, en la papelera o inexistente da el mismo 404 (R6).
async fn exigir_viaje(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    viaje: i64,
) -> Result<i64, AppError> {
    db::cliente_del_viaje(tx, viaje, &FiltroDeCliente::para(usuario, None))
        .await?
        .ok_or(AppError::NoEncontrado)
}

/// Un envío con clave, ya con sus bloqueos y el viaje comprobado.
struct Envio {
    tx: TransaccionDeUsuario,
    recibo: Recibo,
}

impl Envio {
    /// Orden de bloqueos: fase, clave del envío y viaje. La papelera toma los
    /// mismos en ese orden.
    async fn abrir(
        pool: &PgPool,
        usuario: &Usuario,
        viaje: i64,
        clave: String,
        metodo: &str,
        cuerpo: &Value,
    ) -> Result<Self, AppError> {
        let mut tx = transaccion_de_usuario(pool, usuario).await?;
        fase::confirmar_escritura(&mut tx).await?;
        let operacion = format!("{metodo} /viajes/{viaje}/enlaces");
        let mut recibo = Recibo::nuevo(usuario.id, clave, &operacion, "", cuerpo);
        recibo.reservar(&mut tx).await?;
        db::bloquear_viaje(&mut tx, viaje).await?;
        let cliente = exigir_viaje(&mut tx, usuario, viaje).await?;
        if !usuario.rol.es_monitoreo() {
            recibo = recibo.para_cliente(cliente);
        }
        Ok(Self { tx, recibo })
    }

    /// El enlace que dejó un intento anterior con la misma clave, si sigue
    /// activo. `None` si la clave es nueva.
    async fn repetido(&mut self, viaje: i64) -> Result<Option<Enlace>, AppError> {
        let anterior = self
            .recibo
            .anterior(&mut self.tx)
            .await
            .map_err(|error| match error {
                AppError::Conflicto => AppError::EnvioConOtrosDatos,
                otro => otro,
            })?;
        let Some((_, resultado)) = anterior else {
            return Ok(None);
        };
        let id = serde_json::from_str::<Value>(&resultado)
            .ok()
            .and_then(|hecho| hecho["enlace_id"].as_i64())
            .ok_or(AppError::Interno)?;
        db::activo(&mut self.tx, viaje)
            .await?
            .filter(|enlace| enlace.id == id)
            .map(Some)
            .ok_or(AppError::EnlaceInactivo)
    }

    async fn confirmar(mut self, estado: i16, enlace: &Enlace) -> Result<(), AppError> {
        let resultado = json!({ "enlace_id": enlace.id }).to_string();
        self.recibo
            .confirmar(&mut self.tx, estado, &resultado)
            .await?;
        self.tx.commit().await?;
        Ok(())
    }
}

/// Apaga el enlace del viaje dentro de la transacción de quien llama, que ya
/// tiene el bloqueo del viaje. Solo deja evento si el enlace estaba activo.
/// Devuelve si lo estaba.
pub(super) async fn apagar(
    tx: &mut TransaccionDeUsuario,
    operacion: &str,
    viaje: i64,
) -> Result<bool, AppError> {
    let activo = db::activo(tx, viaje).await?;
    db::revocar(tx, viaje).await?;
    if let Some(enlace) = &activo {
        db::registrar(
            tx,
            operacion,
            "enlace_revocado",
            enlace.id,
            Some(&enlace.para_evento()),
            None,
        )
        .await?;
    }
    Ok(activo.is_some())
}

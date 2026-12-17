//! Lo común a enviar un mensaje y avisar al operador (R3, R6): bloqueos,
//! visibilidad, reintentos y evento en una sola transacción.

use serde_json::{Map, Value, json};
use sqlx::PgPool;

use super::{exigir_viaje, rechazo};
use crate::db::enlaces::bloquear_viaje;
use crate::db::eventos::{self, Evento};
use crate::db::fase;
use crate::db::recibos::{Recibo, nueva_operacion};
use crate::db::sesion::{TransaccionDeUsuario, transaccion_de_usuario};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub(super) struct Envio {
    pub tx: TransaccionDeUsuario,
    pub cliente: i64,
    viaje: i64,
    recibo: Recibo,
}

/// Qué dice la bitácora de lo que se guardó. Nunca lleva el texto, el teléfono
/// ni la URL.
pub(super) struct Huella {
    pub accion: &'static str,
    pub entidad: &'static str,
    pub id: i64,
    pub tramo_numero: Option<i32>,
    pub despues: Option<Value>,
}

impl Envio {
    /// Orden de bloqueos: fase, clave del envío y viaje, como en los enlaces y
    /// la papelera. El bloqueo del viaje también ordena sus mensajes: quien
    /// recibe un id mayor confirma después.
    pub async fn abrir(
        pool: &PgPool,
        usuario: &Usuario,
        viaje: i64,
        clave: String,
        recurso: &str,
        cuerpo: &Value,
    ) -> Result<Self, AppError> {
        let mut tx = transaccion_de_usuario(pool, usuario).await?;
        fase::confirmar_escritura(&mut tx).await?;
        let operacion = format!("POST /viajes/{viaje}/{recurso}");
        let mut recibo = Recibo::nuevo(usuario.id, clave, &operacion, "", cuerpo);
        recibo.reservar(&mut tx).await?;
        bloquear_viaje(&mut tx, viaje).await?;
        let cliente = exigir_viaje(&mut tx, usuario, viaje).await?;
        if !usuario.rol.es_monitoreo() {
            recibo = recibo.para_cliente(cliente);
        }
        Ok(Self {
            tx,
            cliente,
            viaje,
            recibo,
        })
    }

    /// El id que dejó un intento anterior con la misma clave. El recibo no
    /// guarda nada más: quien repite vuelve a leer la fila.
    pub async fn repetido(&mut self) -> Result<Option<i64>, AppError> {
        self.recibo
            .anterior(&mut self.tx)
            .await
            .map_err(con_otros_datos)?
            .map(|(_, resultado)| {
                serde_json::from_str::<Value>(&resultado)
                    .ok()
                    .and_then(|hecho| hecho["id"].as_i64())
                    .ok_or(AppError::Interno)
            })
            .transpose()
    }

    /// Deja el evento y el recibo, y confirma todo junto.
    pub async fn confirmar(mut self, huella: Huella) -> Result<(), AppError> {
        let operacion = nueva_operacion(&mut self.tx).await?;
        let evento = Evento {
            accion: huella.accion.to_owned(),
            entidad: huella.entidad.to_owned(),
            entidad_id: huella.id,
            viaje_id: self.viaje,
            tramo_numero: huella.tramo_numero,
            antes: None,
            despues: huella.despues,
            motivo: None,
        };
        // Sin `RETURNING`: un rol cliente escribe el evento, pero no lo lee.
        eventos::registrar_del_editor(&mut self.tx, &operacion, &evento)
            .await
            .map_err(rechazo)?;
        let resultado = json!({ "id": huella.id }).to_string();
        self.recibo
            .confirmar(&mut self.tx, 201, &resultado)
            .await
            .map_err(con_otros_datos)?;
        self.tx.commit().await?;
        Ok(())
    }
}

fn con_otros_datos(error: AppError) -> AppError {
    match error {
        AppError::Conflicto => AppError::EnvioConOtrosDatos,
        otro => otro,
    }
}

/// Los campos del cuerpo, si es un objeto que solo trae `admitidos`.
pub(super) fn campos<'a>(
    cuerpo: &'a Value,
    admitidos: &[&str],
) -> Result<&'a Map<String, Value>, AppError> {
    cuerpo
        .as_object()
        .filter(|campos| {
            campos
                .keys()
                .all(|campo| admitidos.contains(&campo.as_str()))
        })
        .ok_or_else(|| {
            AppError::datos("cuerpo", "hay un campo que no corresponde a esta operación")
        })
}

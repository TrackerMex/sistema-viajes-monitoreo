//! Casos de uso de los catálogos del cliente: operadores, unidades,
//! contactos y rutas frecuentes (specs/migracion-portal-cliente, R28–R41).
//!
//! Toda escritura hace lo mismo, en una sola transacción de usuario:
//! confirma la fase, reserva el recibo de la clave, toma los bloqueos,
//! relee, comprueba la versión, cambia, anota sus eventos y guarda el
//! recibo. Si algo falla, no queda nada.

pub mod contactos;
pub mod operadores;
pub mod rutas;
pub mod unidades;

use std::sync::{Arc, OnceLock};

use serde_json::{Map, Value, json};
use sqlx::PgPool;

use crate::db::eventos::{EventoDeCatalogo, registrar_en_catalogo};
use crate::db::recibos::{self, Recibo};
use crate::db::sesion::{TransaccionDeUsuario, acceso_vigente, transaccion_de_usuario};
use crate::db::{clientes, fase};
use crate::domain::roles::{Rol, Usuario};
use crate::domain::viajes::FiltroDeCliente;
use crate::error::{AppError, Recurso};

/// Un campo de un cambio parcial. `None`: no vino. `Some(None)`: vino nulo o
/// vacío.
pub type Cambio<T> = Option<Option<T>>;

/// Lo que identifica un intento de escritura (R8 y R9).
#[derive(Clone)]
pub struct Envio {
    /// `Idempotency-Key`.
    pub clave: String,
    /// `If-Match`; vacía en las altas.
    pub version: String,
    /// El cuerpo normalizado, para la huella del recibo; nulo en las bajas.
    pub cuerpo: Value,
    /// De qué cliente es lo que se escribe. En un cambio se sabe hasta leer el
    /// recurso: lo anota [`reservar`] y lo consulta [`del_editor`].
    pub cliente: Arc<OnceLock<i64>>,
}

/// Espera una escritura del editor. Si falló porque a media petición perdió el
/// acceso, da el error de ese acceso (R1 y R3) y no el que causó: un 500
/// porque PostgreSQL le negó algo (42501), o el 409 de un cambio que ya no
/// tocó ninguna fila.
///
/// Un 42501 no dice de quién es la culpa: es igual si el usuario perdió su rol
/// que si a una migración le faltó un permiso. Por eso no se mira el código,
/// sino el acceso vigente: si sigue siendo el de la petición, el error es
/// nuestro y se queda como estaba (R6).
///
/// Solo cuenta el cliente de la petición: perder otro a la vez no vuelve un 404
/// el 409 de este (R9).
pub async fn del_editor<T>(
    pool: &PgPool,
    usuario: &Usuario,
    envio: &Envio,
    escritura: impl Future<Output = Result<T, AppError>>,
) -> Result<T, AppError> {
    let error = match escritura.await {
        Err(error @ (AppError::Interno | AppError::ConflictoDelPortal)) => error,
        resultado => return resultado,
    };
    // Si tampoco se puede saber, vale el primer error.
    let Ok((rol, clientes)) = acceso_vigente(pool, usuario).await else {
        return Err(error);
    };
    Err(match rol {
        None => AppError::SinAcceso,
        Some(rol) if rol != Rol::ClienteEditor => AppError::SinPermiso,
        Some(_) if envio.cliente.get().is_some_and(|c| !clientes.contains(c)) => {
            AppError::NoEncontradoDe(Recurso::Cliente)
        }
        Some(_) => error,
    })
}

pub(in crate::casos) async fn abrir(
    pool: &PgPool,
    usuario: &Usuario,
) -> Result<TransaccionDeUsuario, AppError> {
    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    Ok(tx)
}

/// 404 si `cliente` no existe o no es de los clientes del usuario (R3).
pub(in crate::casos) async fn exigir_cliente(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    cliente: i64,
) -> Result<(), AppError> {
    if usuario.clientes.contains(&cliente) && !clientes::nombres(tx, &[cliente]).await?.is_empty() {
        Ok(())
    } else {
        Err(AppError::NoEncontradoDe(Recurso::Cliente))
    }
}

/// Reserva la clave del intento. Con una confirmación anterior igual da su id
/// (R8): quien llama relee el recurso con la autorización vigente.
pub(in crate::casos) async fn reservar(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    envio: Envio,
    operacion: &str,
    cliente: i64,
) -> Result<(Recibo, Option<i64>), AppError> {
    // Al reintentar por un cambio simultáneo ya está anotado, y es el mismo.
    envio.cliente.get_or_init(|| cliente);
    let recibo = Recibo::nuevo(
        usuario.id,
        envio.clave,
        operacion,
        &envio.version,
        &envio.cuerpo,
    )
    .para_cliente(cliente);
    recibo.reservar(tx).await?;
    let anterior = recibo
        .anterior(tx)
        .await
        .map_err(AppError::para_portal)?
        .map(|(_, resultado)| {
            serde_json::from_str::<Value>(&resultado)
                .ok()
                .and_then(|resultado| resultado["id"].as_i64())
                .ok_or(AppError::Interno)
        })
        .transpose()?;
    Ok((recibo, anterior))
}

/// Guarda el recibo y confirma todo. El recibo solo lleva el estado y el id:
/// ni teléfonos ni correos salen de su tabla.
pub(in crate::casos) async fn confirmar(
    mut tx: TransaccionDeUsuario,
    recibo: &Recibo,
    estado: i16,
    id: i64,
) -> Result<(), AppError> {
    recibo
        .confirmar(&mut tx, estado, &json!({ "id": id }).to_string())
        .await
        .map_err(AppError::para_portal)?;
    tx.commit().await?;
    Ok(())
}

/// 409 si lo que se leyó ya no es lo vigente (R9).
pub(in crate::casos) fn comprobar_version(leida: &str, vigente: &str) -> Result<(), AppError> {
    if leida == vigente {
        Ok(())
    } else {
        Err(AppError::ConflictoDelPortal)
    }
}

/// Los campos que cambian entre dos estados de una entidad, para `antes` y
/// `despues` de su evento (R7).
#[derive(Default)]
struct Diferencias {
    antes: Map<String, Value>,
    despues: Map<String, Value>,
    /// Teléfonos y correos: solo se dice que cambiaron, nunca su valor.
    reservados: Vec<&'static str>,
}

impl Diferencias {
    fn campo<T: Into<Value> + PartialEq>(&mut self, nombre: &str, antes: T, despues: T) {
        if antes != despues {
            self.antes.insert(nombre.to_owned(), antes.into());
            self.despues.insert(nombre.to_owned(), despues.into());
        }
    }

    fn reservado(&mut self, nombre: &'static str, antes: Option<&str>, despues: Option<&str>) {
        if antes.unwrap_or_default() != despues.unwrap_or_default() {
            self.reservados.push(nombre);
        }
    }

    fn vacias(&self) -> bool {
        self.despues.is_empty() && self.reservados.is_empty()
    }

    async fn registrar(
        mut self,
        tx: &mut TransaccionDeUsuario,
        operacion: &str,
        entidad: &str,
        accion: &str,
        id: i64,
        cliente: i64,
    ) -> Result<(), AppError> {
        if !self.reservados.is_empty() {
            self.despues
                .insert("campos_cambiados".to_owned(), json!(self.reservados));
        }
        let evento = EventoDeCatalogo {
            accion,
            entidad,
            entidad_id: id,
            cliente_id: cliente,
            antes: (!self.antes.is_empty()).then_some(Value::Object(self.antes)),
            despues: Some(Value::Object(self.despues)),
        };
        registrar_en_catalogo(tx, operacion, &evento).await?;
        Ok(())
    }
}

/// La `operacion_id` que comparten los eventos de una petición.
pub(in crate::casos) async fn nueva_operacion(
    tx: &mut TransaccionDeUsuario,
) -> Result<String, AppError> {
    recibos::nueva_operacion(tx).await
}

/// Un `UPDATE` que no tocó su fila: la vio otra transacción antes.
fn exigir_una(filas: u64) -> Result<(), AppError> {
    if filas == 1 {
        Ok(())
    } else {
        Err(AppError::ConflictoDelPortal)
    }
}

/// La violación de una única es el 409 de su recurso.
fn repetido(error: sqlx::Error, conflicto: AppError) -> AppError {
    if error
        .as_database_error()
        .is_some_and(|error| error.is_unique_violation())
    {
        conflicto
    } else {
        error.into()
    }
}

/// Los clientes del usuario, para el filtro explícito de cada consulta.
fn sus_clientes(usuario: &Usuario) -> FiltroDeCliente {
    FiltroDeCliente::para(usuario, None)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r7_un_evento_dice_que_cambiaron_telefonos_y_correos_sin_su_valor() {
        let mut d = Diferencias::default();
        d.campo("nombre", "Ana", "Ana");
        d.campo("cargo", None::<String>, Some("Jefa".to_owned()));
        d.reservado("telefonos", None, Some("4775550001"));
        d.reservado("correos", Some("a@b.mx"), Some("a@b.mx"));
        assert_eq!(d.reservados, ["telefonos"]);
        assert_eq!(Value::Object(d.antes), json!({ "cargo": null }));
        assert_eq!(Value::Object(d.despues), json!({ "cargo": "Jefa" }));
    }

    #[test]
    fn r7_sin_cambios_no_hay_evento() {
        let mut d = Diferencias::default();
        d.campo("nombre", "Ana", "Ana");
        d.reservado("telefonos", None, Some(""));
        assert!(d.vacias());
    }
}

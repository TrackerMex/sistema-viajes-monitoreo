//! Rutas frecuentes de un cliente (specs/migracion-portal-cliente, R29 y R30).

use sqlx::PgPool;

use super::Envio;
use crate::db;
use crate::db::eventos::{EventoDeCatalogo, registrar_en_catalogo};
use crate::db::rutas::FilaRuta;
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::AppError;

pub struct RutaPorOcultar {
    pub cliente_id: i64,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
}

/// Vacío si el usuario no puede ver el cliente (R29).
pub async fn frecuentes(
    pool: &PgPool,
    usuario: &Usuario,
    cliente: i64,
    q: Option<&str>,
    limite: i64,
) -> Result<Vec<FilaRuta>, AppError> {
    let clientes = FiltroDeCliente::de_un_cliente(usuario, cliente);
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let rutas = db::rutas::frecuentes(&mut tx, cliente, &clientes, q, limite).await?;
    tx.commit().await?;
    Ok(rutas)
}

/// R30. Ocultar una ruta ya oculta no deja eventos.
pub async fn ocultar(
    pool: &PgPool,
    usuario: &Usuario,
    envio: Envio,
    ruta: RutaPorOcultar,
) -> Result<(), AppError> {
    let lugares = [&ruta.origen, &ruta.lugar_carga, &ruta.destino];
    if lugares.iter().all(|lugar| lugar.is_none()) {
        return Err(AppError::datos(
            "origen",
            "escribe el origen, el lugar de carga o el destino",
        ));
    }
    let cliente = ruta.cliente_id;
    let mut tx = super::abrir(pool, usuario).await?;
    super::exigir_cliente(&mut tx, usuario, cliente).await?;
    let (recibo, anterior) = super::reservar(
        &mut tx,
        usuario,
        envio,
        "POST /rutas-frecuentes/ocultar",
        cliente,
    )
    .await?;
    if anterior.is_some() {
        return Ok(());
    }
    let [origen, lugar_carga, destino] = lugares.map(Option::as_deref);
    let cambio = db::rutas::ocultar(&mut tx, cliente, origen, lugar_carga, destino).await?;
    let id = cambio.as_ref().map_or(0, |cambio| cambio.id);
    if let Some(cambio) = cambio {
        let operacion = super::nueva_operacion(&mut tx).await?;
        let evento = EventoDeCatalogo {
            accion: &cambio.accion,
            entidad: "ruta",
            entidad_id: cambio.id,
            cliente_id: cliente,
            antes: cambio.antes,
            despues: cambio.despues,
        };
        registrar_en_catalogo(&mut tx, &operacion, &evento).await?;
    }
    super::confirmar(tx, &recibo, 204, id).await
}

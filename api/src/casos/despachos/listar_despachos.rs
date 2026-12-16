//! Caso de uso: el listado de despachos (specs/migracion-lectura-viajes, R16).

use sqlx::PgPool;

use crate::db;
use crate::db::despachos::{FilaDespacho, FiltrosDeDespachos};
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::fechas::Fecha;
use crate::domain::paginacion::Paginacion;
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeticionDeDespachos<'a> {
    pub clientes: Option<&'a [i64]>,
    pub desde: Option<Fecha>,
    pub hasta: Option<Fecha>,
    pub lector: Option<&'a str>,
    pub paginacion: Paginacion,
}

/// Una página y el total. Un rol cliente solo ve su propio correo en
/// `lectores` (pregunta 2 de la spec).
pub async fn listar_despachos(
    pool: &PgPool,
    usuario: &Usuario,
    peticion: &PeticionDeDespachos<'_>,
    ahora: std::time::SystemTime,
) -> Result<(Vec<FilaDespacho>, i64, Vec<db::solicitudes::Destino>), sqlx::Error> {
    let filtros = FiltrosDeDespachos {
        clientes: FiltroDeCliente::para(usuario, peticion.clientes),
        desde: peticion.desde,
        hasta: peticion.hasta,
        lector: peticion.lector.map(str::to_owned),
    };
    let solo_el_lector = usuario.rol.es_cliente().then_some(usuario.id);
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let despachos =
        db::despachos::pagina(&mut tx, &filtros, solo_el_lector, peticion.paginacion).await?;
    let total = db::despachos::total(&mut tx, &filtros).await?;
    let edicion = if usuario.rol == crate::domain::roles::Rol::ClienteEditor {
        let ids: Vec<_> = despachos.iter().map(|d| d.id).collect();
        db::solicitudes::destinos(&mut tx, usuario, &ids, db::formato::segundos(ahora)).await?
    } else {
        Vec::new()
    };
    tx.commit().await?;
    Ok((despachos, total, edicion))
}

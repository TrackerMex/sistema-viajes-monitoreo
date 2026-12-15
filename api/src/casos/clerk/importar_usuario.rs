//! Caso de uso: `tracker-api clerk importar --usuario <id>` (R19). Un solo
//! usuario activo sin vínculo, para probar con uno antes de sincronizar a
//! todos.

use sqlx::PgConnection;

use crate::casos::clerk::reconciliar::reconciliar;
use crate::casos::clerk::{Detencion, Linea};
use crate::clerk::backend::ClienteClerk;
use crate::db;

/// Por qué no se puede importar ese usuario (código 2, sin cambiar nada).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoImportable {
    NoExiste,
    Inactivo,
    YaVinculado,
}

pub enum Importacion {
    Hecha(Linea),
    NoImportable(NoImportable),
}

pub async fn importar_usuario(
    clerk: &ClienteClerk,
    conn: &mut PgConnection,
    usuario_id: i64,
    simular: bool,
) -> Result<Importacion, Detencion> {
    let Some(usuario) = db::vinculos::uno(conn, usuario_id).await? else {
        return Ok(Importacion::NoImportable(NoImportable::NoExiste));
    };
    if usuario.vinculo.is_some() {
        return Ok(Importacion::NoImportable(NoImportable::YaVinculado));
    }
    match &usuario.datos {
        None => Ok(Importacion::NoImportable(NoImportable::NoExiste)),
        Some(datos) if !datos.activo => Ok(Importacion::NoImportable(NoImportable::Inactivo)),
        Some(_) => reconciliar(clerk, conn, &usuario, simular)
            .await
            .map(Importacion::Hecha),
    }
}

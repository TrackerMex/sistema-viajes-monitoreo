//! Caso de uso: quién soy (R1). Nombre, correo, rol efectivo y clientes del
//! usuario de la sesión, leídos con su transacción de usuario.

use sqlx::PgPool;

use crate::db;
use crate::db::sesion::transaccion_de_usuario;
use crate::domain::roles::{Rol, Usuario};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SesionActual {
    pub nombre: String,
    pub correo: String,
    pub rol: Rol,
    /// `(id, nombre)` por nombre; vacío para monitoreo, que no se filtra por
    /// cliente.
    pub clientes: Vec<(i64, String)>,
}

/// `None` si RLS no deja ver al usuario (no debería pasar: el extractor ya
/// comprobó su rol).
pub async fn sesion_actual(
    pool: &PgPool,
    usuario: &Usuario,
) -> Result<Option<SesionActual>, sqlx::Error> {
    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    let Some((nombre, correo)) = db::usuarios::nombre_y_correo(&mut tx, usuario.id).await? else {
        return Ok(None);
    };
    let clientes = if usuario.rol.es_cliente() {
        db::clientes::nombres(&mut tx, &usuario.clientes).await?
    } else {
        Vec::new()
    };
    tx.commit().await?;
    Ok(Some(SesionActual {
        nombre,
        correo,
        rol: usuario.rol,
        clientes,
    }))
}

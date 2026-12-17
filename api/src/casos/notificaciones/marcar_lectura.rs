use super::Listado;
use crate::{
    db::{fase, notificaciones, sesion::transaccion_de_usuario},
    domain::{notificaciones::primeros_ids, roles::Usuario},
    error::AppError,
};
use sqlx::PgPool;
use std::time::SystemTime;

pub enum Marca {
    Una(i64),
    Varias(Vec<i64>),
    Todas,
}

impl Marca {
    fn seleccion(self) -> Result<Option<Vec<i64>>, AppError> {
        match self {
            Self::Una(id) if id > 0 => Ok(Some(vec![id])),
            Self::Una(_) => Err(AppError::datos("id", "se requiere un entero positivo")),
            Self::Varias(ids) => {
                let ids = primeros_ids(ids.into_iter());
                if ids.is_empty() {
                    return Err(AppError::datos(
                        "ids",
                        "se requiere al menos un entero positivo",
                    ));
                }
                Ok(Some(ids))
            }
            Self::Todas => Ok(None),
        }
    }
}

pub async fn marcar_lectura(
    pool: &PgPool,
    usuario: &Usuario,
    marca: Marca,
    ahora: SystemTime,
) -> Result<Listado, AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let ids = marca.seleccion()?;
    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    fase::confirmar_escritura(&mut tx)
        .await
        .map_err(AppError::para_notificaciones)?;
    notificaciones::marcar(&mut tx, ids.as_deref(), ahora).await?;
    let lotes = notificaciones::listar(&mut tx, ahora).await?;
    tx.commit().await?;
    Ok(Listado {
        lotes,
        solo_lectura: false,
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r5_r6_r7_una_seleccion_invalida_nunca_marca_todas() {
        for marca in [
            Marca::Una(0),
            Marca::Una(-5),
            Marca::Varias(vec![]),
            Marca::Varias(vec![0, -1]),
        ] {
            assert!(matches!(marca.seleccion(), Err(AppError::Invalido { .. })));
        }
        assert_eq!(
            Marca::Varias((-2..=105).collect()).seleccion(),
            Ok(Some((1..=100).collect()))
        );
        assert_eq!(Marca::Todas.seleccion(), Ok(None));
    }
}

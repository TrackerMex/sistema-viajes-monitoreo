//! Escrituras de unidades (specs/migracion-portal-cliente, R35 y R37). La
//! lectura es `casos::unidades::listar_unidades`.

use sqlx::PgPool;

use super::{Cambio, Diferencias, Envio};
use crate::db;
use crate::db::programacion::{bloquear_texto, comprobar_operador_de_unidad};
use crate::db::sesion::TransaccionDeUsuario;
use crate::db::unidades::{DatosDeUnidad, FilaUnidad};
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::{AppError, Recurso};

pub struct AltaDeUnidad {
    pub cliente_id: i64,
    pub economico: String,
    pub placas: Option<String>,
    pub operador_id: Option<i64>,
    pub telefonos: Option<String>,
    pub equipos: Option<String>,
}

#[derive(Default)]
pub struct CambioDeUnidad {
    pub economico: Option<String>,
    pub placas: Cambio<String>,
    pub operador_id: Cambio<i64>,
    pub telefonos: Cambio<String>,
    pub equipos: Cambio<String>,
}

pub const NO_ENCONTRADA: AppError = AppError::NoEncontradoDe(Recurso::Unidad);

async fn leer(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    id: i64,
) -> Result<FilaUnidad, AppError> {
    db::unidades::leer(tx, id, &super::sus_clientes(usuario))
        .await?
        .ok_or(NO_ENCONTRADA)
}

/// El nombre de un operador activo del cliente, o el 404 de R3: un operador
/// de otro cliente, aunque también sea del usuario, no sirve para la unidad.
async fn nombre_del_operador(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    cliente: i64,
    id: i64,
) -> Result<String, AppError> {
    db::operadores::leer(tx, id, &super::sus_clientes(usuario))
        .await?
        .filter(|operador| operador.activo && operador.cliente_id == cliente)
        .map(|operador| operador.nombre)
        .ok_or(AppError::NoEncontradoDe(Recurso::Operador))
}

fn diferencias(antes: Option<&FilaUnidad>, despues: &DatosDeUnidad) -> Diferencias {
    let mut d = Diferencias::default();
    d.campo(
        "economico",
        antes.map(|a| a.economico.clone()),
        Some(despues.economico.clone()),
    );
    d.campo(
        "operador_id",
        antes.and_then(|a| a.operador_asignado),
        despues.operador_id,
    );
    for (campo, antes, despues) in [
        ("placas", antes.map(|a| &a.placas), &despues.placas),
        ("operador", antes.map(|a| &a.operador), &despues.operador),
        ("equipos", antes.map(|a| &a.equipos), &despues.equipos),
    ] {
        d.campo(campo, antes.cloned().flatten(), despues.clone());
    }
    d.reservado(
        "telefonos",
        antes.and_then(|a| a.telefonos.as_deref()),
        despues.telefonos.as_deref(),
    );
    d
}

/// Con un operador nuevo, ningún viaje activo de la unidad puede empalmarse
/// con otro de ese operador; sin operador, la unidad no puede tener viajes
/// activos (R37).
async fn comprobar_reasignacion(
    tx: &mut TransaccionDeUsuario,
    unidad: i64,
    operador: Option<i64>,
    clientes: &FiltroDeCliente,
) -> Result<(), AppError> {
    match operador {
        Some(operador) => comprobar_operador_de_unidad(tx, unidad, operador).await,
        None if db::unidades::con_viajes_activos(tx, unidad, clientes).await? => {
            Err(AppError::OperadorRequerido)
        }
        None => Ok(()),
    }
}

/// R35. Con el económico de una unidad dada de baja la reactiva, como
/// `upsert_unidad` del PHP: lo recibido reemplaza a lo guardado y lo que no
/// vino se conserva.
pub async fn crear(
    pool: &PgPool,
    usuario: &Usuario,
    envio: Envio,
    datos: AltaDeUnidad,
) -> Result<FilaUnidad, AppError> {
    let clientes = super::sus_clientes(usuario);
    let cliente = datos.cliente_id;
    let mut tx = super::abrir(pool, usuario).await?;
    super::exigir_cliente(&mut tx, usuario, cliente).await?;
    let (recibo, anterior) =
        super::reservar(&mut tx, usuario, envio, "POST /unidades", cliente).await?;
    if let Some(id) = anterior {
        return leer(&mut tx, usuario, id).await;
    }

    bloquear_texto(&mut tx, "economico", cliente, &datos.economico, None).await?;
    let previa =
        db::unidades::con_economico(&mut tx, cliente, &datos.economico, None, &clientes).await?;
    if previa.as_ref().is_some_and(|unidad| unidad.activo) {
        return Err(AppError::UnidadRepetida);
    }
    if let Some(unidad) = &previa {
        db::unidades::bloquear(&mut tx, &[unidad.id]).await?;
    }
    let operadores: Vec<i64> = [
        datos.operador_id,
        previa.as_ref().and_then(|unidad| unidad.operador_asignado),
    ]
    .into_iter()
    .flatten()
    .collect();
    db::operadores::bloquear(&mut tx, &operadores).await?;
    let previa = match previa {
        Some(unidad) => Some(leer(&mut tx, usuario, unidad.id).await?),
        None => None,
    };

    // Un operador guardado que ya está dado de baja no vuelve con la unidad.
    let operador_id = datos
        .operador_id
        .or_else(|| previa.as_ref().and_then(|unidad| unidad.operador_id));
    let operador = match operador_id {
        Some(id) => Some(nombre_del_operador(&mut tx, usuario, cliente, id).await?),
        None => None,
    };
    let guardado =
        |campo: fn(&FilaUnidad) -> &Option<String>| previa.as_ref().and_then(|u| campo(u).clone());
    let nuevos = DatosDeUnidad {
        economico: previa
            .as_ref()
            .map_or(datos.economico, |unidad| unidad.economico.clone()),
        placas: datos.placas.or_else(|| guardado(|u| &u.placas)),
        operador_id,
        operador,
        telefonos: datos.telefonos.or_else(|| guardado(|u| &u.telefonos)),
        equipos: datos.equipos.or_else(|| guardado(|u| &u.equipos)),
    };
    let mut d = diferencias(previa.as_ref(), &nuevos);
    let (id, accion) = match &previa {
        Some(unidad) => {
            if operador_id.is_none() || operador_id != unidad.operador_asignado {
                comprobar_reasignacion(&mut tx, unidad.id, operador_id, &clientes).await?;
            }
            super::exigir_una(
                db::unidades::guardar(&mut tx, unidad.id, &clientes, &nuevos).await?,
            )?;
            d.campo("activo", false, true);
            (unidad.id, "unidad_reactivada")
        }
        None => {
            d.antes.clear();
            let id = db::unidades::insertar(&mut tx, cliente, &nuevos)
                .await
                .map_err(|error| super::repetido(error, AppError::UnidadRepetida))?;
            (id, "unidad_creada")
        }
    };
    let operacion = super::nueva_operacion(&mut tx).await?;
    d.registrar(&mut tx, &operacion, "unidad", accion, id, cliente)
        .await?;
    let guardada = leer(&mut tx, usuario, id).await?;
    super::confirmar(tx, &recibo, 201, id).await?;
    Ok(guardada)
}

/// R37.
pub async fn cambiar(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    envio: Envio,
    cambio: CambioDeUnidad,
) -> Result<FilaUnidad, AppError> {
    let clientes = super::sus_clientes(usuario);
    let mut tx = super::abrir(pool, usuario).await?;
    let previa = leer(&mut tx, usuario, id).await?;
    let cliente = previa.cliente_id;
    let version = envio.version.clone();
    let operacion = format!("PATCH /unidades/{id}");
    let (recibo, anterior) = super::reservar(&mut tx, usuario, envio, &operacion, cliente).await?;
    if anterior.is_some() {
        return leer(&mut tx, usuario, id).await;
    }

    bloquear_texto(
        &mut tx,
        "economico",
        cliente,
        &previa.economico,
        cambio.economico.as_deref(),
    )
    .await?;
    db::unidades::bloquear(&mut tx, &[id]).await?;
    let operadores: Vec<i64> = [previa.operador_asignado, cambio.operador_id.flatten()]
        .into_iter()
        .flatten()
        .collect();
    db::operadores::bloquear(&mut tx, &operadores).await?;
    let actual = leer(&mut tx, usuario, id).await?;
    if !actual.activo {
        return Err(NO_ENCONTRADA);
    }
    super::comprobar_version(&version, &actual.version)?;
    // Los bloqueos salieron de `previa`: si cambió, faltaría alguno.
    super::comprobar_version(&previa.version, &actual.version)?;

    let (operador_id, operador) = match cambio.operador_id {
        None => (actual.operador_asignado, actual.operador.clone()),
        Some(None) => (None, None),
        Some(Some(nuevo)) if Some(nuevo) == actual.operador_id => {
            (actual.operador_asignado, actual.operador.clone())
        }
        Some(Some(nuevo)) => (
            Some(nuevo),
            Some(nombre_del_operador(&mut tx, usuario, cliente, nuevo).await?),
        ),
    };
    let nuevos = DatosDeUnidad {
        economico: cambio.economico.unwrap_or_else(|| actual.economico.clone()),
        placas: cambio.placas.unwrap_or_else(|| actual.placas.clone()),
        operador_id,
        operador,
        telefonos: cambio.telefonos.unwrap_or_else(|| actual.telefonos.clone()),
        equipos: cambio.equipos.unwrap_or_else(|| actual.equipos.clone()),
    };
    let d = diferencias(Some(&actual), &nuevos);
    if !d.vacias() {
        if nuevos.economico != actual.economico
            && db::unidades::con_economico(&mut tx, cliente, &nuevos.economico, Some(id), &clientes)
                .await?
                .is_some()
        {
            return Err(AppError::UnidadRepetida);
        }
        if nuevos.operador_id != actual.operador_asignado {
            comprobar_reasignacion(&mut tx, id, nuevos.operador_id, &clientes).await?;
        }
        let filas = db::unidades::guardar(&mut tx, id, &clientes, &nuevos)
            .await
            .map_err(|error| super::repetido(error, AppError::UnidadRepetida))?;
        super::exigir_una(filas)?;
        let operacion = super::nueva_operacion(&mut tx).await?;
        d.registrar(
            &mut tx,
            &operacion,
            "unidad",
            "unidad_cambiada",
            id,
            cliente,
        )
        .await?;
    }
    let guardada = leer(&mut tx, usuario, id).await?;
    super::confirmar(tx, &recibo, 200, id).await?;
    Ok(guardada)
}

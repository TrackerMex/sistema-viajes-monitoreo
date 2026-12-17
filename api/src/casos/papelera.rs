//! R22–R24. Las marcas, el recálculo, el grupo restaurable, cada evento y
//! el recibo comparten una sola transacción de monitoreo.
use super::guardar_viaje::Efecto;
use crate::db::{
    eventos::{self, Evento},
    fase, monitoreo,
    papelera::{self, Fila, Seleccion, Vinculo},
    programacion,
    recibos::{self, Recibo},
    sesion::{self, TransaccionDeUsuario as Tx},
    version,
};
use crate::domain::{
    estados::{self, EstadoTramo},
    paginacion::Paginacion,
    roles::Usuario,
    viajes::EstadoViaje,
};
use crate::error::AppError;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct ResultadoPapelera {
    pub id: i64,
    pub operacion: String,
    pub version: String,
    pub efectos: Vec<Efecto>,
}

pub enum Destino {
    Eliminar { viaje: i64, tramo: Option<i64> },
    Restaurar(String),
}

impl Destino {
    fn ruta(&self) -> String {
        match self {
            Self::Eliminar {
                viaje,
                tramo: Some(t),
            } => format!("POST /viajes/{viaje}/tramos/{t}/papelera"),
            Self::Eliminar { viaje, tramo: None } => format!("POST /viajes/{viaje}/papelera"),
            Self::Restaurar(id) => format!("POST /papelera/{id}/restauraciones"),
        }
    }
}

pub async fn listar(
    pool: &PgPool,
    usuario: &Usuario,
    p: Paginacion,
) -> Result<(i64, Vec<Fila>), AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let mut tx = sesion::transaccion_de_lectura(pool, usuario).await?;
    let pagina = papelera::listar(&mut tx, p).await?;
    tx.commit().await?;
    Ok(pagina)
}

/// Al reintentar, la sesión y el acceso al conjunto se verifican incluso si
/// el viaje ya no aparece en la vista operativa por la baja confirmada.
pub async fn ejecutar(
    pool: &PgPool,
    usuario: &Usuario,
    destino: Destino,
    version: &str,
    clave: String,
    cuerpo: Value,
) -> Result<ResultadoPapelera, AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let mut tx = sesion::transaccion_de_usuario(pool, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    let recibo = Recibo::nuevo(usuario.id, clave, &destino.ruta(), version, &cuerpo);
    recibo.reservar(&mut tx).await?;
    let viaje = match &destino {
        Destino::Eliminar { viaje, .. } => *viaje,
        Destino::Restaurar(id) => papelera::viaje_de_operacion(&mut tx, id).await?,
    };
    programacion::bloquear_para_restaurar(&mut tx, viaje).await?;
    if let Some((_, json)) = recibo.anterior(&mut tx).await? {
        let r = serde_json::from_str(&json).map_err(|_| AppError::Interno)?;
        tx.commit().await?;
        return Ok(r);
    }
    let r = match destino {
        Destino::Eliminar { tramo, .. } => {
            recibos::validar_destino(&mut tx, viaje, tramo).await?;
            if version::viaje(&mut tx, viaje).await?.as_deref() != Some(version) {
                return Err(AppError::Conflicto);
            }
            let motivo = cuerpo
                .get("motivo")
                .and_then(Value::as_str)
                .filter(|m| (1..=255).contains(&m.chars().count()) && cuerpo == json!({"motivo":m}))
                .ok_or_else(|| {
                    AppError::datos("motivo", "envía únicamente un motivo de 1 a 255 caracteres")
                })?;
            eliminar(&mut tx, viaje, tramo, motivo).await?
        }
        Destino::Restaurar(id) => {
            if cuerpo != json!({"operacion":id}) {
                return Err(AppError::datos(
                    "operacion",
                    "debe coincidir con el conjunto a restaurar",
                ));
            }
            let fila = papelera::fila(&mut tx, &id)
                .await?
                .ok_or(AppError::Conflicto)?;
            if fila.version != version || fila.bloqueo.is_some() {
                return Err(AppError::Conflicto);
            }
            restaurar(&mut tx, fila).await?
        }
    };
    let texto = serde_json::to_string(&r).map_err(|_| AppError::Interno)?;
    recibo.confirmar(&mut tx, 200, &texto).await?;
    tx.commit().await?;
    Ok(r)
}

async fn eliminar(
    tx: &mut Tx,
    viaje: i64,
    tramo: Option<i64>,
    motivo: &str,
) -> Result<ResultadoPapelera, AppError> {
    let previo = estado_viaje(tx, viaje).await?;
    let abiertos = monitoreo::tramos(tx, viaje).await?;
    let ultimo = abiertos
        .iter()
        .any(|t| Some(t.id) == tramo && t.estado != EstadoTramo::Cancelado)
        && !abiertos
            .iter()
            .any(|t| Some(t.id) != tramo && t.estado != EstadoTramo::Cancelado);
    let incluye_viaje = tramo.is_none() || ultimo;
    let tramos: Vec<_> = abiertos
        .iter()
        .filter(|t| incluye_viaje || Some(t.id) == tramo)
        .map(|t| t.id)
        .collect();
    let vinculos = papelera::vinculos(tx, viaje, &tramos, false).await?;
    let despachos = vinculos.iter().filter_map(|t| t.despacho).collect();
    let seleccion = Seleccion {
        viaje,
        incluye_viaje,
        tramos,
        despachos,
    };
    let operacion = recibos::nueva_operacion(tx).await?;
    let instante = seleccion.marcar(tx, Some(motivo)).await?;
    seleccion
        .registrar(tx, &operacion, previo.como_texto(), &instante, motivo)
        .await?;
    // enlace-publico-seguimiento, R19: restaurar el viaje no lo revive.
    if incluye_viaje {
        super::enlaces::apagar(tx, &operacion, viaje).await?;
    }
    verificar(tx, &seleccion, true).await?;
    let efectos = aplicar(tx, &seleccion, &vinculos, previo, &operacion, Some(motivo)).await?;
    let fila = papelera::fila(tx, &operacion)
        .await?
        .ok_or(AppError::Interno)?;
    Ok(ResultadoPapelera {
        id: fila.id,
        operacion,
        version: fila.version,
        efectos,
    })
}

async fn restaurar(tx: &mut Tx, fila: Fila) -> Result<ResultadoPapelera, AppError> {
    let viaje = fila.viaje_id;
    let seleccion = Seleccion {
        viaje,
        incluye_viaje: fila.entidad == "viaje",
        tramos: fila.tramos,
        despachos: fila.despachos,
    };
    let vinculos = verificar(tx, &seleccion, true).await?;
    seleccion.marcar(tx, None).await?;
    let previo = estado_viaje(tx, viaje).await?;
    verificar(tx, &seleccion, false).await?;
    // Un viaje cancelado conserva su estado y no ocupa unidad ni operador.
    if previo != EstadoViaje::Cancelado {
        programacion::comprobar_reapertura(tx, viaje).await?;
    }
    papelera::cerrar(tx, &fila.operacion).await?;
    let id = recibos::nueva_operacion(tx).await?;
    let efectos = aplicar(tx, &seleccion, &vinculos, previo, &id, None).await?;
    let version = version::viaje(tx, viaje)
        .await?
        .ok_or(AppError::Conflicto)?;
    Ok(ResultadoPapelera {
        id: viaje,
        operacion: fila.operacion,
        version,
        efectos,
    })
}

async fn verificar(tx: &mut Tx, s: &Seleccion, eliminados: bool) -> Result<Vec<Vinculo>, AppError> {
    let filas = papelera::vinculos(tx, s.viaje, &s.tramos, eliminados).await?;
    if !filas
        .iter()
        .filter_map(|t| t.despacho)
        .eq(s.despachos.iter().copied())
    {
        return Err(AppError::Conflicto);
    }
    Ok(filas)
}

async fn estado_viaje(tx: &mut Tx, id: i64) -> Result<EstadoViaje, AppError> {
    monitoreo::viaje(tx, id)
        .await?
        .ok_or(AppError::NoEncontrado)?
        .parse()
        .map_err(|_| AppError::Interno)
}

async fn aplicar(
    tx: &mut Tx,
    s: &Seleccion,
    vinculos: &[Vinculo],
    previo: EstadoViaje,
    operacion: &str,
    motivo: Option<&str>,
) -> Result<Vec<Efecto>, AppError> {
    let baja = motivo.is_some();
    let mut cambios = Vec::new();
    let mut cambio = |entidad: &str,
                      id: i64,
                      numero: Option<i32>,
                      estado: Option<&str>,
                      nuevo: Option<&str>,
                      marcar: bool| {
        let datos = |en_papelera: bool, e: Option<&str>| {
            let mut d = json!({"en_papelera":en_papelera});
            if let Some(e) = e {
                d["estado"] = json!(e);
            }
            d
        };
        cambios.push(Evento {
            viaje_id: s.viaje,
            entidad: entidad.into(),
            entidad_id: id,
            tramo_numero: numero,
            accion: if baja { "enviar_papelera" } else { "restaurar" }.into(),
            antes: Some(datos(marcar && !baja, estado)),
            despues: Some(datos(marcar && baja, nuevo)),
            motivo: motivo.map(str::to_owned),
        });
    };
    for t in vinculos {
        cambio(
            "tramo",
            t.id,
            Some(t.numero),
            Some(&t.estado),
            Some(&t.estado),
            true,
        );
        if let Some(d) = t.despacho {
            cambio("despacho", d, Some(t.numero), None, None, true);
        }
    }
    let mut nuevo = previo;
    if !s.incluye_viaje && previo != EstadoViaje::Cancelado {
        nuevo = estados::agregado(&monitoreo::tramos(tx, s.viaje).await?);
        if previo != nuevo {
            monitoreo::estado_viaje(tx, s.viaje, nuevo.como_texto()).await?;
        }
    }
    if s.incluye_viaje || nuevo != previo {
        cambio(
            "viaje",
            s.viaje,
            None,
            Some(previo.como_texto()),
            Some(nuevo.como_texto()),
            s.incluye_viaje,
        );
    }
    let mut efectos = Vec::new();
    for evento in cambios {
        eventos::registrar(tx, operacion, &evento).await?;
        efectos.push(Efecto {
            entidad: evento.entidad,
            entidad_id: evento.entidad_id,
            accion: evento.accion,
            despues: evento.despues,
        });
    }
    Ok(efectos)
}

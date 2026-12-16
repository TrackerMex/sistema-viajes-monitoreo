//! R25–R28. Una solicitud propone cambios. Solo la aplicación del administrador
//! modifica el despacho y el programa vinculado en una misma transacción.
use crate::db::{
    fase, programacion,
    recibos::{self, Recibo},
    sesion::{TransaccionDeUsuario as Tx, transaccion_de_lectura, transaccion_de_usuario},
    solicitudes::{self as db, Destino, Fila, Filtros},
};
use crate::domain::{
    estados::instante_valido,
    roles::{Rol, Usuario},
};
use crate::error::AppError;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use utoipa::ToSchema;

const CAMPOS: [&str; 10] = [
    "folio",
    "ruta",
    "origen",
    "lugar_carga",
    "destino",
    "instrucciones",
    "salida_patio_programada",
    "cita_carga",
    "salida_carga_programada",
    "descarga_programada",
];
const HORAS: [&str; 4] = [
    "salida_patio_programada",
    "cita_carga",
    "salida_carga_programada",
    "descarga_programada",
];

/// El detalle de edición se aplana solo en despachos del editor. Para el
/// resto de roles, ninguna de estas propiedades forma parte del objeto.
#[derive(Debug, Serialize, ToSchema)]
pub struct EdicionDisponible {
    #[schema(required = false)]
    pub version: String,
    #[schema(required = false)]
    pub puede_solicitar_edicion: bool,
    #[schema(required = false)]
    pub motivo_no_disponible: Option<&'static str>,
    #[schema(required = false)]
    pub campos_solicitables: Vec<&'static str>,
}

pub fn disponibilidad(d: &Destino) -> EdicionDisponible {
    let motivo = if !d.fuera_de_ventana {
        Some("La solicitud se habilita después del día de captura.")
    } else if d.tramo.is_none() {
        Some("No hay un tramo vinculado de forma inequívoca.")
    } else if !d.abierto {
        Some("El tramo o el viaje está cerrado.")
    } else if d.pendiente {
        Some("Ya hay una solicitud por atender.")
    } else {
        None
    };
    EdicionDisponible {
        version: d.version.clone(),
        puede_solicitar_edicion: motivo.is_none(),
        motivo_no_disponible: motivo,
        campos_solicitables: CAMPOS
            .into_iter()
            .filter(|k| motivo.is_none() && (*k != "folio" || d.todos_abiertos))
            .collect(),
    }
}

#[derive(Serialize, ToSchema)]
pub struct ResumenSolicitudes {
    pub por_atender: i64,
    pub atendidas: i64,
}
#[derive(Serialize, ToSchema)]
pub struct BandejaSolicitudes {
    pub solicitudes: Vec<SolicitudEdicion>,
    pub pagina: i64,
    pub limite: i64,
    pub total: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resumen: Option<ResumenSolicitudes>,
}
#[derive(Serialize, ToSchema)]
pub struct SolicitudEdicion {
    pub id: i64,
    pub estado: String,
    pub folio: Option<String>,
    pub tramo_numero: Option<i64>,
    pub cliente: String,
    pub unidad: Option<String>,
    pub motivo: String,
    pub campos_solicitados: Value,
    pub valores_actuales: Value,
    pub valores_aplicados: Option<Value>,
    pub comentario_admin: Option<String>,
    pub created_at: String,
    pub reviewed_at: Option<String>,
    pub applied_at: Option<String>,
    pub cancelled_at: Option<String>,
    #[serde(flatten)]
    pub revision: Option<RevisionSolicitud>,
}
/// Propiedades exclusivas de la bandeja de administración. El historial
/// del cliente conserva el mismo esquema base sin esta ampliación.
#[derive(Serialize, ToSchema)]
pub struct RevisionSolicitud {
    #[schema(required = false)]
    pub despacho_id: i64,
    #[schema(required = false)]
    pub cliente_id: i64,
    #[schema(required = false)]
    pub solicitado_por: Option<String>,
    #[schema(required = false)]
    pub revisado_por: Option<String>,
    #[schema(required = false)]
    pub valores_vigentes: Option<Value>,
    #[schema(required = false)]
    pub tiene_conflicto: bool,
    #[schema(required = false)]
    pub version: String,
}

fn version(s: &Fila, d: Option<&Destino>) -> String {
    let mut h = Sha256::new();
    h.update(&s.version);
    if let Some(d) = d {
        h.update(&d.version);
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn objeto(s: &str) -> Option<Value> {
    let mut v: Value = serde_json::from_str(s).ok()?;
    for (k, dato) in v.as_object_mut()? {
        if HORAS.contains(&k.as_str())
            && let Some(texto) = dato.as_str()
            && texto.len() == 19
            && texto.as_bytes()[10] == b' '
        {
            *dato = Value::String(format!("{}-06:00", texto.replace(' ', "T")));
        }
    }
    Some(v)
}

fn originales_coinciden(s: &Fila, d: &Destino) -> bool {
    let (Some(cambios), Some(antes), Some(actuales), Some(programa)) = (
        objeto(&s.campos_solicitados),
        objeto(&s.valores_actuales),
        d.vigentes.as_deref().and_then(objeto),
        d.programa.as_deref().and_then(objeto),
    ) else {
        return false;
    };
    let Some(campos) = cambios.as_object() else {
        return false;
    };
    if !d.abierto
        || campos.is_empty()
        || campos.keys().any(|k| {
            !CAMPOS.contains(&k.as_str())
                || antes.get(k).is_none()
                || antes[k] != actuales[k]
                || antes[k] != programa[k]
        })
    {
        return false;
    }
    if let Some(texto) = s.captura.as_ref() {
        let Some(captura) = objeto(texto) else {
            return false;
        };
        if captura["tramo_id"] != json!(d.tramo)
            || captura["cambios"] != cambios
            || (campos.contains_key("folio") && captura["despachos"] != json!(d.vinculados))
        {
            return false;
        }
    }
    true
}
fn presentar(s: Fila, d: Option<&Destino>, propia: bool) -> SolicitudEdicion {
    let revision = (!propia).then(|| RevisionSolicitud {
        version: version(&s, d),
        tiene_conflicto: matches!(s.estado.as_str(), "pendiente" | "en_revision")
            && d.is_none_or(|d| !originales_coinciden(&s, d)),
        despacho_id: s.despacho_id,
        cliente_id: s.cliente_id,
        solicitado_por: s.solicitado_por.clone(),
        revisado_por: s.revisado_por.clone(),
        valores_vigentes: d.and_then(|d| d.vigentes.as_deref()).and_then(objeto).map(
            |mut valores| {
                let pedidos = objeto(&s.campos_solicitados).unwrap_or(Value::Null);
                if let Some(m) = valores.as_object_mut() {
                    m.retain(|k, _| pedidos.get(k).is_some());
                }
                valores
            },
        ),
    });
    let campos = |texto: &str| {
        let mut valores = objeto(texto).unwrap_or_else(|| json!({}));
        if let Some(m) = valores.as_object_mut() {
            m.retain(|k, _| CAMPOS.contains(&k.as_str()));
        }
        valores
    };
    SolicitudEdicion {
        id: s.id,
        estado: s.estado,
        folio: s.folio,
        tramo_numero: s.tramo_numero,
        cliente: s.cliente,
        unidad: s.unidad,
        motivo: s.motivo,
        campos_solicitados: campos(&s.campos_solicitados),
        valores_actuales: campos(&s.valores_actuales),
        valores_aplicados: s.valores_aplicados.as_deref().map(campos),
        comentario_admin: s.comentario_admin,
        created_at: s.created_at,
        reviewed_at: s.reviewed_at,
        applied_at: s.applied_at,
        cancelled_at: s.cancelled_at,
        revision,
    }
}

pub async fn listar(
    pool: &PgPool,
    u: &Usuario,
    f: Filtros<'_>,
    ahora: f64,
) -> Result<BandejaSolicitudes, AppError> {
    if !(if f.propias {
        u.rol.es_cliente()
    } else {
        u.rol == Rol::Admin
    }) {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_lectura(pool, u).await?;
    let (filas, total, por_atender, atendidas) = db::listar(&mut tx, u, &f).await?;
    let destinos = if f.propias {
        Vec::new()
    } else {
        let ids: Vec<_> = filas.iter().map(|s| s.despacho_id).collect();
        db::destinos(&mut tx, u, &ids, ahora).await?
    };
    tx.commit().await?;
    let solicitudes = filas
        .into_iter()
        .map(|s| {
            let d = destinos
                .iter()
                .find(|d| d.id == s.despacho_id && d.cliente_id == s.cliente_id);
            presentar(s, d, f.propias)
        })
        .collect();
    Ok(BandejaSolicitudes {
        solicitudes,
        pagina: f.pagina.pagina,
        limite: f.pagina.limite,
        total,
        resumen: (!f.propias).then_some(ResumenSolicitudes {
            por_atender,
            atendidas,
        }),
    })
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct SolicitudConfirmada {
    pub id: i64,
    pub estado: String,
    /// Versión de la solicitud con el estado resultante de sus destinos.
    pub version: String,
    /// Solo para administración. Crear la propuesta no altera la programación.
    pub efectos: Vec<EfectoEdicion>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct EfectoEdicion {
    pub entidad: String,
    pub entidad_id: i64,
    pub accion: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accion {
    Crear,
    Revisar,
    Aplicar,
}
pub struct EnvioSolicitud {
    pub id: i64,
    pub accion: Accion,
    pub clave: String,
    pub version: String,
    pub cuerpo: Value,
    pub ahora: f64,
}

fn invalido() -> AppError {
    AppError::datos(
        "cambios",
        "indica cambios válidos en los campos programados",
    )
}

fn comprobar_cuerpo(accion: Accion, cuerpo: &Value) -> Result<&'static str, AppError> {
    let (claves, estado): (&[&str], &str) = match accion {
        Accion::Crear => {
            if !cuerpo["motivo"]
                .as_str()
                .is_some_and(|v| (5..=500).contains(&v.chars().count()))
            {
                return Err(AppError::datos(
                    "motivo",
                    "se requieren de 5 a 500 caracteres",
                ));
            }
            if !cuerpo["cambios"].is_object() {
                return Err(invalido());
            }
            (&["motivo", "cambios"], "pendiente")
        }
        Accion::Revisar => (
            &["estado", "comentario"],
            match cuerpo["estado"].as_str() {
                Some("en_revision") => "en_revision",
                Some("rechazada") => "rechazada",
                _ => return Err(AppError::datos("estado", "elige revisión o rechazo")),
            },
        ),
        Accion::Aplicar => (&["comentario"], "aplicada"),
    };
    if cuerpo
        .as_object()
        .is_none_or(|m| m.keys().any(|k| !claves.contains(&k.as_str())))
    {
        return Err(invalido());
    }
    if let Some(v) = cuerpo.get("comentario")
        && !v.is_null()
        && v.as_str().is_none_or(|s| s.chars().count() > 500)
    {
        return Err(AppError::datos("comentario", "usa hasta 500 caracteres"));
    }
    if estado == "rechazada" && cuerpo["comentario"].as_str().is_none_or(str::is_empty) {
        return Err(AppError::datos(
            "comentario",
            "indica el motivo del rechazo",
        ));
    }
    Ok(estado)
}

async fn validar(
    tx: &mut Tx,
    d: &Destino,
    cambios: &Value,
    ahora: f64,
) -> Result<(Value, Value), AppError> {
    let (Some(viaje), Some(tramo)) = (d.viaje, d.tramo) else {
        return Err(AppError::Conflicto);
    };
    if !d.abierto {
        return Err(AppError::Conflicto);
    }
    let actuales = d
        .vigentes
        .as_deref()
        .and_then(objeto)
        .ok_or(AppError::Conflicto)?;
    let programa = d
        .programa
        .as_deref()
        .and_then(objeto)
        .ok_or(AppError::Conflicto)?;
    let mut antes = json!({});
    let mut propuesta = json!({});
    let mut resultado = programa.clone();
    for (k, v) in cambios.as_object().ok_or_else(invalido)? {
        if !CAMPOS.contains(&k.as_str()) {
            return Err(invalido());
        }
        let v = if HORAS.contains(&k.as_str()) {
            let s = v
                .as_str()
                .filter(|s| instante_valido(s))
                .ok_or_else(invalido)?;
            let (fecha, pasado) = db::normalizar_hora(tx, s, ahora).await?;
            if pasado && actuales[k] != fecha {
                return Err(invalido());
            }
            Value::String(fecha)
        } else {
            let maximo = match k.as_str() {
                "folio" | "ruta" => 100,
                "instrucciones" => usize::MAX,
                _ => 255,
            };
            if v.is_null() || v.as_str() == Some("") {
                Value::Null
            } else if v.as_str().is_some_and(|v| v.chars().count() <= maximo) {
                v.clone()
            } else {
                return Err(invalido());
            }
        };
        if matches!(k.as_str(), "folio" | "origen" | "destino") && v.is_null() {
            return Err(invalido());
        }
        if actuales[k] == v {
            continue;
        }
        if actuales[k] != programa[k] {
            return Err(AppError::Conflicto);
        }
        antes[k] = actuales[k].clone();
        resultado[k] = v.clone();
        propuesta[k] = v;
    }
    if propuesta == json!({}) {
        return Err(invalido());
    }
    if ["folio", "origen", "destino"]
        .iter()
        .any(|k| resultado[k].as_str().is_none_or(|v| v.trim().is_empty()))
    {
        return Err(invalido());
    }
    if !db::otros_tramos_completos(tx, d.cliente_id, viaje, tramo).await? {
        return Err(AppError::datos(
            "tramos",
            "se requieren origen y destino en cada tramo vigente",
        ));
    }
    if let Some(folio) = propuesta["folio"].as_str()
        && (!d.todos_abiertos || db::folio_ocupado(tx, d, folio).await?)
    {
        return Err(AppError::Conflicto);
    }
    programacion::comprobar_solicitud(tx, viaje, tramo, &propuesta).await?;
    Ok((propuesta, antes))
}

/// R2 prevalece sobre la validación de formato (R5). También se
/// inspeccionan objetos anidados bajo claves desconocidas.
pub(crate) fn incluye_monitoreo(cuerpo: &Value) -> bool {
    match cuerpo {
        Value::Array(a) => a.iter().any(incluye_monitoreo),
        Value::Object(m) => m.iter().any(|(k, v)| {
            let nombre = k.trim().to_ascii_lowercase();
            nombre.starts_with("gps_")
                || nombre.starts_with("real_")
                || nombre.ends_with("_real")
                || nombre.starts_with("incidencia")
                || nombre.starts_with("eliminado_")
                || matches!(
                    nombre.as_str(),
                    "gps"
                        | "operador_monitoreo"
                        | "geo"
                        | "estado"
                        | "estado_incidencia"
                        | "estado_viaje"
                        | "estado_tramo"
                        | "nota"
                        | "notas"
                        | "observaciones"
                        | "reapertura"
                        | "reaperturas"
                        | "reabrir"
                        | "papelera"
                        | "restaurar"
                        | "anulacion"
                )
                || incluye_monitoreo(v)
        }),
        _ => false,
    }
}

pub async fn guardar(
    pool: &PgPool,
    u: &Usuario,
    e: EnvioSolicitud,
) -> Result<(i16, SolicitudConfirmada), AppError> {
    let crear = e.accion == Accion::Crear;
    let aplicar = e.accion == Accion::Aplicar;
    if u.rol
        != if crear {
            Rol::ClienteEditor
        } else {
            Rol::Admin
        }
    {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_usuario(pool, u).await?;
    fase::confirmar_escritura(&mut tx).await?;
    if crear && incluye_monitoreo(&e.cuerpo) {
        return Err(AppError::SinPermiso);
    }
    let recibo = Recibo::nuevo(
        u.id,
        e.clave,
        &format!("{:?}/solicitudes/{}", e.accion, e.id),
        &e.version,
        &e.cuerpo,
    );
    recibo.reservar(&mut tx).await?;
    let s = if crear {
        None
    } else {
        Some(db::por_id(&mut tx, u, e.id).await?)
    };
    let did = s.as_ref().map_or(e.id, |s| s.despacho_id);
    let previo = db::destinos(&mut tx, u, &[did], e.ahora).await?.pop();
    if crear && previo.is_none() {
        return Err(AppError::NoEncontrado);
    }
    if let Some((codigo, contenido)) = recibo.anterior(&mut tx).await? {
        let r = serde_json::from_str(&contenido).map_err(|_| AppError::Interno)?;
        tx.commit().await?;
        return Ok((codigo, r));
    }
    let estado = comprobar_cuerpo(e.accion, &e.cuerpo)?;
    if crear || aplicar {
        let viaje = previo
            .as_ref()
            .and_then(|d| d.viaje)
            .ok_or(AppError::Conflicto)?;
        let cambios = if let Some(s) = &s {
            objeto(&s.campos_solicitados).ok_or(AppError::Conflicto)?
        } else {
            e.cuerpo["cambios"].clone()
        };
        programacion::bloquear_para_solicitud(&mut tx, viaje, cambios["folio"].as_str()).await?;
    }
    if !crear {
        db::bloquear(&mut tx, e.id).await?;
    }
    let d = db::destinos(&mut tx, u, &[did], e.ahora).await?.pop();
    if previo.as_ref().and_then(|d| d.viaje) != d.as_ref().and_then(|d| d.viaje) {
        return Err(AppError::Conflicto);
    }
    let op = recibos::nueva_operacion(&mut tx).await?;
    let id = if crear {
        let d = d.as_ref().ok_or(AppError::NoEncontrado)?;
        if e.version != d.version || !disponibilidad(d).puede_solicitar_edicion {
            return Err(AppError::Conflicto);
        }
        let (propuesta, antes) = validar(&mut tx, d, &e.cuerpo["cambios"], e.ahora).await?;
        db::crear(
            &mut tx,
            d,
            e.cuerpo["motivo"].as_str().ok_or_else(invalido)?,
            &propuesta,
            &antes,
            &op,
        )
        .await?
    } else {
        let s = db::por_id(&mut tx, u, e.id).await?;
        if e.version != version(&s, d.as_ref())
            || !matches!(s.estado.as_str(), "pendiente" | "en_revision")
        {
            return Err(AppError::Conflicto);
        }
        if aplicar {
            let d = d.as_ref().ok_or(AppError::Conflicto)?;
            if !originales_coinciden(&s, d) {
                return Err(AppError::Conflicto);
            }
            let cambios = objeto(&s.campos_solicitados).ok_or(AppError::Conflicto)?;
            validar(&mut tx, d, &cambios, e.ahora)
                .await
                .map_err(|e| match e {
                    AppError::Invalido { .. } => AppError::Conflicto,
                    _ => e,
                })?;
        }
        db::resolver(&mut tx, e.id, estado, e.cuerpo["comentario"].as_str(), &op).await?;
        e.id
    };
    let codigo = if crear { 201 } else { 200 };
    let guardada = db::por_id(&mut tx, u, id).await?;
    let destino = db::destinos(&mut tx, u, &[did], e.ahora).await?.pop();
    let efectos = if crear {
        Vec::new()
    } else {
        db::efectos(&mut tx, &op)
            .await?
            .into_iter()
            .map(|(entidad, entidad_id, accion)| EfectoEdicion {
                entidad,
                entidad_id,
                accion,
            })
            .collect()
    };
    let respuesta = SolicitudConfirmada {
        id,
        version: version(&guardada, destino.as_ref()),
        estado: guardada.estado,
        efectos,
    };
    let recibo = if crear {
        recibo.para_cliente(guardada.cliente_id)
    } else {
        recibo.solo_admin()
    };
    recibo
        .confirmar(
            &mut tx,
            codigo,
            &serde_json::to_string(&respuesta).map_err(|_| AppError::Interno)?,
        )
        .await?;
    tx.commit().await?;
    Ok((codigo, respuesta))
}

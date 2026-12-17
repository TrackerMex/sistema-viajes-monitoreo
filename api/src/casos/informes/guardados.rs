//! Informes guardados (migracion-importar-informes, R21–R25): la lista y
//! el detalle congelado por rol, el guardado y el reemplazo recalculando
//! con la pieza común del periodo, y el retiro lógico con versión.
//! Monitoreo ve y escribe sus copias nativas (admin, también los
//! heredados); los roles de cliente solo leen la proyección de sus
//! clientes y nunca escriben.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::periodo::{
    FiltrosDePeriodo, InformeCalculado, VistaInforme, interno_json, visible_json,
};
use crate::db::eventos::{EventoDeCatalogo, registrar_en_catalogo};
use crate::db::fase;
use crate::db::informes_guardados as db;
use crate::db::recibos::{Recibo, nueva_operacion};
use crate::db::sesion::{TransaccionDeUsuario, transaccion_de_lectura, transaccion_de_usuario};
use crate::domain::fechas::Fecha;
use crate::domain::horarios::{Instante, texto_cdmx};
use crate::domain::informes_heredados::{FilaHeredada, interpretar};
use crate::domain::roles::Usuario;
use crate::error::{AppError, Recurso};

const TOPE_TRAMOS: i64 = 10_000;
const TOPE_COPIA: usize = 16 * 1024 * 1024;
const TITULO_CLIENTE: &str = "Informe ejecutivo";
const LIMITE_MAXIMO: i64 = 500;

/// Filas reconocidas de una copia y su desglose por tipo de incidencia.
type DetalleReconocido = (Vec<FilaGuardada>, Vec<(String, i64)>);

/// Los siete conteos de la copia (mismos nombres que el contrato).
pub type TotalesGuardados = db::Totales;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumenGuardado {
    pub id: i64,
    pub titulo: String,
    pub cliente_id: Option<i64>,
    pub cliente: Option<String>,
    pub desde: String,
    pub hasta: String,
    pub creado_en: String,
    pub autor_nombre: Option<String>,
    /// `nativo` o `heredado`; nulo para los roles de cliente.
    pub origen: Option<String>,
    pub detalle_disponible: bool,
    pub version: String,
    pub totales: TotalesGuardados,
    pub puede_reemplazar: bool,
    pub puede_retirar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValidacionGuardada {
    pub estado: String,
    pub fecha: Option<String>,
    pub antiguedad_minutos: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilaGuardada {
    /// El id real para monitoreo; `None` en la proyección del cliente,
    /// que no guarda ni recibe identificadores internos (cruce 5, 2k).
    pub viaje_id: Option<i64>,
    pub folio: String,
    pub economico: String,
    pub cliente: Option<String>,
    pub tramo_numero: Option<i64>,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub destino: Option<String>,
    pub estado: Option<String>,
    pub categoria: Option<String>,
    pub salida_patio: Option<String>,
    pub salida_patio_real: Option<String>,
    pub cita_carga: Option<String>,
    pub cita_carga_real: Option<String>,
    pub salida_carga: Option<String>,
    pub salida_carga_real: Option<String>,
    pub descarga_programada: Option<String>,
    pub descarga_real: Option<String>,
    pub requiere_regreso_origen: Option<bool>,
    pub regreso_origen_programado: Option<String>,
    pub regreso_origen_real: Option<String>,
    pub validacion_gps: Option<ValidacionGuardada>,
    pub incidencias: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaginaGuardada {
    pub pagina: i64,
    pub limite: i64,
    pub total: i64,
    pub filas: Vec<FilaGuardada>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetalleGuardado {
    pub resumen: ResumenGuardado,
    pub calculado_en: Option<String>,
    pub unidad: Option<String>,
    pub estado: Option<String>,
    pub tipos_incidencia: Vec<(String, i64)>,
    pub detalle: Option<PaginaGuardada>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListaGuardada {
    pub informes: Vec<ResumenGuardado>,
    pub total: i64,
    pub pagina: i64,
    pub limite: i64,
    pub solo_lectura: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FiltrosLista {
    pub clientes: Vec<i64>,
    pub desde: Option<String>,
    pub hasta: Option<String>,
    pub unidad: Option<i64>,
    pub q: Option<String>,
    pub con_incidencias: bool,
    pub pagina: i64,
    pub limite: i64,
}

/// Lo que la persona pide guardar o reemplazar (sin filas ni contadores:
/// la ruta rechaza esos campos con `deny_unknown_fields` antes de llegar).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InformeNuevoEntrada {
    pub titulo: String,
    pub cliente_id: i64,
    pub desde: String,
    pub hasta: String,
    pub unidad: Option<i64>,
    pub estado: Option<String>,
    pub version_consulta: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetiradoGuardado {
    pub id: i64,
    pub retirado_en: String,
}

async fn exigir_rol(tx: &mut TransaccionDeUsuario, usuario: &Usuario) -> Result<(), AppError> {
    match db::rol_actual(tx).await? {
        Some(rol) if rol == usuario.rol => Ok(()),
        Some(_) => Err(AppError::SinPermiso),
        None => Err(AppError::SinAcceso),
    }
}

fn no_encontrado() -> AppError {
    AppError::NoEncontradoDe(Recurso::Informe)
}

fn en_conflicto() -> AppError {
    AppError::ConflictoDelPortal
}

/// Traduce los códigos SQL de las funciones de la 0017: la identidad ya
/// vigente es un conflicto para quien pide; el 42501 (rol perdido, fase o
/// cliente inactivo) nunca sale como 500.
fn mapear_sql(error: sqlx::Error) -> AppError {
    match error.as_database_error().and_then(|d| d.code()).as_deref() {
        Some("23505") => en_conflicto(),
        Some("42501") => AppError::SinPermiso,
        _ => error.into(),
    }
}

/// Busca sin acentos ni mayúsculas (comparación literal recortada). La
/// minúscula es Unicode completa: «LEÓN» y «ÑANDÚ» también se encuentran.
fn sin_acentos(texto: &str) -> String {
    texto
        .chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            otro => otro,
        })
        .collect()
}

fn contiene(texto: &str, buscado: &str) -> bool {
    sin_acentos(texto).contains(&sin_acentos(buscado))
}

fn paginar<T: Clone>(filas: &[T], pagina: i64, limite: i64) -> (Vec<T>, i64, i64, i64) {
    let pagina = pagina.max(1);
    let limite = limite.clamp(1, LIMITE_MAXIMO);
    let total = filas.len() as i64;
    let inicio = usize::try_from((pagina - 1).saturating_mul(limite)).unwrap_or(usize::MAX);
    let corte: Vec<T> = filas
        .iter()
        .skip(inicio)
        .take(limit_limited(limite))
        .cloned()
        .collect();
    (corte, total, pagina, limite)
}

fn limit_limited(limite: i64) -> usize {
    usize::try_from(limite).unwrap_or(usize::MAX)
}

// ── De filas de la base a resúmenes ─────────────────────────────────────

fn resumen_monitoreo(
    usuario: &Usuario,
    fila: &db::FilaMonitoreo,
    detalle_disponible: bool,
) -> ResumenGuardado {
    let es_autor = fila.autor_id == Some(usuario.id);
    let puede_reemplazar = fila.es_nativo && es_autor;
    ResumenGuardado {
        id: fila.id,
        titulo: fila.titulo.clone(),
        cliente_id: fila.cliente_id,
        cliente: fila.cliente.clone(),
        desde: fila.desde.clone(),
        hasta: fila.hasta.clone(),
        creado_en: fila.creado_en.clone(),
        autor_nombre: fila.autor_nombre.clone(),
        origen: Some(if fila.es_nativo { "nativo" } else { "heredado" }.to_string()),
        detalle_disponible,
        version: fila.version.clone(),
        totales: fila.totales(),
        puede_reemplazar,
        puede_retirar: puede_reemplazar || es_admin(&usuario.rol),
    }
}

fn es_admin(rol: &crate::domain::roles::Rol) -> bool {
    *rol == crate::domain::roles::Rol::Admin
}

fn resumen_proyeccion(fila: &db::FilaProyeccion, detalle_disponible: bool) -> ResumenGuardado {
    ResumenGuardado {
        id: fila.id,
        titulo: TITULO_CLIENTE.to_string(),
        cliente_id: Some(fila.cliente_id),
        cliente: Some(fila.cliente.clone()),
        desde: fila.desde.clone(),
        hasta: fila.hasta.clone(),
        creado_en: fila.creado_en.clone(),
        autor_nombre: None,
        origen: None,
        detalle_disponible,
        version: fila.version.clone(),
        totales: fila.totales(),
        puede_reemplazar: false,
        puede_retirar: false,
    }
}

// ── Detalle reconocido (nativo, heredado y proyección) ─────────────────

fn texto_de(valor: &Value, clave: &str) -> Option<String> {
    valor.get(clave).and_then(Value::as_str).map(str::to_string)
}

fn entero_de(valor: &Value, clave: &str) -> Option<i64> {
    valor.get(clave).and_then(Value::as_i64)
}

fn fecha_de_unix(valor: &Value, clave: &str) -> Option<String> {
    entero_de(valor, clave).map(texto_cdmx)
}

fn categoria_texto(nombre: &str) -> Option<&'static str> {
    match nombre {
        "ATiempo" => Some("a_tiempo"),
        "ConRetraso" => Some("con_retraso"),
        "Cancelado" => Some("cancelados"),
        "EnCurso" => Some("en_ruta"),
        "Pendiente" => Some("programados"),
        otro => match otro {
            "a_tiempo" | "con_retraso" | "en_ruta" | "programados" | "cancelados" => {
                Some(match otro {
                    "a_tiempo" => "a_tiempo",
                    "con_retraso" => "con_retraso",
                    "en_ruta" => "en_ruta",
                    "programados" => "programados",
                    _ => "cancelados",
                })
            }
            _ => None,
        },
    }
}

/// La copia interna que escribe `interno_json` de la pieza común.
fn detalle_interno(datos: Option<&str>) -> Option<DetalleReconocido> {
    let valor: Value = serde_json::from_str(datos?).ok()?;
    let filas_valor = valor.get("filas")?.as_array()?;
    let calculado = entero_de(&valor, "hora_calculo");
    let mut filas = Vec::with_capacity(filas_valor.len());
    for fila in filas_valor {
        let gps_fecha = entero_de(fila, "validacion_gps_fecha");
        filas.push(FilaGuardada {
            viaje_id: entero_de(fila, "viaje_id"),
            folio: texto_de(fila, "folio").unwrap_or_default(),
            economico: texto_de(fila, "economico").unwrap_or_default(),
            cliente: texto_de(fila, "cliente"),
            tramo_numero: entero_de(fila, "tramo_numero"),
            ruta: texto_de(fila, "ruta"),
            origen: texto_de(fila, "origen"),
            destino: texto_de(fila, "destino"),
            estado: texto_de(fila, "estado"),
            categoria: texto_de(fila, "categoria")
                .and_then(|c| categoria_texto(&c).map(str::to_string)),
            salida_patio: fecha_de_unix(fila, "salida_patio"),
            salida_patio_real: fecha_de_unix(fila, "salida_patio_real"),
            cita_carga: fecha_de_unix(fila, "cita_carga"),
            cita_carga_real: fecha_de_unix(fila, "cita_carga_real"),
            salida_carga: fecha_de_unix(fila, "salida_carga"),
            salida_carga_real: fecha_de_unix(fila, "salida_carga_real"),
            descarga_programada: fecha_de_unix(fila, "descarga_programada"),
            descarga_real: fecha_de_unix(fila, "descarga_real"),
            requiere_regreso_origen: fila.get("requiere_regreso_origen").and_then(Value::as_bool),
            regreso_origen_programado: fecha_de_unix(fila, "regreso_origen_programado"),
            regreso_origen_real: fecha_de_unix(fila, "regreso_origen_real"),
            validacion_gps: texto_de(fila, "validacion_gps").map(|estado| ValidacionGuardada {
                estado,
                fecha: gps_fecha.map(texto_cdmx),
                antiguedad_minutos: match (calculado, gps_fecha) {
                    (Some(c), Some(f)) => Some((c - f) / 60),
                    _ => None,
                },
            }),
            incidencias: entero_de(fila, "incidencias"),
        });
    }
    let tipos = valor
        .get("tipos_incidencia")
        .and_then(Value::as_array)
        .map(|lista| {
            lista
                .iter()
                .filter_map(|par| {
                    let par = par.as_array()?;
                    Some((par.first()?.as_str()?.to_string(), par.get(1)?.as_i64()?))
                })
                .collect()
        })
        .unwrap_or_default();
    Some((filas, tipos))
}

fn fila_heredada_a_guardada(fila: &FilaHeredada) -> FilaGuardada {
    FilaGuardada {
        viaje_id: Some(fila.viaje_id),
        folio: fila.folio.clone(),
        economico: fila.economico.clone().unwrap_or_default(),
        cliente: fila.cliente.clone(),
        tramo_numero: fila.tramo_numero,
        ruta: fila.ruta.clone(),
        origen: fila.origen.clone(),
        destino: fila.destino.clone(),
        estado: fila.estado.clone(),
        categoria: None,
        salida_patio: fila.salida_patio.clone(),
        salida_patio_real: fila.salida_patio_real.clone(),
        cita_carga: fila.cita_carga.clone(),
        cita_carga_real: fila.cita_carga_real.clone(),
        salida_carga: fila.salida_carga.clone(),
        salida_carga_real: fila.salida_carga_real.clone(),
        descarga_programada: fila.descarga_programada.clone(),
        descarga_real: fila.descarga_real.clone(),
        requiere_regreso_origen: fila.requiere_regreso_origen,
        regreso_origen_programado: fila.regreso_origen_programado.clone(),
        regreso_origen_real: fila.regreso_origen_real.clone(),
        validacion_gps: None,
        incidencias: fila.incidencias,
    }
}

/// El detalle reconocido de una copia de monitoreo: (filas, tipos). Para
/// lo heredado exige además que cada fila pertenezca al cliente del
/// informe; con pertenencia incierta no hay detalle.
async fn detalle_monitoreo(
    tx: &mut TransaccionDeUsuario,
    fila: &db::FilaMonitoreo,
) -> Result<Option<DetalleReconocido>, AppError> {
    if fila.es_nativo {
        return Ok(detalle_interno(fila.datos_informe.as_deref()));
    }
    let Some(cliente) = fila.cliente_id else {
        return Ok(None);
    };
    let Some(heredadas) = interpretar(fila.datos_informe.as_deref()) else {
        return Ok(None);
    };
    // Un error de la base se propaga: solo la pertenencia incierta (la
    // consulta responde que no) quita el detalle.
    if !db::pertenencia_ok(tx, cliente, &heredadas).await? {
        return Ok(None);
    }
    Ok(Some((
        heredadas.iter().map(fila_heredada_a_guardada).collect(),
        Vec::new(),
    )))
}

fn detalle_proyeccion(detalle_texto: &str) -> Option<DetalleReconocido> {
    let valor: Value = serde_json::from_str(detalle_texto).ok()?;
    let lista = valor.get("filas")?.as_array()?;
    let mut filas = Vec::with_capacity(lista.len());
    for fila in lista {
        let gps = fila.get("validacion_gps");
        filas.push(FilaGuardada {
            // La proyección no guarda el id interno del viaje (cruce 5):
            // ningún valor guardado se devuelve al cliente aunque una
            // copia antigua lo trajera.
            viaje_id: None,
            folio: texto_de(fila, "folio").unwrap_or_default(),
            economico: texto_de(fila, "economico").unwrap_or_default(),
            cliente: None,
            tramo_numero: entero_de(fila, "tramo_numero"),
            ruta: texto_de(fila, "ruta"),
            origen: texto_de(fila, "origen"),
            destino: texto_de(fila, "destino"),
            estado: texto_de(fila, "estado"),
            categoria: texto_de(fila, "categoria"),
            salida_patio: texto_de(fila, "salida_patio"),
            salida_patio_real: texto_de(fila, "salida_patio_real"),
            cita_carga: texto_de(fila, "cita_carga"),
            cita_carga_real: texto_de(fila, "cita_carga_real"),
            salida_carga: texto_de(fila, "salida_carga"),
            salida_carga_real: texto_de(fila, "salida_carga_real"),
            descarga_programada: texto_de(fila, "descarga_programada"),
            descarga_real: texto_de(fila, "descarga_real"),
            requiere_regreso_origen: fila.get("requiere_regreso_origen").and_then(Value::as_bool),
            regreso_origen_programado: texto_de(fila, "regreso_origen_programado"),
            regreso_origen_real: texto_de(fila, "regreso_origen_real"),
            validacion_gps: match gps {
                Some(Value::Object(_)) => Some(ValidacionGuardada {
                    estado: texto_de(gps?, "estado").unwrap_or_default(),
                    fecha: texto_de(gps?, "fecha"),
                    antiguedad_minutos: entero_de(gps?, "antiguedad_minutos"),
                }),
                Some(Value::String(estado)) => Some(ValidacionGuardada {
                    estado: estado.clone(),
                    fecha: None,
                    antiguedad_minutos: None,
                }),
                _ => None,
            },
            incidencias: entero_de(fila, "incidencias"),
        });
    }
    // El desglose normalizado que la proyección guarda junto a las filas
    // (2h): solo tipo y cantidad ya normalizados por el cálculo; las
    // copias sembradas sin la clave quedan con el desglose vacío.
    let tipos = valor
        .get("tipos_incidencia")
        .and_then(Value::as_array)
        .map(|lista| {
            lista
                .iter()
                .filter_map(|par| {
                    Some((
                        par.get("tipo")?.as_str()?.to_string(),
                        par.get("cantidad")?.as_i64()?,
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    Some((filas, tipos))
}

// ── Listar y detalle (R23, R24) ─────────────────────────────────────────

pub async fn listar(
    pool: &PgPool,
    usuario: &Usuario,
    filtros: &FiltrosLista,
) -> Result<ListaGuardada, AppError> {
    let pagina = filtros.pagina.max(1);
    let limite = filtros.limite.clamp(1, LIMITE_MAXIMO);
    let desplazamiento = (pagina - 1).saturating_mul(limite);
    let q_texto = filtros
        .q
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty());
    let q_patron = q_texto.map(crate::db::formato::patron_que_contiene);
    let filtros_sql = db::FiltrosSql {
        clientes: &filtros.clientes,
        desde: filtros.desde.as_deref(),
        hasta: filtros.hasta.as_deref(),
        unidad: filtros.unidad,
        q_patron,
        con_incidencias: filtros.con_incidencias,
    };

    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    exigir_rol(&mut tx, usuario).await?;

    // Filtro, total, orden y página van en SQL (2h): el detalle solo se
    // lee para comprobar la disponibilidad de las filas de la página y,
    // con filtro por unidad o texto, para cruzar los históricos —uno a
    // uno, soltando cada detalle al terminar con él—.
    let (resumenes, total) = if usuario.rol.es_monitoreo() {
        if filtros.unidad.is_some() || q_texto.is_some() {
            let filas = db::listar_monitoreo(&mut tx, &filtros_sql, None).await?;
            let mut filtrados: Vec<ResumenGuardado> = Vec::new();
            for fila in filas {
                // La fila se consume aquí: su detalle heredado no se
                // acumula con los demás.
                let detalle: Option<DetalleReconocido> = if fila.es_nativo {
                    None
                } else {
                    detalle_monitoreo(&mut tx, &fila).await?
                };
                if let Some(buscado) = q_texto {
                    if fila.es_nativo {
                        // La condición de texto ya la aplicó SQL (título,
                        // autor, fechas y económicos de control).
                    } else {
                        let coincide = contiene(&fila.titulo, buscado)
                            || contiene(&fila.desde, buscado)
                            || contiene(&fila.hasta, buscado)
                            || contiene(&fila.creado_en[..10.min(fila.creado_en.len())], buscado)
                            || detalle.as_ref().map(|d| &d.0).is_some_and(|lista| {
                                lista.iter().any(|f| contiene(&f.economico, buscado))
                            });
                        if !coincide {
                            continue;
                        }
                    }
                }
                let disponible = if fila.es_nativo {
                    true
                } else {
                    detalle.is_some()
                };
                filtrados.push(resumen_monitoreo(usuario, &fila, disponible));
            }
            let total = filtrados.len() as i64;
            let (corte, _, _, _) = paginar(&filtrados, pagina, limite);
            // La disponibilidad de las nativas de la página se verifica
            // leyendo solo su detalle (2h).
            let mut corte = corte;
            let ids_nativos: Vec<i64> = corte
                .iter()
                .filter(|r| r.origen.as_deref() == Some("nativo"))
                .map(|r| r.id)
                .collect();
            if !ids_nativos.is_empty() {
                let internos: std::collections::HashMap<i64, bool> =
                    db::detalles_monitoreo(&mut tx, &ids_nativos)
                        .await?
                        .into_iter()
                        .map(|(id, datos)| (id, detalle_interno(datos.as_deref()).is_some()))
                        .collect();
                for resumen in &mut corte {
                    if let Some(disponible) = internos.get(&resumen.id) {
                        resumen.detalle_disponible = *disponible;
                    }
                }
            }
            (corte, total)
        } else {
            let filas =
                db::listar_monitoreo(&mut tx, &filtros_sql, Some((limite, desplazamiento))).await?;
            let total = filas.first().map(|f| f.total).unwrap_or(0);
            let ids_nativos: Vec<i64> =
                filas.iter().filter(|f| f.es_nativo).map(|f| f.id).collect();
            let internos: std::collections::HashMap<i64, bool> = if ids_nativos.is_empty() {
                std::collections::HashMap::new()
            } else {
                db::detalles_monitoreo(&mut tx, &ids_nativos)
                    .await?
                    .into_iter()
                    .map(|(id, datos)| (id, detalle_interno(datos.as_deref()).is_some()))
                    .collect()
            };
            let mut resumenes = Vec::with_capacity(filas.len());
            for fila in &filas {
                let disponible = if fila.es_nativo {
                    internos.get(&fila.id).copied().unwrap_or(false)
                } else {
                    detalle_monitoreo(&mut tx, fila).await?.is_some()
                };
                resumenes.push(resumen_monitoreo(usuario, fila, disponible));
            }
            (resumenes, total)
        }
    } else {
        let filas = db::listar_proyeccion(&mut tx, &filtros_sql, limite, desplazamiento).await?;
        let total = filas.first().map(|f| f.total).unwrap_or(0);
        let ids: Vec<i64> = filas.iter().map(|f| f.id).collect();
        let detalles: std::collections::HashMap<i64, String> = if ids.is_empty() {
            std::collections::HashMap::new()
        } else {
            db::detalles_proyeccion(&mut tx, &ids)
                .await?
                .into_iter()
                .collect()
        };
        let resumenes = filas
            .iter()
            .map(|fila| {
                let disponible = detalles
                    .get(&fila.id)
                    .and_then(|d| detalle_proyeccion(d))
                    .is_some();
                resumen_proyeccion(fila, disponible)
            })
            .collect();
        (resumenes, total)
    };

    let solo_lectura = match crate::db::estado_copia::para_usuario(&mut tx).await {
        Ok((encendida, _, _)) => {
            tx.commit().await?;
            !encendida
        }
        Err(_) => {
            tracing::warn!("no se pudo leer la fase de escritura al listar informes");
            true
        }
    };

    Ok(ListaGuardada {
        informes: resumenes,
        total,
        pagina,
        limite,
        solo_lectura,
    })
}

pub async fn obtener(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    pagina_detalle: i64,
    limite_detalle: i64,
) -> Result<DetalleGuardado, AppError> {
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    exigir_rol(&mut tx, usuario).await?;

    if usuario.rol.es_monitoreo() {
        let fila = db::obtener_monitoreo(&mut tx, id)
            .await?
            .ok_or_else(no_encontrado)?;
        let detalle = detalle_monitoreo(&mut tx, &fila).await?;
        let disponible = detalle.is_some();
        let resumen = resumen_monitoreo(usuario, &fila, disponible);
        let (filas, tipos) = detalle.unwrap_or_default();
        let unidad = match fila
            .filtros
            .as_ref()
            .and_then(|f| f.get("unidad"))
            .and_then(Value::as_i64)
        {
            Some(unidad_id) => db::nombre_unidad(&mut tx, unidad_id).await?,
            None => None,
        };
        let estado = fila
            .filtros
            .as_ref()
            .and_then(|f| f.get("estado"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let detalle_pagina = if disponible {
            let (corte, total, pagina, limite) = paginar(
                &filas,
                pagina_detalle.max(1),
                limite_detalle.clamp(1, LIMITE_MAXIMO),
            );
            Some(PaginaGuardada {
                pagina,
                limite,
                total,
                filas: corte,
            })
        } else {
            None
        };
        tx.commit().await?;
        return Ok(DetalleGuardado {
            resumen,
            calculado_en: fila.calculado_en.clone(),
            unidad,
            estado,
            tipos_incidencia: tipos,
            detalle: detalle_pagina,
        });
    }

    let fila = db::obtener_proyeccion(&mut tx, id)
        .await?
        .ok_or_else(no_encontrado)?;
    let detalle = detalle_proyeccion(&fila.detalle);
    let disponible = detalle.is_some();
    let resumen = resumen_proyeccion(&fila, disponible);
    let (filas, tipos) = detalle.unwrap_or_default();
    let detalle_pagina = if disponible {
        let (corte, total, pagina, limite) = paginar(
            &filas,
            pagina_detalle.max(1),
            limite_detalle.clamp(1, LIMITE_MAXIMO),
        );
        Some(PaginaGuardada {
            pagina,
            limite,
            total,
            filas: corte,
        })
    } else {
        None
    };
    tx.commit().await?;
    Ok(DetalleGuardado {
        resumen,
        calculado_en: None,
        unidad: None,
        estado: None,
        tipos_incidencia: tipos,
        detalle: detalle_pagina,
    })
}

// ── Guardar y reemplazar (R22) ──────────────────────────────────────────

/// El estado del viaje llega como texto libre: solo los cuatro valores
/// del enum de la base entran al cálculo (un texto fuera de ahí sería un
/// 22P02 de SQL convertido en 500 si se ligara tal cual).
fn validar_estado(estado: &Option<String>) -> Result<(), AppError> {
    match estado.as_deref() {
        None => Ok(()),
        Some(valor) if crate::domain::informes::estado_de_viaje_valido(valor) => Ok(()),
        Some(_) => Err(AppError::datos(
            "estado",
            "debe ser planificado, en_curso, completado o cancelado",
        )),
    }
}

fn validar_titulo(titulo: &str) -> Result<String, AppError> {
    let recortado = titulo.trim();
    if recortado.chars().count() == 0
        || recortado.chars().count() > 255
        || recortado.chars().any(|c| c.is_control())
    {
        return Err(AppError::datos(
            "titulo",
            "debe tener entre 1 y 255 caracteres, sin caracteres de control",
        ));
    }
    Ok(recortado.to_string())
}

fn validar_periodo(desde: &str, hasta: &str) -> Result<(Fecha, Fecha), AppError> {
    let desde_f =
        Fecha::desde_texto(desde).ok_or(AppError::datos("desde", "debe ser una fecha válida"))?;
    let hasta_f =
        Fecha::desde_texto(hasta).ok_or(AppError::datos("hasta", "debe ser una fecha válida"))?;
    if desde_f > hasta_f {
        return Err(AppError::datos(
            "desde",
            "debe estar antes o igual que «hasta»",
        ));
    }
    Ok((desde_f, hasta_f))
}

fn totales_de(calculado: &InformeCalculado) -> TotalesGuardados {
    TotalesGuardados {
        total_tramos: calculado.indicadores.total(),
        a_tiempo: calculado.indicadores.a_tiempo,
        con_retraso: calculado.indicadores.con_retraso,
        en_ruta: calculado.indicadores.en_curso,
        programados: calculado.indicadores.pendientes,
        cancelados: calculado.indicadores.cancelados,
        total_incidencias: calculado.total_incidencias,
    }
}

fn evento_despues(
    version: &str,
    entrada: &InformeNuevoEntrada,
    filtros: &Value,
    totales: &TotalesGuardados,
    heredado: bool,
) -> Value {
    json!({
        "version": version,
        "desde": entrada.desde,
        "hasta": entrada.hasta,
        "filtros": filtros,
        "total_tramos": totales.total_tramos,
        "a_tiempo": totales.a_tiempo,
        "con_retraso": totales.con_retraso,
        "en_ruta": totales.en_ruta,
        "programados": totales.programados,
        "cancelados": totales.cancelados,
        "total_incidencias": totales.total_incidencias,
        "heredado": heredado,
    })
}

fn filtros_de(entrada: &InformeNuevoEntrada, desde: Fecha, hasta: Fecha) -> FiltrosDePeriodo {
    FiltrosDePeriodo {
        desde,
        hasta,
        clientes: vec![entrada.cliente_id],
        unidad: entrada.unidad,
        estado_viaje: entrada.estado.clone(),
        categoria: None,
        vista: VistaInforme::Ejecutivo,
    }
}

/// Recalcula en la transacción de escritura y comprueba la versión que
/// vio la persona, los topes y que la selección no venga vacía.
async fn recalcular(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    entrada: &InformeNuevoEntrada,
    periodo: (Fecha, Fecha),
    ahora: Instante,
) -> Result<(InformeCalculado, TotalesGuardados, String, Value), AppError> {
    let filtros = filtros_de(entrada, periodo.0, periodo.1);
    let calculado = super::periodo::calcular_periodo(tx, usuario, &filtros, ahora).await?;
    if calculado.version_consulta != entrada.version_consulta {
        return Err(en_conflicto());
    }
    if calculado.filas.is_empty() {
        return Err(AppError::datos(
            "periodo",
            "la selección no tiene tramos; ajusta el periodo o los filtros",
        ));
    }
    if i64::try_from(calculado.filas.len()).unwrap_or(i64::MAX) > TOPE_TRAMOS {
        return Err(AppError::LimiteExcedido(
            "La selección supera los 10 000 tramos; acota los filtros antes de guardar.",
        ));
    }
    let interno = interno_json(&calculado);
    if interno.len() > TOPE_COPIA {
        return Err(AppError::LimiteExcedido(
            "La copia supera los 16 MiB; acota los filtros antes de guardar.",
        ));
    }
    let totales = totales_de(&calculado);
    let visible = visible_json(&calculado);
    Ok((calculado, totales, interno, visible))
}

async fn resumen_de_control(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    id: i64,
) -> Result<ResumenGuardado, AppError> {
    let fila = db::obtener_monitoreo(tx, id)
        .await?
        .ok_or_else(no_encontrado)?;
    Ok(resumen_monitoreo(usuario, &fila, true))
}

pub async fn guardar(
    pool: &PgPool,
    usuario: &Usuario,
    clave: String,
    entrada: &InformeNuevoEntrada,
    cuerpo: &Value,
    ahora: Instante,
) -> Result<(i16, ResumenGuardado), AppError> {
    let titulo = validar_titulo(&entrada.titulo)?;
    let periodo = validar_periodo(&entrada.desde, &entrada.hasta)?;
    validar_estado(&entrada.estado)?;

    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    exigir_rol(&mut tx, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    let recibo = Recibo::nuevo(usuario.id, clave, "POST /informes", "", cuerpo);
    recibo.reservar(&mut tx).await?;
    if let Some((estado, contenido)) = recibo.anterior(&mut tx).await.map_err(|e| match e {
        AppError::Conflicto => en_conflicto(),
        otro => otro,
    })? {
        let resumen: ResumenGuardado =
            serde_json::from_str(&contenido).map_err(|_| AppError::Interno)?;
        tx.commit().await?;
        return Ok((estado, resumen));
    }

    let nombre_cliente = db::nombre_cliente_activo(&mut tx, entrada.cliente_id)
        .await?
        .ok_or(AppError::NoEncontradoDe(Recurso::Cliente))?;

    let (calculado, totales, interno, visible) =
        recalcular(&mut tx, usuario, entrada, periodo, ahora).await?;
    let filtros = filtros_de(entrada, periodo.0, periodo.1).filtros_canonicos();
    let (id, _creado) = match db::guardar(
        &mut tx,
        entrada.cliente_id,
        &titulo,
        &entrada.desde,
        &entrada.hasta,
        &filtros,
        &calculado.version_consulta,
        ahora,
        &totales,
        &interno,
        &visible,
        entrada.unidad,
    )
    .await
    {
        Ok(par) => par,
        Err(error)
            if error
                .as_database_error()
                .is_some_and(|d| d.code().as_deref() == Some("23505")) =>
        {
            // Identidad ya vigente (también en la carrera entre dos altas):
            // la transacción quedó abortada, así que la copia se busca en
            // una lectura nueva y el 409 la referencia si es del autor.
            drop(tx);
            let mut lectura = transaccion_de_lectura(pool, usuario).await?;
            let existente = db::copia_vigente(
                &mut lectura,
                usuario.id,
                entrada.cliente_id,
                &entrada.desde,
                &entrada.hasta,
                &filtros,
            )
            .await?;
            return Err(match existente {
                Some((copia_id, copia_version)) => AppError::InformeDuplicado {
                    id: copia_id,
                    version: copia_version,
                },
                None => en_conflicto(),
            });
        }
        Err(error) => return Err(mapear_sql(error)),
    };

    let operacion = nueva_operacion(&mut tx).await?;
    registrar_en_catalogo(
        &mut tx,
        &operacion,
        &EventoDeCatalogo {
            accion: "informe_guardado",
            entidad: "informe",
            entidad_id: id,
            cliente_id: entrada.cliente_id,
            antes: None,
            despues: Some(evento_despues(
                &calculado.version_consulta,
                entrada,
                &filtros,
                &totales,
                false,
            )),
        },
    )
    .await?;

    let mut resumen = resumen_de_control(&mut tx, usuario, id).await?;
    resumen.cliente = Some(nombre_cliente);
    recibo
        .confirmar(
            &mut tx,
            201,
            &serde_json::to_string(&resumen).map_err(|_| AppError::Interno)?,
        )
        .await?;
    tx.commit().await?;
    Ok((201, resumen))
}

#[allow(clippy::too_many_arguments)]
pub async fn reemplazar(
    pool: &PgPool,
    usuario: &Usuario,
    clave: String,
    version_esperada: String,
    id: i64,
    entrada: &InformeNuevoEntrada,
    mensaje_yo: &Value,
    ahora: Instante,
) -> Result<(i16, ResumenGuardado), AppError> {
    let titulo = validar_titulo(&entrada.titulo)?;
    let periodo = validar_periodo(&entrada.desde, &entrada.hasta)?;
    validar_estado(&entrada.estado)?;

    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    exigir_rol(&mut tx, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    let recibo = Recibo::nuevo(
        usuario.id,
        clave,
        "PUT /informes/{id}",
        &version_esperada,
        mensaje_yo,
    );
    recibo.reservar(&mut tx).await?;
    if let Some((estado, contenido)) = recibo.anterior(&mut tx).await.map_err(|e| match e {
        AppError::Conflicto => en_conflicto(),
        otro => otro,
    })? {
        let resumen: ResumenGuardado =
            serde_json::from_str(&contenido).map_err(|_| AppError::Interno)?;
        tx.commit().await?;
        return Ok((estado, resumen));
    }

    // La identidad vigente: misma copia, del autor y sin retirar; si no,
    // para quien pide no existe (la RLS ya oculta lo ajeno al monitorista).
    let control = db::control_de(&mut tx, id)
        .await?
        .ok_or_else(no_encontrado)?;
    if !control.nativo || control.autor_id != Some(usuario.id) || control.retirado_en.is_some() {
        return Err(no_encontrado());
    }
    if control.version != version_esperada {
        return Err(en_conflicto());
    }
    let filtros_actuales = control.filtros.clone().unwrap_or_else(|| json!({}));
    let filtros_nuevos_propios = filtros_de(entrada, periodo.0, periodo.1).filtros_canonicos();
    let identidad = control.cliente_id == Some(entrada.cliente_id)
        && control.desde.as_deref() == Some(entrada.desde.as_str())
        && control.hasta.as_deref() == Some(entrada.hasta.as_str())
        && filtros_actuales == filtros_nuevos_propios;
    if !identidad {
        return Err(en_conflicto());
    }
    if db::nombre_cliente_activo(&mut tx, entrada.cliente_id)
        .await?
        .is_none()
    {
        return Err(AppError::NoEncontradoDe(Recurso::Cliente));
    }

    let antes = db::obtener_monitoreo(&mut tx, id)
        .await?
        .ok_or_else(no_encontrado)?;
    let nombre_cliente = antes.cliente.clone();
    let (calculado, totales, interno, visible) =
        recalcular(&mut tx, usuario, entrada, periodo, ahora).await?;
    let filtros = filtros_de(entrada, periodo.0, periodo.1).filtros_canonicos();
    let reemplazada = db::reemplazar(
        &mut tx,
        id,
        &version_esperada,
        &titulo,
        &calculado.version_consulta,
        ahora,
        &totales,
        &interno,
        &visible,
        entrada.unidad,
    )
    .await
    .map_err(mapear_sql)?;
    if !reemplazada {
        return Err(en_conflicto());
    }

    let operacion = nueva_operacion(&mut tx).await?;
    let despues_entrada = InformeNuevoEntrada {
        titulo: titulo.clone(),
        ..entrada.clone()
    };
    registrar_en_catalogo(
        &mut tx,
        &operacion,
        &EventoDeCatalogo {
            accion: "informe_reemplazado",
            entidad: "informe",
            entidad_id: id,
            cliente_id: entrada.cliente_id,
            antes: Some(json!({
                "version": antes.version,
                "desde": antes.desde,
                "hasta": antes.hasta,
                "filtros": filtros_actuales,
                "total_tramos": antes.totales().total_tramos,
                "a_tiempo": antes.totales().a_tiempo,
                "con_retraso": antes.totales().con_retraso,
                "en_ruta": antes.totales().en_ruta,
                "programados": antes.totales().programados,
                "cancelados": antes.totales().cancelados,
                "total_incidencias": antes.totales().total_incidencias,
                "heredado": false,
            })),
            despues: Some(evento_despues(
                &calculado.version_consulta,
                &despues_entrada,
                &filtros,
                &totales,
                false,
            )),
        },
    )
    .await?;

    let mut resumen = resumen_de_control(&mut tx, usuario, id).await?;
    resumen.cliente = nombre_cliente;
    recibo
        .confirmar(
            &mut tx,
            200,
            &serde_json::to_string(&resumen).map_err(|_| AppError::Interno)?,
        )
        .await?;
    tx.commit().await?;
    Ok((200, resumen))
}

// ── Retirar (R25) ───────────────────────────────────────────────────────

pub async fn retirar(
    pool: &PgPool,
    usuario: &Usuario,
    clave: String,
    version_esperada: String,
    id: i64,
) -> Result<(i16, RetiradoGuardado), AppError> {
    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    exigir_rol(&mut tx, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    let recibo = Recibo::nuevo(
        usuario.id,
        clave,
        "DELETE /informes/{id}",
        &version_esperada,
        &json!({}),
    );
    recibo.reservar(&mut tx).await?;
    if let Some((estado, contenido)) = recibo.anterior(&mut tx).await.map_err(|e| match e {
        AppError::Conflicto => en_conflicto(),
        otro => otro,
    })? {
        let retirado: RetiradoGuardado =
            serde_json::from_str(&contenido).map_err(|_| AppError::Interno)?;
        tx.commit().await?;
        return Ok((estado, retirado));
    }

    let vigente = db::version_vigente(&mut tx, id).await?;
    let Some(vigente) = vigente else {
        return Err(no_encontrado());
    };
    if vigente != version_esperada {
        return Err(en_conflicto());
    }
    let fila = db::obtener_monitoreo(&mut tx, id)
        .await?
        .ok_or_else(no_encontrado)?;
    let retirado = db::retirar(&mut tx, id, &version_esperada)
        .await
        .map_err(mapear_sql)?;
    if !retirado {
        return Err(match db::version_vigente(&mut tx, id).await? {
            None => no_encontrado(),
            Some(_) => en_conflicto(),
        });
    }

    let operacion = nueva_operacion(&mut tx).await?;
    let antes = json!({"version": vigente, "retirado": false});
    let despues = json!({"version": vigente, "retirado": true});
    match fila.cliente_id {
        Some(cliente_id) => {
            registrar_en_catalogo(
                &mut tx,
                &operacion,
                &EventoDeCatalogo {
                    accion: "informe_retirado",
                    entidad: "informe",
                    entidad_id: id,
                    cliente_id,
                    antes: Some(antes),
                    despues: Some(despues),
                },
            )
            .await?;
        }
        None => {
            db::registrar_retiro_sin_cliente(&mut tx, &operacion, id, &antes, &despues).await?;
        }
    }

    let retirado_en = db::retirado_en(&mut tx, id)
        .await?
        .ok_or(AppError::Interno)?;
    let resultado = RetiradoGuardado { id, retirado_en };
    recibo
        .confirmar(
            &mut tx,
            200,
            &serde_json::to_string(&resultado).map_err(|_| AppError::Interno)?,
        )
        .await?;
    tx.commit().await?;
    Ok((200, resultado))
}

//! INFRASTRUCTURE: bloqueos compartidos y comprobación transaccional de la
//! programación (migracion-escritura-monitoreo, R7 y R29; design §§5 y 7).
//!
//! `bloquear_viaje` serializa a todos los escritores del agregado de un
//! viaje: primero bloqueos asesores de transacción por los recursos que el
//! viaje ocupa (económico normalizado con cliente, unidad, operador y
//! folio normalizado con cliente, en ese orden), después las claves por id
//! y al final las filas del viaje, sus tramos (los despachos vinculados solo llevan bloqueo asesor),
//! por id ascendente en cada grupo. Nunca actualiza filas ni amplía
//! privilegios: los bloqueos de fila son `SELECT … FOR UPDATE` bajo el rol
//! de la transacción del usuario (`tracker_app` con RLS); lo que la sesión
//! no puede ver no existe para estas funciones (404 indistinguible, R4).
//!
//! `comprobar_reapertura` se llama DESPUÉS de aplicar la reapertura
//! (R16) y ANTES del `commit` de quien llama: si devuelve error, la
//! transacción se revierte entera, así que ningún cambio queda a medias.

use serde_json::Value;
use sqlx::Row;

use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::estados::{EstadoTramo, instante_valido};
use crate::domain::fechas::Fecha;
use crate::domain::horarios::{
    Ocupacion, TramoProgramado, ocupacion, ocupacion_dias_completos, ocupacion_estimada,
    se_empalman, validar_programacion,
};
use crate::error::{AppError, Empalmado};

/// La identidad que ocupan los recursos de un viaje, ya leída bajo la RLS
/// de la transacción.
#[derive(Debug, Clone, PartialEq, Eq)]
struct IdentidadViaje {
    cliente_id: i64,
    folio: String,
    unidad_id: i64,
    economico: String,
    operador_id: Option<i64>,
    operador_activo: bool,
    fecha_inicio: Fecha,
    fecha_fin: Option<Fecha>,
}

impl IdentidadViaje {
    /// Ante un cambio de texto entre lecturas, volver a adquirir el conjunto
    /// aunque las dos grafías pudieran compartir el mismo bloqueo.
    fn misma(&self, otra: &IdentidadViaje) -> bool {
        self.cliente_id == otra.cliente_id
            && self.unidad_id == otra.unidad_id
            && self.operador_id == otra.operador_id
            && self.operador_activo == otra.operador_activo
            && self.folio == otra.folio
            && self.economico == otra.economico
    }
}

fn identidad_desde_fila(fila: &sqlx::postgres::PgRow) -> Result<IdentidadViaje, AppError> {
    let fecha_inicio_texto: String = fila.try_get("fecha_inicio")?;
    let fecha_inicio = Fecha::desde_texto(&fecha_inicio_texto).ok_or(AppError::Interno)?;
    let fecha_fin_texto: Option<String> = fila.try_get("fecha_fin")?;
    Ok(IdentidadViaje {
        cliente_id: fila.try_get("cliente_id")?,
        folio: fila.try_get("folio")?,
        unidad_id: fila.try_get("unidad_id")?,
        economico: fila.try_get("economico")?,
        operador_id: fila.try_get("operador_id")?,
        operador_activo: fila.try_get("operador_activo")?,
        fecha_inicio,
        fecha_fin: fecha_fin_texto.and_then(|t| Fecha::desde_texto(&t)),
    })
}

async fn leer_identidad(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    incluir_papelera: bool,
    bloquear: bool,
) -> Result<Option<IdentidadViaje>, AppError> {
    let desde = concat!(
        "SELECT v.cliente_id, v.folio, v.unidad_id, u.economico, u.operador_id, ",
        "COALESCE(o.activo, false) AS operador_activo, ",
        "to_char(v.fecha_inicio, 'YYYY-MM-DD') AS fecha_inicio, ",
        "to_char(v.fecha_fin, 'YYYY-MM-DD') AS fecha_fin ",
        "FROM viajes v ",
        "JOIN unidades u ON u.id = v.unidad_id AND u.cliente_id = v.cliente_id ",
        "LEFT JOIN operadores o ON o.id = u.operador_id AND o.cliente_id = v.cliente_id ",
        "WHERE v.id = $1 AND ($2 OR v.eliminado_at IS NULL) ",
        "AND (tracker_es_monitoreo() OR v.cliente_id = ANY(tracker_clientes_del_usuario()))",
    );
    let fila = if bloquear {
        sqlx::query(
            "SELECT v.cliente_id, v.folio, v.unidad_id, u.economico, u.operador_id, \
                    COALESCE(o.activo, false) AS operador_activo, \
                    to_char(v.fecha_inicio, 'YYYY-MM-DD') AS fecha_inicio, \
                    to_char(v.fecha_fin, 'YYYY-MM-DD') AS fecha_fin \
             FROM viajes v \
             JOIN unidades u ON u.id = v.unidad_id AND u.cliente_id = v.cliente_id \
             LEFT JOIN operadores o ON o.id = u.operador_id AND o.cliente_id = v.cliente_id \
             WHERE v.id = $1 AND ($2 OR v.eliminado_at IS NULL) \
             FOR UPDATE OF v",
        )
        .bind(viaje_id)
        .bind(incluir_papelera)
        .fetch_optional(tx.conexion())
        .await?
    } else {
        sqlx::query(desde)
            .bind(viaje_id)
            .bind(incluir_papelera)
            .fetch_optional(tx.conexion())
            .await?
    };
    fila.as_ref().map(identidad_desde_fila).transpose()
}

async fn ids_de_tramos(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    incluir_papelera: bool,
    bloquear: bool,
) -> Result<Vec<i64>, AppError> {
    let filas = if bloquear {
        sqlx::query(
            "SELECT vt.id FROM viaje_tramos vt \
             WHERE vt.viaje_id = $1 AND ($2 OR vt.eliminado_at IS NULL) \
             ORDER BY vt.id FOR UPDATE",
        )
        .bind(viaje_id)
        .bind(incluir_papelera)
        .fetch_all(tx.conexion())
        .await?
    } else {
        sqlx::query(
            "SELECT vt.id FROM viaje_tramos vt JOIN viajes v ON v.id = vt.viaje_id \
             WHERE vt.viaje_id = $1 AND ($2 OR vt.eliminado_at IS NULL) \
               AND (tracker_es_monitoreo() OR v.cliente_id = ANY(tracker_clientes_del_usuario())) \
             ORDER BY vt.id",
        )
        .bind(viaje_id)
        .bind(incluir_papelera)
        .fetch_all(tx.conexion())
        .await?
    };
    let mut ids = Vec::with_capacity(filas.len());
    for fila in &filas {
        ids.push(fila.try_get(0)?);
    }
    Ok(ids)
}

/// Ids de los despachos vinculados al viaje (design §7: cliente, unidad,
/// folio, número y fecha local de la salida de patio o la de inicio).
async fn ids_de_despachos(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    incluir_papelera: bool,
) -> Result<Vec<i64>, AppError> {
    // El rol no modifica despachos. Su bloqueo asesor se mantiene hasta el commit.
    let filas = {
        sqlx::query(
            "SELECT DISTINCT d.id \
             FROM viaje_tramos vt \
             JOIN viajes v ON v.id = vt.viaje_id \
             JOIN despachos d ON d.cliente_id = v.cliente_id \
               AND d.unidad_id = v.unidad_id AND d.folio = v.folio \
               AND d.tramo_numero = vt.tramo_numero \
               AND d.fecha_programada = COALESCE( \
                 (vt.salida_patio AT TIME ZONE 'America/Mexico_City')::date, v.fecha_inicio) \
             WHERE vt.viaje_id = $1 AND ($2 OR vt.eliminado_at IS NULL) AND ($2 OR d.eliminado_at IS NULL) \
               AND (tracker_es_monitoreo() OR v.cliente_id = ANY(tracker_clientes_del_usuario())) \
             ORDER BY d.id",
        )
        .bind(viaje_id).bind(incluir_papelera)
        .fetch_all(tx.conexion())
        .await?
    };
    let mut ids = Vec::with_capacity(filas.len());
    for fila in &filas {
        ids.push(fila.try_get(0)?);
    }
    Ok(ids)
}

pub(crate) async fn bloquear_asesor(
    tx: &mut TransaccionDeUsuario,
    clave: &str,
) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(clave)
        .execute(tx.conexion())
        .await?;
    Ok(())
}

/// R7, R24 y R28. La misma comparación de folios que en la comprobación
/// de ocupación: btrim y ci_ai. PostgreSQL calcula el hash con ICU, incluso
/// para un acento escrito como carácter combinado. Ordenar y deduplicar las
/// claves numéricas evita que dos cambios A→B y B→A inviertan los bloqueos.
async fn claves_de_texto(
    conexion: &mut sqlx::PgConnection,
    recurso: &str,
    cliente: i64,
    actual: &str,
    nuevo: Option<&str>,
) -> Result<Vec<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT DISTINCT hashtextextended(
             ($1::text || ':' || $2::bigint::text || ':' || btrim(valor)) COLLATE ci_ai, 0
         ) AS clave
         FROM (VALUES ($3::text), ($4::text)) AS recursos(valor)
         WHERE valor IS NOT NULL
         ORDER BY clave",
    )
    .bind(recurso)
    .bind(cliente)
    .bind(actual)
    .bind(nuevo)
    .fetch_all(conexion)
    .await
}

pub(crate) async fn bloquear_texto(
    tx: &mut TransaccionDeUsuario,
    recurso: &str,
    cliente: i64,
    actual: &str,
    nuevo: Option<&str>,
) -> Result<(), AppError> {
    let claves = claves_de_texto(tx.conexion(), recurso, cliente, actual, nuevo).await?;
    for clave in claves {
        sqlx::query("SELECT pg_advisory_xact_lock($1)")
            .bind(clave)
            .execute(tx.conexion())
            .await?;
    }
    Ok(())
}

/// Como `bloquear_texto`, para muchos textos de una vez. La lista ya va
/// ordenada: `unnest` la entrega en su orden.
pub(crate) async fn bloquear_textos(
    tx: &mut TransaccionDeUsuario,
    recurso: &str,
    cliente: i64,
    textos: &[String],
) -> Result<(), AppError> {
    let claves: Vec<i64> = sqlx::query_scalar(
        "SELECT DISTINCT hashtextextended(
             ($1::text || ':' || $2::bigint::text || ':' || btrim(valor)) COLLATE ci_ai, 0
         ) AS clave
         FROM unnest($3::text[]) AS valor ORDER BY clave",
    )
    .bind(recurso)
    .bind(cliente)
    .bind(textos)
    .fetch_all(tx.conexion())
    .await?;
    sqlx::query("SELECT pg_advisory_xact_lock(clave) FROM unnest($1::bigint[]) AS clave")
        .bind(claves)
        .execute(tx.conexion())
        .await
        .map_err(repetible)?;
    Ok(())
}

/// Como `bloquear_asesor`, para muchas claves, en el orden de la lista.
pub(crate) async fn bloquear_asesores(
    tx: &mut TransaccionDeUsuario,
    claves: &[String],
) -> Result<(), AppError> {
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtextextended(clave, 0)) FROM unnest($1::text[]) AS clave",
    )
    .bind(claves)
    .execute(tx.conexion())
    .await
    .map_err(repetible)?;
    Ok(())
}

/// PostgreSQL deshizo esta transacción para romper un interbloqueo: se puede
/// repetir desde el principio.
fn repetible(error: sqlx::Error) -> AppError {
    let interbloqueo = error
        .as_database_error()
        .is_some_and(|e| e.code().as_deref() == Some("40P01"));
    if interbloqueo {
        AppError::Conflicto
    } else {
        error.into()
    }
}

pub(crate) fn clave_unidad(unidad_id: i64) -> String {
    format!("unidad:{unidad_id}")
}

pub(crate) fn clave_operador(operador_id: i64) -> String {
    format!("operador:{operador_id}")
}

/// Serializa todos los escritores del agregado del viaje y confirma que
/// existe fuera de la papelera y es visible para la sesión (R4 y R7;
/// design §5, «Bloqueos compartidos»). No actualiza nada.
///
/// Si entre la primera lectura y los bloqueos cambió el conjunto
/// (identidad del viaje, tramos o despachos), devuelve
/// `AppError::Conflicto`: quien llama debe revertir la transacción y
/// reiniciar la adquisición completa (design §5).
pub async fn bloquear_viaje(tx: &mut TransaccionDeUsuario, viaje_id: i64) -> Result<(), AppError> {
    bloquear_conjunto(tx, viaje_id, Bloqueo::Viaje).await
}

/// La restauración debe adquirir también los bloqueos de las filas eliminadas.
pub async fn bloquear_para_restaurar(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
) -> Result<(), AppError> {
    bloquear_conjunto(tx, viaje_id, Bloqueo::Restaurar).await
}

/// R25 y R28: editor y admin comparten el orden de los demás escritores.
/// Solo toman bloqueos asesores, incluso cuando el folio no cambia.
pub async fn bloquear_para_solicitud(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    folio_nuevo: Option<&str>,
) -> Result<(), AppError> {
    bloquear_conjunto(tx, viaje_id, Bloqueo::Solicitud(folio_nuevo)).await
}

enum Bloqueo<'a> {
    Viaje,
    Restaurar,
    Solicitud(Option<&'a str>),
}

async fn bloquear_conjunto(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    modo: Bloqueo<'_>,
) -> Result<(), AppError> {
    let incluir_papelera = matches!(modo, Bloqueo::Restaurar);
    let bloquear_filas = !matches!(modo, Bloqueo::Solicitud(_));
    let folio_nuevo = match modo {
        Bloqueo::Solicitud(folio) => folio,
        _ => None,
    };
    // Primera lectura, sin bloqueo: de aquí salen los recursos que hay
    // que bloquear en orden. Lo que la RLS no deja ver es «no existe».
    let inicial = leer_identidad(tx, viaje_id, incluir_papelera, false)
        .await?
        .ok_or(AppError::NoEncontrado)?;
    let tramos_inicial = ids_de_tramos(tx, viaje_id, incluir_papelera, false).await?;
    let despachos_inicial = ids_de_despachos(tx, viaje_id, incluir_papelera).await?;

    // Fase 1: bloqueos asesores de recursos, en el orden de §5 y, dentro
    // de cada grupo, ordenados por clave para evitar inversiones de orden.
    bloquear_texto(
        tx,
        "economico",
        inicial.cliente_id,
        &inicial.economico,
        None,
    )
    .await?;
    bloquear_asesor(tx, &clave_unidad(inicial.unidad_id)).await?;
    if let Some(operador_id) = inicial.operador_id {
        bloquear_asesor(tx, &clave_operador(operador_id)).await?;
    }
    bloquear_texto(tx, "folio", inicial.cliente_id, &inicial.folio, folio_nuevo).await?;

    // Fase 2: la misma clave por id para todos los escritores, en el
    // orden viaje, tramos y despachos, por id ascendente en cada grupo.
    bloquear_asesor(tx, &format!("viaje:{viaje_id}")).await?;
    for tramo_id in &tramos_inicial {
        bloquear_asesor(tx, &format!("tramo:{tramo_id}")).await?;
    }
    for despacho_id in &despachos_inicial {
        bloquear_asesor(tx, &format!("despacho:{despacho_id}")).await?;
    }

    // Fase 3: releer el conjunto. FOR UPDATE excluiría las filas del editor
    // por RLS y no sustituye los bloqueos asesores de la fase 2.
    let bloqueado = leer_identidad(tx, viaje_id, incluir_papelera, bloquear_filas)
        .await?
        .ok_or(AppError::NoEncontrado)?;
    if !inicial.misma(&bloqueado) {
        return Err(AppError::Conflicto);
    }
    let tramos = ids_de_tramos(tx, viaje_id, incluir_papelera, bloquear_filas).await?;
    if tramos != tramos_inicial {
        return Err(AppError::Conflicto);
    }
    let despachos = ids_de_despachos(tx, viaje_id, incluir_papelera).await?;
    if despachos != despachos_inicial {
        return Err(AppError::Conflicto);
    }
    Ok(())
}

// ── Empalmes (migracion-portal-cliente, R17, R18, R28 y R37) ─────────────

/// Qué comparten dos viajes que se empalman.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motivo {
    Unidad,
    Operador,
}

/// Un viaje activo que ocupa la unidad o el operador en un intervalo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Empalme {
    pub viaje_id: i64,
    pub folio: String,
    pub estado: String,
    pub unidad_id: i64,
    pub economico: String,
    pub operador_id: Option<i64>,
    pub operador: Option<String>,
    pub inicio: i64,
    pub fin: i64,
    pub motivo: Motivo,
    /// Le faltan horarios: se tomó por días completos.
    pub estimada: bool,
}

impl Empalme {
    /// El 409 de R17, que dice qué está ocupado y por cuál viaje.
    pub fn error(self) -> AppError {
        let por_unidad = self.motivo == Motivo::Unidad;
        AppError::Empalme(Box::new(Empalmado {
            por_unidad,
            nombre: if por_unidad {
                self.economico
            } else {
                self.operador.unwrap_or_default()
            },
            folio: self.folio,
        }))
    }
}

/// Un viaje activo con su ocupación.
pub(crate) struct Ocupado {
    pub viaje_id: i64,
    folio: String,
    estado: String,
    pub unidad_id: i64,
    economico: String,
    pub operador_id: Option<i64>,
    operador: Option<String>,
    pub ocupacion: Ocupacion,
}

/// Los viajes activos (Términos) de esas unidades o de las unidades con esos
/// operadores, por id. Un viaje de otro cliente no existe para esta consulta.
pub(crate) async fn ocupados(
    tx: &mut TransaccionDeUsuario,
    unidades: &[i64],
    operadores: &[i64],
    excluir_viaje: Option<i64>,
) -> Result<Vec<Ocupado>, AppError> {
    let filas = sqlx::query(
        "SELECT v.id, v.folio, v.estado::text AS estado, v.unidad_id, u.economico, \
                o.id AS operador_id, coalesce(o.nombre, u.operador) AS operador, \
                to_char(v.fecha_inicio, 'YYYY-MM-DD') AS fecha_inicio, \
                to_char(v.fecha_fin, 'YYYY-MM-DD') AS fecha_fin, vt.tramo_numero, \
                extract(epoch from vt.salida_patio)::bigint AS salida_patio, \
                extract(epoch from vt.cita_carga)::bigint AS cita_carga, \
                extract(epoch from vt.salida_carga)::bigint AS salida_carga, \
                extract(epoch from vt.descarga_programada)::bigint AS descarga, \
                extract(epoch from vt.regreso_origen_programado)::bigint AS regreso \
         FROM viajes v \
         JOIN unidades u ON u.id = v.unidad_id AND u.cliente_id = v.cliente_id \
         LEFT JOIN operadores o ON o.id = u.operador_id AND o.cliente_id = u.cliente_id \
         JOIN viaje_tramos vt ON vt.viaje_id = v.id AND vt.eliminado_at IS NULL \
           AND vt.estado <> 'cancelado' \
         WHERE v.eliminado_at IS NULL AND v.estado IN ('planificado', 'en_curso') \
           AND v.id IS DISTINCT FROM $3 AND (v.unidad_id = ANY($1) OR u.operador_id = ANY($2)) \
           AND (tracker_es_monitoreo() OR v.cliente_id = ANY(tracker_clientes_del_usuario())) \
         ORDER BY v.id, vt.tramo_numero, vt.id",
    )
    .bind(unidades)
    .bind(operadores)
    .bind(excluir_viaje)
    .fetch_all(tx.conexion())
    .await?;

    let mut viajes = Vec::new();
    for grupo in
        filas.chunk_by(|a, b| a.try_get::<i64, _>("id").ok() == b.try_get::<i64, _>("id").ok())
    {
        let mut tramos = Vec::with_capacity(grupo.len());
        for fila in grupo {
            tramos.push(TramoProgramado {
                numero: fila.try_get("tramo_numero")?,
                cancelado: false,
                salida_patio: fila.try_get("salida_patio")?,
                cita_carga: fila.try_get("cita_carga")?,
                salida_carga: fila.try_get("salida_carga")?,
                descarga: fila.try_get("descarga")?,
                regreso: fila.try_get("regreso")?,
            });
        }
        let fila = &grupo[0];
        let fecha = |texto: String| Fecha::desde_texto(&texto).ok_or(AppError::Interno);
        let desde = fecha(fila.try_get("fecha_inicio")?)?;
        let hasta = fila
            .try_get::<Option<String>, _>("fecha_fin")?
            .map(fecha)
            .transpose()?;
        let Some(ocupacion) = ocupacion_estimada(&tramos, desde, hasta) else {
            continue;
        };
        viajes.push(Ocupado {
            viaje_id: fila.try_get("id")?,
            folio: fila.try_get("folio")?,
            estado: fila.try_get("estado")?,
            unidad_id: fila.try_get("unidad_id")?,
            economico: fila.try_get("economico")?,
            operador_id: fila.try_get("operador_id")?,
            operador: fila.try_get("operador")?,
            ocupacion,
        });
    }
    Ok(viajes)
}

/// Los viajes activos que se empalman con `intervalo` por la unidad o por el
/// operador, por inicio de ocupación e id. Con los dos motivos a la vez, es la
/// unidad. No bloquea: cada escritura la repite con sus bloqueos tomados (R10).
pub async fn empalmes(
    tx: &mut TransaccionDeUsuario,
    unidad_id: Option<i64>,
    operador_id: Option<i64>,
    intervalo: &Ocupacion,
    excluir_viaje: Option<i64>,
) -> Result<Vec<Empalme>, AppError> {
    let vecinos = ocupados(
        tx,
        unidad_id.as_slice(),
        operador_id.as_slice(),
        excluir_viaje,
    );
    let mut lista: Vec<Empalme> = vecinos
        .await?
        .into_iter()
        .filter(|viaje| se_empalman(&viaje.ocupacion, intervalo))
        .map(|viaje| Empalme {
            motivo: if Some(viaje.unidad_id) == unidad_id {
                Motivo::Unidad
            } else {
                Motivo::Operador
            },
            viaje_id: viaje.viaje_id,
            folio: viaje.folio,
            estado: viaje.estado,
            unidad_id: viaje.unidad_id,
            economico: viaje.economico,
            operador_id: viaje.operador_id,
            operador: viaje.operador,
            inicio: viaje.ocupacion.desde,
            fin: viaje.ocupacion.hasta,
            estimada: !viaje.ocupacion.completa,
        })
        .collect();
    lista.sort_by_key(|empalme| (empalme.inicio, empalme.viaje_id));
    Ok(lista)
}

/// Antes de asignar `operador_id` a la unidad (R18 y R37): ningún viaje activo
/// de la unidad puede empalmarse con uno que ese operador ya tiene en otra.
/// Requiere los bloqueos de la unidad y del operador.
pub async fn comprobar_operador_de_unidad(
    tx: &mut TransaccionDeUsuario,
    unidad_id: i64,
    operador_id: i64,
) -> Result<(), AppError> {
    for viaje in ocupados(tx, &[unidad_id], &[], None).await? {
        let ocupado = empalmes(tx, None, Some(operador_id), &viaje.ocupacion, None)
            .await?
            .into_iter()
            .find(|empalme| empalme.unidad_id != unidad_id);
        if let Some(empalme) = ocupado {
            return Err(empalme.error());
        }
    }
    Ok(())
}

/// Las omisiones conservan el horario. Un valor nulo o mal formado no
/// equivale a una omisión y no debe llegar al cast de PostgreSQL.
fn horarios_solicitados(cambios: &Value) -> Result<[Option<&str>; 4], AppError> {
    let campos = cambios
        .as_object()
        .ok_or_else(|| AppError::datos("cambios", "se requiere un objeto"))?;
    let horario = |campo: &str| {
        campos
            .get(campo)
            .map(|valor| {
                valor
                    .as_str()
                    .filter(|s| instante_valido(s))
                    .ok_or_else(|| {
                        AppError::datos(
                            campo,
                            "se requiere fecha y hora RFC 3339 con segundos y desfase",
                        )
                    })
            })
            .transpose()
    };
    Ok([
        horario("salida_patio_programada")?,
        horario("cita_carga")?,
        horario("salida_carga_programada")?,
        horario("descarga_programada")?,
    ])
}

/// El JOIN proyecta la propuesta únicamente en el tramo solicitado, sin
/// escribir. PostgreSQL interpreta cada desfase antes de pasar a segundos UTC.
async fn leer_tramos(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    propuesta: Option<(i64, &Value)>,
) -> Result<Vec<TramoProgramado>, AppError> {
    let (destino, horas) = match propuesta {
        Some((id, cambios)) => (Some(id), horarios_solicitados(cambios)?),
        None => (None, [None; 4]),
    };
    let [salida, cita, carga, descarga] = horas;
    let filas = sqlx::query(
        "SELECT vt.tramo_numero, vt.estado::text AS estado, p.id IS NOT NULL AS solicitado, \
                extract(epoch from coalesce(p.salida, vt.salida_patio))::bigint AS salida_patio, \
                extract(epoch from coalesce(p.cita, vt.cita_carga))::bigint AS cita_carga, \
                extract(epoch from coalesce(p.carga, vt.salida_carga))::bigint AS salida_carga, \
                extract(epoch from coalesce(p.descarga, vt.descarga_programada))::bigint AS descarga, \
                (extract(epoch from vt.regreso_origen_programado))::bigint AS regreso \
         FROM viaje_tramos vt \
         JOIN viajes v ON v.id = vt.viaje_id \
         LEFT JOIN (VALUES ($2::bigint, $3::text::timestamptz, $4::text::timestamptz, \
                           $5::text::timestamptz, $6::text::timestamptz)) \
                   AS p(id, salida, cita, carga, descarga) ON p.id = vt.id \
         WHERE vt.viaje_id = $1 AND vt.eliminado_at IS NULL \
           AND (tracker_es_monitoreo() OR v.cliente_id = ANY(tracker_clientes_del_usuario())) \
         ORDER BY vt.tramo_numero, vt.id",
    )
    .bind(viaje_id)
    .bind(destino)
    .bind(salida)
    .bind(cita)
    .bind(carga)
    .bind(descarga)
    .fetch_all(tx.conexion())
    .await?;
    let mut tramos = Vec::with_capacity(filas.len());
    let mut encontrado = false;
    for fila in &filas {
        let estado: String = fila.try_get("estado")?;
        if fila.try_get::<bool, _>("solicitado")? {
            if !EstadoTramo::leer(&estado).is_some_and(EstadoTramo::abierto) {
                return Err(AppError::Conflicto);
            }
            encontrado = true;
        }
        tramos.push(TramoProgramado {
            numero: fila.try_get("tramo_numero")?,
            cancelado: estado == "cancelado",
            salida_patio: fila.try_get("salida_patio")?,
            cita_carga: fila.try_get("cita_carga")?,
            salida_carga: fila.try_get("salida_carga")?,
            descarga: fila.try_get("descarga")?,
            regreso: fila.try_get("regreso")?,
        });
    }
    if destino.is_some() && !encontrado {
        return Err(AppError::NoEncontrado);
    }
    Ok(tramos)
}

/// R25, R28 y R29: validar el resultado completo tanto al solicitar como al
/// aplicar, bajo los bloqueos de bloquear_para_solicitud y antes de mutar.
pub async fn comprobar_solicitud(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    tramo_id: i64,
    cambios: &Value,
) -> Result<(), AppError> {
    comprobar_programacion(tx, viaje_id, Some((tramo_id, cambios))).await
}

fn ocupacion_afectada(
    operador_id: Option<i64>,
    operador_activo: bool,
    tramos: &[TramoProgramado],
) -> Result<(i64, Ocupacion), AppError> {
    let operador_id = operador_id
        .filter(|_| operador_activo)
        .ok_or(AppError::Conflicto)?;
    validar_programacion(tramos).map_err(|motivo| {
        tracing::warn!(%motivo, "programación incompatible");
        AppError::Conflicto
    })?;
    let intervalo = ocupacion(tramos)
        .filter(|o| o.completa)
        .ok_or(AppError::Conflicto)?;
    Ok((operador_id, intervalo))
}

/// Comprueba la programación tras aplicar una reapertura, antes del
/// `commit` (R29): la secuencia completa del viaje afectado y que su
/// ocupación no se empalme con la de ningún vecino por unidad u operador.
///
/// Devuelve `AppError::Conflicto` si falta la identidad del operador del
/// viaje afectado, si algún horario impide comprobarlo o si hay empalme;
/// el llamante no confirma la transacción y todo se revierte. Vecino
/// histórico sin operador asignado: se compara solo por unidad y queda
/// señalado en la traza para la 17. Vecino con horarios incompletos: se
/// cubren sus días completos locales (design §7). No toma bloqueos ni
/// actualiza filas: se espera que `bloquear_viaje` ya corrió en esta
/// transacción.
pub async fn comprobar_reapertura(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
) -> Result<(), AppError> {
    comprobar_programacion(tx, viaje_id, None).await
}

async fn comprobar_programacion(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    propuesta: Option<(i64, &Value)>,
) -> Result<(), AppError> {
    let identidad = leer_identidad(tx, viaje_id, false, false)
        .await?
        .ok_or(AppError::NoEncontrado)?;
    let tramos = leer_tramos(tx, viaje_id, propuesta).await?;
    if propuesta.is_some() && tramos.len() > 20 {
        return Err(AppError::Conflicto);
    }
    let (operador_id, ocupacion_viaje) =
        ocupacion_afectada(identidad.operador_id, identidad.operador_activo, &tramos)?;

    let vecinos = sqlx::query(
        "SELECT v.id, \
                to_char(v.fecha_inicio, 'YYYY-MM-DD') AS fecha_inicio, \
                to_char(v.fecha_fin, 'YYYY-MM-DD') AS fecha_fin, \
                u.operador_id \
         FROM viajes v \
         JOIN unidades u ON u.id = v.unidad_id \
         WHERE v.eliminado_at IS NULL AND v.id <> $1 \
           AND v.estado::text <> 'cancelado' \
           AND (tracker_es_monitoreo() OR v.cliente_id = ANY(tracker_clientes_del_usuario())) \
           AND (v.unidad_id = $2 OR u.operador_id = $3) \
         ORDER BY v.id",
    )
    .bind(viaje_id)
    .bind(identidad.unidad_id)
    .bind(operador_id)
    .fetch_all(tx.conexion())
    .await?;

    for vecino in &vecinos {
        let vecino_id: i64 = vecino.try_get("id")?;
        let operador_vecino: Option<i64> = vecino.try_get("operador_id")?;
        if operador_vecino.is_none() {
            tracing::warn!(
                vecino_id,
                viaje_id,
                "vecino histórico sin operador asignado; se compara solo por unidad (excepción para la 17)"
            );
        }
        let tramos_vecino = leer_tramos(tx, vecino_id, None).await?;
        let ocupacion_vecino = match ocupacion(&tramos_vecino).filter(|o| o.completa) {
            Some(ocupacion) => ocupacion,
            None => {
                let desde_texto: String = vecino.try_get("fecha_inicio")?;
                let desde = Fecha::desde_texto(&desde_texto).ok_or(AppError::Interno)?;
                let hasta_texto: Option<String> = vecino.try_get("fecha_fin")?;
                let hasta = hasta_texto.and_then(|t| Fecha::desde_texto(&t));
                ocupacion_dias_completos(desde, hasta)
            }
        };
        if se_empalman(&ocupacion_viaje, &ocupacion_vecino) {
            tracing::warn!(viaje_id, vecino_id, "empalme de ocupación");
            return Err(AppError::Conflicto);
        }
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[sqlx::test(migrator = "crate::db::MIGRATOR")]
    async fn r25_r28_folios_se_bloquean_en_el_mismo_orden_sin_repetir_claves(
        pool: sqlx::PgPool,
    ) -> Result<(), sqlx::Error> {
        let mut conn = pool.acquire().await?;
        let claves = claves_de_texto(&mut conn, "folio", 7, " Z-2 ", Some("Á-1")).await?;
        assert_eq!(claves.len(), 2);
        assert!(claves[0] < claves[1]);
        assert_eq!(
            claves,
            claves_de_texto(&mut conn, "folio", 7, "a-1", Some("z-2")).await?
        );
        let unica = claves_de_texto(&mut conn, "folio", 7, " Á-1 ", Some("a\u{301}-1")).await?;
        assert_eq!(unica.len(), 1);
        assert_eq!(
            unica,
            claves_de_texto(&mut conn, "folio", 7, "A-1", None).await?
        );
        Ok(())
    }

    #[test]
    fn r25_r28_horarios_parciales_preservan_omisiones_y_desfases() {
        let cambios = json!({
            "salida_patio_programada":"2026-12-31T23:45:00-06:00",
            "cita_carga":"2027-01-01T06:00:00Z",
            "salida_carga_programada":"2027-01-01T08:00:00+01:00",
            "descarga_programada":"2027-01-01T02:00:00-06:00",
        });
        assert_eq!(
            horarios_solicitados(&cambios),
            Ok([
                Some("2026-12-31T23:45:00-06:00"),
                Some("2027-01-01T06:00:00Z"),
                Some("2027-01-01T08:00:00+01:00"),
                Some("2027-01-01T02:00:00-06:00")
            ])
        );
        assert_eq!(
            horarios_solicitados(
                &json!({"folio":"N-1","salida_carga_programada":"2026-12-31T09:30:00Z"})
            ),
            Ok([None, None, Some("2026-12-31T09:30:00Z"), None])
        );
        assert_eq!(
            horarios_solicitados(&json!({"ruta":"Norte"})),
            Ok([None; 4])
        );
    }

    #[test]
    fn r25_r29_no_confunde_fecha_invalida_o_nula_con_omision() {
        for dato in [
            json!(null),
            json!(1),
            json!("2026-02-29T11:00:00Z"),
            json!("2026-10-20T08:00:00"),
        ] {
            assert!(matches!(horarios_solicitados(&json!({"cita_carga":dato})),
                Err(AppError::Invalido {parametro,..}) if parametro=="cita_carga"));
        }
    }

    #[test]
    fn r29_exige_operador_activo_y_valida_el_viaje_completo_con_regreso() {
        let primero = TramoProgramado {
            numero: 1,
            cancelado: false,
            salida_patio: Some(1),
            cita_carga: Some(2),
            salida_carga: Some(3),
            descarga: Some(4),
            regreso: None,
        };
        let segundo = TramoProgramado {
            numero: 2,
            cancelado: false,
            salida_patio: Some(5),
            cita_carga: Some(6),
            salida_carga: Some(7),
            descarga: Some(8),
            regreso: Some(10),
        };
        let mut tramos = [primero, segundo];
        assert_eq!(
            ocupacion_afectada(None, true, &tramos),
            Err(AppError::Conflicto)
        );
        assert_eq!(
            ocupacion_afectada(Some(9), false, &tramos),
            Err(AppError::Conflicto)
        );
        assert_eq!(
            ocupacion_afectada(Some(9), true, &tramos),
            Ok((
                9,
                Ocupacion {
                    desde: 1,
                    hasta: 10,
                    completa: true
                }
            ))
        );
        tramos[1].salida_patio = Some(4);
        assert_eq!(
            ocupacion_afectada(Some(9), true, &tramos),
            Err(AppError::Conflicto)
        );
        tramos[1].salida_patio = Some(5);
        tramos[1].descarga = Some(10);
        assert_eq!(
            ocupacion_afectada(Some(9), true, &tramos),
            Err(AppError::Conflicto)
        );
        tramos[1].descarga = None;
        assert_eq!(
            ocupacion_afectada(Some(9), true, &tramos),
            Err(AppError::Conflicto)
        );
    }

    #[sqlx::test(migrator = "crate::db::MIGRATOR")]
    async fn r7_r28_ignora_acentos_y_extremos_pero_distingue_cliente_recurso_y_texto(
        pool: sqlx::PgPool,
    ) -> Result<(), sqlx::Error> {
        let mut conn = pool.acquire().await?;
        let base = claves_de_texto(&mut conn, "folio", 1, "José Ñúñez", None).await?;
        assert_eq!(
            base,
            claves_de_texto(&mut conn, "folio", 1, "  JOSE NUNEZ ", None).await?
        );
        assert_ne!(
            base,
            claves_de_texto(&mut conn, "folio", 2, "José Ñúñez", None).await?
        );
        assert_ne!(
            base,
            claves_de_texto(&mut conn, "economico", 1, "José Ñúñez", None).await?
        );
        assert_ne!(
            base,
            claves_de_texto(&mut conn, "folio", 1, "José  Ñúñez", None).await?
        );
        Ok(())
    }
}

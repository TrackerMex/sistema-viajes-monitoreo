//! Copias guardadas de informes (migracion-importar-informes, R21–R25):
//! mapeo del registro de monitoreo, la proyección del cliente, las
//! funciones SQL de guardar/reemplazar/retirar y la comprobación de
//! pertenencia de las filas heredadas. La RLS ya acota quién ve qué
//! (0017); aquí se reafirma el filtro de cliente donde la consulta lo
//! permite.

use serde_json::Value;
use sqlx::AssertSqlSafe;

use super::formato::instante;
use super::sesion::TransaccionDeUsuario;
use crate::domain::informes_heredados::FilaHeredada;

/// Los siete conteos de una copia (design §8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Totales {
    pub total_tramos: i64,
    pub a_tiempo: i64,
    pub con_retraso: i64,
    pub en_ruta: i64,
    pub programados: i64,
    pub cancelados: i64,
    pub total_incidencias: i64,
}

impl Totales {
    pub fn json(&self) -> Value {
        serde_json::json!({
            "total_tramos": self.total_tramos,
            "a_tiempo": self.a_tiempo,
            "con_retraso": self.con_retraso,
            "en_ruta": self.en_ruta,
            "programados": self.programados,
            "cancelados": self.cancelados,
            "total_incidencias": self.total_incidencias,
        })
    }
}

/// Una copia tal como la ve monitoreo.
#[derive(Debug, sqlx::FromRow)]
pub struct FilaMonitoreo {
    pub id: i64,
    pub titulo: String,
    pub cliente_id: Option<i64>,
    pub cliente: Option<String>,
    pub desde: String,
    pub hasta: String,
    pub creado_en: String,
    pub autor_nombre: Option<String>,
    pub autor_id: Option<i64>,
    pub es_nativo: bool,
    pub version: String,
    pub total_tramos: i64,
    pub a_tiempo: i64,
    pub con_retraso: i64,
    pub en_ruta: i64,
    pub programados: i64,
    pub cancelados: i64,
    pub total_incidencias: i64,
    pub calculado_en: Option<String>,
    pub filtros: Option<Value>,
    pub economicos: Vec<String>,
    /// Conteo de copias que cumplen los filtros, antes de paginar.
    pub total: i64,
    pub datos_informe: Option<String>,
}

impl FilaMonitoreo {
    pub fn totales(&self) -> Totales {
        Totales {
            total_tramos: self.total_tramos,
            a_tiempo: self.a_tiempo,
            con_retraso: self.con_retraso,
            en_ruta: self.en_ruta,
            programados: self.programados,
            cancelados: self.cancelados,
            total_incidencias: self.total_incidencias,
        }
    }
}

const COLUMNAS_MONITOREO: &str = "g.id, g.titulo, g.cliente_id, c.nombre AS cliente, \
    to_char(COALESCE(ctrl.desde, g.fecha_despacho), 'YYYY-MM-DD') AS desde, \
    to_char(COALESCE(ctrl.hasta, g.fecha_despacho), 'YYYY-MM-DD') AS hasta, \
    {creado} AS creado_en, ctrl.autor_nombre, ctrl.autor_id, \
    ctrl.informe_id IS NOT NULL AS es_nativo, \
    COALESCE(ctrl.version, tracker_informe_version_heredada(g)) AS version, \
    g.total_despachos::bigint AS total_tramos, g.a_tiempo::bigint, g.con_retraso::bigint, \
    g.en_ruta::bigint, g.programados::bigint, \
    COALESCE(ctrl.cancelados, 0)::bigint AS cancelados, g.total_incidencias::bigint, \
    {calculado} AS calculado_en, ctrl.filtros AS filtros, \
    COALESCE(ctrl.economicos, '{{}}'::text[]) AS economicos, \
    COUNT(*) OVER () AS total, {datos} AS datos_informe";

/// `con_datos` solo para el detalle de una copia: el listado nunca lee el
/// detalle de las nativas (puede pesar hasta 16 MiB); el de las heredadas
/// sí viaja, porque para filtrarlas por unidad/texto hay que mirarlo.
fn columnas_monitoreo(con_datos: bool) -> String {
    COLUMNAS_MONITOREO
        .replace("{creado}", &instante("g.fecha_creacion"))
        .replace("{calculado}", &instante("ctrl.calculado_en"))
        .replace(
            "{datos}",
            if con_datos {
                "g.datos_informe"
            } else {
                "CASE WHEN ctrl.informe_id IS NULL THEN g.datos_informe END"
            },
        )
}

/// Filtros de la lista ya resueltos a parámetros SQL: el patrón de texto
/// viene escapado (`patron_que_contiene`) y la comparación va con la
/// colación `ci_ai`, la misma normalización de `q` de la feature 5.
#[derive(Debug, Clone)]
pub struct FiltrosSql<'a> {
    pub clientes: &'a [i64],
    pub desde: Option<&'a str>,
    pub hasta: Option<&'a str>,
    pub unidad: Option<i64>,
    pub q_patron: Option<String>,
    pub con_incidencias: bool,
}

/// Las copias que puede ver monitoreo (la RLS ya deja fuera retirados y,
/// al monitorista, lo que no es suyo), filtradas en SQL por cliente,
/// periodo que se cruza, unidad, texto y «solo con incidencias». Sin
/// `pagina` devuelve todas las candidatas (para que el caso cruce los
/// históricos con su detalle, uno a uno); con `pagina`, la página pedida
/// y el total de candidatas. El detalle solo viaja en las heredadas.
pub async fn listar_monitoreo(
    tx: &mut TransaccionDeUsuario,
    filtros: &FiltrosSql<'_>,
    pagina: Option<(i64, i64)>,
) -> Result<Vec<FilaMonitoreo>, sqlx::Error> {
    let limite_sql = if pagina.is_some() {
        " LIMIT $7 OFFSET $8"
    } else {
        ""
    };
    let mut consulta = sqlx::query_as(AssertSqlSafe(format!(
        "SELECT {} \
           FROM informes_guardados g \
           LEFT JOIN informes_control ctrl ON ctrl.informe_id = g.id \
           LEFT JOIN clientes c ON c.id = g.cliente_id \
          WHERE ($1::bigint[] IS NULL OR COALESCE(g.cliente_id, ctrl.cliente_id) = ANY($1)) \
            AND ($2::date IS NULL OR COALESCE(ctrl.hasta, g.fecha_despacho) >= $2::date) \
            AND ($3::date IS NULL OR COALESCE(ctrl.desde, g.fecha_despacho) <= $3::date) \
            AND (NOT $4 OR g.total_incidencias > 0) \
            AND ($5::bigint IS NULL OR ctrl.unidad_id = $5) \
            AND ($6::text IS NULL OR ctrl.informe_id IS NULL \
                 OR g.titulo COLLATE ci_ai LIKE $6 ESCAPE '\\' \
                 OR ctrl.autor_nombre COLLATE ci_ai LIKE $6 ESCAPE '\\' \
                 OR to_char(COALESCE(ctrl.desde, g.fecha_despacho), 'YYYY-MM-DD') COLLATE ci_ai LIKE $6 ESCAPE '\\' \
                 OR to_char(COALESCE(ctrl.hasta, g.fecha_despacho), 'YYYY-MM-DD') COLLATE ci_ai LIKE $6 ESCAPE '\\' \
                 OR to_char(g.fecha_creacion, 'YYYY-MM-DD') COLLATE ci_ai LIKE $6 ESCAPE '\\' \
                 OR EXISTS (SELECT 1 FROM unnest(ctrl.economicos) e \
                             WHERE e COLLATE ci_ai LIKE $6 ESCAPE '\\')) \
          ORDER BY g.fecha_creacion DESC, g.id DESC{limite_sql}",
        columnas_monitoreo(false)
    )));
    consulta = consulta
        .bind(if filtros.clientes.is_empty() {
            None::<Vec<i64>>
        } else {
            Some(filtros.clientes.to_vec())
        })
        .bind(filtros.desde)
        .bind(filtros.hasta)
        .bind(filtros.con_incidencias)
        .bind(filtros.unidad)
        .bind(filtros.q_patron.as_deref());
    if let Some((limite, desplazamiento)) = pagina {
        consulta = consulta.bind(limite).bind(desplazamiento);
    }
    consulta.fetch_all(tx.conexion()).await
}

pub async fn obtener_monitoreo(
    tx: &mut TransaccionDeUsuario,
    id: i64,
) -> Result<Option<FilaMonitoreo>, sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT {} \
           FROM informes_guardados g \
           LEFT JOIN informes_control ctrl ON ctrl.informe_id = g.id \
           LEFT JOIN clientes c ON c.id = g.cliente_id \
          WHERE g.id = $1",
        columnas_monitoreo(true)
    )))
    .bind(id)
    .fetch_optional(tx.conexion())
    .await
}

/// El detalle interno de unas copias, solo para comprobar la disponibilidad
/// de las que salen en la página (nunca para listar).
pub async fn detalles_monitoreo(
    tx: &mut TransaccionDeUsuario,
    ids: &[i64],
) -> Result<Vec<(i64, Option<String>)>, sqlx::Error> {
    sqlx::query_as("SELECT id, datos_informe FROM informes_guardados WHERE id = ANY($1)")
        .bind(ids)
        .fetch_all(tx.conexion())
        .await
}

/// Una copia tal como la ve un rol de cliente: solo la proyección.
#[derive(Debug, sqlx::FromRow)]
pub struct FilaProyeccion {
    pub id: i64,
    pub cliente_id: i64,
    pub cliente: String,
    pub desde: String,
    pub hasta: String,
    pub creado_en: String,
    pub version: String,
    pub total_tramos: i64,
    pub a_tiempo: i64,
    pub con_retraso: i64,
    pub en_ruta: i64,
    pub programados: i64,
    pub cancelados: i64,
    pub total_incidencias: i64,
    /// Conteo de copias que cumplen los filtros, antes de paginar.
    pub total: i64,
    pub detalle: String,
}

impl FilaProyeccion {
    pub fn totales(&self) -> Totales {
        Totales {
            total_tramos: self.total_tramos,
            a_tiempo: self.a_tiempo,
            con_retraso: self.con_retraso,
            en_ruta: self.en_ruta,
            programados: self.programados,
            cancelados: self.cancelados,
            total_incidencias: self.total_incidencias,
        }
    }
}

const COLUMNAS_PROYECCION: &str = "p.informe_id AS id, p.cliente_id, c.nombre AS cliente, \
    to_char(p.desde, 'YYYY-MM-DD') AS desde, to_char(p.hasta, 'YYYY-MM-DD') AS hasta, \
    {creado} AS creado_en, p.version, p.total_tramos::bigint, p.a_tiempo::bigint, \
    p.con_retraso::bigint, p.en_ruta::bigint, p.programados::bigint, \
    p.cancelados::bigint, p.total_incidencias::bigint, \
    COUNT(*) OVER () AS total, {detalle} AS detalle";

/// El detalle solo viaja al pedir una copia o las de la página ya elegida;
/// la lista filtra y pagina sin leerlo.
fn columnas_proyeccion(con_detalle: bool) -> String {
    COLUMNAS_PROYECCION
        .replace("{creado}", &instante("p.creado_en"))
        .replace(
            "{detalle}",
            if con_detalle {
                "p.detalle::text"
            } else {
                "''::text"
            },
        )
}

/// La página pedida de la proyección del cliente, ya filtrada en SQL
/// (cliente, periodo que se cruza, unidad, texto y solo incidencias) y
/// sin leer el detalle de ninguna copia.
pub async fn listar_proyeccion(
    tx: &mut TransaccionDeUsuario,
    filtros: &FiltrosSql<'_>,
    limite: i64,
    desplazamiento: i64,
) -> Result<Vec<FilaProyeccion>, sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT {} \
           FROM informes_proyeccion p \
           JOIN clientes c ON c.id = p.cliente_id \
          WHERE ($1::bigint[] IS NULL OR p.cliente_id = ANY($1)) \
            AND ($2::date IS NULL OR p.hasta >= $2::date) \
            AND ($3::date IS NULL OR p.desde <= $3::date) \
            AND (NOT $4 OR p.total_incidencias > 0) \
            AND ($5::bigint IS NULL OR p.unidad_id = $5) \
            AND ($6::text IS NULL \
                 OR 'Informe ejecutivo' COLLATE ci_ai LIKE $6 ESCAPE '\\' \
                 OR to_char(p.desde, 'YYYY-MM-DD') COLLATE ci_ai LIKE $6 ESCAPE '\\' \
                 OR to_char(p.hasta, 'YYYY-MM-DD') COLLATE ci_ai LIKE $6 ESCAPE '\\' \
                 OR to_char(p.creado_en, 'YYYY-MM-DD') COLLATE ci_ai LIKE $6 ESCAPE '\\' \
                 OR EXISTS (SELECT 1 FROM unnest(p.economicos) e \
                             WHERE e COLLATE ci_ai LIKE $6 ESCAPE '\\')) \
          ORDER BY p.creado_en DESC, p.informe_id DESC \
          LIMIT $7 OFFSET $8",
        columnas_proyeccion(false)
    )))
    .bind(if filtros.clientes.is_empty() {
        None::<Vec<i64>>
    } else {
        Some(filtros.clientes.to_vec())
    })
    .bind(filtros.desde)
    .bind(filtros.hasta)
    .bind(filtros.con_incidencias)
    .bind(filtros.unidad)
    .bind(filtros.q_patron.as_deref())
    .bind(limite)
    .bind(desplazamiento)
    .fetch_all(tx.conexion())
    .await
}

pub async fn obtener_proyeccion(
    tx: &mut TransaccionDeUsuario,
    id: i64,
) -> Result<Option<FilaProyeccion>, sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT {} \
           FROM informes_proyeccion p \
           JOIN clientes c ON c.id = p.cliente_id \
          WHERE p.informe_id = $1",
        columnas_proyeccion(true)
    )))
    .bind(id)
    .fetch_optional(tx.conexion())
    .await
}

/// El detalle de la proyección solo para las copias de la página ya elegida.
pub async fn detalles_proyeccion(
    tx: &mut TransaccionDeUsuario,
    ids: &[i64],
) -> Result<Vec<(i64, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT informe_id, detalle::text FROM informes_proyeccion WHERE informe_id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(tx.conexion())
    .await
}

/// El registro auxiliar de una copia, si existe. Bajo la RLS de
/// `informes_control` (admin todo; monitorista, solo lo suyo nativo).
#[derive(Debug, sqlx::FromRow)]
pub struct FilaControl {
    pub cliente_id: Option<i64>,
    pub desde: Option<String>,
    pub hasta: Option<String>,
    pub filtros: Option<Value>,
    pub version: String,
    pub autor_id: Option<i64>,
    pub nativo: bool,
    pub creado_en: String,
    pub calculado_en: Option<String>,
    pub retirado_en: Option<String>,
}

pub async fn control_de(
    tx: &mut TransaccionDeUsuario,
    informe: i64,
) -> Result<Option<FilaControl>, sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT cliente_id, to_char(desde, 'YYYY-MM-DD') AS desde, \
                to_char(hasta, 'YYYY-MM-DD') AS hasta, filtros, version, autor_id, \
                nativo, {} AS creado_en, {} AS calculado_en, \
                {} AS retirado_en \
           FROM informes_control WHERE informe_id = $1",
        instante("creado_en"),
        instante("calculado_en"),
        instante("retirado_en")
    )))
    .bind(informe)
    .fetch_optional(tx.conexion())
    .await
}

/// La versión vigente de una copia visible para monitoreo (la del control
/// si es nativa; la heredada calculada si no tiene fila).
pub async fn version_vigente(
    tx: &mut TransaccionDeUsuario,
    informe: i64,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COALESCE(ctrl.version, tracker_informe_version_heredada(g)) \
           FROM informes_guardados g \
           LEFT JOIN informes_control ctrl ON ctrl.informe_id = g.id \
          WHERE g.id = $1",
    )
    .bind(informe)
    .fetch_optional(tx.conexion())
    .await
}

/// La copia vigente de este autor con esta identidad, si ya existe: es la
/// referencia que lleva el 409 de duplicada (cruce 10). Solo la del propio
/// autor sale de aquí.
pub async fn copia_vigente(
    tx: &mut TransaccionDeUsuario,
    autor: i64,
    cliente: i64,
    desde: &str,
    hasta: &str,
    filtros: &Value,
) -> Result<Option<(i64, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT informe_id, version FROM informes_control \
          WHERE nativo AND retirado_en IS NULL AND autor_id = $1 AND cliente_id = $2 \
            AND desde = $3::date AND hasta = $4::date AND filtros = $5::jsonb",
    )
    .bind(autor)
    .bind(cliente)
    .bind(desde)
    .bind(hasta)
    .bind(filtros.to_string())
    .fetch_optional(tx.conexion())
    .await
}

pub async fn cliente_activo(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT FROM clientes WHERE id = $1 AND activo)")
        .bind(cliente)
        .fetch_one(tx.conexion())
        .await
}

pub async fn nombre_unidad(
    tx: &mut TransaccionDeUsuario,
    unidad: i64,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT economico FROM unidades WHERE id = $1")
        .bind(unidad)
        .fetch_optional(tx.conexion())
        .await
}

/// Todas las filas heredadas pertenecen al cliente del informe: cada
/// viaje existe con ese cliente y cada tramo numerado cuelga de ese viaje.
pub async fn pertenencia_ok(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    filas: &[FilaHeredada],
) -> Result<bool, sqlx::Error> {
    let viajes: Vec<i64> = filas.iter().map(|f| f.viaje_id).collect();
    let numeros: Vec<Option<i64>> = filas.iter().map(|f| f.tramo_numero).collect();
    sqlx::query_scalar(
        "SELECT NOT EXISTS ( \
            SELECT 1 FROM unnest($1::bigint[], $2::bigint[]) AS x(viaje_id, tramo_numero) \
             WHERE NOT EXISTS ( \
                SELECT 1 FROM viajes v \
                  JOIN viaje_tramos t ON t.viaje_id = v.id AND t.tramo_numero = x.tramo_numero \
                 WHERE v.id = x.viaje_id AND v.cliente_id = $3))",
    )
    .bind(viajes)
    .bind(numeros)
    .bind(cliente)
    .fetch_one(tx.conexion())
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn guardar(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    titulo: &str,
    desde: &str,
    hasta: &str,
    filtros: &Value,
    version: &str,
    calculado_unix: i64,
    totales: &Totales,
    interno: &str,
    visible: &Value,
    unidad: Option<i64>,
) -> Result<(i64, String), sqlx::Error> {
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT id, {} AS creado_en FROM tracker_informe_guardar( \
            $1, $2, $3::date, $4::date, $5::jsonb, $6, to_timestamp($7::float8), \
            $8::jsonb, $9, $10::jsonb, $11)",
        instante("creado_en")
    )))
    .bind(cliente)
    .bind(titulo)
    .bind(desde)
    .bind(hasta)
    .bind(filtros.to_string())
    .bind(version)
    .bind(calculado_unix)
    .bind(totales.json().to_string())
    .bind(interno)
    .bind(visible.to_string())
    .bind(unidad)
    .fetch_one(tx.conexion())
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn reemplazar(
    tx: &mut TransaccionDeUsuario,
    informe: i64,
    version_esperada: &str,
    titulo: &str,
    version_nueva: &str,
    calculado_unix: i64,
    totales: &Totales,
    interno: &str,
    visible: &Value,
    unidad: Option<i64>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT tracker_informe_reemplazar($1, $2, $3, $4, to_timestamp($5::float8), \
            $6::jsonb, $7, $8::jsonb, $9)",
    )
    .bind(informe)
    .bind(version_esperada)
    .bind(titulo)
    .bind(version_nueva)
    .bind(calculado_unix)
    .bind(totales.json().to_string())
    .bind(interno)
    .bind(visible.to_string())
    .bind(unidad)
    .fetch_one(tx.conexion())
    .await
}

pub async fn retirar(
    tx: &mut TransaccionDeUsuario,
    informe: i64,
    version: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_informe_retirar($1, $2)")
        .bind(informe)
        .bind(version)
        .fetch_one(tx.conexion())
        .await
}

/// El rol efectivo del usuario de la transacción, o `None` si ya no tiene.
pub async fn rol_actual(
    tx: &mut TransaccionDeUsuario,
) -> Result<Option<crate::domain::roles::Rol>, sqlx::Error> {
    let rol: Option<String> = sqlx::query_scalar("SELECT tracker_rol_actual()::text")
        .fetch_one(tx.conexion())
        .await?;
    Ok(rol.and_then(|rol| rol.parse().ok()))
}

pub async fn nombre_cliente_activo(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT nombre FROM clientes WHERE id = $1 AND activo")
        .bind(cliente)
        .fetch_optional(tx.conexion())
        .await
}

/// La copia vigente conserva esta identidad (mismo cliente, periodo y
/// filtros canónicos) además de ser del autor.
pub async fn identidad_ok(
    tx: &mut TransaccionDeUsuario,
    informe: i64,
    cliente: i64,
    desde: &str,
    hasta: &str,
    filtros: &Value,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM informes_control \
          WHERE informe_id = $1 AND nativo AND retirado_en IS NULL \
            AND autor_id = (SELECT tracker_usuario_actual()) \
            AND cliente_id = $2 AND desde = $3::date AND hasta = $4::date \
            AND filtros = $5::jsonb)",
    )
    .bind(informe)
    .bind(cliente)
    .bind(desde)
    .bind(hasta)
    .bind(filtros.to_string())
    .fetch_one(tx.conexion())
    .await
}

/// El evento de retiro de un heredado sin cliente: `registrar_en_catalogo`
/// exige un cliente del JOIN, y la política `evento_informe` de la 0017 sí
/// admite cliente nulo. Mismo contenido que el del catálogo.
pub async fn registrar_retiro_sin_cliente(
    tx: &mut TransaccionDeUsuario,
    operacion: &str,
    informe: i64,
    antes: &Value,
    despues: &Value,
) -> Result<(), sqlx::Error> {
    let filas = sqlx::query(
        "INSERT INTO bitacora_eventos \
            (operacion_id, actor_id, actor_nombre, accion, entidad, entidad_id, cliente_id, \
             antes, despues) \
         SELECT $1::text::uuid, u.id, u.nombre, 'informe_retirado', 'informe', $2, NULL, \
                $3::text::jsonb, $4::text::jsonb \
           FROM usuarios u WHERE u.id = (SELECT tracker_usuario_actual())",
    )
    .bind(operacion)
    .bind(informe)
    .bind(antes.to_string())
    .bind(despues.to_string())
    .execute(tx.conexion())
    .await?
    .rows_affected();
    if filas == 1 {
        Ok(())
    } else {
        Err(sqlx::Error::RowNotFound)
    }
}

pub async fn retirado_en(
    tx: &mut TransaccionDeUsuario,
    informe: i64,
) -> Result<Option<String>, sqlx::Error> {
    let texto = instante("retirado_en");
    sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT {texto} FROM informes_control WHERE informe_id = $1 AND retirado_en IS NOT NULL"
    )))
    .bind(informe)
    .fetch_optional(tx.conexion())
    .await
}

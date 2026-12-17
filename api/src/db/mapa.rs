//! INFRASTRUCTURE: lecturas del mapa en vivo (specs/mapa-en-vivo, R4 y R5).
//!
//! La visibilidad y el retraso de un viaje son los de `db/viajes.rs`, y
//! «ahora» es el reloj de la API. La última posición se busca unidad por
//! unidad con su índice: un `DISTINCT ON` leería el historial entero.

use sqlx::{FromRow, Postgres, QueryBuilder};

use crate::db::formato::instante;
use crate::db::sesion::TransaccionDeUsuario;
use crate::db::viajes::{
    DESDE_VIAJES, con_reloj, de_los_clientes_en, filtrar, tramo_visible, viaje_con_retraso,
};
use crate::domain::mapa::{Lugar, LugaresDelTramo, Medidas, Posicion};
use crate::domain::viajes::{FiltroDeCliente, FiltrosDeViajes};

/// Puntos del recorrido de un viaje, como mucho.
const MAXIMO_DE_LA_TRAZA: i64 = 500;

/// Posición, inicio del viaje y distancias. Las mismas columnas que devuelve
/// `tracker_enlace_mapa` para el enlace público.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct FilaMedidas {
    pub gps_lng: Option<f64>,
    pub gps_lat: Option<f64>,
    pub gps_ts: Option<String>,
    pub gps_segundos: Option<f64>,
    pub gps_velocidad: Option<f64>,
    pub gps_rumbo: Option<f64>,
    pub inicio_segundos: Option<f64>,
    pub metros_restantes: Option<f64>,
    pub metros_totales: Option<f64>,
}

impl FilaMedidas {
    fn posicion(&mut self) -> Option<Posicion> {
        Some(Posicion {
            lat: self.gps_lat?,
            lng: self.gps_lng?,
            velocidad: self.gps_velocidad?,
            rumbo: self.gps_rumbo?,
            segundos: self.gps_segundos?,
            ts: self.gps_ts.take()?,
        })
    }
}

impl From<FilaMedidas> for Medidas {
    fn from(mut fila: FilaMedidas) -> Self {
        Self {
            posicion: fila.posicion(),
            inicio_segundos: fila.inicio_segundos,
            metros_restantes: fila.metros_restantes,
            metros_totales: fila.metros_totales,
        }
    }
}

/// Los lugares del tramo en curso, también como los devuelve
/// `tracker_enlace_mapa`.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct FilaLugares {
    pub origen: Option<String>,
    pub origen_lng: Option<f64>,
    pub origen_lat: Option<f64>,
    pub carga: Option<String>,
    pub carga_lng: Option<f64>,
    pub carga_lat: Option<f64>,
    pub destino: Option<String>,
    pub destino_lng: Option<f64>,
    pub destino_lat: Option<f64>,
}

impl From<FilaLugares> for LugaresDelTramo {
    fn from(fila: FilaLugares) -> Self {
        let lugar = |texto, lng, lat| Lugar { texto, lng, lat };
        Self {
            origen: lugar(fila.origen, fila.origen_lng, fila.origen_lat),
            carga: lugar(fila.carga, fila.carga_lng, fila.carga_lat),
            destino: lugar(fila.destino, fila.destino_lng, fila.destino_lat),
        }
    }
}

/// Una unidad activa, con el viaje que tiene en curso y su última posición.
#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct FilaUnidad {
    pub id: i64,
    pub economico: String,
    pub cliente_id: i64,
    pub cliente: String,
    pub operador: Option<String>,
    pub viaje_id: Option<i64>,
    pub folio: Option<String>,
    pub con_retraso: bool,
    #[sqlx(flatten)]
    pub medidas: FilaMedidas,
}

#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct FilaMapa {
    pub id: i64,
    pub folio: String,
    pub economico: String,
    pub estado: String,
    pub con_retraso: bool,
    #[sqlx(flatten)]
    pub lugares: FilaLugares,
    #[sqlx(flatten)]
    pub medidas: FilaMedidas,
}

// ── Fragmentos ──────────────────────────────────────────────────────────

/// Las columnas de [`FilaMedidas`]: posición `p`, ventana del viaje `w` y
/// lugares del tramo `l`.
fn medidas() -> String {
    format!(
        "ST_X(p.punto::geometry) AS gps_lng, ST_Y(p.punto::geometry) AS gps_lat, \
         {} AS gps_ts, extract(epoch FROM p.ts)::float8 AS gps_segundos, \
         p.velocidad AS gps_velocidad, p.rumbo AS gps_rumbo, \
         extract(epoch FROM w.inicio)::float8 AS inicio_segundos, \
         ST_Distance(p.punto, l.destino) AS metros_restantes, \
         ST_Distance(l.origen, l.destino) AS metros_totales",
        instante("p.ts")
    )
}

/// El reporte más nuevo de la unidad `u` desde que es de su cliente actual,
/// hasta 5 minutos después de `r.ahora`.
const ULTIMA_POSICION: &str = "(SELECT g.punto, g.ts, g.velocidad, g.rumbo \
       FROM posiciones_gps g \
      WHERE g.unidad_id = u.id AND g.cliente_id = u.cliente_id \
        AND g.ts <= r.ahora + interval '5 minutes' \
      ORDER BY g.ts DESC LIMIT 1) p";

// ── Consultas ───────────────────────────────────────────────────────────

/// Las unidades activas de `clientes`, por económico. Si una tiene dos viajes
/// en curso, cuenta el que empezó después.
pub async fn unidades(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    clientes: &FiltroDeCliente,
) -> Result<Vec<FilaUnidad>, sqlx::Error> {
    let mut sql = con_reloj(ahora);
    sql.push(format!(
        ", en_curso AS MATERIALIZED ( \
           SELECT DISTINCT ON (v.unidad_id, v.cliente_id) \
                  v.id, v.unidad_id, v.cliente_id, v.folio, {} AS con_retraso, \
                  tracker_tramo_en_curso(v.id) AS tramo_id \
             FROM viajes v CROSS JOIN reloj r \
            WHERE v.eliminado_at IS NULL AND v.estado = 'en_curso' \
              AND EXISTS (SELECT 1 FROM viaje_tramos tv WHERE {})",
        viaje_con_retraso(false),
        tramo_visible("tv", false)
    ));
    de_los_clientes_en(&mut sql, "v", clientes);
    sql.push(format!(
        " ORDER BY v.unidad_id, v.cliente_id, v.fecha_inicio DESC, v.id DESC), \
         lugares AS MATERIALIZED ( \
           SELECT * FROM tracker_lugares_de_tramos(ARRAY(SELECT tramo_id FROM en_curso))) \
         SELECT u.id, u.economico, u.cliente_id, c.nombre AS cliente, \
                coalesce(nullif(btrim(u.operador::text), ''), o.nombre::text) AS operador, \
                v.id AS viaje_id, v.folio, coalesce(v.con_retraso, false) AS con_retraso, {} \
           FROM unidades u CROSS JOIN reloj r \
           JOIN clientes c ON c.id = u.cliente_id AND c.activo \
           LEFT JOIN operadores o ON o.id = u.operador_id AND o.cliente_id = u.cliente_id \
           LEFT JOIN en_curso v ON v.unidad_id = u.id AND v.cliente_id = u.cliente_id \
           LEFT JOIN lugares l ON l.tramo_id = v.tramo_id \
           LEFT JOIN LATERAL tracker_ventana_del_viaje(v.id) w ON true \
           LEFT JOIN LATERAL {ULTIMA_POSICION} ON true \
          WHERE u.activo",
        medidas()
    ));
    de_los_clientes_en(&mut sql, "u", clientes);
    sql.push(" ORDER BY u.economico, u.id");
    sql.build_query_as::<FilaUnidad>()
        .fetch_all(tx.conexion())
        .await
}

/// El viaje con los lugares de su tramo en curso, si es visible como en su
/// detalle. La posición sale solo mientras está en curso.
pub async fn viaje(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    id: i64,
    clientes: &FiltroDeCliente,
) -> Result<Option<FilaMapa>, sqlx::Error> {
    let mut sql = con_reloj(ahora);
    sql.push(format!(
        "SELECT v.id, v.folio, u.economico, v.estado::text AS estado, {} AS con_retraso, \
                t.origen, ST_X(l.origen::geometry) AS origen_lng, \
                ST_Y(l.origen::geometry) AS origen_lat, \
                t.lugar_carga AS carga, ST_X(l.carga::geometry) AS carga_lng, \
                ST_Y(l.carga::geometry) AS carga_lat, \
                t.destino, ST_X(l.destino::geometry) AS destino_lng, \
                ST_Y(l.destino::geometry) AS destino_lat, {}",
        viaje_con_retraso(true),
        medidas()
    ));
    sql.push(DESDE_VIAJES);
    sql.push(format!(
        "LEFT JOIN viaje_tramos t ON t.id = tracker_tramo_en_curso(v.id) \
         LEFT JOIN LATERAL tracker_lugares_de_tramos(ARRAY[t.id]) l ON true \
         LEFT JOIN LATERAL tracker_ventana_del_viaje(v.id) w ON true \
         LEFT JOIN LATERAL {ULTIMA_POSICION} ON v.estado = 'en_curso'"
    ));
    este_viaje(&mut sql, id, clientes);
    sql.build_query_as::<FilaMapa>()
        .fetch_optional(tx.conexion())
        .await
}

/// `WHERE` de un solo viaje, visible con las reglas de su detalle.
fn este_viaje(sql: &mut QueryBuilder<Postgres>, id: i64, clientes: &FiltroDeCliente) {
    let filtros = FiltrosDeViajes {
        incluir_cancelados: true,
        ..FiltrosDeViajes::default()
    };
    filtrar(sql, &filtros, clientes, false);
    sql.push(" AND v.id = ");
    sql.push_bind(id);
}

/// `(lng, lat)` del recorrido real del viaje, en orden. Si no caben en
/// [`MAXIMO_DE_LA_TRAZA`], parte el viaje en cortes iguales y toma el primer
/// punto de cada uno y el último: así no lee todo el recorrido de un viaje largo.
pub async fn traza(
    tx: &mut TransaccionDeUsuario,
    ahora: f64,
    id: i64,
    clientes: &FiltroDeCliente,
) -> Result<Vec<(f64, f64)>, sqlx::Error> {
    // Con RLS, una comparación que llama a funciones no entra al índice: los
    // cortes se calculan antes y las posiciones se comparan con columnas.
    let entre = |desde: &str, hasta: &str| {
        format!(
            "SELECT g.ts, g.punto FROM posiciones_gps g \
              WHERE g.unidad_id = a.unidad_id AND g.cliente_id = a.cliente_id \
                AND g.ts >= {desde} AND g.ts {hasta}"
        )
    };
    let todo = entre("a.inicio", "<= a.fin");
    let de_un_corte = entre("a.desde", "< a.hasta");
    let cortes = MAXIMO_DE_LA_TRAZA - 1;
    let mut sql = con_reloj(ahora);
    sql.push(
        ", ventana AS MATERIALIZED ( \
           SELECT v.unidad_id, v.cliente_id, w.inicio, \
                  LEAST(w.fin, r.ahora + interval '5 minutes') AS fin",
    );
    sql.push(DESDE_VIAJES);
    sql.push("CROSS JOIN LATERAL tracker_ventana_del_viaje(v.id) w");
    este_viaje(&mut sql, id, clientes);
    sql.push(format!(
        "), primeras AS MATERIALIZED ( \
           SELECT p.* FROM ventana a \
            CROSS JOIN LATERAL ({todo} ORDER BY g.ts LIMIT {MAXIMO_DE_LA_TRAZA} + 1) p), \
         caben AS MATERIALIZED (SELECT count(*) <= {MAXIMO_DE_LA_TRAZA} AS todas FROM primeras), \
         ultima AS MATERIALIZED ( \
           SELECT p.* FROM ventana a \
            CROSS JOIN LATERAL ({todo} ORDER BY g.ts DESC LIMIT 1) p \
            WHERE NOT (SELECT todas FROM caben)), \
         cortes AS MATERIALIZED ( \
           SELECT a.unidad_id, a.cliente_id, \
                  a.inicio + (u.ts - a.inicio) * n / {cortes} AS desde, \
                  a.inicio + (u.ts - a.inicio) * (n + 1) / {cortes} AS hasta \
             FROM ventana a CROSS JOIN ultima u CROSS JOIN generate_series(0, {cortes} - 1) n) \
         SELECT ST_X(t.punto::geometry), ST_Y(t.punto::geometry) FROM ( \
             SELECT ts, punto FROM primeras WHERE (SELECT todas FROM caben) \
             UNION ALL SELECT p.ts, p.punto FROM cortes a \
                        CROSS JOIN LATERAL ({de_un_corte} ORDER BY g.ts LIMIT 1) p \
             UNION ALL SELECT ts, punto FROM ultima) t \
          ORDER BY t.ts"
    ));
    sql.build_query_as::<(f64, f64)>()
        .fetch_all(tx.conexion())
        .await
}

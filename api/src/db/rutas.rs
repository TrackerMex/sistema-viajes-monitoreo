//! INFRASTRUCTURE: rutas frecuentes de un cliente (specs/migracion-portal-cliente,
//! R29 y R30), como `handle_buscar_rutas_historial` del PHP: el catálogo
//! (`tramos_catalogo`) y las rutas de los tramos que todavía no están en él.
//!
//! Toda consulta lleva el filtro explícito de cliente, además de RLS (R47).

use serde_json::Value;
use sqlx::{FromRow, Postgres, QueryBuilder};

use crate::db::formato::{instante, patron_que_contiene, solo_de};
use crate::db::sesion::TransaccionDeUsuario;
use crate::db::viajes::firma;
use crate::domain::viajes::FiltroDeCliente;

#[derive(Debug, Clone, PartialEq, FromRow)]
pub struct FilaRuta {
    /// Nulo si la ruta sale de los tramos.
    pub id: Option<i64>,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
    pub instrucciones: Option<String>,
    pub etiqueta: String,
    pub veces_usada: i64,
    pub ultima_vez_usada: Option<String>,
    pub es_favorito: bool,
}

/// Lo que cambió al ocultar una ruta, para su evento.
pub struct CambioDeRuta {
    pub id: i64,
    pub accion: String,
    pub antes: Option<Value>,
    pub despues: Option<Value>,
}

/// En qué campo coincide `q` (R29): 0 la ruta o la etiqueta, 1 el origen, 2
/// el lugar de carga, 3 el destino, 4 ninguno; 9 para todas sin `q`.
fn prioridad(sql: &mut QueryBuilder<Postgres>, patron: Option<&str>, campos: &[(&str, u8)]) {
    let Some(patron) = patron else {
        sql.push("9");
        return;
    };
    sql.push("CASE");
    for (campo, lugar) in campos {
        sql.push(format!(" WHEN {campo} COLLATE ci_ai LIKE "));
        sql.push_bind(patron.to_owned());
        sql.push(format!(r" ESCAPE '\' THEN {lugar}"));
    }
    sql.push(" ELSE 4 END");
}

/// Como mucho `limite` rutas de `cliente`, una por firma. Una ruta sin firma
/// (sin origen, lugar de carga ni destino) no llena ningún tramo: no sale.
///
/// La firma se compara con `ci_ai`, igual que su columna única: el catálogo
/// no guarda dos rutas que solo se distinguen por un acento.
pub async fn frecuentes(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    clientes: &FiltroDeCliente,
    q: Option<&str>,
    limite: i64,
) -> Result<Vec<FilaRuta>, sqlx::Error> {
    let patron = q.map(patron_que_contiene);
    let patron = patron.as_deref();
    let limpio = |columna: &str| format!("NULLIF(btrim({columna}), '') AS {}", &columna[2..]);

    let mut sql = QueryBuilder::<Postgres>::new(format!(
        "WITH catalogo AS ( \
           SELECT c.id, c.activo, c.es_favorito, {}, {}, {}, {}, {}, c.veces_usada, \
                  COALESCE(c.ultima_vez_usada, c.updated_at, c.created_at) AS usada, \
                  {} COLLATE ci_ai AS firma, ",
        limpio("c.ruta"),
        limpio("c.origen"),
        limpio("c.lugar_carga"),
        limpio("c.destino"),
        limpio("c.instrucciones"),
        firma("c"),
    ));
    prioridad(
        &mut sql,
        patron,
        &[
            ("c.ruta", 0),
            ("c.etiqueta", 0),
            ("c.origen", 1),
            ("c.lugar_carga", 2),
            ("c.destino", 3),
        ],
    );
    sql.push(" AS prioridad FROM tramos_catalogo c WHERE c.cliente_id = ");
    sql.push_bind(cliente);
    solo_de(&mut sql, "c.cliente_id", clientes);
    sql.push(format!(
        "), tramos AS ( \
           SELECT t.id, {}, {}, {}, {}, {}, \
                  COALESCE(t.updated_at, t.created_at, v.updated_at, v.created_at) AS usada, \
                  {} COLLATE ci_ai AS firma, ",
        limpio("t.ruta"),
        limpio("t.origen"),
        limpio("t.lugar_carga"),
        limpio("t.destino"),
        limpio("t.instrucciones"),
        firma("t"),
    ));
    prioridad(
        &mut sql,
        patron,
        &[
            ("t.ruta", 0),
            ("t.origen", 1),
            ("t.lugar_carga", 2),
            ("t.destino", 3),
        ],
    );
    sql.push(
        " AS prioridad FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id \
          WHERE t.eliminado_at IS NULL AND v.eliminado_at IS NULL AND t.estado <> 'cancelado' \
            AND v.cliente_id = ",
    );
    sql.push_bind(cliente);
    solo_de(&mut sql, "v.cliente_id", clientes);
    // Del historial, el texto del tramo más reciente entre los que mejor
    // coinciden: los cuatro campos salen siempre del mismo tramo.
    sql.push(format!(
        "), historial AS ( \
           SELECT DISTINCT ON (t.firma) t.*, \
                  count(*) OVER (PARTITION BY t.firma) AS veces, \
                  max(t.usada) OVER (PARTITION BY t.firma) AS ultima \
           FROM tramos t \
           WHERE t.firma IS NOT NULL \
             AND NOT EXISTS (SELECT FROM catalogo c WHERE c.firma = t.firma) \
           ORDER BY t.firma, t.prioridad, t.usada DESC, t.id DESC \
         ), del_catalogo AS ( \
           SELECT DISTINCT ON (c.firma) c.* FROM catalogo c \
           WHERE c.activo AND c.firma IS NOT NULL \
           ORDER BY c.firma, c.prioridad, c.es_favorito DESC, c.veces_usada DESC, c.id \
         ), rutas AS ( \
           SELECT c.id, c.ruta, c.origen, c.lugar_carga, c.destino, c.instrucciones, \
                  c.veces_usada, c.usada, c.es_favorito, c.prioridad, c.firma, \
                  CASE WHEN c.es_favorito THEN 0 ELSE 1 END AS fuente \
             FROM del_catalogo c \
           UNION ALL \
           SELECT NULL, h.ruta, h.origen, h.lugar_carga, h.destino, h.instrucciones, \
                  h.veces, h.ultima, false, h.prioridad, h.firma, 2 \
             FROM historial h \
         ) \
         SELECT r.id, r.ruta, r.origen, r.lugar_carga, r.destino, r.instrucciones, \
                concat_ws(' · ', r.ruta, COALESCE(r.origen, 'Origen') || ' -> ' \
                                         || COALESCE(r.destino, 'Destino')) AS etiqueta, \
                r.veces_usada, {} AS ultima_vez_usada, r.es_favorito \
         FROM rutas r WHERE r.prioridad <> 4 \
         ORDER BY r.prioridad, r.fuente, r.veces_usada DESC, r.usada DESC, r.firma LIMIT ",
        instante("r.usada"),
    ));
    sql.push_bind(limite);
    sql.build_query_as().fetch_all(tx.conexion()).await
}

/// Deja oculta la ruta con esa firma, o la crea oculta (R30). `None` si ya lo
/// estaba. `tracker_app` no escribe `tramos_catalogo`: la función comprueba
/// otra vez el rol y el cliente de la sesión.
pub async fn ocultar(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    origen: Option<&str>,
    lugar_carga: Option<&str>,
    destino: Option<&str>,
) -> Result<Option<CambioDeRuta>, sqlx::Error> {
    let fila: Option<(i64, String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT id, accion, antes::text, despues::text FROM tracker_prog_ocultar_ruta($1, $2, $3, $4)",
    )
    .bind(cliente)
    .bind(origen)
    .bind(lugar_carga)
    .bind(destino)
    .fetch_optional(tx.conexion())
    .await?;
    let leer = |texto: Option<String>| -> Result<Option<Value>, sqlx::Error> {
        texto
            .map(|texto| serde_json::from_str(&texto))
            .transpose()
            .map_err(|error| sqlx::Error::Decode(error.into()))
    };
    fila.map(|(id, accion, antes, despues)| {
        Ok(CambioDeRuta {
            id,
            accion,
            antes: leer(antes)?,
            despues: leer(despues)?,
        })
    })
    .transpose()
}

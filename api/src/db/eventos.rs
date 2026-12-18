//! Eventos de negocio de monitoreo (R6, R8). Un evento por entidad dentro
//! de la misma transacción que la mutación y su recibo de idempotencia.

use serde_json::Value;
use sqlx::error::BoxDynError;
use sqlx::postgres::PgArguments;
use sqlx::{Arguments, PgPool, Postgres, QueryBuilder};

use crate::db::formato::{instante, patron_que_contiene};
use crate::db::sesion::TransaccionDeUsuario;
use crate::db::viajes::FilaEvento;
use crate::domain::{fechas::Fecha, paginacion::Paginacion};

/// El caso de uso construye la proyección de campos modificados, nunca el
/// cuerpo HTTP ni una fila completa. No recibe identidad, folio ni cliente.
pub struct Evento {
    pub accion: String,
    pub entidad: String,
    pub entidad_id: i64,
    pub viaje_id: i64,
    pub tramo_numero: Option<i32>,
    pub antes: Option<Value>,
    pub despues: Option<Value>,
    pub motivo: Option<String>,
}

// Defensa adicional ante una proyección accidental de campos reservados.
// No se silencian cambios: si falla el evento debe revertirse la operación.
fn contiene_datos_reservados(valor: &Value) -> bool {
    match valor {
        Value::Array(elementos) => elementos.iter().any(contiene_datos_reservados),
        Value::Object(campos) => campos.iter().any(|(nombre, valor)| {
            let nombre = nombre.to_lowercase();
            nombre.split('_').any(|parte| {
                matches!(
                    parte,
                    "authorization"
                        | "cookie"
                        | "password"
                        | "clave"
                        | "token"
                        | "url"
                        | "enlace"
                        | "telefono"
                        | "telefonos"
                        | "teléfono"
                        | "teléfonos"
                        | "correo"
                        | "correos"
                )
            }) || contiene_datos_reservados(valor)
        }),
        _ => false,
    }
}

/// El `INSERT` de un evento de un viaje, con los datos del propio viaje.
macro_rules! insertar_evento {
    () => {
        "INSERT INTO bitacora_eventos
            (operacion_id, actor_id, actor_nombre, accion, entidad, entidad_id,
             cliente_id, viaje_id, folio, tramo_numero, antes, despues, motivo)
         SELECT $1::text::uuid, u.id, u.nombre, $2, $3, $4,
                v.cliente_id, v.id, v.folio, $6, $7::text::jsonb, $8::text::jsonb, $9
           FROM viajes v
           JOIN usuarios u ON u.id = tracker_usuario_actual()
          WHERE v.id = $5 AND (tracker_es_monitoreo()
                OR v.cliente_id = ANY(tracker_clientes_del_usuario()))"
    };
}

fn argumentos(operacion: &str, evento: &Evento) -> Result<PgArguments, sqlx::Error> {
    if [&evento.antes, &evento.despues]
        .into_iter()
        .flatten()
        .any(contiene_datos_reservados)
    {
        return Err(sqlx::Error::Protocol("Campo reservado en el evento".into()));
    }
    let mut argumentos = PgArguments::default();
    let mut agregar = || -> Result<(), BoxDynError> {
        argumentos.add(operacion)?;
        argumentos.add(&evento.accion)?;
        argumentos.add(&evento.entidad)?;
        argumentos.add(evento.entidad_id)?;
        argumentos.add(evento.viaje_id)?;
        argumentos.add(evento.tramo_numero)?;
        argumentos.add(evento.antes.as_ref().map(Value::to_string))?;
        argumentos.add(evento.despues.as_ref().map(Value::to_string))?;
        argumentos.add(&evento.motivo)
    };
    agregar().map_err(sqlx::Error::Encode)?;
    Ok(argumentos)
}

/// El llamador ya confirmó la fase y bloqueó el viaje. Un error, incluida
/// la ausencia del viaje o del actor, obliga al llamador a descartar la tx.
pub async fn registrar(
    tx: &mut TransaccionDeUsuario,
    operacion: &str,
    evento: &Evento,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar_with(
        concat!(insertar_evento!(), " RETURNING id"),
        argumentos(operacion, evento)?,
    )
    .fetch_one(tx.conexion())
    .await
}

/// Un evento del motor de reglas (motor-reglas, R2/R12): como `Evento` pero
/// con la regla que lo propuso y viaje opcional (una alerta de GEO y la
/// edición de una regla no pertenecen a un viaje).
pub struct EventoConRegla {
    pub accion: String,
    pub entidad: String,
    pub entidad_id: i64,
    pub viaje_id: Option<i64>,
    pub tramo_numero: Option<i32>,
    pub antes: Option<Value>,
    pub despues: Option<Value>,
    pub motivo: Option<String>,
    pub regla: Option<String>,
}

/// Como `registrar`, con `regla_proponente` (dudas.md 2: sin cambiar la
/// firma de `registrar`). Lo llaman los casos del motor en su transacción.
pub async fn registrar_con_regla(
    tx: &mut TransaccionDeUsuario,
    operacion: &str,
    evento: &EventoConRegla,
) -> Result<i64, sqlx::Error> {
    if [&evento.antes, &evento.despues]
        .into_iter()
        .flatten()
        .any(contiene_datos_reservados)
    {
        return Err(sqlx::Error::Protocol("Campo reservado en el evento".into()));
    }
    let mut argumentos = PgArguments::default();
    let mut agregar = || -> Result<(), BoxDynError> {
        argumentos.add(operacion)?;
        argumentos.add(&evento.accion)?;
        argumentos.add(&evento.entidad)?;
        argumentos.add(evento.entidad_id)?;
        argumentos.add(evento.viaje_id)?;
        argumentos.add(evento.tramo_numero)?;
        argumentos.add(evento.antes.as_ref().map(Value::to_string))?;
        argumentos.add(evento.despues.as_ref().map(Value::to_string))?;
        argumentos.add(&evento.motivo)?;
        argumentos.add(&evento.regla)
    };
    agregar().map_err(sqlx::Error::Encode)?;
    sqlx::query_scalar_with(
        "INSERT INTO bitacora_eventos
            (operacion_id, actor_id, actor_nombre, accion, entidad, entidad_id,
             cliente_id, viaje_id, folio, tramo_numero, antes, despues, motivo,
             regla_proponente)
         SELECT $1::text::uuid, u.id, u.nombre, $2, $3, $4,
                v.cliente_id, $5, v.folio, $6, $7::text::jsonb, $8::text::jsonb, $9, $10
           FROM usuarios u
           LEFT JOIN viajes v ON v.id = $5
          WHERE u.id = tracker_usuario_actual()
         RETURNING id",
        argumentos,
    )
    .fetch_one(tx.conexion())
    .await
}

/// Publica una carga JSON por `NOTIFY` tras confirmar la transacción que la
/// originó (motor-reglas, R17): cada réplica escucha el canal
/// `tracker_eventos` y lo relay a sus suscriptores SSE.
pub async fn notificar(pool: &PgPool, carga: &str) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_notify('tracker_eventos', $1)")
        .bind(carga)
        .execute(pool)
        .await?;
    Ok(())
}

/// Como `registrar`, para un `cliente_editor` (migracion-portal-cliente, R7):
/// sin `RETURNING`, porque escribe eventos pero no los lee.
pub async fn registrar_del_editor(
    tx: &mut TransaccionDeUsuario,
    operacion: &str,
    evento: &Evento,
) -> Result<(), sqlx::Error> {
    let filas = sqlx::query_with(insertar_evento!(), argumentos(operacion, evento)?)
        .execute(tx.conexion())
        .await?
        .rows_affected();
    if filas == 1 {
        Ok(())
    } else {
        Err(sqlx::Error::RowNotFound)
    }
}

/// Un evento de los catálogos del cliente: unidad, operador, contacto o ruta
/// (migracion-portal-cliente, R7). No pertenece a ningún viaje.
pub struct EventoDeCatalogo<'a> {
    pub accion: &'a str,
    pub entidad: &'a str,
    pub entidad_id: i64,
    pub cliente_id: i64,
    pub antes: Option<Value>,
    pub despues: Option<Value>,
}

/// Sin `RETURNING`: el cliente_editor escribe eventos, pero no los lee.
pub async fn registrar_en_catalogo(
    tx: &mut TransaccionDeUsuario,
    operacion: &str,
    evento: &EventoDeCatalogo<'_>,
) -> Result<(), sqlx::Error> {
    if [&evento.antes, &evento.despues]
        .into_iter()
        .flatten()
        .any(contiene_datos_reservados)
    {
        return Err(sqlx::Error::Protocol("Campo reservado en el evento".into()));
    }
    let filas = sqlx::query(
        "INSERT INTO bitacora_eventos
            (operacion_id, actor_id, actor_nombre, accion, entidad, entidad_id, cliente_id,
             antes, despues)
         SELECT $1::text::uuid, u.id, u.nombre, $2, $3, $4, c.id, $6::text::jsonb, $7::text::jsonb
           FROM usuarios u, clientes c
          WHERE u.id = tracker_usuario_actual() AND c.id = $5
            AND (tracker_es_monitoreo() OR c.id = ANY(tracker_clientes_del_usuario()))",
    )
    .bind(operacion)
    .bind(evento.accion)
    .bind(evento.entidad)
    .bind(evento.entidad_id)
    .bind(evento.cliente_id)
    .bind(evento.antes.as_ref().map(Value::to_string))
    .bind(evento.despues.as_ref().map(Value::to_string))
    .execute(tx.conexion())
    .await?
    .rows_affected();
    if filas == 1 {
        Ok(())
    } else {
        Err(sqlx::Error::RowNotFound)
    }
}

/// El histórico de seguimiento puede carecer de cliente o despacho.
/// Nunca se deduce un viaje por coincidencias del folio.
pub async fn registrar_en_seguimiento(
    tx: &mut TransaccionDeUsuario,
    operacion: &str,
    id: i64,
    accion: &str,
    antes: &Value,
    despues: &Value,
    motivo: Option<&str>,
) -> Result<i64, sqlx::Error> {
    if contiene_datos_reservados(antes) || contiene_datos_reservados(despues) {
        return Err(sqlx::Error::Protocol("Campo reservado en el evento".into()));
    }
    sqlx::query_scalar(
        "INSERT INTO bitacora_eventos (operacion_id,actor_id,actor_nombre,accion,entidad,entidad_id,
            cliente_id,folio,tramo_numero,antes,despues,motivo)
         SELECT $1::text::uuid,u.id,u.nombre,$2,'incidencia_seguimiento',i.id,
                COALESCE(s.cliente_id, d.cliente_id),s.folio,d.tramo_numero,
                $4::text::jsonb, $5::text::jsonb, $6
         FROM seguimiento_incidencias i JOIN seguimiento_despacho s ON s.id=i.seguimiento_id
         JOIN usuarios u ON u.id=tracker_usuario_actual()
         LEFT JOIN despachos d ON d.id=s.despacho_id
         WHERE i.id=$3 AND d.eliminado_at IS NULL AND tracker_es_monitoreo() RETURNING id",
    )
    .bind(operacion)
    .bind(accion)
    .bind(id)
    .bind(antes.to_string())
    .bind(despues.to_string())
    .bind(motivo)
    .fetch_one(tx.conexion())
    .await
}

/// Parámetros validados de la lectura global (pantalla-bitacora, R4).
pub struct FiltrosBitacora<'a> {
    pub desde: Option<Fecha>,
    pub hasta: Option<Fecha>,
    pub folio: Option<&'a str>,
    pub cliente: Option<i64>,
    pub usuario: Option<i64>,
    pub tipo: Option<&'a str>,
}

#[derive(serde::Deserialize)]
pub struct FilaBitacora {
    #[serde(flatten)]
    pub evento: FilaEvento,
    pub actor_id: Option<i64>,
    pub entidad_id: i64,
    pub cliente_id: Option<i64>,
    pub cliente_nombre: Option<String>,
    pub entidad_nombre: Option<String>,
    pub viaje_id: Option<i64>,
    pub folio: Option<String>,
}

fn construir_pagina_global(
    prefijo: &str,
    filtros: &FiltrosBitacora<'_>,
    pagina: Paginacion,
) -> QueryBuilder<Postgres> {
    let mut sql = QueryBuilder::<Postgres>::new(prefijo);
    sql.push(
        "WITH visibles AS NOT MATERIALIZED (
            SELECT id, instante FROM bitacora_eventos
            WHERE (SELECT tracker_es_monitoreo())",
    );
    // Los dos límites son medianoches de Ciudad de México como timestamptz
    // (operador leakproof para entrar en el índice bajo RLS, incluso en días de 23 o 25 h).
    if let Some(desde) = filtros.desde {
        sql.push(" AND instante >= (")
            .push_bind(desde.to_string())
            .push("::date::timestamp AT TIME ZONE 'America/Mexico_City')");
    }
    if let Some(hasta) = filtros.hasta {
        sql.push(" AND instante < ((")
            .push_bind(hasta.to_string())
            .push("::date + 1)::timestamp AT TIME ZONE 'America/Mexico_City')");
    }
    if let Some(folio) = filtros.folio {
        sql.push(" AND folio IS NOT NULL AND folio COLLATE ci_ai LIKE ")
            .push_bind(patron_que_contiene(folio))
            .push(r" ESCAPE '\'");
    }
    if let Some(cliente) = filtros.cliente {
        sql.push(" AND cliente_id = ").push_bind(cliente);
    }
    if let Some(usuario) = filtros.usuario {
        sql.push(" AND actor_id = ").push_bind(usuario);
    }
    if let Some(tipo) = filtros.tipo {
        sql.push(" AND accion = ").push_bind(tipo);
    }
    sql.push(
        "), pagina AS (
            SELECT id, instante FROM visibles ORDER BY instante DESC, id DESC LIMIT ",
    )
    .push_bind(pagina.limite)
    .push(" OFFSET ")
    .push_bind(pagina.desplazamiento())
    .push(
        "), detalle AS (
            SELECT e.id, p.instante AS original, ",
    )
    .push(instante("p.instante"))
    .push(
        " AS instante, e.actor_id, e.actor_nombre, e.accion, e.entidad, e.entidad_id,
                   e.cliente_id, c.nombre AS cliente_nombre,
                   COALESCE(u.nombre, un.economico, op.nombre, ct.nombre,
                            NULLIF(btrim(rc.etiqueta), '')) AS entidad_nombre,
                   e.viaje_id, e.folio, e.tramo_numero, e.antes, e.despues, e.motivo,
                   e.regla_proponente
            FROM pagina p
            JOIN bitacora_eventos e ON e.id = p.id
            LEFT JOIN clientes c ON c.id = e.cliente_id
            LEFT JOIN usuarios u ON e.entidad = 'usuario' AND u.id = e.entidad_id
            LEFT JOIN unidades un ON e.entidad = 'unidad' AND un.id = e.entidad_id
            LEFT JOIN operadores op ON e.entidad = 'operador' AND op.id = e.entidad_id
            LEFT JOIN directorio_monitoreo ct
                   ON e.entidad = 'contacto' AND ct.id = e.entidad_id
            LEFT JOIN tramos_catalogo rc
                   ON e.entidad IN ('ruta', 'tramo_catalogo') AND rc.id = e.entidad_id
        )
        SELECT (SELECT count(*) FROM visibles),
               COALESCE(jsonb_agg(to_jsonb(detalle) - 'original'
                                  ORDER BY original DESC, id DESC)::text, '[]')
        FROM detalle",
    );
    sql
}

/// Se cuentan y paginan las claves antes de traer los cambios JSON y el
/// cliente. NOT MATERIALIZED permite planes distintos para total y página.
pub async fn pagina_global(
    tx: &mut TransaccionDeUsuario,
    filtros: &FiltrosBitacora<'_>,
    pagina: Paginacion,
) -> Result<(i64, Vec<FilaBitacora>), sqlx::Error> {
    let mut sql = construir_pagina_global("", filtros, pagina);
    let (total, json): (i64, String) = sql.build_query_as().fetch_one(tx.conexion()).await?;
    let eventos = serde_json::from_str(&json).map_err(|e| sqlx::Error::Decode(Box::new(e)))?;
    Ok((total, eventos))
}

/// Plan de ejecución de `pagina_global` bajo la transacción activa (`tracker_app` + RLS).
#[doc(hidden)]
pub async fn plan_pagina_global(
    tx: &mut TransaccionDeUsuario,
    filtros: &FiltrosBitacora<'_>,
    pagina: Paginacion,
) -> Result<Vec<String>, sqlx::Error> {
    let mut sql = construir_pagina_global("EXPLAIN (FORMAT TEXT) ", filtros, pagina);
    sql.build_query_scalar().fetch_all(tx.conexion()).await
}

pub struct Facetas {
    pub clientes: Vec<(i64, String)>,
    pub usuarios: Vec<(i64, String)>,
    pub tipos: Vec<String>,
}

/// Opciones presentes en el historial completo. El último nombre registrado
/// evita duplicar al mismo actor cuando cambió de nombre.
pub async fn facetas(tx: &mut TransaccionDeUsuario) -> Result<Facetas, sqlx::Error> {
    const MAXIMO: i64 = 500;
    let clientes = sqlx::query_as(
        "SELECT c.id, c.nombre FROM clientes c
         WHERE EXISTS (SELECT 1 FROM bitacora_eventos e WHERE e.cliente_id = c.id)
         ORDER BY c.nombre, c.id LIMIT $1",
    )
    .bind(MAXIMO)
    .fetch_all(tx.conexion())
    .await?;
    let usuarios = sqlx::query_as(
        "SELECT actor_id, actor_nombre FROM (
             SELECT DISTINCT ON (actor_id) actor_id, actor_nombre
             FROM bitacora_eventos WHERE actor_id IS NOT NULL
             ORDER BY actor_id, instante DESC, id DESC
         ) ultimos ORDER BY actor_nombre COLLATE ci_ai, actor_id LIMIT $1",
    )
    .bind(MAXIMO)
    .fetch_all(tx.conexion())
    .await?;
    let tipos =
        sqlx::query_scalar("SELECT DISTINCT accion FROM bitacora_eventos ORDER BY accion LIMIT $1")
            .bind(MAXIMO)
            .fetch_all(tx.conexion())
            .await?;
    Ok(Facetas {
        clientes,
        usuarios,
        tipos,
    })
}

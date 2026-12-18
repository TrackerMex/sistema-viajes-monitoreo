//! Montaje de las pruebas de programación del portal
//! (migracion-portal-cliente, R8–R27): dos clientes con sus unidades y
//! operadores, sin MariaDB, la escritura encendida y el reloj que pida cada
//! prueba.

use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use serde_json::{Value, json};
use sqlx::{Connection, PgConnection, PgPool};
use tracker_api::domain::horarios::segundos_de;
use tracker_api::routes::{AppState, router};

use super::clerk::{JwksLocal, RelojDePrueba, RelojFijo};
use super::lectura::Api;

/// El mediodía con que empieza casi toda prueba, y su día.
pub const AHORA: &str = "2026-12-16T12:00:00-06:00";
pub const HOY: &str = "2026-12-16";

/// Unidades de Bajío (cliente 2): las dos primeras con operador (21 y 22), la
/// tercera sin él.
pub const UNIDAD: i64 = 201;
pub const OTRA_UNIDAD: i64 = 202;
pub const SIN_OPERADOR: i64 = 203;
pub const JUAN: i64 = 21;
pub const ANA: i64 = 22;
pub const LUIS: i64 = 23;

const BASE: &str = "
    INSERT INTO clientes (id, nombre, slug) VALUES
        (1, 'Norte', 'norte'), (2, 'Bajío', 'bajio'), (3, 'Sur', 'sur');
    INSERT INTO operadores (id, cliente_id, nombre, activo) VALUES
        (11, 1, 'Omar Norte', true), (21, 2, 'Juan Pérez', true), (22, 2, 'Ana Ruiz', true),
        (23, 2, 'Luis Mora', true), (24, 2, 'Beto Baja', false);
    INSERT INTO unidades (id, cliente_id, economico, operador_id, operador, telefonos, activo) VALUES
        (101, 1, 'N-101', 11, 'Omar Norte', NULL, true),
        (201, 2, 'B-201', 21, 'Juan Pérez', '4771112233', true),
        (202, 2, 'B-202', 22, 'Ana Ruiz', NULL, true),
        (203, 2, 'B-203', NULL, NULL, NULL, true),
        (204, 2, 'B-204', 23, 'Luis Mora', NULL, false);
    INSERT INTO usuarios (id, email, password_hash, nombre, role) VALUES
        (1, 'admin@example.com', 'x', 'Ada Admin', 'admin'),
        (2, 'geo@example.com', 'x', 'Geo Uno', 'editor'),
        (4, 'lector@example.com', 'x', 'Lía Lectora', 'lector'),
        (5, 'editor@example.com', 'x', 'Eva Editora', 'editor');
    INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (4, 2), (5, 2);
    INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) VALUES
        (1, 'admin', 'admin', 'Prueba'), (2, 'monitorista', 'editor', 'Prueba'),
        (5, 'cliente_editor', 'editor', 'Prueba');
    INSERT INTO vinculos_clerk (usuario_id, clerk_user_id)
        SELECT id, 'user_escenario' || id FROM usuarios;
    ALTER TABLE viajes ALTER COLUMN id RESTART WITH 1000;
    ALTER TABLE viaje_tramos ALTER COLUMN id RESTART WITH 2000;
    ALTER TABLE despachos ALTER COLUMN id RESTART WITH 3000;
    ALTER TABLE tramos_catalogo ALTER COLUMN id RESTART WITH 4000;
    SELECT tracker_cambiar_fase(true, 'Prueba del portal');";

/// La base montada y la API con el reloj en [`AHORA`].
pub async fn montar(pool: &PgPool) -> Api {
    ejecutar(pool, BASE).await;
    api_a_las(pool, AHORA).await
}

/// Otra API sobre la misma base con el reloj fijo en ese instante.
pub async fn api_a_las(pool: &PgPool, instante: &str) -> Api {
    super::importar::usar_el_lector();
    let segundos = segundos_de(instante).expect("el instante no es válido");
    let jwks = JwksLocal::con_la_principal().await;
    let reloj_de_tokens = RelojDePrueba::nuevo();
    let app = router(AppState {
        pool: pool.clone(),
        verificador: jwks.verificador(reloj_de_tokens.clone()),
        reloj: Arc::new(RelojFijo(
            UNIX_EPOCH + Duration::from_secs(segundos.unsigned_abs()),
        )),
        gps: Arc::new(tracker_api::gps::ConfigGpsRuntime::apagado()),
        eventos: tokio::sync::broadcast::channel(16).0,
    });
    Api {
        app,
        jwks,
        reloj_de_tokens,
    }
}

/// SQL directo como dueño de la base.
pub async fn ejecutar(pool: &PgPool, sql: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
        .execute(pool)
        .await
        .unwrap_or_else(|error| panic!("{error}: {sql}"));
}

/// Filas de una consulta, cada una como JSON.
pub async fn filas(pool: &PgPool, consulta: &str) -> Vec<Value> {
    sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(format!(
        "SELECT to_jsonb(q)::text FROM ({consulta}) q"
    )))
    .fetch_all(pool)
    .await
    .unwrap_or_else(|error| panic!("{error}: {consulta}"))
    .iter()
    .map(|texto| serde_json::from_str(texto).expect("una fila no es JSON"))
    .collect()
}

/// Todo lo que una escritura del portal puede tocar: dos fotos iguales dicen
/// que la base no cambió.
pub async fn foto(pool: &PgPool) -> Vec<Value> {
    let mut foto = Vec::new();
    for tabla in [
        "viajes",
        "viaje_tramos",
        "despachos",
        "unidades",
        "operadores",
        "directorio_monitoreo",
        "tramos_catalogo",
        "bitacora_eventos",
        "recibos_escritura",
    ] {
        foto.extend(
            filas(
                pool,
                &format!("SELECT '{tabla}' AS tabla, t.* FROM {tabla} t ORDER BY t::text"),
            )
            .await,
        );
    }
    foto
}

/// Un tramo con sus cuatro horas del mismo día.
pub fn tramo(dia: &str, horas: [&str; 4]) -> Value {
    let [salida, cita, carga, descarga] = horas.map(|hora| format!("{dia}T{hora}:00-06:00"));
    json!({
        "origen": "Patio León",
        "destino": "Patio Querétaro",
        "salida_patio": salida,
        "cita_carga": cita,
        "salida_carga": carga,
        "descarga_programada": descarga,
    })
}

/// De las 08:00 a las 18:00 de ese día.
pub fn jornada(dia: &str) -> Value {
    tramo(dia, ["08:00", "09:00", "10:00", "18:00"])
}

/// `base` con los campos de `cambios` encima.
pub fn con(base: Value, cambios: Value) -> Value {
    let (Value::Object(mut base), Value::Object(cambios)) = (base, cambios) else {
        panic!("se esperaban dos objetos");
    };
    base.extend(cambios);
    Value::Object(base)
}

pub fn viaje(folio: &str, unidad: i64, operador: i64, tramos: Vec<Value>) -> Value {
    json!({
        "cliente_id": 2,
        "folio": folio,
        "unidad_id": unidad,
        "operador_id": operador,
        "tramos": tramos,
    })
}

/// `cuantos` caracteres que ocupan lo más posible en JSON: fuera del plano
/// básico, un cliente que escapa los escribe como `\ud83d\ude9a`, 12 bytes.
pub fn al_tope(cuantos: usize) -> String {
    "🚚".repeat(cuantos)
}

/// `base` con cada texto en el máximo que admite el contrato y un regreso a
/// origen a las 20:00 de ese día.
pub fn tramo_al_tope(base: Value, dia: &str) -> Value {
    con(
        base,
        json!({
            "ruta": al_tope(100),
            "origen": al_tope(255),
            "lugar_carga": al_tope(255),
            "destino": al_tope(255),
            "instrucciones": al_tope(2_000),
            "requiere_regreso_origen": true,
            "regreso_origen_programado": format!("{dia}T20:00:00-06:00"),
        }),
    )
}

/// El mismo JSON con todo lo que no es ASCII escapado como `\uXXXX`.
pub fn escapado(valor: &Value) -> String {
    let mut texto = String::new();
    for caracter in valor.to_string().chars() {
        if caracter.is_ascii() {
            texto.push(caracter);
        } else {
            for unidad in caracter.encode_utf16(&mut [0; 2]) {
                texto.push_str(&format!("\\u{unidad:04x}"));
            }
        }
    }
    texto
}

/// `texto` con espacios al final hasta medir `bytes`.
pub fn relleno(texto: &str, bytes: usize) -> String {
    assert!(texto.len() <= bytes, "ya mide {} bytes", texto.len());
    format!("{texto}{}", " ".repeat(bytes - texto.len()))
}

/// Un viaje guardado por el PHP: sin pasar por la API, con el despacho de
/// cada tramo capturado en `capturado`. Da los ids de sus tramos.
pub async fn heredado(
    pool: &PgPool,
    id: i64,
    (folio, unidad): (&str, i64),
    (inicio, fin): (&str, Option<&str>),
    tramos: &[Value],
    capturado: Option<&str>,
) -> Vec<i64> {
    sqlx::query(
        "INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin) \
         SELECT $1, u.cliente_id, u.id, $2, $3::text::date, $4::text::date \
           FROM unidades u WHERE u.id = $5",
    )
    .bind(id)
    .bind(folio)
    .bind(inicio)
    .bind(fin)
    .bind(unidad)
    .execute(pool)
    .await
    .expect("no se pudo guardar el viaje");
    let mut ids = Vec::new();
    for (numero, tramo) in (1_i64..).zip(tramos) {
        let texto = |campo: &str| tramo[campo].as_str().map(str::to_owned);
        let tramo_id: i64 = sqlx::query_scalar(
            "INSERT INTO viaje_tramos (viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, \
                salida_patio, cita_carga, salida_carga, descarga_programada, \
                requiere_regreso_origen, regreso_origen_programado) \
             VALUES ($1, $2, $3, $4, $5, $6, $7::text::timestamptz, $8::text::timestamptz, \
                $9::text::timestamptz, $10::text::timestamptz, $11, $12::text::timestamptz) \
             RETURNING id",
        )
        .bind(id)
        .bind(numero)
        .bind(texto("ruta"))
        .bind(texto("origen"))
        .bind(texto("lugar_carga"))
        .bind(texto("destino"))
        .bind(texto("salida_patio"))
        .bind(texto("cita_carga"))
        .bind(texto("salida_carga"))
        .bind(texto("descarga_programada"))
        .bind(tramo["requiere_regreso_origen"].as_bool().unwrap_or(false))
        .bind(texto("regreso_origen_programado"))
        .fetch_one(pool)
        .await
        .expect("no se pudo guardar el tramo");
        if let Some(capturado) = capturado {
            sqlx::query(
                "INSERT INTO despachos (cliente_id, unidad_id, folio, fecha_programada, \
                    tramo_numero, origen, destino, salida_patio_programada, cita_carga, \
                    salida_carga_programada, descarga_programada, source_system, \
                    planificador_creado_at) \
                 SELECT v.cliente_id, v.unidad_id, v.folio, \
                    coalesce((t.salida_patio AT TIME ZONE 'America/Mexico_City')::date, \
                             v.fecha_inicio), \
                    t.tramo_numero, t.origen, t.destino, t.salida_patio, t.cita_carga, \
                    t.salida_carga, t.descarga_programada, 'planificador', $2::text::timestamptz \
                   FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id WHERE t.id = $1",
            )
            .bind(tramo_id)
            .bind(capturado)
            .execute(pool)
            .await
            .expect("no se pudo guardar el despacho");
        }
        ids.push(tramo_id);
    }
    ids
}

// ── Peticiones a la vez (R10) ───────────────────────────────────────────

/// Una conexión propia. Las de `pool` salen de un cupo que comparten todas las
/// pruebas del archivo: si quien retiene y quien observa las tomaran de ahí,
/// podrían dejar sin conexión a las peticiones que esperan.
async fn conexion_aparte(pool: &PgPool) -> PgConnection {
    PgConnection::connect_with(&pool.connect_options())
        .await
        .expect("no se pudo abrir otra conexión")
}

/// Espera a que `cuantas` conexiones de esta base estén detenidas en un
/// bloqueo. Si no llegan, la prueba falla.
async fn detenidas(pool: &PgPool, cuantas: i64) {
    let mut conexion = conexion_aparte(pool).await;
    tokio::time::timeout(Duration::from_secs(30), async {
        loop {
            let ahora: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM pg_stat_activity \
                 WHERE datname = current_database() AND wait_event_type = 'Lock'",
            )
            .fetch_one(&mut conexion)
            .await
            .expect("no se pudo leer quién espera");
            if ahora >= cuantas {
                return;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("no llegaron {cuantas} peticiones a esperar a la vez"));
}

/// Atiende las dos peticiones a la vez: la prueba retiene `recurso` hasta que
/// las dos están dentro de su transacción, detenidas, y entonces lo suelta.
/// PostgreSQL da los bloqueos en el orden de llegada, así que `primera` es la
/// que pasa antes.
pub async fn a_la_vez<A, B>(
    pool: &PgPool,
    recurso: &str,
    primera: impl Future<Output = A>,
    segunda: impl Future<Output = B>,
) -> (A, B) {
    let retenido = retener(pool, recurso).await;
    let (a, b, ()) = tokio::join!(
        primera,
        async {
            detenidas(pool, 1).await;
            segunda.await
        },
        async {
            detenidas(pool, 2).await;
            soltar(retenido).await;
        }
    );
    (a, b)
}

/// Detiene `peticion` en `recurso`, aplica `mientras` y confirma las dos
/// cosas juntas: la petición sigue con lo que encuentra después.
pub async fn mientras_espera<A>(
    pool: &PgPool,
    recurso: &str,
    peticion: impl Future<Output = A>,
    mientras: impl AsyncFnOnce(&mut PgConnection),
) -> A {
    let mut retenido = retener(pool, recurso).await;
    let (a, ()) = tokio::join!(peticion, async {
        detenidas(pool, 1).await;
        mientras(&mut retenido).await;
        soltar(retenido).await;
    });
    a
}

/// El mismo bloqueo asesor que toman los escritores: `unidad:201` u
/// `operador:21`, o `folio:2:TN-1`, que no distingue mayúsculas ni acentos.
/// Con `tabla:viajes` detiene a quien vaya a escribir en esa tabla.
async fn retener(pool: &PgPool, recurso: &str) -> PgConnection {
    let mut conexion = conexion_aparte(pool).await;
    sqlx::query("BEGIN")
        .execute(&mut conexion)
        .await
        .expect("no se pudo abrir la transacción");
    if let Some(tabla) = recurso.strip_prefix("tabla:") {
        let bloqueo = format!("LOCK TABLE {tabla} IN EXCLUSIVE MODE");
        sqlx::raw_sql(sqlx::AssertSqlSafe(bloqueo))
            .execute(&mut conexion)
            .await
            .expect("no se pudo retener la tabla");
        return conexion;
    }
    let clave = if recurso.starts_with("folio:") {
        "SELECT pg_advisory_xact_lock(hashtextextended($1::text COLLATE ci_ai, 0))"
    } else {
        "SELECT pg_advisory_xact_lock(hashtextextended($1, 0))"
    };
    sqlx::query(clave)
        .bind(recurso)
        .execute(&mut conexion)
        .await
        .expect("no se pudo retener el recurso");
    conexion
}

async fn soltar(mut retenido: PgConnection) {
    sqlx::query("COMMIT")
        .execute(&mut retenido)
        .await
        .expect("no se soltó el bloqueo");
}

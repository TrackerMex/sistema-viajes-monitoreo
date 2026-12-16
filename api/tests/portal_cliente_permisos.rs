//! Quién puede programar y qué se lo impide
//! (specs/migracion-portal-cliente, R1, R2, R4, R6 y R48): la sesión, el rol
//! y la fase antes de leer el cuerpo, y la base aunque la API fallara.
#![allow(clippy::unwrap_used)]

mod comun;

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, header};
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA};
use comun::portal::{Envio, clave_nueva, esperar, rechazo, version};
use comun::programar::{HOY, JUAN, UNIDAD, ejecutar, filas, foto, jornada, montar, viaje};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool, Postgres, Transaction};
use tower::ServiceExt;

const RUTAS: [(Method, &str); 3] = [
    (Method::POST, "/api/v2/viajes"),
    (Method::POST, "/api/v2/viajes/1000/tramos"),
    (Method::PATCH, "/api/v2/viajes/1000"),
];

/// Manda un cuerpo que no es JSON, sin las cabeceras del envío: si la
/// respuesta es de sesión, rol o fase, es que no se llegó a leer.
async fn a_ciegas(api: &Api, metodo: &Method, ruta: &str, usuario: Option<i64>) -> (u16, String) {
    let (estado, codigo, _) = en_crudo(api, metodo, ruta, usuario, None, "{").await;
    (estado, codigo)
}

/// Estado, código y mensaje de un cuerpo mandado tal cual.
async fn en_crudo(
    api: &Api,
    metodo: &Method,
    ruta: &str,
    usuario: Option<i64>,
    clave: Option<String>,
    cuerpo: &str,
) -> (u16, String, String) {
    let mut peticion = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(clave) = clave {
        peticion = peticion.header("Idempotency-Key", clave);
    }
    if let Some(usuario) = usuario {
        peticion = peticion.header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(usuario, true)),
        );
    }
    let respuesta = api
        .app
        .clone()
        .oneshot(peticion.body(Body::from(cuerpo.to_owned())).unwrap())
        .await
        .unwrap();
    let estado = respuesta.status().as_u16();
    let cuerpo = to_bytes(respuesta.into_body(), 1024 * 1024).await.unwrap();
    let cuerpo: Value = serde_json::from_slice(&cuerpo).unwrap();
    let texto = |campo: &str| cuerpo["error"][campo].as_str().unwrap().to_owned();
    (estado, texto("code"), texto("message"))
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_r2_sesion_rol_y_fase_van_antes_que_el_envio(pool: PgPool) {
    let api = montar(&pool).await;
    ejecutar(
        &pool,
        "INSERT INTO usuarios (id, email, password_hash, nombre, role)
         VALUES (6, 'sin.clientes@example.com', 'x', 'Sin Clientes', 'lector');
         INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) VALUES (6, 'user_escenario6')",
    )
    .await;
    let antes = foto(&pool).await;
    let esperado = |estado: u16, codigo: &str| (estado, codigo.to_owned());
    for (metodo, ruta) in &RUTAS {
        for (usuario, respuesta) in [
            (None, esperado(401, "sin_sesion")),
            (Some(6), esperado(403, "sin_acceso")),
            (Some(LECTOR_BAJIO), esperado(403, "sin_permiso")),
            (Some(MONITORISTA), esperado(403, "sin_permiso")),
            (Some(ADMIN), esperado(403, "sin_permiso")),
            (Some(EDITOR_BAJIO), esperado(400, "datos_invalidos")),
        ] {
            assert_eq!(
                a_ciegas(&api, metodo, ruta, usuario).await,
                respuesta,
                "{metodo} {ruta} {usuario:?}"
            );
        }
    }
    // Con la escritura apagada, el rol sigue yendo antes que la fase.
    ejecutar(&pool, "SELECT tracker_cambiar_fase(false, 'Prueba')").await;
    for (metodo, ruta) in &RUTAS {
        for (usuario, respuesta) in [
            (LECTOR_BAJIO, esperado(403, "sin_permiso")),
            (EDITOR_BAJIO, esperado(503, "solo_lectura")),
        ] {
            assert_eq!(
                a_ciegas(&api, metodo, ruta, Some(usuario)).await,
                respuesta,
                "{metodo} {ruta} {usuario}"
            );
        }
    }
    // Y si no se puede saber en qué fase está, es como apagada.
    ejecutar(&pool, "DELETE FROM capacidad_escritura").await;
    for (metodo, ruta) in &RUTAS {
        assert_eq!(
            a_ciegas(&api, metodo, ruta, Some(EDITOR_BAJIO)).await,
            esperado(503, "solo_lectura")
        );
    }
    assert_eq!(foto(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_una_clave_repetida_se_rechaza_tambien_dentro_de_un_tramo(pool: PgPool) {
    let api = montar(&pool).await;
    let valido = viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)]).to_string();
    let antes = foto(&pool).await;
    let (metodo, ruta) = &RUTAS[0];
    for campo in ["folio", "origen"] {
        let clave = format!("\"{campo}\":");
        let repetido = valido.replacen(&clave, &format!("{clave}\"dato privado\",{clave}"), 1);
        assert_ne!(repetido, valido);
        let (estado, codigo, mensaje) = en_crudo(
            &api,
            metodo,
            ruta,
            Some(EDITOR_BAJIO),
            Some(clave_nueva()),
            &repetido,
        )
        .await;
        assert_eq!((estado, codigo.as_str()), (400, "datos_invalidos"));
        assert!(!mensaje.contains("dato privado"), "{mensaje}");
    }
    assert_eq!(foto(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_sin_base_responde_503_sin_detalles(pool: PgPool) {
    let api = montar(&pool).await;
    pool.close().await;
    let envio = Envio::alta("viajes", viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)]));
    let (codigo, mensaje) = rechazo(&api, envio, 503).await;
    assert_eq!(codigo, "base_no_disponible");
    assert!(!mensaje.to_lowercase().contains("pool"), "{mensaje}");
}

/// Las nueve funciones de programación, con recursos que existen y son del
/// cliente 2: solo falla quien no es su editor.
fn funciones() -> Vec<String> {
    let textos = "'R', 'O', 'L', 'D', NULL";
    let horas = "'2026-12-18 08:00-06', '2026-12-18 09:00-06', '2026-12-18 10:00-06', \
                 '2026-12-18 18:00-06'";
    vec![
        "SELECT tracker_prog_insertar_viaje(2, 201, 'X-1', '2026-12-18', '2026-12-18')".into(),
        format!("SELECT tracker_prog_insertar_tramo(1000, 9, {textos}, {horas}, false, NULL)"),
        format!("SELECT tracker_prog_actualizar_tramo(2000, {textos}, {horas}, false, NULL)"),
        "SELECT tracker_prog_actualizar_folio(1000, 'X-1')".into(),
        "SELECT tracker_prog_actualizar_fechas(1000, '2026-12-18', '2026-12-18')".into(),
        "SELECT tracker_prog_insertar_despacho(2000, now())".into(),
        format!(
            "SELECT tracker_prog_actualizar_despacho(3000, 2000, 'X-1', {textos}, {horas}, \
             '[]', now())"
        ),
        "SELECT * FROM tracker_prog_registrar_ruta(2, 'R', 'O', 'L', 'D', NULL)".into(),
        "SELECT * FROM tracker_prog_ocultar_ruta(2, 'O', 'L', 'D')".into(),
    ]
}

/// Escrituras directas del editor en los catálogos y lo que nadie escribe
/// directamente en viajes, tramos, despachos y rutas.
const DIRECTAS: [&str; 14] = [
    "INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio) \
     VALUES (2, 201, 'X-1', '2026-12-18')",
    "UPDATE viajes SET folio = 'X-1' WHERE id = 1000",
    "INSERT INTO viaje_tramos (viaje_id, tramo_numero) VALUES (1000, 9)",
    "UPDATE viaje_tramos SET origen = 'X' WHERE id = 2000",
    "INSERT INTO despachos (cliente_id, unidad_id, folio, fecha_programada) \
     VALUES (2, 201, 'X-1', '2026-12-18')",
    "UPDATE despachos SET folio = 'X-1' WHERE id = 3000",
    "INSERT INTO tramos_catalogo (cliente_id, etiqueta) VALUES (2, 'X')",
    "UPDATE tramos_catalogo SET activo = false WHERE id = 4000",
    "INSERT INTO unidades (cliente_id, economico) VALUES (2, 'X-1')",
    "UPDATE unidades SET placas = 'X' WHERE id = 201",
    "INSERT INTO operadores (cliente_id, nombre) VALUES (2, 'X')",
    "UPDATE operadores SET nombre = 'X' WHERE id = 21",
    "INSERT INTO directorio_monitoreo (cliente_id, nombre, telefonos, correos) \
     VALUES (2, 'X', '[]', '[]')",
    "UPDATE directorio_monitoreo SET nombre = 'X' WHERE id = 700",
];

/// Lo de monitoreo: reales, GPS, estados, incidencias, reaperturas, uso de
/// rutas y papelera.
const DE_MONITOREO: [&str; 15] = [
    "UPDATE viaje_tramos SET salida_patio_real = now() WHERE id = 2000",
    "UPDATE viaje_tramos SET vacio_real = now() WHERE id = 2000",
    "UPDATE viaje_tramos SET gps_estado = 'X', gps_timestamp = now() WHERE id = 2000",
    "UPDATE viaje_tramos SET operador_monitoreo = 'GEO-01' WHERE id = 2000",
    "UPDATE viaje_tramos SET estado = 'completado' WHERE id = 2000",
    "UPDATE viaje_tramos SET eliminado_at = now() WHERE id = 2000",
    "UPDATE viajes SET estado = 'completado' WHERE id = 1000",
    "UPDATE viajes SET notas = 'X' WHERE id = 1000",
    "UPDATE viajes SET eliminado_at = now() WHERE id = 1000",
    "UPDATE despachos SET eliminado_at = now() WHERE id = 3000",
    "INSERT INTO viaje_incidencias (viaje_id, tramo_id, tipo) VALUES (1000, 2000, 'X')",
    "INSERT INTO estados_incidencia (origen, incidencia_id, estado) VALUES ('viaje', 1, 'cerrada')",
    "INSERT INTO viaje_reaperturas (viaje_id, usuario_id, estado_previo, motivo, tramo_ids) \
     VALUES (1000, 5, 'completado', 'X', '[2000]')",
    "INSERT INTO cierres_de_tramo (tramo_id) VALUES (2000)",
    "UPDATE tramos_catalogo SET veces_usada = 99 WHERE id = 4000",
];

/// Lo que pasa con una escritura: cuántas filas toca o el código del error.
async fn intentar(tx: &mut Transaction<'_, Postgres>, sql: &str) -> Result<u64, String> {
    sqlx::query("SAVEPOINT antes")
        .execute(&mut **tx)
        .await
        .unwrap();
    let resultado = sqlx::query(AssertSqlSafe(sql))
        .execute(&mut **tx)
        .await
        .map(|hecho| hecho.rows_affected())
        .map_err(|error| {
            let codigo = error.as_database_error().and_then(|e| e.code());
            codigo.map_or_else(|| error.to_string(), |codigo| codigo.into_owned())
        });
    sqlx::query("ROLLBACK TO SAVEPOINT antes")
        .execute(&mut **tx)
        .await
        .unwrap();
    resultado
}

/// La transacción que abre la API para ese usuario, o la de `tracker_servicio`
/// fuera de una petición con sesión.
async fn como(pool: &PgPool, usuario: Option<i64>) -> Transaction<'static, Postgres> {
    let mut tx = pool.begin().await.unwrap();
    let rol = match usuario {
        Some(_) => "SET LOCAL ROLE tracker_app",
        None => "SET LOCAL ROLE tracker_servicio",
    };
    sqlx::query(rol).execute(&mut *tx).await.unwrap();
    if let Some(usuario) = usuario {
        sqlx::query("SELECT set_config('tracker.usuario_id', $1, true)")
            .bind(usuario.to_string())
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    tx
}

/// Un viaje del editor con su tramo, su despacho, su ruta y un contacto.
async fn con_un_viaje(pool: &PgPool) -> Api {
    let api = montar(pool).await;
    let cuerpo = viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)]);
    esperar(&api, Envio::alta("viajes", cuerpo), 201).await;
    ejecutar(
        pool,
        "INSERT INTO directorio_monitoreo (id, cliente_id, nombre, telefonos, correos)
         VALUES (700, 2, 'Contacto', '[]', '[]')",
    )
    .await;
    api
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r48_la_base_solo_deja_programar_al_editor_y_por_sus_funciones(pool: PgPool) {
    con_un_viaje(&pool).await;
    let antes = foto(&pool).await;
    let prohibido = Err("42501".to_owned());

    // El editor: sus funciones sí; lo demás, ni directo ni lo de monitoreo.
    let mut tx = como(&pool, Some(EDITOR_BAJIO)).await;
    for sql in funciones() {
        // El tramo ya tiene su despacho: la función corre y choca con él.
        let esperado = if sql.contains("insertar_despacho") {
            Err("23505".to_owned())
        } else {
            Ok(1)
        };
        let filas = intentar(&mut tx, &sql).await;
        assert_eq!(filas, esperado, "{sql}");
    }
    for sql in DIRECTAS.iter().take(8).chain(&DE_MONITOREO) {
        let resultado = intentar(&mut tx, sql).await;
        assert!(
            resultado == prohibido || resultado == Ok(0),
            "editor: {sql}: {resultado:?}"
        );
    }
    drop(tx);

    // El lector y monitoreo: ninguna función; el lector, además, nada.
    for usuario in [LECTOR_BAJIO, MONITORISTA, ADMIN] {
        let mut tx = como(&pool, Some(usuario)).await;
        for sql in funciones() {
            assert_eq!(intentar(&mut tx, &sql).await, prohibido, "{usuario}: {sql}");
        }
        let escrituras: Vec<&str> = if usuario == LECTOR_BAJIO {
            DIRECTAS.iter().chain(&DE_MONITOREO).copied().collect()
        } else {
            // Los catálogos del cliente no son de monitoreo, y lo programado
            // tampoco: `viajes` a `directorio_monitoreo`, en ese orden.
            DIRECTAS.to_vec()
        };
        for sql in escrituras {
            let resultado = intentar(&mut tx, sql).await;
            assert!(
                resultado == prohibido || resultado == Ok(0),
                "{usuario}: {sql}: {resultado:?}"
            );
        }
        drop(tx);
    }

    // Fuera de una petición con sesión, todo es un error de permisos.
    let mut tx = como(&pool, None).await;
    for sql in funciones()
        .iter()
        .map(String::as_str)
        .chain(DIRECTAS)
        .chain(DE_MONITOREO)
    {
        assert_eq!(intentar(&mut tx, sql).await, prohibido, "servicio: {sql}");
    }
    drop(tx);
    assert_eq!(foto(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_r48_las_funciones_no_alcanzan_las_columnas_de_monitoreo(pool: PgPool) {
    // El rol dueño de las funciones no tiene permiso sobre ninguna, así que
    // ni un error dentro de ellas podría escribirlas.
    let columnas = filas(
        &pool,
        "SELECT table_name || '.' || column_name AS columna \
           FROM information_schema.columns \
          WHERE table_name IN ('viajes', 'viaje_tramos', 'despachos') \
            AND (column_name LIKE '%\\_real' OR column_name LIKE 'gps\\_%' \
              OR column_name LIKE 'eliminado\\_%' \
              OR column_name IN ('operador_monitoreo', 'estado', 'notas')) \
            AND (has_column_privilege('tracker_programacion', table_name, column_name, 'UPDATE') \
              OR has_column_privilege('tracker_programacion', table_name, column_name, 'INSERT'))",
    )
    .await;
    assert_eq!(columnas, Vec::<Value>::new());
    // Ni borrar nada.
    let borrables = filas(
        &pool,
        "SELECT c.relname FROM pg_class c \
          WHERE c.relnamespace = 'public'::regnamespace AND c.relkind = 'r' \
            AND has_table_privilege('tracker_programacion', c.oid, 'DELETE, TRUNCATE')",
    )
    .await;
    assert_eq!(borrables, Vec::<Value>::new());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_r48_con_la_escritura_apagada_la_base_tampoco_deja(pool: PgPool) {
    con_un_viaje(&pool).await;
    ejecutar(&pool, "SELECT tracker_cambiar_fase(false, 'Prueba')").await;
    let antes = foto(&pool).await;
    let mut tx = como(&pool, Some(EDITOR_BAJIO)).await;
    for sql in funciones() {
        assert_eq!(
            intentar(&mut tx, &sql).await,
            Err("42501".to_owned()),
            "{sql}"
        );
    }
    for sql in &DIRECTAS[8..] {
        let resultado = intentar(&mut tx, sql).await;
        assert!(
            resultado == Err("42501".to_owned()) || resultado == Ok(0),
            "{sql}: {resultado:?}"
        );
    }
    drop(tx);
    assert_eq!(foto(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_la_api_rechaza_cada_campo_de_monitoreo_al_agregar_y_al_corregir(pool: PgPool) {
    let api = con_un_viaje(&pool).await;
    let detalle = api.ok("/api/v2/viajes/1000", EDITOR_BAJIO).await;
    let vigente = version(&detalle["viaje"]);
    let antes = foto(&pool).await;
    for campo in [
        "salida_patio_real",
        "cita_carga_real",
        "salida_carga_real",
        "descarga_real",
        "regreso_origen_real",
        "vacio_real",
        "gps_estado",
        "gps_timestamp",
        "operador_monitoreo",
        "estado",
        "notas",
        "incidencias",
        "eliminado_at",
        "eliminado_motivo",
        "created_by_usuario_id",
    ] {
        let con_campo = |mut objeto: Value| {
            objeto[campo] = Value::Null;
            objeto
        };
        let envios = [
            (
                Method::POST,
                "viajes/1000/tramos",
                con_campo(jornada("2026-12-18")),
            ),
            (
                Method::PATCH,
                "viajes/1000",
                con_campo(json!({ "folio": "F-2" })),
            ),
            (
                Method::PATCH,
                "viajes/1000",
                json!({ "tramos": [con_campo(json!({ "id": 2000 }))] }),
            ),
        ];
        for (metodo, ruta, cuerpo) in envios {
            let envio = Envio {
                metodo,
                ruta,
                usuario: EDITOR_BAJIO,
                clave: clave_nueva(),
                version: Some(&vigente),
                cuerpo: Some(cuerpo),
            };
            assert_eq!(rechazo(&api, envio, 403).await.0, "sin_permiso", "{campo}");
        }
    }
    assert_eq!(foto(&pool).await, antes);
}

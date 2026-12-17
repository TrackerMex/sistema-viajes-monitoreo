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
async fn r4_r5_un_campo_de_monitoreo_es_403_aunque_el_cuerpo_no_se_pueda_leer(pool: PgPool) {
    let api = con_un_viaje(&pool).await;
    let antes = foto(&pool).await;
    let catalogos = [
        (Method::POST, "/api/v2/unidades"),
        (Method::PATCH, "/api/v2/unidades/201"),
        (Method::POST, "/api/v2/operadores"),
        (Method::PATCH, "/api/v2/operadores/21"),
        (Method::POST, "/api/v2/contactos"),
        (Method::PATCH, "/api/v2/contactos/700"),
        (Method::POST, "/api/v2/rutas-frecuentes/ocultar"),
    ];
    let responde = async |metodo: &Method, ruta: &str, cuerpo: &str| {
        let clave = Some(clave_nueva());
        let (estado, codigo, mensaje) =
            en_crudo(&api, metodo, ruta, Some(EDITOR_BAJIO), clave, cuerpo).await;
        assert!(!mensaje.contains("privado"), "{mensaje}");
        (estado, codigo)
    };
    for cuerpo in [
        // Un decimal, que ningún campo admite.
        r#"{"vacio_real":12.5}"#,
        r#"{"gps_latitud":19.43,"gps_longitud":1e999}"#,
        r#"{"folio":1.5,"estado":null}"#,
        r#"{"tramos":[{"origen":"A"},{"descarga_real":1.5}]}"#,
        // Una clave repetida, sea la reservada u otra.
        r#"{"estado":"privado","estado":"completado"}"#,
        r#"{"folio":"A","folio":"B","notas":"privado"}"#,
        r#"{"tramos":[{"vacio_real":"2026-12-16","vacio_real":null}]}"#,
        r#"{"tramos":[{"estado":null}],"tramos":[]}"#,
        // Escrita con escapes es la misma clave.
        r#"{"\u0067ps_estado":1.5}"#,
    ] {
        for (metodo, ruta) in RUTAS.iter().chain(&catalogos) {
            assert_eq!(
                responde(metodo, ruta, cuerpo).await,
                (403, "sin_permiso".to_owned()),
                "{metodo} {ruta} {cuerpo}"
            );
        }
    }
    // Sin un campo reservado, o si ni siquiera es JSON, sigue siendo 400.
    for cuerpo in [
        r#"{"folio":1.5}"#,
        r#"{"folio":"privado","folio":"B"}"#,
        r#"{"estado":1.5"#,
        r#"{"estado":1.5}}"#,
        r#"["estado"]"#,
        r#"{"folio":{"estado":1.5}}"#,
    ] {
        for (metodo, ruta) in RUTAS.iter().chain(&catalogos) {
            assert_eq!(
                responde(metodo, ruta, cuerpo).await,
                (400, "datos_invalidos".to_owned()),
                "{metodo} {ruta} {cuerpo}"
            );
        }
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
            "SELECT tracker_prog_actualizar_despacho(3000, 2000, '{{folio}}', 'X-1', {textos}, \
             {horas}, '[]', now())"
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

/// Un texto de una consulta de una fila, en esa transacción.
async fn dato(tx: &mut Transaction<'_, Postgres>, sql: &str) -> Option<String> {
    sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_one(&mut **tx)
        .await
        .unwrap_or_else(|error| panic!("{error}: {sql}"))
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r48_la_api_no_puede_crear_tablas_temporales(pool: PgPool) {
    montar(&pool).await;
    for usuario in [Some(LECTOR_BAJIO), Some(EDITOR_BAJIO), Some(ADMIN), None] {
        let mut tx = como(&pool, usuario).await;
        assert_eq!(
            intentar(
                &mut tx,
                "CREATE TEMP TABLE accesos_efectivos (usuario_id bigint)"
            )
            .await,
            Err("42501".to_owned()),
            "{usuario:?}"
        );
    }
    // Ni los dueños de las funciones, que corren con sus permisos.
    let con_permiso = filas(
        &pool,
        "SELECT rolname FROM pg_roles \
          WHERE rolname LIKE 'tracker\\_%' AND NOT rolsuper \
            AND oid <> (SELECT datdba FROM pg_database WHERE datname = current_database()) \
            AND has_database_privilege(oid, current_database(), 'TEMPORARY')",
    )
    .await;
    assert_eq!(con_permiso, Vec::<Value>::new());
}

/// La reproducción de la revisión: un `cliente_lector` con SQL directo pone
/// delante de las tablas reales otras temporales con el mismo nombre.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r48_una_tabla_temporal_no_engana_a_las_guardas(pool: PgPool) {
    con_un_viaje(&pool).await;
    ejecutar(
        &pool,
        "INSERT INTO despacho_origen_destino (id, folio, unidad, fecha_programada)
         SELECT 800, d.folio, u.economico, d.fecha_programada
           FROM despachos d JOIN unidades u ON u.id = d.unidad_id WHERE d.id = 3000;
         -- Como si alguien devolviera el permiso: queda el search_path.
         DO $$ BEGIN
             EXECUTE format('GRANT TEMPORARY ON DATABASE %I TO tracker_app', current_database());
         END $$;",
    )
    .await;
    let antes = foto(&pool).await;
    let huella = "SELECT tracker_huella_papelera(1000, true, '{2000}', '{3000}')";
    let verdadera = dato(&mut como(&pool, Some(MONITORISTA)).await, huella).await;
    assert!(verdadera.is_some());

    for falso in ["cliente_editor", "admin"] {
        let mut tx = como(&pool, Some(LECTOR_BAJIO)).await;
        sqlx::raw_sql(AssertSqlSafe(format!(
            "CREATE TEMP TABLE accesos_efectivos AS
                SELECT {LECTOR_BAJIO}::bigint AS usuario_id, true AS activo,
                       '{falso}'::rol_usuario AS rol_efectivo;
             CREATE TEMP TABLE usuario_clientes AS
                SELECT {LECTOR_BAJIO}::bigint AS usuario_id, unnest('{{1,2}}'::bigint[]) AS cliente_id;
             CREATE TEMP TABLE clientes AS SELECT unnest('{{1,2}}'::bigint[]) AS id, true AS activo;
             CREATE TEMP TABLE vinculos_clerk AS
                SELECT {LECTOR_BAJIO}::bigint AS usuario_id, 'user_falso'::text AS clerk_user_id;
             GRANT SELECT ON accesos_efectivos, usuario_clientes, clientes, vinculos_clerk TO PUBLIC;"
        )))
        .execute(&mut *tx)
        .await
        .unwrap();
        // Sin esto la prueba pasaría aunque las temporales no sirvieran.
        assert_eq!(
            dato(&mut tx, "SELECT rol_efectivo::text FROM accesos_efectivos").await,
            Some(falso.to_owned())
        );
        for (sql, esperado) in [
            ("SELECT tracker_rol_actual()::text", Some("cliente_lector")),
            ("SELECT tracker_clientes_del_usuario()::text", Some("{2}")),
            ("SELECT tracker_es_monitoreo()::text", Some("false")),
            (
                "SELECT count(*)::text FROM tracker_acceso_por_clerk('user_falso')",
                Some("0"),
            ),
            (huella, None),
        ] {
            assert_eq!(
                dato(&mut tx, sql).await.as_deref(),
                esperado,
                "{falso}: {sql}"
            );
        }
        for sql in [
            "SELECT tracker_prog_insertar_viaje(1, 101, 'X-1', '2026-12-18', '2026-12-18')",
            "SELECT tracker_prog_insertar_viaje(2, 201, 'X-1', '2026-12-18', '2026-12-18')",
            "SELECT tracker_prog_actualizar_folio(1000, 'X-1')",
            "INSERT INTO unidades (cliente_id, economico) VALUES (1, 'X-1')",
            "INSERT INTO unidades (cliente_id, economico) VALUES (2, 'X-1')",
            "UPDATE viaje_tramos SET salida_patio_real = now() WHERE id = 2000",
        ] {
            let resultado = intentar(&mut tx, sql).await;
            assert!(
                resultado == Err("42501".to_owned()) || resultado == Ok(0),
                "{falso}: {sql}: {resultado:?}"
            );
        }
    }

    // Lo mismo con las tablas que leen las otras dos guardas.
    let mut tx = como(&pool, Some(LECTOR_BAJIO)).await;
    sqlx::raw_sql(
        "CREATE TEMP TABLE despacho_origen_destino AS
            SELECT 900::bigint AS id, NULL::bigint AS cliente_id, NULL::bigint AS despacho_id,
                   'F-1'::text AS folio, date '2026-12-16' AS fecha_programada, 'B-201'::text AS unidad;
         CREATE TEMP TABLE despachos AS
            SELECT 900::bigint AS id, 2::bigint AS cliente_id, 900::bigint AS unidad_id,
                   'F-1'::text AS folio, date '2026-12-16' AS fecha_programada;
         CREATE TEMP TABLE unidades AS
            SELECT 900::bigint AS id, 2::bigint AS cliente_id, 'B-201'::text AS economico;
         GRANT SELECT ON despacho_origen_destino, despachos, unidades TO PUBLIC;",
    )
    .execute(&mut *tx)
    .await
    .unwrap();
    for (id, esperado) in [(800, "true"), (900, "false")] {
        assert_eq!(
            dato(
                &mut tx,
                &format!("SELECT tracker_origen_visible({id}, '{{2}}')::text")
            )
            .await
            .as_deref(),
            Some(esperado),
            "origen {id}"
        );
    }
    drop(tx);
    let mut tx = como(&pool, Some(MONITORISTA)).await;
    sqlx::raw_sql("CREATE TEMP TABLE viajes AS SELECT * FROM public.viajes WHERE false")
        .execute(&mut *tx)
        .await
        .unwrap();
    assert_eq!(dato(&mut tx, huella).await, verdadera);
    drop(tx);
    assert_eq!(foto(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r48_toda_funcion_con_permisos_ajenos_busca_al_final_en_pg_temp(pool: PgPool) {
    // Sin nombrar pg_temp, PostgreSQL lo busca antes que nada. Las guardas
    // sin SECURITY DEFINER cuentan igual: deciden qué ve y qué escribe la API.
    let funciones = |condicion: &str| {
        format!(
            "SELECT p.oid::regprocedure::text AS funcion FROM pg_proc p \
              WHERE p.pronamespace = 'public'::regnamespace \
                AND (p.prosecdef OR p.proname LIKE 'tracker\\_%') \
                AND NOT EXISTS (SELECT FROM pg_depend d WHERE d.classid = 'pg_proc'::regclass \
                                   AND d.objid = p.oid AND d.deptype = 'e') \
                AND {condicion} ORDER BY 1"
        )
    };
    let sin_cerrar = filas(
        &pool,
        &funciones(
            "NOT EXISTS (SELECT FROM unnest(p.proconfig) c \
               WHERE c LIKE 'search\\_path=%' AND c LIKE '%, pg\\_temp')",
        ),
    )
    .await;
    assert_eq!(sin_cerrar, Vec::<Value>::new());
    assert!(filas(&pool, &funciones("p.prosecdef")).await.len() > 20);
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

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r48_editor_no_puede_dar_de_baja_una_unidad_por_sql(pool: PgPool) {
    con_un_viaje(&pool).await;
    let mut tx = como(&pool, Some(EDITOR_BAJIO)).await;
    // El portal solo reactiva unidades; la baja por SQL directo no pasa la
    // política ni siquiera de una unidad de su cliente.
    assert_eq!(
        intentar(&mut tx, "UPDATE unidades SET activo = false WHERE id = 201").await,
        Err("42501".to_owned())
    );
    // Reactivar una unidad inactiva del cliente sí sigue permitido.
    assert_eq!(
        intentar(&mut tx, "UPDATE unidades SET activo = true WHERE id = 204").await,
        Ok(1)
    );
    drop(tx);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r48_evento_portal_rechaza_despacho_de_otro_folio_y_viaje_en_catalogos(pool: PgPool) {
    con_un_viaje(&pool).await;
    // Otro viaje del mismo cliente y unidad, con el tramo 1 y otro folio:
    // su evento no puede apuntar al despacho del primer viaje.
    ejecutar(
        &pool,
        "INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio, estado, created_by_usuario_id) \
         VALUES (1002, 2, 201, 'F-2', '2026-12-18', 'en_curso', 5)",
    )
    .await;
    let mut tx = como(&pool, Some(EDITOR_BAJIO)).await;
    let despacho_ajeno = format!(
        "INSERT INTO bitacora_eventos (operacion_id, actor_id, actor_nombre, accion, entidad, \
             entidad_id, cliente_id, viaje_id, folio, tramo_numero) \
         SELECT gen_random_uuid(), u.id, u.nombre, 'despacho_creado', 'despacho', 3000, \
             2, 1002, 'F-2', 1 \
           FROM usuarios u WHERE u.id = {EDITOR_BAJIO}"
    );
    assert_eq!(
        intentar(&mut tx, &despacho_ajeno).await,
        Err("42501".to_owned()),
        "despacho de otro folio: {despacho_ajeno}"
    );
    // Un evento de catálogo no puede colgarse de un viaje.
    let catalogo_con_viaje = format!(
        "INSERT INTO bitacora_eventos (operacion_id, actor_id, actor_nombre, accion, entidad, \
             entidad_id, cliente_id, viaje_id, folio, tramo_numero) \
         SELECT gen_random_uuid(), u.id, u.nombre, 'unidad_creada', 'unidad', 201, \
             2, 1000, 'F-1', 1 \
           FROM usuarios u WHERE u.id = {EDITOR_BAJIO}"
    );
    assert_eq!(
        intentar(&mut tx, &catalogo_con_viaje).await,
        Err("42501".to_owned()),
        "catálogo con viaje: {catalogo_con_viaje}"
    );
    drop(tx);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r48_funciones_prog_rechazan_folio_vacio_o_duplicado(pool: PgPool) {
    con_un_viaje(&pool).await;
    let mut tx = como(&pool, Some(EDITOR_BAJIO)).await;
    for sql in [
        "SELECT tracker_prog_insertar_viaje(2, 201, '   ', '2026-12-18', '2026-12-18')",
        "SELECT tracker_prog_actualizar_folio(1000, '   ')",
    ] {
        assert_eq!(
            intentar(&mut tx, sql).await,
            Err("23514".to_owned()),
            "folio vacío: {sql}"
        );
    }
    assert_eq!(
        intentar(
            &mut tx,
            "SELECT tracker_prog_insertar_viaje(2, 201, ' f-1 ', '2026-12-18', '2026-12-18')"
        )
        .await,
        Err("23505".to_owned()),
        "folio duplicado del F-1 vigente"
    );
    drop(tx);
}

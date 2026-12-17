//! Guardas de las rutas de importación e informes (migracion-importar-informes,
//! R1–R3, R6): la matriz completa de sesión, rol, doble factor y fase tomada
//! del contrato OpenAPI, la fase que se apaga entre la guarda y la escritura, y
//! las cabeceras del envío.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use comun::lectura::{
    ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, SIN_CLIENTES, escenario,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const CLAVE_FASE: i64 = 0x7472_6163_6b66_6173;

/// Las rutas de importación e informes del contrato publicado.
fn rutas_del_contrato() -> Vec<(Method, String)> {
    let ruta = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../web/src/lib/api/openapi.json"
    );
    let contrato: Value =
        serde_json::from_str(&std::fs::read_to_string(ruta).expect("falta openapi.json")).unwrap();
    let mut rutas = Vec::new();
    for (camino, metodos) in contrato["paths"].as_object().unwrap() {
        if !(camino.starts_with("/api/v2/importaciones") || camino.starts_with("/api/v2/informes"))
        {
            continue;
        }
        for metodo in metodos.as_object().unwrap().keys() {
            let metodo = match metodo.as_str() {
                "get" => Method::GET,
                "post" => Method::POST,
                "put" => Method::PUT,
                "delete" => Method::DELETE,
                _ => continue,
            };
            rutas.push((metodo, camino.replace("{id}", "1")));
        }
    }
    rutas.sort_by(|a, b| (a.1.as_str(), a.0.as_str()).cmp(&(b.1.as_str(), b.0.as_str())));
    rutas
}

/// Lo que cambia por ruta: quién entra y si exige la fase.
struct Caso {
    importacion: bool,
    escritura: bool,
}

fn caso_de(metodo: &Method, ruta: &str) -> Caso {
    Caso {
        importacion: ruta.starts_with("/api/v2/importaciones"),
        escritura: *metodo != Method::GET,
    }
}

/// Un cuerpo inválido a propósito: si un rechazo no llega antes que él, el
/// estado esperado (401/403/503) no aparece.
fn cuerpo_invalido(metodo: &Method, ruta: &str) -> Option<(String, &'static str)> {
    if *metodo == Method::GET || *metodo == Method::DELETE {
        return None;
    }
    if ruta.contains("/hojas") || ruta.contains("/vistas-previas") {
        Some((
            "no-es-multipart".to_owned(),
            "multipart/form-data; boundary=x",
        ))
    } else {
        Some(("{}".to_owned(), "application/json"))
    }
}

async fn enviar(
    api: &Api,
    metodo: Method,
    ruta: &str,
    token: Option<&str>,
    cuerpo: Option<(String, &str)>,
) -> (StatusCode, String) {
    let mut constructor = Request::builder().method(metodo.clone()).uri(ruta);
    if let Some(token) = token {
        constructor = constructor.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    if let Some((_, tipo)) = &cuerpo {
        constructor = constructor.header(header::CONTENT_TYPE, *tipo);
    }
    let body = cuerpo
        .map(|(texto, _)| Body::from(texto))
        .unwrap_or(Body::empty());
    let respuesta = api
        .app
        .clone()
        .oneshot(constructor.body(body).unwrap())
        .await
        .unwrap();
    let estado = respuesta.status();
    let bytes = axum::body::to_bytes(respuesta.into_body(), usize::MAX)
        .await
        .unwrap();
    (estado, String::from_utf8_lossy(&bytes).into_owned())
}

fn paso(estado: StatusCode) -> bool {
    !matches!(
        estado,
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::SERVICE_UNAVAILABLE
    )
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_r2_r3_la_matriz_de_cada_ruta_del_contrato(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    sqlx::raw_sql("SELECT tracker_cambiar_fase(true, 'matriz')")
        .execute(&pool)
        .await
        .unwrap();

    let rutas = rutas_del_contrato();
    assert!(rutas.len() >= 12, "solo {} rutas", rutas.len());

    for (metodo, ruta) in &rutas {
        let caso = caso_de(metodo, ruta);
        let cuerpo = cuerpo_invalido(metodo, ruta);
        let con = |descripcion: &str, estado: StatusCode| {
            format!("{metodo} {ruta} {descripcion}: {estado}")
        };

        // Sin sesión: siempre 401.
        let (estado, texto) = enviar(&api, metodo.clone(), ruta, None, cuerpo.clone()).await;
        assert_eq!(
            estado,
            StatusCode::UNAUTHORIZED,
            "{}: {texto}",
            con("sin sesión", estado)
        );

        // Admin sin doble factor: 403.
        let sin_factor = api.token_de(ADMIN, false);
        let (estado, texto) = enviar(
            &api,
            metodo.clone(),
            ruta,
            Some(&sin_factor),
            cuerpo.clone(),
        )
        .await;
        assert_eq!(
            estado,
            StatusCode::FORBIDDEN,
            "{}: {texto}",
            con("sin 2FA", estado)
        );
        assert!(texto.contains("doble_factor_requerido"), "{texto}");

        // Roles.
        let admin = api.token_de(ADMIN, true);
        for (usuario, token, permitido) in [
            (
                MONITORISTA,
                api.token_de(MONITORISTA, true),
                !caso.importacion,
            ),
            (
                EDITOR_BAJIO,
                api.token_de(EDITOR_BAJIO, true),
                !caso.importacion && !caso.escritura,
            ),
            (
                LECTOR_BAJIO,
                api.token_de(LECTOR_BAJIO, true),
                !caso.importacion && !caso.escritura,
            ),
        ] {
            let (estado, texto) =
                enviar(&api, metodo.clone(), ruta, Some(&token), cuerpo.clone()).await;
            if permitido {
                assert!(
                    paso(estado),
                    "{}: {texto}",
                    con(&format!("usuario {usuario}"), estado)
                );
            } else {
                assert_eq!(
                    estado,
                    StatusCode::FORBIDDEN,
                    "{}: {texto}",
                    con(&format!("usuario {usuario}"), estado)
                );
            }
        }
        let (estado, texto) =
            enviar(&api, metodo.clone(), ruta, Some(&admin), cuerpo.clone()).await;
        assert!(paso(estado), "{}: {texto}", con("admin", estado));

        // Cliente sin asignación: sin rol efectivo, 403 sin_acceso.
        let sin_clientes = api.token_de(SIN_CLIENTES, true);
        let (estado, texto) = enviar(
            &api,
            metodo.clone(),
            ruta,
            Some(&sin_clientes),
            cuerpo.clone(),
        )
        .await;
        assert_eq!(
            estado,
            StatusCode::FORBIDDEN,
            "{}: {texto}",
            con("sin asignación", estado)
        );
        assert!(texto.contains("sin_acceso"), "{texto}");

        // Fase apagada: las escrituras 503; las lecturas siguen.
        sqlx::raw_sql("SELECT tracker_cambiar_fase(false, 'matriz')")
            .execute(&pool)
            .await
            .unwrap();
        let (estado, texto) =
            enviar(&api, metodo.clone(), ruta, Some(&admin), cuerpo.clone()).await;
        if caso.escritura {
            assert_eq!(
                estado,
                StatusCode::SERVICE_UNAVAILABLE,
                "{}: {texto}",
                con("fase apagada", estado)
            );
            assert!(texto.contains("solo_lectura"), "{texto}");
        } else {
            assert!(
                paso(estado),
                "{}: {texto}",
                con("lectura con fase apagada", estado)
            );
        }
        sqlx::raw_sql("SELECT tracker_cambiar_fase(true, 'matriz')")
            .execute(&pool)
            .await
            .unwrap();
    }
    // Fase ilegible (sin fila): las escrituras 503, con el mismo escenario.
    sqlx::raw_sql("DELETE FROM capacidad_escritura")
        .execute(&pool)
        .await
        .unwrap();
    let admin = api.token_de(ADMIN, true);
    for (metodo, ruta) in rutas_del_contrato() {
        if caso_de(&metodo, &ruta).escritura {
            let (estado, texto) = enviar(
                &api,
                metodo.clone(),
                &ruta,
                Some(&admin),
                cuerpo_invalido(&metodo, &ruta),
            )
            .await;
            assert_eq!(
                estado,
                StatusCode::SERVICE_UNAVAILABLE,
                "{metodo} {ruta}: {texto}"
            );
        }
    }
}

/// La fase se apaga entre la guarda (extractor) y la escritura (dentro de la
/// transacción): el relee de `confirmar_escritura` manda y no queda nada.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_la_fase_apagada_entre_la_guarda_y_la_escritura_no_deja_nada(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    sqlx::raw_sql("SELECT tracker_cambiar_fase(true, 'carrera')")
        .execute(&pool)
        .await
        .unwrap();
    let admin = api.token_de(ADMIN, true);
    let cuerpo = cuerpo_valido("Plantilla carrera");

    // Una transacción sostiene el lado exclusivo del bloqueo de fase.
    let mut bloqueo = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(CLAVE_FASE)
        .execute(&mut *bloqueo)
        .await
        .unwrap();

    let peticion = {
        let app = api.app.clone();
        let admin = admin.clone();
        let cuerpo = cuerpo.clone();
        tokio::spawn(async move {
            let peticion = Request::builder()
                .method(Method::PUT)
                .uri("/api/v2/importaciones/plantillas")
                .header(header::AUTHORIZATION, format!("Bearer {admin}"))
                .header(header::CONTENT_TYPE, "application/json")
                .header("Idempotency-Key", "a90dc550-2379-48db-8b8c-0000000000b1")
                .body(Body::from(cuerpo))
                .unwrap();
            app.oneshot(peticion).await.unwrap()
        })
    };

    // Hasta que la petición espera el bloqueo de fase.
    let mut espera = false;
    for _ in 0..600 {
        espera = sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND NOT granted \
                AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
        )
        .fetch_one(&pool)
        .await
        .unwrap()
            > 0;
        if espera {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert!(espera, "la petición no tomó el bloqueo de fase");

    // Con el bloqueo tomado, la fase se apaga y se confirma.
    sqlx::query("UPDATE capacidad_escritura SET encendida = false")
        .execute(&mut *bloqueo)
        .await
        .unwrap();
    bloqueo.commit().await.unwrap();

    let respuesta = peticion.await.unwrap();
    assert_eq!(respuesta.status(), StatusCode::SERVICE_UNAVAILABLE);
    let guardadas: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM import_plantillas_excel WHERE nombre = 'Plantilla carrera'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(guardadas, 0, "quedó escrita la plantilla");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_cabeceras_de_envio(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    sqlx::raw_sql("SELECT tracker_cambiar_fase(true, 'envios')")
        .execute(&pool)
        .await
        .unwrap();
    let admin = api.token_de(ADMIN, true);
    let cuerpo = cuerpo_valido("Plantilla cabeceras");
    let ruta = "/api/v2/importaciones/plantillas";
    let con = |cabeceras: &[(&str, &str)], cuerpo: &str| {
        let mut constructor = Request::builder()
            .method(Method::PUT)
            .uri(ruta)
            .header(header::AUTHORIZATION, format!("Bearer {admin}"))
            .header(header::CONTENT_TYPE, "application/json");
        for (nombre, valor) in cabeceras {
            constructor = constructor.header(*nombre, *valor);
        }
        constructor.body(Body::from(cuerpo.to_owned())).unwrap()
    };

    // Clave repetida.
    let respuesta = api
        .app
        .clone()
        .oneshot(con(
            &[
                ("Idempotency-Key", "a90dc550-2379-48db-8b8c-0000000000b2"),
                ("Idempotency-Key", "a90dc550-2379-48db-8b8c-0000000000b3"),
            ],
            &cuerpo,
        ))
        .await
        .unwrap();
    assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);

    // Clave que no es UUID.
    let respuesta = api
        .app
        .clone()
        .oneshot(con(&[("Idempotency-Key", "no-es-uuid")], &cuerpo))
        .await
        .unwrap();
    assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);

    // Misma clave con otro contenido: 409.
    let clave = "a90dc550-2379-48db-8b8c-0000000000b4";
    let primera = api
        .app
        .clone()
        .oneshot(con(&[("Idempotency-Key", clave)], &cuerpo))
        .await
        .unwrap();
    assert!(primera.status().is_success(), "{}", primera.status());
    let otra = cuerpo_valido("Otra plantilla");
    let segunda = api
        .app
        .clone()
        .oneshot(con(&[("Idempotency-Key", clave)], &otra))
        .await
        .unwrap();
    assert_eq!(segunda.status(), StatusCode::CONFLICT);
}

fn cuerpo_valido(nombre: &str) -> String {
    json!({
        "cliente_id": 2,
        "nombre": nombre,
        "encabezados": ["Folio", "Unidad", "Operador", "Fecha", "Origen", "Destino",
                        "Salida", "Carga", "SalidaCarga", "Descarga"],
        "mapeo": {
            "folio": "Folio", "unidad": "Unidad", "operador": "Operador",
            "fecha_inicio": "Fecha", "origen": "Origen", "destino": "Destino",
            "salida_patio": "Salida", "cita_carga": "Carga",
            "salida_carga": "SalidaCarga", "descarga_programada": "Descarga",
        },
    })
    .to_string()
}

// ── Semilla de informes y libro de importación ─────────────────────────

fn fila_interna(viaje: i64, numero: i64, folio: &str, economico: &str) -> Value {
    json!({
        "viaje_id": viaje, "folio": folio, "economico": economico,
        "cliente": "Logística Bajío", "cliente_id": 2,
        "tramo_numero": numero, "ruta": "León → Celaya", "origen": "León", "destino": "Celaya",
        "estado": "en_curso", "categoria": "EnCurso",
        "salida_patio": 1797000000_i64, "requiere_regreso_origen": false, "incidencias": 1,
    })
}

/// Copia nativa del administrador, como en `informes_huecos.rs`.
async fn sembrar_nativa(pool: &PgPool, version: &str) -> i64 {
    let filas = vec![fila_interna(5, 1, "LB-0202", "LB-201")];
    let interno = json!({
        "hora_calculo": 1797000000_i64, "version_consulta": "versemilla",
        "indicadores": {"total_tramos": 1, "a_tiempo": 0, "con_retraso": 0, "en_curso": 1,
                        "pendientes": 0, "cancelados": 0},
        "total_incidencias": 1, "tipos_incidencia": [["Demora", 1]], "filas": filas,
    })
    .to_string();
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO informes_guardados (cliente_id, created_by_usuario_id, titulo, fecha_despacho, \
            total_despachos, a_tiempo, con_retraso, en_ruta, programados, total_incidencias, \
            datos_informe) VALUES (2, $1, 'Copia', '2026-12-01', 1, 0, 0, 1, 0, 1, $2) RETURNING id",
    )
    .bind(ADMIN)
    .bind(&interno)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO informes_control (informe_id, nativo, autor_id, autor_nombre, cliente_id, desde, \
            hasta, filtros, unidad_id, economicos, version, cancelados, calculado_en, creado_en, \
            actualizado_en) VALUES ($1, true, $2, 'Admin', 2, '2026-12-01', '2026-12-31', \
            '{}'::jsonb, 201, '{}', $3, 0, now(), now(), now())",
    )
    .bind(id)
    .bind(ADMIN)
    .bind(version)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO informes_proyeccion (informe_id, cliente_id, desde, hasta, version, creado_en, \
            total_tramos, a_tiempo, con_retraso, en_ruta, programados, cancelados, total_incidencias, \
            detalle, unidad_id, economicos) VALUES ($1, 2, '2026-12-01', '2026-12-31', $2, now(), \
            1, 0, 0, 1, 0, 0, 1, '{\"filas\": []}'::jsonb, 201, '{}')",
    )
    .bind(id)
    .bind(version)
    .execute(pool)
    .await
    .unwrap();
    id
}

const ENCABEZADOS_DEL_LIBRO: [&str; 10] = [
    "Folio",
    "Unidad",
    "Operador",
    "Fecha inicio",
    "Origen",
    "Destino",
    "Salida de patio",
    "Cita de carga",
    "Salida de carga",
    "Descarga programada",
];

fn libro_de_una_fila() -> Vec<u8> {
    use comun::importar::{C, Libro, hoja};
    let mut todas = vec![
        ENCABEZADOS_DEL_LIBRO
            .iter()
            .map(|t| C::from(*t))
            .collect::<Vec<C>>(),
    ];
    todas.push(
        [
            "IMP-100",
            "LB-201",
            "Carlos Ramírez Vega",
            "2026-12-16",
            "Patio León",
            "Celaya",
            "06:00",
            "07:00",
            "08:00",
            "12:00",
        ]
        .iter()
        .map(|t| C::from(*t))
        .collect(),
    );
    Libro::nuevo(&[("Viajes", hoja(&todas))]).bytes()
}

fn opciones_de_importacion() -> Value {
    json!({
        "cliente_id": 2, "hoja": "Viajes", "fila_encabezado": 1,
        "mapeo": {
            "folio": "Folio", "unidad": "Unidad", "operador": "Operador",
            "fecha_inicio": "Fecha inicio", "origen": "Origen", "destino": "Destino",
            "salida_patio": "Salida de patio", "cita_carga": "Cita de carga",
            "salida_carga": "Salida de carga", "descarga_programada": "Descarga programada",
        },
        "columnas": null, "filtro_fecha": null, "plantilla_id": null, "version_plantilla": null,
    })
}

// ── Montaje de la carrera de fase ──────────────────────────────────────

fn peticion_json(
    metodo: Method,
    ruta: &str,
    token: &str,
    cabeceras: &[(&str, &str)],
    cuerpo: Option<&str>,
) -> Request<Body> {
    let mut constructor = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
    if cuerpo.is_some() {
        constructor = constructor.header(header::CONTENT_TYPE, "application/json");
    }
    for (nombre, valor) in cabeceras {
        constructor = constructor.header(*nombre, *valor);
    }
    constructor
        .body(
            cuerpo
                .map(|c| Body::from(c.to_owned()))
                .unwrap_or(Body::empty()),
        )
        .unwrap()
}

fn peticion_multipart(
    ruta: &str,
    token: &str,
    libro: &[u8],
    opciones: &Value,
    clave: &str,
    version: Option<&str>,
) -> Request<Body> {
    use comun::importar::{cuerpo_multipart, partes};
    let cuerpo = cuerpo_multipart(&partes(libro, opciones.to_string().as_bytes()));
    let mut constructor = Request::builder()
        .method(Method::POST)
        .uri(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        // El límite es el de `comun::importar`, que no lo publica.
        .header(
            header::CONTENT_TYPE,
            "multipart/form-data; boundary=limite-de-prueba",
        )
        .header("Idempotency-Key", clave);
    if let Some(version) = version {
        constructor = constructor.header("If-Match", format!("\"{version}\""));
    }
    constructor.body(Body::from(cuerpo)).unwrap()
}

/// Retiene la fase, lanza la petición, espera a que se bloquee, apaga la fase y
/// la confirma: el relee de la transacción tiene que rechazarla.
async fn carrera(api: &Api, pool: &PgPool, peticion: Request<Body>) -> (StatusCode, String) {
    sqlx::raw_sql("SELECT tracker_cambiar_fase(true, 'carrera')")
        .execute(pool)
        .await
        .unwrap();
    let mut bloqueo = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(CLAVE_FASE)
        .execute(&mut *bloqueo)
        .await
        .unwrap();
    let tarea = {
        let app = api.app.clone();
        tokio::spawn(async move { app.oneshot(peticion).await.unwrap() })
    };
    let mut espera = false;
    for _ in 0..800 {
        espera = sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND NOT granted \
                AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
        )
        .fetch_one(pool)
        .await
        .unwrap()
            > 0;
        if espera {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert!(espera, "la petición no tomó el bloqueo de fase");
    sqlx::query("UPDATE capacidad_escritura SET encendida = false")
        .execute(&mut *bloqueo)
        .await
        .unwrap();
    bloqueo.commit().await.unwrap();
    let respuesta = tarea.await.unwrap();
    let estado = respuesta.status();
    let bytes = axum::body::to_bytes(respuesta.into_body(), usize::MAX)
        .await
        .unwrap();
    (estado, String::from_utf8_lossy(&bytes).into_owned())
}

async fn contar(pool: &PgPool, consulta: &'static str) -> i64 {
    sqlx::query_scalar(consulta).fetch_one(pool).await.unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_la_fase_se_apaga_entre_la_guarda_y_la_escritura_en_las_demas_rutas(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let admin = api.token_de(ADMIN, true);
    let clave = |n: u32| format!("b90dc550-2379-48db-8b8c-{n:012x}");

    let recibos = contar(&pool, "SELECT count(*) FROM recibos_escritura").await;
    let copias = contar(&pool, "SELECT count(*) FROM informes_guardados").await;

    // POST /informes.
    let cuerpo = json!({
        "titulo": "Carrera", "cliente_id": 2, "desde": "2026-12-16",
        "hasta": "2026-12-16", "version_consulta": "x",
    })
    .to_string();
    let (estado, texto) = carrera(
        &api,
        &pool,
        peticion_json(
            Method::POST,
            "/api/v2/informes",
            &admin,
            &[("Idempotency-Key", &clave(1))],
            Some(&cuerpo),
        ),
    )
    .await;
    assert_eq!(
        estado,
        StatusCode::SERVICE_UNAVAILABLE,
        "POST informes: {texto}"
    );
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM informes_guardados").await,
        copias
    );

    // PUT y DELETE sobre una copia del admin.
    let copia = sembrar_nativa(&pool, "vcopia").await;
    let cuerpo_del_put = json!({"titulo": "Otra", "cliente_id": 2, "desde": "2026-12-01",
                               "hasta": "2026-12-31", "version_consulta": "x"})
    .to_string();
    for (metodo, n) in [(Method::PUT, 2), (Method::DELETE, 3)] {
        let (estado, texto) = carrera(
            &api,
            &pool,
            peticion_json(
                metodo.clone(),
                &format!("/api/v2/informes/{copia}"),
                &admin,
                &[("Idempotency-Key", &clave(n)), ("If-Match", "\"vcopia\"")],
                if metodo == Method::PUT {
                    Some(cuerpo_del_put.as_str())
                } else {
                    None
                },
            ),
        )
        .await;
        assert_eq!(
            estado,
            StatusCode::SERVICE_UNAVAILABLE,
            "{metodo} informe {copia}: {texto}"
        );
    }
    let (version, retirado): (String, Option<String>) = sqlx::query_as(
        "SELECT version, retirado_en::text FROM informes_control WHERE informe_id = $1",
    )
    .bind(copia)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(version, "vcopia");
    assert!(retirado.is_none());

    // Vista previa y confirmación de importación.
    let libro = libro_de_una_fila();
    let opciones = opciones_de_importacion();
    let (estado, texto) = carrera(
        &api,
        &pool,
        peticion_multipart(
            "/api/v2/importaciones/vistas-previas",
            &admin,
            &libro,
            &opciones,
            &clave(4),
            None,
        ),
    )
    .await;
    assert_eq!(
        estado,
        StatusCode::SERVICE_UNAVAILABLE,
        "vista previa: {texto}"
    );
    // Ninguno de los rechazos dejó recibo.
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM recibos_escritura").await,
        recibos
    );

    // Una vista previa normal para tener su confirmación.
    sqlx::raw_sql("SELECT tracker_cambiar_fase(true, 'carrera')")
        .execute(&pool)
        .await
        .unwrap();
    let clave_previa = clave(5);
    let respuesta = api
        .multipart(comun::importar::Peticion {
            ruta: "/api/v2/importaciones/vistas-previas",
            token: Some(admin.clone()),
            clave: Some(clave_previa.as_str()),
            version: None,
            cuerpo: comun::importar::cuerpo_multipart(&comun::importar::partes(
                &libro,
                opciones.to_string().as_bytes(),
            )),
        })
        .await;
    assert_eq!(respuesta.estado, StatusCode::OK, "{}", respuesta.texto);
    let vista = respuesta.json();
    let lote = vista["lote_id"].as_i64().unwrap();
    let version_vista = vista["version"].as_str().unwrap().to_owned();
    let recibos_de_la_vista = contar(&pool, "SELECT count(*) FROM recibos_escritura").await;
    let viajes_antes = contar(&pool, "SELECT count(*) FROM viajes").await;
    let (estado, texto) = carrera(
        &api,
        &pool,
        peticion_multipart(
            &format!("/api/v2/importaciones/vistas-previas/{lote}/confirmaciones"),
            &admin,
            &libro,
            &opciones,
            &clave(6),
            Some(&version_vista),
        ),
    )
    .await;
    assert_eq!(
        estado,
        StatusCode::SERVICE_UNAVAILABLE,
        "confirmación: {texto}"
    );
    let estado_del_lote: String =
        sqlx::query_scalar("SELECT estado FROM import_lotes WHERE id = $1")
            .bind(lote)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_ne!(estado_del_lote, "importado");
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM viajes").await,
        viajes_antes,
        "la confirmación rechazada creó viajes"
    );
    // La confirmación rechazada tampoco dejó recibo.
    assert_eq!(
        contar(&pool, "SELECT count(*) FROM recibos_escritura").await,
        recibos_de_la_vista
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_cabecera_inventada_se_ignora_y_las_obligatorias_faltan_400(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    sqlx::raw_sql("SELECT tracker_cambiar_fase(true, 'cabeceras')")
        .execute(&pool)
        .await
        .unwrap();
    let admin = api.token_de(ADMIN, true);
    let ruta = "/api/v2/importaciones/plantillas";
    let clave = "c90dc550-2379-48db-8b8c-0000000000c1";
    let cuerpo = cuerpo_valido("Plantilla inventada");

    // Un encabezado inventado se ignora: la petición sigue funcionando.
    let respuesta = api
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri(ruta)
                .header(header::AUTHORIZATION, format!("Bearer {admin}"))
                .header(header::CONTENT_TYPE, "application/json")
                .header("Idempotency-Key", clave)
                .header("X-Inventada", "1")
                .body(Body::from(cuerpo.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(respuesta.status().is_success(), "{}", respuesta.status());

    // Falta la clave de repetición donde se exige.
    let respuesta = api
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri(ruta)
                .header(header::AUTHORIZATION, format!("Bearer {admin}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(cuerpo_valido("Otra sin clave")))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);

    // Falta If-Match donde la ruta lo exige: el árbol responde 400 (el
    // contrato debería decir cuál de los dos códigos es el suyo).
    let copia = sembrar_nativa(&pool, "vcopia").await;
    let respuesta = api
        .app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri(format!("/api/v2/informes/{copia}"))
                .header(header::AUTHORIZATION, format!("Bearer {admin}"))
                .header(header::CONTENT_TYPE, "application/json")
                .header("Idempotency-Key", "c90dc550-2379-48db-8b8c-0000000000c2")
                .body(Body::from(
                    json!({"titulo": "Otra", "cliente_id": 2, "desde": "2026-12-01",
                           "hasta": "2026-12-31", "version_consulta": "x"})
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(respuesta.status(), StatusCode::BAD_REQUEST);
}

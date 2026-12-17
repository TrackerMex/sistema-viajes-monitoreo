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
use serde_json::Value;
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
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_una_fase_ilegible_es_503_en_las_escrituras(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let admin = api.token_de(ADMIN, true);
    sqlx::raw_sql("DELETE FROM capacidad_escritura")
        .execute(&pool)
        .await
        .unwrap();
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

fn cuerpo_valido(nombre: &str) -> String {
    serde_json::json!({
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

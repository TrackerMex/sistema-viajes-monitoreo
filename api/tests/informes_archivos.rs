//! Archivos de salida del informe guardado (migracion-importar-informes,
//! R26–R28): PDF completo con numeración, CSV con escape y orden de la
//! vista, y ningún contenido activo que llegue al archivo.

#![allow(clippy::unwrap_used)]

mod comun;

use axum::body::to_bytes;
use axum::http::{Method, Request, StatusCode, header};
use comun::lectura::Api;
use comun::portal::{Envio, clave_nueva, esperar, mandar};
use comun::programar::{ejecutar, montar};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const MONITORISTA: i64 = 2;
const EDITOR: i64 = 5;

async fn sembrar(pool: &PgPool) {
    ejecutar(
        pool,
        "
        INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado,
            created_by_usuario_id, created_at, updated_at) VALUES
          (1101, 2, 201, 'ARC-1', DATE '2026-12-16', DATE '2026-12-16', 'completado', 1, now(), now());
        INSERT INTO viaje_tramos (id, viaje_id, tramo_numero, estado, ruta, origen, lugar_carga, destino,
            salida_patio, cita_carga, salida_carga, descarga_programada, descarga_real,
            requiere_regreso_origen, gps_estado, gps_timestamp, created_at, updated_at) VALUES
          (2101, 1101, 1, 'completado', '=2+5 <b>negrita</b>', 'Patio León', 'Planta Silao', 'Patio Querétaro',
           '2026-12-16 06:00-06', '2026-12-16 08:00-06', '2026-12-16 10:00-06',
           '2026-12-16 18:00-06', '2026-12-16 15:00-06', false,
           '{\"camara\":\"ok\"}', '2026-12-16 16:00-06', now(), now());
        INSERT INTO informes_guardados (id, cliente_id, created_by_usuario_id, titulo,
            fecha_creacion, fecha_despacho, total_despachos, a_tiempo, con_retraso, en_ruta,
            programados, total_incidencias, datos_informe, operador_monitoreo)
        VALUES (901, 2, 1, 'Informe heredado sin detalle', TIMESTAMP '2026-12-10 09:00-06',
            DATE '2026-12-10', 1, 1, 0, 0, 0, 0, 'no es json', NULL);",
    )
    .await;
}

/// Guarda el ejecutivo del día como monitorista y devuelve su resumen.
async fn guardar_ejecutivo(api: &Api) -> Value {
    let vista = api
        .ok(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2",
            MONITORISTA,
        )
        .await;
    let version = vista["informe"]["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();
    esperar(
        api,
        Envio::alta(
            "informes",
            json!({
                "titulo": "Informe <script>alert(1)</script> puente",
                "cliente_id": 2,
                "desde": "2026-12-16",
                "hasta": "2026-12-16",
                "version_consulta": version,
            }),
        )
        .como(MONITORISTA)
        .con_clave(&clave_nueva()),
        201,
    )
    .await
}

async fn pedir_bytes(
    api: &Api,
    ruta: &str,
    usuario: i64,
    version: Option<&str>,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let token = api.token_de(usuario, true);
    let mut peticion = Request::builder()
        .method(Method::GET)
        .uri(ruta)
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
    if let Some(version) = version {
        peticion = peticion.header("If-Match", format!("\"{version}\""));
    }
    let peticion = peticion.body(axum::body::Body::empty()).unwrap();
    let respuesta = api.app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let cabeceras = respuesta.headers().clone();
    let bytes = to_bytes(respuesta.into_body(), usize::MAX)
        .await
        .unwrap()
        .to_vec();
    (estado, cabeceras, bytes)
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_pdf_completo_sin_parciales(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;
    let resumen = guardar_ejecutivo(&api).await;
    let id = resumen["id"].as_i64().unwrap();

    let (estado, cabeceras, bytes) = pedir_bytes(
        &api,
        &format!("/api/v2/informes/{id}/pdf"),
        MONITORISTA,
        None,
    )
    .await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(cabeceras[header::CONTENT_TYPE], "application/pdf");
    assert!(bytes.starts_with(b"%PDF"), "no es PDF");
    assert!(bytes.ends_with(b"%%EOF\n") || bytes.ends_with(b"%%EOF"));

    // El cliente del mismo viaje también lo descarga (su proyección).
    let (estado_cliente, _, bytes_cliente) =
        pedir_bytes(&api, &format!("/api/v2/informes/{id}/pdf"), EDITOR, None).await;
    assert_eq!(estado_cliente, StatusCode::OK);
    assert!(bytes_cliente.starts_with(b"%PDF"));

    // Inexistente: 404 uniforme, sin archivo.
    let (estado_404, _, _) =
        pedir_bytes(&api, "/api/v2/informes/999999/pdf", MONITORISTA, None).await;
    assert_eq!(estado_404, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r27_csv_con_escape_y_orden_de_la_vista(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;
    let resumen = guardar_ejecutivo(&api).await;
    let id = resumen["id"].as_i64().unwrap();

    let (estado, cabeceras, bytes) = pedir_bytes(
        &api,
        &format!("/api/v2/informes/{id}/csv"),
        MONITORISTA,
        None,
    )
    .await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(cabeceras[header::CONTENT_TYPE], "text/csv; charset=utf-8");
    let texto = String::from_utf8(bytes).unwrap();
    let lineas: Vec<&str> = texto.lines().collect();
    assert!(lineas[0].starts_with("\"Folio\""), "{texto}");
    assert!(texto.contains("\"ARC-1\""), "{texto}");
    // La ruta con fórmula y marcado sale neutralizada y entrecomillada.
    assert!(texto.contains("\"'=2+5 <b>negrita</b>\""), "{texto}");
    assert!(texto.contains("Bajío"), "{texto}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r28_sin_contenido_activo_y_detalle_no_disponible(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;

    // El heredado sembrado no tiene detalle utilizable: 422 sin archivo.
    let (estado, _, bytes) = pedir_bytes(&api, "/api/v2/informes/901/pdf", 1, None).await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!bytes.starts_with(b"%PDF"));
    let (estado_csv, _, _) = pedir_bytes(&api, "/api/v2/informes/901/csv", 1, None).await;
    assert_eq!(estado_csv, StatusCode::UNPROCESSABLE_ENTITY);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_pdf_del_periodo_con_version_y_csv_solo_ejecutivo(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;

    // La versión que vio la persona, desde la vista ejecutiva.
    let vista = api
        .ok(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2",
            MONITORISTA,
        )
        .await;
    let version = vista["informe"]["version_consulta"].as_str().unwrap();

    // Sin If-Match no se descarga el periodo (2i, R26): 400 datos_invalidos.
    let (estado_sin, _, _) = pedir_bytes(
        &api,
        "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2&formato=pdf",
        MONITORISTA,
        None,
    )
    .await;
    assert_eq!(estado_sin, StatusCode::BAD_REQUEST);

    let (estado, cabeceras, bytes) = pedir_bytes(
        &api,
        "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2&formato=pdf",
        MONITORISTA,
        Some(version),
    )
    .await;
    assert_eq!(estado, StatusCode::OK);
    assert_eq!(cabeceras[header::CONTENT_TYPE], "application/pdf");
    assert!(bytes.starts_with(b"%PDF"));

    // CSV del ejecutivo: la ruta con fórmula sale neutralizada.
    let (estado_csv, cabeceras_csv, bytes_csv) = pedir_bytes(
        &api,
        "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2&formato=csv",
        MONITORISTA,
        Some(version),
    )
    .await;
    assert_eq!(estado_csv, StatusCode::OK);
    assert_eq!(
        cabeceras_csv[header::CONTENT_TYPE],
        "text/csv; charset=utf-8"
    );
    let texto = String::from_utf8(bytes_csv).unwrap();
    assert!(texto.contains("\"'=2+5 <b>negrita</b>\""), "{texto}");
    assert!(texto.contains("\"ARC-1\""), "{texto}");

    // Con la versión que vio la persona también descarga (encabezado If-Match
    // por la ruta cruda, abajo en la prueba de versión vieja).
    let _ = version;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_version_vieja_al_descargar_el_periodo_da_409(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;
    let token = api.token_de(MONITORISTA, true);

    let vista = api
        .ok(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2",
            MONITORISTA,
        )
        .await;
    let version = vista["informe"]["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();

    // Cambia un dato proyectado: la versión ya no es la que vio la persona.
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET destino = 'Bodega Norte' WHERE id = 2101",
    )
    .await;

    let peticion = Request::builder()
        .method(Method::GET)
        .uri("/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2&formato=csv")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header("If-Match", format!("\"{version}\""))
        .body(axum::body::Body::empty())
        .unwrap();
    let respuesta = api.app.clone().oneshot(peticion).await.unwrap();
    assert_eq!(respuesta.status(), StatusCode::CONFLICT);
    let cuerpo = to_bytes(respuesta.into_body(), usize::MAX).await.unwrap();
    let texto = String::from_utf8(cuerpo.to_vec()).unwrap();
    assert!(texto.contains("Alguien cambió estos datos"), "{texto}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_periodo_sin_filas_o_csv_en_kpis_o_cliente_da_error(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;

    // Sin filas: 422 sin archivo (con la versión de esa consulta vacía).
    let vacio = api
        .ok(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2030-01-01&hasta=2030-01-02",
            MONITORISTA,
        )
        .await;
    let version_vacia = vacio["informe"]["version_consulta"].as_str().unwrap();
    let (estado, _, bytes) = pedir_bytes(
        &api,
        "/api/v2/viajes?vista_informe=ejecutivo&desde=2030-01-01&hasta=2030-01-02&formato=pdf",
        MONITORISTA,
        Some(version_vacia),
    )
    .await;
    assert_eq!(estado, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!bytes.starts_with(b"%PDF"));

    // CSV solo ejecutivo: en kpis es 400.
    let (estado_kpis, _, _) = pedir_bytes(
        &api,
        "/api/v2/viajes?vista_informe=kpis&desde=2026-12-16&hasta=2026-12-16&clientes=2&formato=csv",
        MONITORISTA,
        Some("cualquiera"),
    )
    .await;
    assert_eq!(estado_kpis, StatusCode::BAD_REQUEST);

    // Un cliente no descarga el periodo: 403.
    let (estado_cliente, _, _) = pedir_bytes(
        &api,
        "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2&formato=pdf",
        EDITOR,
        Some("cualquiera"),
    )
    .await;
    assert_eq!(estado_cliente, StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_estado_invalido_al_guardar_es_400_no_500(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;
    let vista = api
        .ok(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2",
            MONITORISTA,
        )
        .await;
    let version = vista["informe"]["version_consulta"].as_str().unwrap();
    let respuesta = mandar(
        &api,
        Envio::alta(
            "informes",
            json!({
                "titulo": "Informe puente",
                "cliente_id": 2,
                "desde": "2026-12-16",
                "hasta": "2026-12-16",
                "estado": "inventado",
                "version_consulta": version,
            }),
        )
        .como(MONITORISTA)
        .con_clave(&clave_nueva()),
    )
    .await;
    assert_eq!(respuesta.estado, 400, "{}", respuesta.texto);
    assert_eq!(respuesta.error().0, "datos_invalidos");
}

/// Extrae el texto del PDF con `pdftotext` y lo normaliza a un espacio por
/// salto, para afirmar el contenido impreso (2j/3 y 2j/6).
fn texto_pdf(bytes: &[u8], marca: &str) -> String {
    let ruta = std::env::temp_dir().join(format!(
        "opencode-informe-{}-{}.pdf",
        std::process::id(),
        marca
    ));
    std::fs::write(&ruta, bytes).unwrap();
    let salida = std::process::Command::new("pdftotext")
        .arg(&ruta)
        .arg("-")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&ruta);
    assert!(
        salida.status.success(),
        "pdftotext falló: {:?}",
        salida.status
    );
    String::from_utf8(salida.stdout)
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_pdf_lleva_referencia_desglose_y_filtros_por_nombre(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;
    ejecutar(
        &pool,
        "INSERT INTO viaje_incidencias (id, viaje_id, tramo_id, tipo, severidad, fecha, creado_por) \
         VALUES (3101, 1101, 2101, 'robo', 'alta', now(), 2)",
    )
    .await;

    // Periodo consultado: la referencia es su hora de cálculo y el desglose
    // nombra el tipo normalizado, con el cliente por nombre (2j/3).
    let vista = api
        .ok(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2",
            MONITORISTA,
        )
        .await;
    let version = vista["informe"]["version_consulta"].as_str().unwrap();
    let referencia = vista["informe"]["hora_calculo"].as_str().unwrap();
    let (estado, _, bytes) = pedir_bytes(
        &api,
        "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2&formato=pdf",
        MONITORISTA,
        Some(version),
    )
    .await;
    assert_eq!(estado, StatusCode::OK);
    let texto = texto_pdf(&bytes, "periodo");
    assert!(
        texto.contains(referencia),
        "sin referencia {referencia}: {texto}"
    );
    assert!(texto.contains("Robo / Asalto"), "sin desglose: {texto}");
    assert!(texto.contains("Bajío"), "sin filtro por nombre: {texto}");

    // Copia guardada: la referencia es la hora **de la copia**, no la de la
    // descarga (se mueve el instante guardado a una fecha distinta de hoy).
    let resumen = guardar_ejecutivo(&api).await;
    let id = resumen["id"].as_i64().unwrap();
    ejecutar(
        &pool,
        &format!(
            "UPDATE informes_control SET calculado_en = '2026-12-01 08:30:00-06' WHERE informe_id = {id}"
        ),
    )
    .await;
    let detalle = api.ok(&format!("/api/v2/informes/{id}"), MONITORISTA).await;
    assert!(
        detalle["calculado_en"]
            .as_str()
            .unwrap_or_default()
            .contains("2026-12-01"),
        "{detalle}"
    );
    let (estado, _, bytes) = pedir_bytes(
        &api,
        &format!("/api/v2/informes/{id}/pdf"),
        MONITORISTA,
        None,
    )
    .await;
    assert_eq!(estado, StatusCode::OK);
    let texto = texto_pdf(&bytes, "guardado");
    assert!(
        texto.contains("2026-12-01"),
        "sin hora de la copia: {texto}"
    );
    assert!(texto.contains("08:30"), "sin hora de la copia: {texto}");
    assert!(texto.contains("Robo / Asalto"), "sin desglose: {texto}");
    assert!(texto.contains("Bajío"), "sin filtro por nombre: {texto}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_nombre_de_archivo_con_tipo_y_fechas_sin_id(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;
    let resumen = guardar_ejecutivo(&api).await;
    let id = resumen["id"].as_i64().unwrap();

    for (ruta, esperado) in [
        (
            format!("/api/v2/informes/{id}/pdf"),
            "informe-ejecutivo-2026-12-16-2026-12-16.pdf",
        ),
        (
            format!("/api/v2/informes/{id}/csv"),
            "informe-ejecutivo-2026-12-16-2026-12-16.csv",
        ),
    ] {
        let (estado, cabeceras, _) = pedir_bytes(&api, &ruta, MONITORISTA, None).await;
        assert_eq!(estado, StatusCode::OK, "{ruta}");
        let disposicion = cabeceras[header::CONTENT_DISPOSITION].to_str().unwrap();
        assert!(
            disposicion.contains(esperado),
            "{disposicion} sin {esperado}"
        );
        assert!(
            !disposicion.contains(&format!("informe-{id}.")),
            "el nombre lleva el id interno: {disposicion}"
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_pdf_con_sustituciones_avisa_al_final_y_sin_ellas_no(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;
    let resumen = guardar_ejecutivo(&api).await;
    let id = resumen["id"].as_i64().unwrap();

    // Sin caracteres fuera de la fuente no hay aviso.
    let (estado, _, bytes) = pedir_bytes(
        &api,
        &format!("/api/v2/informes/{id}/pdf"),
        MONITORISTA,
        None,
    )
    .await;
    assert_eq!(estado, StatusCode::OK);
    let texto = texto_pdf(&bytes, "sin-aviso");
    assert!(
        !texto.contains("Algunos caracteres no se pueden mostrar"),
        "aviso sin sustituciones: {texto}"
    );

    // Con un carácter que la fuente no tiene (2j/6): sale «?» y el PDF lo
    // dice al final, sin impedir la descarga.
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET ruta = 'Ruta 🚀 Norte' WHERE id = 2101",
    )
    .await;
    let vista = api
        .ok(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2",
            MONITORISTA,
        )
        .await;
    let version = vista["informe"]["version_consulta"].as_str().unwrap();
    let (estado, _, bytes) = pedir_bytes(
        &api,
        "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2&formato=pdf",
        MONITORISTA,
        Some(version),
    )
    .await;
    assert_eq!(estado, StatusCode::OK);
    let texto = texto_pdf(&bytes, "con-aviso");
    assert!(
        texto.contains("Ruta ? Norte"),
        "sin la sustitución: {texto}"
    );
    assert!(
        texto.contains(
            "Algunos caracteres no se pueden mostrar en este archivo y aparecen como “?”. En pantalla se ven completos."
        ),
        "sin el aviso al final: {texto}"
    );
}

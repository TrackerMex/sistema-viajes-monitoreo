// Huecos de prueba de la API de informes (migracion-importar-informes, R17,
// R18, R21, R25, R26): la RLS y las funciones administrativas llamadas
// directo como `tracker_app`, una semilla con cancelados y sin `fecha_fin`,
// el retiro de un heredado por admin y el tope de páginas del PDF.
// R14/R15 y R10–R13 no son de esta parte.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use comun::lectura::{ADMIN, Api, MONITORISTA, escenario};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

// ── Ayudas ────────────────────────────────────────────────────────────

async fn sql(pool: &PgPool, texto: &'static str) {
    sqlx::raw_sql(texto).execute(pool).await.unwrap();
}

/// Una transacción como la de una petición: rol `tracker_app` y usuario.
async fn como(pool: &PgPool, usuario: i64) -> sqlx::Transaction<'_, sqlx::Postgres> {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_app")
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("SELECT set_config('tracker.usuario_id', $1, true)")
        .bind(usuario.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    tx
}

fn fila_interna(viaje: i64, numero: i64, folio: &str, economico: &str) -> Value {
    json!({
        "viaje_id": viaje, "folio": folio, "economico": economico,
        "cliente": "Logística Bajío", "cliente_id": 2,
        "tramo_numero": numero, "ruta": "León → Celaya", "origen": "León", "destino": "Celaya",
        "estado": "en_curso", "categoria": "EnCurso",
        "salida_patio": 1797000000_i64, "salida_patio_real": null,
        "cita_carga": null, "cita_carga_real": null, "salida_carga": null,
        "salida_carga_real": null, "descarga_programada": null, "descarga_real": null,
        "requiere_regreso_origen": false, "regreso_origen_programado": null,
        "regreso_origen_real": null, "validacion_gps": null, "validacion_gps_fecha": null,
        "incidencias": 1,
    })
}

fn interno(filas: Vec<Value>) -> String {
    json!({
        "hora_calculo": 1797000000_i64, "version_consulta": "versemilla",
        "indicadores": {"total_tramos": filas.len(), "a_tiempo": 0, "con_retraso": 0,
                        "en_curso": filas.len(), "pendientes": 0, "cancelados": 0},
        "total_incidencias": 1, "tipos_incidencia": [["Demora", 1]], "filas": filas,
    })
    .to_string()
}

fn fila_visible(folio: &str, economico: &str) -> Value {
    json!({
        "folio": folio, "economico": economico, "tramo_numero": 1, "ruta": "León → Celaya",
        "origen": "León", "destino": "Celaya", "estado": "en_curso", "categoria": "en_ruta",
        "salida_patio": "2026-12-11T09:00:00-06:00",
        "requiere_regreso_origen": false, "incidencias": 1,
    })
}

/// Copia nativa completa (guardado + control + proyección), como la deja el caso.
async fn sembrar_nativa(pool: &PgPool, autor: i64, autor_nombre: &str, version: &str) -> i64 {
    let filas = vec![fila_interna(5, 1, "LB-0202", "LB-201")];
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO informes_guardados (cliente_id, created_by_usuario_id, titulo, \
            fecha_despacho, total_despachos, a_tiempo, con_retraso, en_ruta, programados, \
            total_incidencias, datos_informe) \
         VALUES (2, $1, 'Título interno', '2026-12-01', 1, 0, 0, 1, 0, 1, $2) RETURNING id",
    )
    .bind(autor)
    .bind(interno(filas.clone()))
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO informes_control (informe_id, nativo, autor_id, autor_nombre, cliente_id, \
            desde, hasta, filtros, unidad_id, economicos, version, cancelados, calculado_en, \
            creado_en, actualizado_en) \
         VALUES ($1, true, $2, $3, 2, '2026-12-01', '2026-12-31', '{}'::jsonb, 201, '{}', $4, \
                 0, now(), now(), now())",
    )
    .bind(id)
    .bind(autor)
    .bind(autor_nombre)
    .bind(version)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO informes_proyeccion (informe_id, cliente_id, desde, hasta, version, \
            creado_en, total_tramos, a_tiempo, con_retraso, en_ruta, programados, cancelados, \
            total_incidencias, detalle, unidad_id, economicos) \
         VALUES ($1, 2, '2026-12-01', '2026-12-31', $2, now(), 1, 0, 0, 1, 0, 0, 1, $3::jsonb, \
                 201, '{}')",
    )
    .bind(id)
    .bind(version)
    .bind(json!({"filas": [fila_visible("LB-0202", "LB-201")]}).to_string())
    .execute(pool)
    .await
    .unwrap();
    id
}

/// Copia heredada del PHP: solo `informes_guardados`, con pares `{v,t}`.
async fn sembrar_heredada(pool: &PgPool, cliente: Option<i64>) -> i64 {
    let pares = json!([{
        "v": {"id": 5, "folio": "LB-0202", "economico": "LB-201"},
        "t": {"tramo_numero": 1, "origen": "León", "destino": "Celaya", "estado": "en_curso",
              "incidencias": [{}, {}]},
    }])
    .to_string();
    sqlx::query_scalar(
        "INSERT INTO informes_guardados (cliente_id, created_by_usuario_id, titulo, fecha_despacho, \
            total_despachos, a_tiempo, con_retraso, en_ruta, programados, total_incidencias, \
            datos_informe) \
         VALUES ($1, 1, 'Informe viejo', '2026-12-02', 1, 0, 0, 1, 0, 2, $2) RETURNING id",
    )
    .bind(cliente)
    .bind(pares)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn enviar(
    api: &Api,
    usuario: i64,
    metodo: Method,
    ruta: &str,
    cabeceras: &[(&str, &str)],
) -> (StatusCode, String) {
    let mut constructor = Request::builder().method(metodo).uri(ruta).header(
        header::AUTHORIZATION,
        format!("Bearer {}", api.token_de(usuario, true)),
    );
    for (nombre, valor) in cabeceras {
        constructor = constructor.header(*nombre, *valor);
    }
    let respuesta = api
        .app
        .clone()
        .oneshot(constructor.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let estado = respuesta.status();
    let bytes = axum::body::to_bytes(respuesta.into_body(), usize::MAX)
        .await
        .unwrap();
    (estado, String::from_utf8_lossy(&bytes).into_owned())
}

// ── RLS y funciones administrativas llamadas directo (R21, R25) ───────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_rls_de_informes_guardados_por_autor(pool: PgPool) {
    escenario(&pool).await;
    let de_admin = sembrar_nativa(&pool, ADMIN, "Admin", "vadmin").await;
    let del_monitorista = sembrar_nativa(&pool, MONITORISTA, "Moni", "vmoni").await;

    let mut tx = como(&pool, MONITORISTA).await;
    let ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM informes_guardados ORDER BY id")
        .fetch_all(&mut *tx)
        .await
        .unwrap();
    assert_eq!(ids, [del_monitorista], "ve la copia de otro: {de_admin}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r25_retirar_llamada_directo_respeta_autor_y_admin(pool: PgPool) {
    escenario(&pool).await;
    sql(&pool, "SELECT tracker_cambiar_fase(true, 'prueba')").await;
    let de_admin = sembrar_nativa(&pool, ADMIN, "Admin", "vadmin").await;
    let del_monitorista = sembrar_nativa(&pool, MONITORISTA, "Moni", "vmoni").await;

    let mut tx = como(&pool, MONITORISTA).await;
    let ajena: bool = sqlx::query_scalar("SELECT tracker_informe_retirar($1, $2)")
        .bind(de_admin)
        .bind("vadmin")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert!(!ajena, "un monitorista retiró la copia de otro");
    let propia: bool = sqlx::query_scalar("SELECT tracker_informe_retirar($1, $2)")
        .bind(del_monitorista)
        .bind("vmoni")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert!(propia);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_reemplazar_llamado_directo_respeta_la_version(pool: PgPool) {
    escenario(&pool).await;
    sql(&pool, "SELECT tracker_cambiar_fase(true, 'prueba')").await;
    let del_monitorista = sembrar_nativa(&pool, MONITORISTA, "Moni", "vmoni").await;
    async fn reemplazar(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        informe: i64,
        version: &str,
    ) -> bool {
        let datos = json!({"total_tramos": 1, "a_tiempo": 0, "con_retraso": 0, "en_ruta": 1, "programados": 0, "cancelados": 0, "total_incidencias": 1});
        sqlx::query_scalar(
            "SELECT tracker_informe_reemplazar($1, $2, 'Título', 'vnueva', now(), $3::jsonb, \
                    '{}', $4::jsonb, NULL)",
        )
        .bind(informe)
        .bind(version)
        .bind(datos.to_string())
        .bind(datos.to_string())
        .fetch_one(&mut **tx)
        .await
        .unwrap()
    }
    let mut tx = como(&pool, MONITORISTA).await;
    assert!(
        !reemplazar(&mut tx, del_monitorista, "otra").await,
        "reemplazó con una versión vieja"
    );
    assert!(
        reemplazar(&mut tx, del_monitorista, "vmoni").await,
        "no reemplazó con la versión vigente"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r25_admin_retira_un_heredado_y_la_segunda_peticion_da_404(pool: PgPool) {
    escenario(&pool).await;
    sql(&pool, "SELECT tracker_cambiar_fase(true, 'prueba')").await;
    let heredado = sembrar_heredada(&pool, Some(2)).await;
    let api = Api::nueva(pool.clone()).await;
    let lista = api.ok("/api/v2/informes", ADMIN).await;
    let version = lista["informes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == heredado)
        .expect("el heredado no aparece")["version"]
        .as_str()
        .unwrap()
        .to_owned();

    let (estado, texto) = enviar(
        &api,
        ADMIN,
        Method::DELETE,
        &format!("/api/v2/informes/{heredado}"),
        &[
            ("Idempotency-Key", "f90dc550-2379-48db-8b8c-0000000000a1"),
            ("If-Match", &format!("\"{version}\"")),
        ],
    )
    .await;
    assert_eq!(estado, StatusCode::OK, "{texto}");
    // La segunda petición ya no lo ve.
    let (estado, texto) = enviar(
        &api,
        ADMIN,
        Method::DELETE,
        &format!("/api/v2/informes/{heredado}"),
        &[
            ("Idempotency-Key", "f90dc550-2379-48db-8b8c-0000000000a2"),
            ("If-Match", &format!("\"{version}\"")),
        ],
    )
    .await;
    assert_eq!(estado, StatusCode::NOT_FOUND, "{texto}");
}

// ── R17/R18: cancelados, completados en viaje cancelado y sin fecha_fin ─

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_r18_semilla_con_cancelados_y_sin_fecha_fin(pool: PgPool) {
    escenario(&pool).await;
    sql(
        &pool,
        "INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, \
            created_by_usuario_id, created_at, updated_at) VALUES \
          (2001, 2, (SELECT id FROM unidades WHERE cliente_id = 2 ORDER BY id LIMIT 1), 'HUE-1', DATE '2026-12-15', DATE '2026-12-16', 'cancelado', 1, now(), now()), \
          (2002, 2, (SELECT id FROM unidades WHERE cliente_id = 2 ORDER BY id LIMIT 1), 'HUE-2', DATE '2026-12-16', DATE '2026-12-16', 'completado', 1, now(), now()), \
          (2003, 2, (SELECT id FROM unidades WHERE cliente_id = 2 ORDER BY id LIMIT 1), 'HUE-3', DATE '2026-12-16', NULL, 'en_curso', 1, now(), now()); \
         INSERT INTO viaje_tramos (id, viaje_id, tramo_numero, estado, ruta, origen, lugar_carga, \
            destino, salida_patio, cita_carga, salida_carga, descarga_programada, descarga_real, \
            requiere_regreso_origen, created_at, updated_at) VALUES \
          (2101, 2001, 1, 'completado', 'A-B', 'A', '', 'B', '2026-12-15 06:00-06', \
             '2026-12-15 08:00-06', '2026-12-15 10:00-06', '2026-12-15 18:00-06', \
             '2026-12-15 20:00-06', false, now(), now()), \
          (2102, 2001, 2, 'cancelado', 'B-C', 'B', '', 'C', '2026-12-16 06:00-06', \
             '2026-12-16 08:00-06', '2026-12-16 10:00-06', '2026-12-16 18:00-06', NULL, \
             false, now(), now()), \
          (2103, 2002, 1, 'completado', 'A-B', 'A', '', 'B', '2026-12-16 06:00-06', \
             '2026-12-16 08:00-06', '2026-12-16 10:00-06', '2026-12-16 14:00-06', \
             '2026-12-16 13:00-06', false, now(), now()), \
          (2104, 2003, 1, 'en_curso', 'A-B', 'A', '', 'B', '2026-12-16 09:00-06', \
             '2026-12-16 10:00-06', NULL, '2026-12-16 20:00-06', NULL, false, now(), now()), \
          (2105, 2003, 2, 'pendiente', 'B-C', 'B', '', 'C', '2026-12-17 09:00-06', \
             '2026-12-17 10:00-06', NULL, '2026-12-17 20:00-06', NULL, false, now(), now());",
    )
    .await;
    let api = Api::nueva(pool.clone()).await;
    let kpi = api
        .ok(
            "/api/v2/viajes?vista_informe=kpis&desde=2026-12-16&hasta=2026-12-16&clientes=2",
            ADMIN,
        )
        .await;
    let ind = &kpi["informe"]["indicadores"];
    let suma = [
        "a_tiempo",
        "con_retraso",
        "en_ruta",
        "programados",
        "cancelados",
    ]
    .iter()
    .map(|c| ind[*c].as_i64().unwrap())
    .sum::<i64>();
    assert_eq!(suma, ind["total_tramos"].as_i64().unwrap(), "{kpi}");
    for categoria in [
        "a_tiempo",
        "con_retraso",
        "en_ruta",
        "programados",
        "cancelados",
    ] {
        assert!(
            ind[categoria].as_i64().unwrap() >= 1,
            "falta {categoria}: {kpi}"
        );
    }
}

// ── R26: topes del archivo ─────────────────────────────────────────────

fn informe_de_muchas_filas() -> tracker_api::pdf::InformeArchivo {
    tracker_api::pdf::InformeArchivo {
        titulo: "Informe de prueba".to_string(),
        periodo: "2026-12-01 a 2026-12-31".to_string(),
        filtros: "Cliente: Uno".to_string(),
        referencia: Some("2026-12-17 12:00".to_string()),
        indicadores: vec![("Total de tramos".to_string(), "80".to_string())],
        desglose: vec![("Demora".to_string(), 1)],
        encabezados: [
            "Folio",
            "Cliente",
            "Unidad",
            "Tramo",
            "Ruta",
            "Estado",
            "Categoría",
            "Salida de patio prog.",
            "Descarga prog.",
            "Descarga real",
            "Validación GPS",
            "Incidencias",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect(),
        filas: (1..=80)
            .map(|n| {
                vec![
                    format!("F-{n}"),
                    "Cliente".to_string(),
                    "U-1".to_string(),
                    n.to_string(),
                    "León → Celaya".to_string(),
                    "completado".to_string(),
                    "A tiempo".to_string(),
                    "2026-12-01 06:00".to_string(),
                    "2026-12-01 18:00".to_string(),
                    "2026-12-01 17:00".to_string(),
                    "Validado".to_string(),
                    "0".to_string(),
                ]
            })
            .collect(),
    }
}

fn fecha_de_prueba() -> tracker_api::pdf::FechaHoraInforme {
    tracker_api::pdf::FechaHoraInforme {
        anio: 2026,
        mes: 12,
        dia: 17,
        hora: 12,
        minuto: 0,
        segundo: 0,
    }
}

#[test]
fn r26_los_topes_se_prueban_chicos_y_los_de_produccion_son_los_de_la_spec() {
    use tracker_api::pdf::{self, ErrorPdf, LIMITES_DE_ARCHIVO, LimitesDeArchivo};
    // Los de producción son los de la spec.
    assert_eq!(LIMITES_DE_ARCHIVO.max_paginas, 500);
    assert_eq!(LIMITES_DE_ARCHIVO.max_bytes, 25 * 1024 * 1024);
    assert_eq!(
        LIMITES_DE_ARCHIVO.max_tiempo,
        std::time::Duration::from_secs(30)
    );

    let informe = informe_de_muchas_filas();
    let fecha = fecha_de_prueba();
    // Páginas: con 80 filas hay más de una; el tope chico la rechaza sin archivo.
    let una_pagina = LimitesDeArchivo {
        max_paginas: 1,
        ..LIMITES_DE_ARCHIVO
    };
    assert_eq!(
        pdf::generar_pdf_con_limites(&informe, &fecha, &una_pagina),
        Err(ErrorPdf::DemasiadasPaginas)
    );
    // Bytes: el archivo terminado pasa del tope chico y no se devuelve.
    let pocos_bytes = LimitesDeArchivo {
        max_bytes: 100,
        ..LIMITES_DE_ARCHIVO
    };
    assert_eq!(
        pdf::generar_pdf_con_limites(&informe, &fecha, &pocos_bytes),
        Err(ErrorPdf::DemasiadoGrande)
    );
    // Con los de producción sí sale el PDF.
    assert!(
        pdf::generar_pdf_con_limites(&informe, &fecha, &LIMITES_DE_ARCHIVO)
            .unwrap()
            .starts_with(b"%PDF")
    );
}

#[tokio::test]
async fn r26_el_tiempo_agotado_no_entrega_un_archivo() {
    use tracker_api::pdf::{self, ErrorPdf, LIMITES_DE_ARCHIVO, LimitesDeArchivo};
    let sin_tiempo = LimitesDeArchivo {
        max_tiempo: std::time::Duration::from_nanos(1),
        ..LIMITES_DE_ARCHIVO
    };
    let resultado = pdf::generar_pdf_async_con_limites(
        informe_de_muchas_filas(),
        fecha_de_prueba(),
        &sin_tiempo,
    )
    .await
    .unwrap();
    assert_eq!(resultado, Err(ErrorPdf::TiempoAgotado));
}

// ── R5: si falla la auditoría no queda el cambio ───────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_si_falla_el_evento_no_queda_el_retiro(pool: PgPool) {
    escenario(&pool).await;
    sql(&pool, "SELECT tracker_cambiar_fase(true, 'prueba')").await;
    let heredado = sembrar_heredada(&pool, Some(2)).await;
    let api = Api::nueva(pool.clone()).await;
    let lista = api.ok("/api/v2/informes", ADMIN).await;
    let version = lista["informes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == heredado)
        .expect("el heredado no aparece")["version"]
        .as_str()
        .unwrap()
        .to_owned();
    // La auditoría del retiro ya no puede escribirse.
    sql(
        &pool,
        "ALTER TABLE bitacora_eventos ADD CONSTRAINT prueba_sin_informe CHECK (entidad <> 'informe')",
    )
    .await;
    let (estado, texto) = enviar(
        &api,
        ADMIN,
        Method::DELETE,
        &format!("/api/v2/informes/{heredado}"),
        &[
            ("Idempotency-Key", "f90dc550-2379-48db-8b8c-0000000000a3"),
            ("If-Match", &format!("\"{version}\"")),
        ],
    )
    .await;
    assert!(
        estado.is_server_error(),
        "el fallo de auditoría se disfrazó de {estado}: {texto}"
    );
    let retirado: Option<String> =
        sqlx::query_scalar("SELECT retirado_en::text FROM informes_control WHERE informe_id = $1")
            .bind(heredado)
            .fetch_optional(&pool)
            .await
            .unwrap();
    assert!(
        retirado.is_none(),
        "quedó el retiro sin su evento: {retirado:?}"
    );
}

async fn enviar_json(
    api: &Api,
    usuario: i64,
    metodo: Method,
    ruta: &str,
    cabeceras: &[(&str, &str)],
    cuerpo: &str,
) -> (StatusCode, String) {
    let mut constructor = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(usuario, true)),
        )
        .header(header::CONTENT_TYPE, "application/json");
    for (nombre, valor) in cabeceras {
        constructor = constructor.header(*nombre, *valor);
    }
    let respuesta = api
        .app
        .clone()
        .oneshot(constructor.body(Body::from(cuerpo.to_owned())).unwrap())
        .await
        .unwrap();
    let estado = respuesta.status();
    let bytes = axum::body::to_bytes(respuesta.into_body(), usize::MAX)
        .await
        .unwrap();
    (estado, String::from_utf8_lossy(&bytes).into_owned())
}

/// El simétrico del retiro: si el evento del alta falla, no queda la copia.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_si_falla_el_evento_no_queda_el_informe(pool: PgPool) {
    escenario(&pool).await;
    sql(&pool, "SELECT tracker_cambiar_fase(true, 'prueba')").await;
    let api = Api::nueva(pool.clone()).await;
    // La versión que ve la persona sale de la misma consulta que va a guardar.
    let periodo = api
        .ok(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-01&hasta=2026-12-31&clientes=2",
            ADMIN,
        )
        .await;
    assert!(
        periodo["informe"]["indicadores"]["total_tramos"]
            .as_i64()
            .unwrap()
            > 0,
        "{periodo}"
    );
    let version = periodo["informe"]["version_consulta"]
        .as_str()
        .unwrap()
        .to_owned();
    let copias = || async {
        sqlx::query_scalar::<_, i64>(
            "SELECT (SELECT count(*) FROM informes_guardados) \
                 + (SELECT count(*) FROM informes_control) \
                 + (SELECT count(*) FROM informes_proyeccion)",
        )
        .fetch_one(&pool)
        .await
        .unwrap()
    };
    let antes = copias().await;

    // La auditoría del alta ya no puede escribirse.
    sql(
        &pool,
        "ALTER TABLE bitacora_eventos ADD CONSTRAINT prueba_sin_informe \
            CHECK (entidad <> 'informe')",
    )
    .await;
    let cuerpo = json!({
        "titulo": "Informe de prueba",
        "cliente_id": 2,
        "desde": "2026-12-01",
        "hasta": "2026-12-31",
        "version_consulta": version,
    })
    .to_string();
    let (estado, texto) = enviar_json(
        &api,
        ADMIN,
        Method::POST,
        "/api/v2/informes",
        &[("Idempotency-Key", "e90dc550-2379-48db-8b8c-0000000000a4")],
        &cuerpo,
    )
    .await;
    assert!(
        estado.is_server_error(),
        "el fallo de auditoría se disfrazó de {estado}: {texto}"
    );
    assert_eq!(copias().await, antes, "quedó la copia sin su evento");
}

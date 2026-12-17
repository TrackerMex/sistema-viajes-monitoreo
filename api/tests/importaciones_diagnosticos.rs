//! CSV de diagnósticos de un lote (migracion-importar-informes, R27):
//! solo admin y solo lotes propios, en el orden de la vista, con escape
//! como el CSV de informes y sin valores personales.

#![allow(clippy::unwrap_used)]

mod comun;

use axum::body::to_bytes;
use axum::http::{Method, Request, StatusCode, header};
use comun::lectura::{ADMIN, Api, MONITORISTA, escenario};
use sqlx::{AssertSqlSafe, PgPool};
use tower::ServiceExt;

const LOTE_PROPIO: i64 = 9631;
const LOTE_AJENO: i64 = 9632;
/// La importación de `LOTE_PROPIO`.
const LOTE_IMPORTADO: i64 = 9633;

async fn sembrar(pool: &PgPool) {
    escenario(pool).await;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "INSERT INTO import_lotes (id, cliente_id, usuario_id, hoja_nombre, total_filas, \
             filas_validas, filas_error, filas_duplicadas, estado, resumen_json) \
           OVERRIDING SYSTEM VALUE VALUES \
           ({LOTE_PROPIO},2,{ADMIN},'Hoja1',3,1,2,0,'preview','{{}}'::jsonb),\
           ({LOTE_AJENO},2,{MONITORISTA},'Hoja1',1,0,1,0,'preview','{{}}'::jsonb); \
         INSERT INTO importacion_lotes (lote_id, actor_id, cliente_id, version, \
             huella_archivo, huella_seleccion, huella_resultado, avisos) \
           OVERRIDING SYSTEM VALUE VALUES \
           ({LOTE_PROPIO},{ADMIN},2,'vrev1',repeat('a',64),repeat('b',64),repeat('c',64),1),\
           ({LOTE_AJENO},{MONITORISTA},2,'vrev2',repeat('d',64),repeat('e',64),repeat('f',64),0); \
         INSERT INTO importacion_diagnosticos (lote_id, orden, hoja, fila, columna, campo, \
             gravedad, codigo, mensaje, correccion) VALUES \
           ({LOTE_PROPIO},3,'Hoja1',12,3,'cita_carga','error','orden_horarios',\
             'La cita de carga debe ser posterior a la salida de patio.',\
             'Corrige el archivo y vuelve a validarlo.'),\
           ({LOTE_PROPIO},1,'Hoja1',5,NULL,'folio','error','folio_repetido',\
             '=2+5 \"formula\" con, coma imported',\
             'Deja un solo folio por cliente y fecha.'),\
           ({LOTE_PROPIO},2,'Hoja1',5,2,'unidad','aviso','unidad_nueva',\
             'Se creara la unidad auxiliar REV-9.',\
             'Revisa el economico antes de confirmar.');"
    )))
    .execute(pool)
    .await
    .unwrap();
}

async fn descargar(
    api: &Api,
    ruta_lote: i64,
    token: Option<&str>,
) -> (StatusCode, axum::http::HeaderMap, String) {
    let mut builder = Request::builder().method(Method::GET).uri(format!(
        "/api/v2/importaciones/lotes/{ruta_lote}/errores.csv"
    ));
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let peticion = builder.body(axum::body::Body::empty()).unwrap();
    let respuesta = api.app.clone().oneshot(peticion).await.unwrap();
    let estado = respuesta.status();
    let cabeceras = respuesta.headers().clone();
    let bytes = to_bytes(respuesta.into_body(), usize::MAX).await.unwrap();
    (
        estado,
        cabeceras,
        String::from_utf8(bytes.to_vec()).unwrap(),
    )
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r27_csv_de_diagnosticos_en_orden_y_con_escape(pool: PgPool) {
    sembrar(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let (estado, cabeceras, texto) =
        descargar(&api, LOTE_PROPIO, Some(&api.token_de(ADMIN, true))).await;
    assert_eq!(estado, StatusCode::OK, "{texto}");
    let tipo = cabeceras[header::CONTENT_TYPE].to_str().unwrap();
    assert!(tipo.starts_with("text/csv"), "{tipo}");
    assert!(
        cabeceras[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap()
            .contains("errores-de-importacion.csv"),
        "nombre de archivo sin id"
    );

    let mut lineas = texto.lines();
    assert_eq!(
        lineas.next(),
        Some("\"hoja\",\"fila\",\"campo\",\"gravedad\",\"mensaje\",\"corrección\"")
    );
    let filas: Vec<&str> = lineas.collect();
    assert_eq!(filas.len(), 3, "{texto}");
    // El orden guardado con la vista previa, no el de inserción.
    assert!(
        filas[0].starts_with("\"Hoja1\",\"5\",\"folio\""),
        "{}",
        filas[0]
    );
    assert!(
        filas[1].starts_with("\"Hoja1\",\"5\",\"unidad\""),
        "{}",
        filas[1]
    );
    assert!(
        filas[2].starts_with("\"Hoja1\",\"12\",\"cita_carga\""),
        "{}",
        filas[2]
    );
    // La fórmula se neutraliza y las comillas se duplican, como en informes.
    assert!(
        filas[0].contains("\"'=2+5 \"\"formula\"\" con, coma imported\""),
        "{}",
        filas[0]
    );
    assert!(texto.contains("\r\n"), "CRLF");
    assert_eq!(cabeceras[header::CACHE_CONTROL], "no-store");
    assert_eq!(cabeceras[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    // El lote importado trae los avisos de su vista previa.
    sqlx::raw_sql(AssertSqlSafe(format!(
        "INSERT INTO importacion_lotes (lote_id, vista_id, actor_id, cliente_id, version, avisos) \
         VALUES ({LOTE_IMPORTADO},{LOTE_PROPIO},{ADMIN},2,'vrev3',1)"
    )))
    .execute(&pool)
    .await
    .unwrap();
    let (estado, _, del_importado) =
        descargar(&api, LOTE_IMPORTADO, Some(&api.token_de(ADMIN, true))).await;
    assert_eq!((estado, &del_importado), (StatusCode::OK, &texto));
    // Sin valores de las celdas: solo los textos de los diagnósticos.
    assert!(!texto.contains("477"), "sin datos personales de las filas");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r27_csv_solo_admin_y_lotes_propios(pool: PgPool) {
    sembrar(&pool).await;
    let api = Api::nueva(pool.clone()).await;

    // Lote de otro actor: 404, igual que uno inexistente.
    let (estado_ajeno, _, _) = descargar(&api, LOTE_AJENO, Some(&api.token_de(ADMIN, true))).await;
    assert_eq!(estado_ajeno, StatusCode::NOT_FOUND);
    let (estado_nada, _, _) = descargar(&api, 999999, Some(&api.token_de(ADMIN, true))).await;
    assert_eq!(estado_nada, StatusCode::NOT_FOUND);

    // Monitorista aunque sea su lote: 403 (solo admin descarga).
    let (estado_mon, _, _) =
        descargar(&api, LOTE_AJENO, Some(&api.token_de(MONITORISTA, true))).await;
    assert_eq!(estado_mon, StatusCode::FORBIDDEN);

    // Sin sesión: 401.
    let (estado_sin, _, _) = descargar(&api, LOTE_PROPIO, None).await;
    assert_eq!(estado_sin, StatusCode::UNAUTHORIZED);
}

//! Confirmar una vista previa de importación (migracion-importar-informes,
//! R15, design §6): revalidación contra la base en la misma transacción que
//! aplica, idempotencia y errores que no escriben nada.
//!
//! Mientras la vista previa (R14) y la confirmación sigan provisionales,
//! estas pruebas quedan rojas contra `error_interno`: no se marcan
//! `#[ignore]` ni se aflojan.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Duration;

use axum::http::StatusCode;
use comun::importar::{C, Libro, cuerpo_multipart, hoja, partes};
use comun::lectura::Respuesta;
use comun::programar::montar;
use serde_json::{Value, json};
use sqlx::PgPool;

const ENCABEZADOS: [&str; 10] = [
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

fn fila_buena() -> Vec<C> {
    [
        "IMP-001",
        "B-201",
        "Juan Pérez",
        "2026-12-17",
        "Patio León",
        "Querétaro",
        "06:00",
        "07:00",
        "08:00",
        "12:00",
    ]
    .iter()
    .map(|t| C::from(*t))
    .collect()
}

fn construir_libro(filas: Vec<Vec<C>>) -> Vec<u8> {
    let mut todas = vec![ENCABEZADOS.iter().map(|t| C::from(*t)).collect::<Vec<C>>()];
    todas.extend(filas);
    Libro::nuevo(&[("Viajes", hoja(&todas))]).bytes()
}

fn opciones() -> Value {
    json!({
        "cliente_id": 2,
        "hoja": "Viajes",
        "fila_encabezado": 1,
        "mapeo": {
            "folio": "Folio",
            "unidad": "Unidad",
            "operador": "Operador",
            "fecha_inicio": "Fecha inicio",
            "origen": "Origen",
            "destino": "Destino",
            "salida_patio": "Salida de patio",
            "cita_carga": "Cita de carga",
            "salida_carga": "Salida de carga",
            "descarga_programada": "Descarga programada"
        },
        "columnas": null,
        "filtro_fecha": null,
        "plantilla_id": null,
        "version_plantilla": null,
    })
}

async fn enviar(
    api: &comun::lectura::Api,
    usuario: i64,
    ruta: &str,
    libro: &[u8],
    opciones: &Value,
    clave: &str,
    version: Option<&str>,
) -> Respuesta {
    api.multipart(comun::importar::Peticion {
        ruta,
        token: Some(api.token_de(usuario, true)),
        clave: Some(clave),
        version,
        cuerpo: cuerpo_multipart(&partes(libro, opciones.to_string().as_bytes())),
    })
    .await
}

fn clave(n: u32) -> String {
    format!("6f0dc550-2379-48db-8b8c-{n:012x}")
}

/// Crea la vista previa por HTTP y devuelve (lote_id, version).
async fn previsualizar(
    api: &comun::lectura::Api,
    libro: &[u8],
    opciones: &Value,
    n: u32,
) -> (i64, String, Value) {
    let respuesta = enviar(
        api,
        1,
        "/api/v2/importaciones/vistas-previas",
        libro,
        opciones,
        &clave(n),
        None,
    )
    .await;
    assert_eq!(respuesta.estado, StatusCode::OK, "{}", respuesta.texto);
    let vista = respuesta.json();
    (
        vista["lote_id"].as_i64().unwrap(),
        vista["version"].as_str().unwrap().to_owned(),
        vista,
    )
}

async fn confirmar(
    api: &comun::lectura::Api,
    usuario: i64,
    lote: i64,
    libro: &[u8],
    opciones: &Value,
    clave: &str,
    version: &str,
) -> Respuesta {
    enviar(
        api,
        usuario,
        &format!("/api/v2/importaciones/vistas-previas/{lote}/confirmaciones"),
        libro,
        opciones,
        clave,
        Some(version),
    )
    .await
}

async fn viajes_con_folio(pool: &PgPool, folio: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM viajes WHERE folio = $1 AND cliente_id = 2")
        .bind(folio)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r15_confirmar_aplica_la_vista_y_responde_201(pool: PgPool) {
    let api = montar(&pool).await;
    let libro = construir_libro(vec![fila_buena()]);
    let (lote, version, vista) = previsualizar(&api, &libro, &opciones(), 1).await;
    assert_eq!(vista["totales"]["nuevas"], 1, "{vista}");
    assert_eq!(vista["totales"]["con_errores"], 0, "{vista}");

    let respuesta = confirmar(&api, 1, lote, &libro, &opciones(), &clave(2), &version).await;
    assert_eq!(respuesta.estado, StatusCode::CREATED, "{}", respuesta.texto);
    let cuerpo = respuesta.json();
    assert_ne!(
        cuerpo["lote_id"].as_i64().unwrap(),
        lote,
        "el lote devuelto es el importado"
    );
    assert_eq!(cuerpo["viajes_creados"], 1, "{cuerpo}");
    assert_eq!(cuerpo["viajes_afectados"], 1, "{cuerpo}");
    assert_eq!(cuerpo["tramos_creados"], 1, "{cuerpo}");
    assert_eq!(cuerpo["desde"], "2026-12-17", "{cuerpo}");
    assert_eq!(cuerpo["hasta"], "2026-12-17", "{cuerpo}");
    assert_eq!(viajes_con_folio(&pool, "IMP-001").await, 1);
    let tramos: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id \
          WHERE v.folio = 'IMP-001'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(tramos, 1);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r15_archivo_u_opciones_distintos_409_sin_escribir(pool: PgPool) {
    let api = montar(&pool).await;
    let libro = construir_libro(vec![fila_buena()]);
    let (lote, version, _vista) = previsualizar(&api, &libro, &opciones(), 11).await;

    // Otro archivo (otra fila), mismas opciones.
    let mut otra = fila_buena();
    otra[0] = C::from("IMP-002");
    let otro_libro = construir_libro(vec![otra]);
    let respuesta = confirmar(
        &api,
        1,
        lote,
        &otro_libro,
        &opciones(),
        &clave(12),
        &version,
    )
    .await;
    assert_eq!(
        respuesta.estado,
        StatusCode::CONFLICT,
        "{}",
        respuesta.texto
    );
    assert_eq!(respuesta.error().0, "conflicto");
    assert_eq!(viajes_con_folio(&pool, "IMP-002").await, 0);

    // Mismo archivo, otras opciones (filtro de fecha que la vista no traía).
    let mut opciones2 = opciones();
    opciones2["filtro_fecha"] = json!("2026-12-17");
    let respuesta = confirmar(&api, 1, lote, &libro, &opciones2, &clave(13), &version).await;
    assert_eq!(
        respuesta.estado,
        StatusCode::CONFLICT,
        "{}",
        respuesta.texto
    );
    assert_eq!(viajes_con_folio(&pool, "IMP-001").await, 0);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r15_cambios_en_la_base_desde_la_vista_409(pool: PgPool) {
    // La unidad cambia de operador entre la vista y la confirmación.
    let api = montar(&pool).await;
    let libro = construir_libro(vec![fila_buena()]);
    let (lote, version, _vista) = previsualizar(&api, &libro, &opciones(), 21).await;
    sqlx::query("UPDATE unidades SET operador_id = 22 WHERE id = 201")
        .execute(&pool)
        .await
        .unwrap();
    let respuesta = confirmar(&api, 1, lote, &libro, &opciones(), &clave(22), &version).await;
    assert_eq!(
        respuesta.estado,
        StatusCode::CONFLICT,
        "{}",
        respuesta.texto
    );
    assert_eq!(viajes_con_folio(&pool, "IMP-001").await, 0);

    // El folio ya existe (otro alta ganó entre vista y confirmación).
    let (lote2, version2, _otra) = previsualizar(&api, &libro, &opciones(), 23).await;
    // La vista nueva ya ve el cambio de operador: se restaura y se crea el viaje.
    sqlx::query("UPDATE unidades SET operador_id = 21 WHERE id = 201")
        .execute(&pool)
        .await
        .unwrap();
    let (lote3, version3, _otra) = previsualizar(&api, &libro, &opciones(), 24).await;
    sqlx::query(
        "INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, \
            estado, created_by_usuario_id) \
         VALUES (2, 201, 'IMP-001', DATE '2026-12-17', DATE '2026-12-17', 'planificado', 1)",
    )
    .execute(&pool)
    .await
    .unwrap();
    let respuesta = confirmar(&api, 1, lote3, &libro, &opciones(), &clave(25), &version3).await;
    assert_eq!(
        respuesta.estado,
        StatusCode::CONFLICT,
        "{}",
        respuesta.texto
    );
    assert_eq!(
        viajes_con_folio(&pool, "IMP-001").await,
        1,
        "solo quedó el viaje ajeno a la vista"
    );
    let _ = (lote2, version2);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r15_vista_ajena_inexistente_o_con_otra_version(pool: PgPool) {
    let api = montar(&pool).await;
    sqlx::raw_sql(
        "INSERT INTO usuarios (id, email, password_hash, nombre, role) \
           VALUES (6, 'admin2@example.com', 'x', 'Segundo Admin', 'admin'); \
         INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
           VALUES (6, 'admin', 'admin', 'Prueba'); \
         INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) \
           VALUES (6, 'user_escenario6');",
    )
    .execute(&pool)
    .await
    .unwrap();
    let libro = construir_libro(vec![fila_buena()]);
    let (lote, version, _vista) = previsualizar(&api, &libro, &opciones(), 31).await;

    // Ajena: otro admin no la ve, como si no existiera.
    let ajena = confirmar(&api, 6, lote, &libro, &opciones(), &clave(32), &version).await;
    let inexistente = confirmar(&api, 1, 999_999, &libro, &opciones(), &clave(33), &version).await;
    assert_eq!(ajena.estado, StatusCode::NOT_FOUND, "{}", ajena.texto);
    assert_eq!(
        ajena.error(),
        inexistente.error(),
        "ajena e inexistente no se distinguen"
    );

    // Versión que no es la de la vista (vieja o ajena): 409 sin escribir.
    let respuesta = confirmar(&api, 1, lote, &libro, &opciones(), &clave(34), "vieja").await;
    assert_eq!(
        respuesta.estado,
        StatusCode::CONFLICT,
        "{}",
        respuesta.texto
    );
    assert_eq!(viajes_con_folio(&pool, "IMP-001").await, 0);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r15_reintento_con_la_misma_clave_devuelve_lo_mismo(pool: PgPool) {
    let api = montar(&pool).await;
    let libro = construir_libro(vec![fila_buena()]);
    let (lote, version, _vista) = previsualizar(&api, &libro, &opciones(), 41).await;
    let primera = confirmar(&api, 1, lote, &libro, &opciones(), &clave(42), &version).await;
    assert_eq!(primera.estado, StatusCode::CREATED, "{}", primera.texto);
    let reintento = confirmar(&api, 1, lote, &libro, &opciones(), &clave(42), &version).await;
    assert_eq!(reintento.estado, StatusCode::CREATED, "{}", reintento.texto);
    assert_eq!(
        reintento.json(),
        primera.json(),
        "misma respuesta, sin duplicar"
    );
    assert_eq!(viajes_con_folio(&pool, "IMP-001").await, 1);

    // Consumida con otra clave: 409 y ningún viaje de más.
    let otra = confirmar(&api, 1, lote, &libro, &opciones(), &clave(43), &version).await;
    assert_eq!(otra.estado, StatusCode::CONFLICT, "{}", otra.texto);
    assert_eq!(viajes_con_folio(&pool, "IMP-001").await, 1);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r15_dos_confirmaciones_a_la_vez_solo_una_aplica(pool: PgPool) {
    let api = montar(&pool).await;
    let libro = construir_libro(vec![fila_buena()]);
    let (lote, version, _vista) = previsualizar(&api, &libro, &opciones(), 51).await;
    let opciones = opciones();
    let (clave_a, clave_b) = (clave(52), clave(53));
    let (a, b) = tokio::join!(
        confirmar(&api, 1, lote, &libro, &opciones, &clave_a, &version),
        confirmar(&api, 1, lote, &libro, &opciones, &clave_b, &version),
    );
    let estados = [a.estado, b.estado];
    assert!(
        estados.contains(&StatusCode::CREATED),
        "{estados:?}: {} / {}",
        a.texto,
        b.texto
    );
    // La otra no aplica nada: 409 si alcanzó el caso (lote ya consumido) o
    // 429 si la plaza —uno por usuario— la frenó antes de entrar.
    assert!(
        estados.contains(&StatusCode::CONFLICT) || estados.contains(&StatusCode::TOO_MANY_REQUESTS),
        "{estados:?}: {} / {}",
        a.texto,
        b.texto
    );
    assert_eq!(viajes_con_folio(&pool, "IMP-001").await, 1);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r15_rol_y_fase(pool: PgPool) {
    let api = montar(&pool).await;
    let libro = construir_libro(vec![fila_buena()]);
    let (lote, version, _vista) = previsualizar(&api, &libro, &opciones(), 61).await;

    // Sin rol de admin no se confirma (y la vista sigue viva para el admin).
    let respuesta = confirmar(&api, 2, lote, &libro, &opciones(), &clave(62), &version).await;
    assert_eq!(
        respuesta.estado,
        StatusCode::FORBIDDEN,
        "{}",
        respuesta.texto
    );

    // Fase apagada a mitad de camino: 503 de solo lectura, sin escribir.
    sqlx::raw_sql("SELECT tracker_cambiar_fase(false, 'prueba de la 16')")
        .execute(&pool)
        .await
        .unwrap();
    let respuesta = confirmar(&api, 1, lote, &libro, &opciones(), &clave(63), &version).await;
    assert_eq!(
        respuesta.estado,
        StatusCode::SERVICE_UNAVAILABLE,
        "{}",
        respuesta.texto
    );
    assert_eq!(respuesta.error().0, "solo_lectura");
    assert_eq!(viajes_con_folio(&pool, "IMP-001").await, 0);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r15_cancelar_a_media_peticion_suelta_la_plaza(pool: PgPool) {
    let api = montar(&pool).await;
    let libro = construir_libro(vec![fila_buena()]);
    let (lote, version, _vista) = previsualizar(&api, &libro, &opciones(), 71).await;
    // Se abandona la confirmación mientras analiza el archivo.
    let abandonada = tokio::time::timeout(
        Duration::from_millis(50),
        confirmar(&api, 1, lote, &libro, &opciones(), &clave(72), &version),
    )
    .await;
    assert!(abandonada.is_err());
    // La plaza quedó libre y la vista, sin consumir: se puede confirmar.
    let respuesta = confirmar(&api, 1, lote, &libro, &opciones(), &clave(73), &version).await;
    assert_eq!(respuesta.estado, StatusCode::CREATED, "{}", respuesta.texto);
    assert_eq!(viajes_con_folio(&pool, "IMP-001").await, 1);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r15_con_errores_o_sin_nuevas_no_se_confirma(pool: PgPool) {
    let api = montar(&pool).await;
    // Una fila buena y una con operador desconocido: la vista trae errores.
    let mut mala = fila_buena();
    mala[0] = C::from("IMP-009");
    mala[2] = C::from("Nadie Conocido");
    // Otro horario, para que el único error sea el operador desconocido.
    mala[6] = C::from("13:00");
    mala[7] = C::from("14:00");
    mala[8] = C::from("15:00");
    mala[9] = C::from("19:00");
    let libro = construir_libro(vec![fila_buena(), mala]);
    let (lote, version, vista) = previsualizar(&api, &libro, &opciones(), 81).await;
    assert_eq!(vista["totales"]["con_errores"], 1, "{vista}");
    let respuesta = confirmar(&api, 1, lote, &libro, &opciones(), &clave(82), &version).await;
    assert_eq!(
        respuesta.estado,
        StatusCode::BAD_REQUEST,
        "{}",
        respuesta.texto
    );
    assert_eq!(
        viajes_con_folio(&pool, "IMP-001").await,
        0,
        "ni la fila buena se aplica"
    );
    assert_eq!(viajes_con_folio(&pool, "IMP-009").await, 0);

    // Todas omitidas (ese viaje ya se importó): sin filas nuevas, 400. Se
    // importa primero de verdad para que la segunda vista las vea omitidas.
    let libro_previo = construir_libro(vec![fila_buena()]);
    let (lote_previo, version_previa, _vista_previa) =
        previsualizar(&api, &libro_previo, &opciones(), 85).await;
    let aplicada = confirmar(
        &api,
        1,
        lote_previo,
        &libro_previo,
        &opciones(),
        &clave(86),
        &version_previa,
    )
    .await;
    assert_eq!(aplicada.estado, StatusCode::CREATED, "{}", aplicada.texto);
    let libro = construir_libro(vec![fila_buena()]);
    let (lote, version, vista) = previsualizar(&api, &libro, &opciones(), 83).await;
    assert_eq!(vista["totales"]["nuevas"], 0, "{vista}");
    let respuesta = confirmar(&api, 1, lote, &libro, &opciones(), &clave(84), &version).await;
    assert_eq!(
        respuesta.estado,
        StatusCode::BAD_REQUEST,
        "{}",
        respuesta.texto
    );
    assert_eq!(
        viajes_con_folio(&pool, "IMP-001").await,
        1,
        "solo el que ya existía"
    );
}

//! Paridad de informes con el PHP fotografiado (migracion-importar-informes,
//! R40): los cálculos del periodo y el guardado/retiro se contrastan contra
//! las fotografías de escrituras de `informe-4.md` y contra valores
//! calculados a mano desde el JavaScript de Bitácora, sobre el mismo
//! escenario. Las diferencias deliberadas con el PHP quedan documentadas
//! por id en `docs/api-v2.md` (sin aceptación general).

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::http::Method;
use comun::lectura::ADMIN;
use comun::portal::{Envio, esperar};
use comun::programar::{ejecutar, montar};
use serde_json::{Value, json};
use sqlx::PgPool;

const MONITORISTA: i64 = 2;

/// Un viaje nativo completado a tiempo el 12, con su despacho y un
/// seguimiento histórico coincidente por la misma unidad y folio, más un
/// despacho histórico sin tramo (P6 de la 17: sin doble conteo).
async fn sembrar(pool: &PgPool) {
    ejecutar(
        pool,
        "
        INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado,
            created_by_usuario_id, created_at, updated_at) VALUES
          (1201, 2, 201, 'LB-PAR-1', DATE '2026-12-12', DATE '2026-12-12', 'completado', 1, now(), now());
        INSERT INTO viaje_tramos (id, viaje_id, tramo_numero, estado, ruta, origen, lugar_carga, destino,
            salida_patio, cita_carga, salida_carga, descarga_programada, descarga_real,
            created_at, updated_at) VALUES
          (2201, 1201, 1, 'completado', 'LEO-QRO', 'Patio León', 'Planta Silao', 'Patio Querétaro',
           '2026-12-12 06:00-06', '2026-12-12 08:00-06', '2026-12-12 10:00-06',
           '2026-12-12 18:00-06', '2026-12-12 15:00-06', now(), now());
        INSERT INTO despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero)
          VALUES (3201, 2, 201, 'LB-PAR-1', DATE '2026-12-12', 1),
                 (3202, 2, 202, 'LB-SIN-TRAMO', DATE '2026-12-12', 1);
        INSERT INTO seguimiento_despacho (cliente_id, despacho_id, folio, unidad, fecha_programada)
          VALUES (2, 3201, 'LB-PAR-1', 'B-201', DATE '2026-12-12');",
    )
    .await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r40_paridad_informes_y_calculos(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;

    // El KPI cuenta solo el tramo nativo: ni el seguimiento histórico
    // coincidente ni el despacho sin tramo suman (P6).
    let kpi = api
        .ok(
            "/api/v2/viajes?vista_informe=kpis&desde=2026-12-12&hasta=2026-12-12&clientes=2",
            MONITORISTA,
        )
        .await;
    assert_eq!(kpi["informe"]["indicadores"]["total_tramos"], 1, "{kpi}");
    assert_eq!(kpi["informe"]["indicadores"]["a_tiempo"], 1, "{kpi}");

    // Guardar como admin el mismo informe de la foto `admin-inserta`: el PHP
    // confiaba los contadores al navegador; v2 recalcula (aquí coinciden
    // porque el cálculo a mano da los mismos números que mandó la foto).
    // La copia guardada es del ejecutivo: su versión es la de esa vista.
    let ejecutivo = api
        .ok(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-12&hasta=2026-12-12&clientes=2",
            ADMIN,
        )
        .await;
    let version = ejecutivo["informe"]["version_consulta"]
        .as_str()
        .unwrap()
        .to_string();
    let resumen = esperar(
        &api,
        Envio::alta(
            "informes",
            json!({
                "titulo": "Informe puente",
                "cliente_id": 2,
                "desde": "2026-12-12",
                "hasta": "2026-12-12",
                "version_consulta": version,
            }),
        )
        .como(ADMIN)
        .con_clave(&comun::portal::clave_nueva()),
        201,
    )
    .await;
    assert_eq!(resumen["titulo"], "Informe puente", "{resumen}");
    assert_eq!(resumen["totales"]["total_tramos"], 1, "{resumen}");
    assert_eq!(resumen["totales"]["a_tiempo"], 1, "{resumen}");

    // La fila persistida coincide en lo que la foto compara: título,
    // cliente, fecha de despacho (= desde) y totales.
    let foto: Value = serde_json::from_str(include_str!(
        "fixtures/escrituras/bitacora/src/informe/guardar_informe/POST/admin-inserta.json"
    ))
    .unwrap();
    let fila_foto = foto["despues"]["informes_guardados"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["titulo"] == "Informe puente")
        .expect("la foto trae el informe insertado");
    let id = resumen["id"].as_i64().unwrap();
    let fila_v2: (String, i64, String, i64, i64) = sqlx::query_as(
        "SELECT titulo, cliente_id, fecha_despacho::text, \
         CAST(total_despachos AS bigint), CAST(a_tiempo AS bigint) \
         FROM informes_guardados WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(fila_v2.0, fila_foto["titulo"].as_str().unwrap());
    assert_eq!(fila_v2.1, fila_foto["cliente_id"].as_i64().unwrap());
    assert_eq!(fila_v2.2, fila_foto["fecha_despacho"].as_str().unwrap());
    assert_eq!(fila_v2.3, fila_foto["total_despachos"].as_i64().unwrap());
    assert_eq!(fila_v2.4, fila_foto["a_tiempo"].as_i64().unwrap());

    // Retirar: 200 con su marca; el detalle ya no existe y el viaje queda.
    let version_copia = resumen["version"].as_str().unwrap().to_string();
    let retirado = esperar(
        &api,
        Envio::baja(&format!("informes/{id}"), &version_copia)
            .como(ADMIN)
            .con_clave(&comun::portal::clave_nueva()),
        200,
    )
    .await;
    assert_eq!(retirado["id"], id, "{retirado}");
    let detalle = api
        .pedir(
            Method::GET,
            &format!("/api/v2/informes/{id}"),
            Some(&api.token_de(ADMIN, true)),
        )
        .await;
    assert_eq!(detalle.estado, 404);
    let viajes: i64 = sqlx::query_scalar("SELECT count(*) FROM viajes WHERE id = 1201")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(viajes, 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r40_sheet_descargar_no_existe(pool: PgPool) {
    let api = montar(&pool).await;
    let token = api.token_de(ADMIN, true);

    // Ninguna ruta v2 descarga desde Sheets ni acepta una URL como archivo.
    let hoja = api
        .pedir(Method::POST, "/api/v2/importaciones/hojas", Some(&token))
        .await;
    assert_ne!(hoja.estado, 200);
    let descarga = api
        .pedir(
            Method::GET,
            "/api/v2/importaciones/sheet-descargar",
            Some(&token),
        )
        .await;
    assert_eq!(descarga.estado, 404);

    // Y el contrato publicado no declara ninguna ruta de descarga externa.
    let abierto = api.ok("/api/v2/openapi.json", ADMIN).await;
    let rutas = abierto["paths"].as_object().unwrap();
    assert!(
        !rutas
            .keys()
            .any(|ruta| ruta.to_lowercase().contains("sheet")),
        "rutas con sheet: {:?}",
        rutas.keys().collect::<Vec<_>>()
    );
}

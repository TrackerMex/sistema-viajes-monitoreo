//! KPI del periodo e informe ejecutivo (migracion-importar-informes,
//! R17–R20): selección temporal, las cinco categorías que suman el total,
// validación GPS desde los conceptos e incidencias sin doble conteo.

#![allow(clippy::unwrap_used)]

mod comun;

use comun::programar::{ejecutar, montar};
use sqlx::PgPool;
use tracker_api::domain::roles::{Rol, Usuario};

const MONITORISTA: i64 = 2;
const EDITOR: i64 = 5;

/// Siembra el escenario del periodo: un viaje que cruza el día (completado
/// tardío y a tiempo), uno en curso, uno planeado a futuro, uno en papelera
/// y uno del otro cliente. El reloj del arnés es el mediodía del 16 CDMX.
async fn sembrar(pool: &PgPool) {
    ejecutar(
        pool,
        "
        INSERT INTO unidades (id, cliente_id, economico, activo) VALUES (301, 3, 'S-301', true);
        INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado,
            created_by_usuario_id, created_at, updated_at) VALUES
          (1001, 2, 201, 'PER-1', DATE '2026-12-15', DATE '2026-12-16', 'completado', 1, now(), now()),
          (1002, 2, 201, 'PER-2', DATE '2026-12-16', NULL, 'en_curso', 1, now(), now()),
          (1003, 2, 202, 'PER-3', DATE '2026-12-16', DATE '2026-12-16', 'planificado', 1, now(), now()),
          (1004, 2, 201, 'PER-4', DATE '2026-12-16', DATE '2026-12-16', 'completado', 1, now(), now()),
          (1005, 1, 101, 'PER-5', DATE '2026-12-16', DATE '2026-12-16', 'completado', 1, now(), now()),
          (1006, 2, 201, 'PER-6', DATE '2026-12-16', DATE '2026-12-16', 'en_curso', 1, now(), now()),
          (1007, 2, 202, 'PER-7', DATE '2026-12-15', DATE '2026-12-16', 'completado', 1, now(), now()),
          (1008, 2, 201, 'PER-8', DATE '2026-12-16', DATE '2026-12-16', 'cancelado', 1, now(), now()),
          (1009, 3, 301, 'PER-9', DATE '2026-12-16', DATE '2026-12-16', 'cancelado', 1, now(), now());
        UPDATE viajes SET eliminado_at = now(), eliminado_por_usuario_id = 1,
            eliminado_motivo = 'Duplicado' WHERE id = 1004;
        INSERT INTO viaje_tramos (id, viaje_id, tramo_numero, estado, ruta, origen, lugar_carga, destino,
            salida_patio, cita_carga, salida_carga, descarga_programada, descarga_real,
            requiere_regreso_origen, regreso_origen_programado, regreso_origen_real,
            gps_estado, gps_timestamp, created_at, updated_at) VALUES
          (2001, 1001, 1, 'completado', 'LEO-QRO', 'Patio León', 'Planta Silao', 'Patio Querétaro',
           '2026-12-15 06:00-06', '2026-12-15 08:00-06', '2026-12-15 10:00-06',
           '2026-12-15 18:00-06', '2026-12-15 20:00-06', false, NULL, NULL,
           '{\"camara\":\"ok\",\"boton_panico\":\"pending\"}', '2026-12-15 21:00-06', now(), now()),
          (2002, 1001, 2, 'completado', 'QRO-SIL', 'Patio Querétaro', 'Bodega Norte', 'Planta Silao',
           '2026-12-16 06:00-06', '2026-12-16 08:00-06', '2026-12-16 10:00-06',
           '2026-12-16 18:00-06', '2026-12-16 15:00-06', false, NULL, NULL,
           '{\"camara\":\"ok\",\"boton_panico\":\"ok\"}', '2026-12-16 16:00-06', now(), now()),
          (2003, 1002, 1, 'en_curso', 'LEO-CEL', 'Patio León', 'Planta Silao', 'Bodega Celaya',
           '2026-12-16 08:00-06', '2026-12-16 09:00-06', NULL,
           '2026-12-16 20:00-06', NULL, false, NULL, NULL,
           '{\"camara\":\"pending\"}', '2026-12-16 09:00-06', now(), now()),
          (2004, 1003, 1, 'pendiente', 'CEL-TOL', 'Bodega Celaya', 'Planta Celaya', 'Bodega Toluca',
           '2026-12-20 08:00-06', '2026-12-20 09:00-06', '2026-12-20 11:00-06',
           '2026-12-20 18:00-06', NULL, false, NULL, NULL, NULL, NULL, now(), now()),
          (2005, 1004, 1, 'completado', 'LEO-QRO', 'Patio León', 'Planta Silao', 'Patio Querétaro',
           '2026-12-16 06:00-06', '2026-12-16 08:00-06', '2026-12-16 10:00-06',
           '2026-12-16 18:00-06', '2026-12-16 19:00-06', false, NULL, NULL, NULL, NULL, now(), now()),
          (2006, 1005, 1, 'completado', 'MEX-PUE', 'CDMX', 'Planta Norte', 'Puebla',
           '2026-12-16 06:00-06', '2026-12-16 08:00-06', '2026-12-16 10:00-06',
           '2026-12-16 18:00-06', '2026-12-16 17:00-06', false, NULL, NULL, NULL, NULL, now(), now()),
          (2007, 1001, 3, 'completado', 'SIL-MEX', 'Planta Silao', 'Bodega Norte', 'CDMX',
           NULL, '2026-12-16 08:00-06', '2026-12-16 10:00-06',
           '2026-12-16 18:00-06', '2026-12-16 15:00-06', false, NULL, NULL, NULL, NULL, now(), now()),
          (2008, 1006, 1, 'en_curso', 'LEO-QRO', 'Patio León', 'Planta Silao', 'Patio Querétaro',
           '2026-12-16 00:00-06', '2026-12-16 02:00-06', NULL,
           '2026-12-16 12:00-06', NULL, false, NULL, NULL, NULL, NULL, now(), now()),
          (2009, 1007, 1, 'completado', 'QRO-LEO', 'Patio Querétaro', 'Bodega Norte', 'Patio León',
           '2026-12-15 23:59:59-06', '2026-12-16 01:00-06', '2026-12-16 03:00-06',
           '2026-12-16 08:00-06', '2026-12-16 07:00-06', false, NULL, NULL, NULL, NULL, now(), now()),
          (2010, 1008, 1, 'cancelado', 'LEO-QRO', 'Patio León', 'Planta Silao', 'Patio Querétaro',
           '2026-12-16 07:00-06', '2026-12-16 08:00-06', '2026-12-16 10:00-06',
           '2026-12-16 18:00-06', NULL, false, NULL, NULL, NULL, NULL, now(), now()),
          (2011, 1009, 1, 'cancelado', 'MER-CUN', 'Mérida', 'Planta Mérida', 'Cancún',
           '2026-12-16 07:00-06', '2026-12-16 08:00-06', '2026-12-16 10:00-06',
           '2026-12-16 18:00-06', NULL, false, NULL, NULL, NULL, NULL, now(), now());
        INSERT INTO viaje_incidencias (id, viaje_id, tramo_id, tipo, severidad, fecha, creado_por) VALUES
          (3001, 1001, 2001, 'desconexion_bateria', 'alta', now(), 2),
          (3002, 1001, 2001, 'Desconexión de batería', 'alta', now(), 2),
          (3003, 1001, 2001, 'desconexion_bateria', 'alta', now(), 2),
          (3004, 1002, 2003, 'Se ponchó una llanta en la carretera', 'media', now(), 2),
          (3005, 1002, 2003, '', 'media', now(), 2);
        INSERT INTO estados_incidencia (origen, incidencia_id, estado, anulada, importada) VALUES
          ('viaje', 3001, 'abierta', false, false),
          ('viaje', 3002, 'resuelta', false, false),
          ('viaje', 3003, 'abierta', true, false),
          ('viaje', 3004, 'abierta', false, false),
          ('viaje', 3005, 'abierta', false, false);",
    )
    .await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_kpi_cruza_el_periodo_y_excluye_papelera(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;

    // El viaje PER-1 empieza el 15 y termina el 16: cruza el día 16 y aporta
    // sus dos tramos; el de papelera (PER-4) no cuenta.
    let kpi = api
        .ok(
            "/api/v2/viajes?vista_informe=kpis&desde=2026-12-16&hasta=2026-12-16&clientes=2",
            MONITORISTA,
        )
        .await;
    let informe = &kpi["informe"];
    assert_eq!(informe["indicadores"]["total_tramos"], 8, "{kpi}");
    assert_eq!(informe["detalle"]["total"], 8, "{kpi}");
    let folios: Vec<&str> = informe["detalle"]["filas"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|f| f["folio"].as_str())
        .collect();
    assert!(folios.contains(&"PER-1"), "{kpi}");
    assert!(!folios.contains(&"PER-4"), "{kpi}");

    // Sin `vista_informe` la respuesta normal no trae `informe`.
    let normal = api
        .ok(
            "/api/v2/viajes?desde=2026-12-16&hasta=2026-12-16&clientes=2",
            MONITORISTA,
        )
        .await;
    assert!(normal.get("informe").is_none(), "{normal}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_cinco_categorias_suman_el_total(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;

    let kpi = api
        .ok(
            "/api/v2/viajes?vista_informe=kpis&desde=2026-12-16&hasta=2026-12-16&clientes=2",
            MONITORISTA,
        )
        .await;
    let ind = &kpi["informe"]["indicadores"];
    assert_eq!(ind["con_retraso"], 1, "{kpi}");
    assert_eq!(ind["a_tiempo"], 3, "{kpi}");
    // El tramo en curso de PER-2 ya pasó su descarga programada (20:00 es
    // futuro al mediodía, así que ni siquiera tardío): cuenta una sola vez.
    assert_eq!(ind["en_ruta"], 2, "{kpi}");
    assert_eq!(ind["programados"], 1, "{kpi}");
    assert_eq!(ind["cancelados"], 1, "{kpi}");
    let suma = ind["a_tiempo"].as_i64().unwrap()
        + ind["con_retraso"].as_i64().unwrap()
        + ind["en_ruta"].as_i64().unwrap()
        + ind["programados"].as_i64().unwrap()
        + ind["cancelados"].as_i64().unwrap();
    assert_eq!(suma, ind["total_tramos"].as_i64().unwrap(), "{kpi}");

    // Por categoría: el detalle se acota sin tocar los indicadores.
    let en_curso = api
        .ok(
            "/api/v2/viajes?vista_informe=kpis&desde=2026-12-16&hasta=2026-12-16&clientes=2&categoria=en_ruta",
            MONITORISTA,
        )
        .await;
    assert_eq!(en_curso["informe"]["detalle"]["total"], 2, "{en_curso}");
    assert_eq!(
        en_curso["informe"]["indicadores"]["total_tramos"], 8,
        "{en_curso}"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_ejecutivo_por_salida_de_patio(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;

    // Ejecutivo: solo tramos con salida de patio programada el 16 (PER-1
    // tramo 1 salió el 15 y queda fuera; PER-3 sale el 20 y también).
    let eje = api
        .ok(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2026-12-16&hasta=2026-12-16&clientes=2",
            MONITORISTA,
        )
        .await;
    let informe = &eje["informe"];
    assert_eq!(informe["indicadores"]["total_tramos"], 4, "{eje}");
    let filas = informe["detalle"]["filas"].as_array().unwrap();
    assert_eq!(filas.len(), 4, "{eje}");
    // PER-1 tramo 2: GPS completo → Validado, con fecha.
    let validado = filas.iter().find(|f| f["folio"] == "PER-1").unwrap();
    assert_eq!(
        validado["validacion_gps"]["estado"], "Validado",
        "{validado}"
    );
    assert!(
        validado["validacion_gps"]["fecha"]
            .as_str()
            .is_some_and(|f| f.contains("2026-12-16"))
    );
    // Bordes contra la consulta real (2j/7 y 2j/8, sin funciones puras):
    // PER-6 sale exactamente a medianoche del 16 y entra; PER-7 salió un
    // segundo antes y queda fuera; PER-8 es un viaje cancelado y entra; el
    // tramo 3 de PER-1 no tiene salida de patio y no suma una quinta fila.
    assert!(filas.iter().any(|f| f["folio"] == "PER-6"), "{eje}");
    assert!(!filas.iter().any(|f| f["folio"] == "PER-7"), "{eje}");
    let cancelado = filas.iter().find(|f| f["folio"] == "PER-8").unwrap();
    assert_eq!(cancelado["categoria"], "cancelados", "{eje}");
    assert_eq!(
        filas.iter().filter(|f| f["folio"] == "PER-1").count(),
        1,
        "{eje}"
    );
    // PER-2: con fecha pero sin validar (pending) → Pendiente, no Validado.
    let pendiente = filas.iter().find(|f| f["folio"] == "PER-2").unwrap();
    assert_eq!(
        pendiente["validacion_gps"]["estado"], "Pendiente de validación",
        "{pendiente}"
    );

    // Selección vacía: ceros y lista vacía, sin error.
    let vacio = api
        .ok(
            "/api/v2/viajes?vista_informe=ejecutivo&desde=2030-01-01&hasta=2030-01-02",
            MONITORISTA,
        )
        .await;
    assert_eq!(
        vacio["informe"]["indicadores"]["total_tramos"], 0,
        "{vacio}"
    );
    assert_eq!(vacio["informe"]["detalle"]["total"], 0, "{vacio}");
    assert!(
        vacio["informe"]["detalle"]["filas"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r20_incidencias_una_vez_y_separadas(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;

    let kpi = api
        .ok(
            "/api/v2/viajes?vista_informe=kpis&desde=2026-12-16&hasta=2026-12-16&clientes=2",
            MONITORISTA,
        )
        .await;
    let informe = &kpi["informe"];
    // Dos incidencias del tramo 2001, la tercera anulada no cuenta.
    assert_eq!(informe["indicadores"]["total_incidencias"], 4, "{kpi}");
    let tipos = informe["tipos_incidencia"].as_array().unwrap();
    let por_tipo: std::collections::HashMap<&str, i64> = tipos
        .iter()
        .map(|t| (t["tipo"].as_str().unwrap(), t["cantidad"].as_i64().unwrap()))
        .collect();
    assert_eq!(por_tipo.get("Desconexión de batería"), Some(&2), "{kpi}");
    assert_eq!(por_tipo.get("Otro"), Some(&1), "{kpi}");
    assert_eq!(por_tipo.get("Sin tipo"), Some(&1), "{kpi}");
    // Sin la descripción libre en el desglose del informe.
    assert!(!informe.to_string().contains("Se ponchó"), "{informe}");

    // El detalle cuenta por tramo: el 2001 trae 2, no las duplica al total.
    let fila = informe["detalle"]["filas"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["folio"] == "PER-1" && f["tramo_numero"] == 1)
        .unwrap();
    assert_eq!(fila["incidencias"], 2, "{fila}");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_facetas_clientes_y_aislamiento(pool: PgPool) {
    let api = montar(&pool).await;
    sembrar(&pool).await;

    // El monitorista ve las opciones de cliente de su selección.
    let kpi = api
        .ok(
            "/api/v2/viajes?vista_informe=kpis&desde=2026-12-16&hasta=2026-12-16",
            MONITORISTA,
        )
        .await;
    let clientes = kpi["facetas"]["clientes"].as_array().unwrap();
    assert!(clientes.iter().any(|c| c["nombre"] == "Bajío"), "{kpi}");
    assert!(clientes.iter().any(|c| c["nombre"] == "Norte"), "{kpi}");
    // El cliente 3 solo tiene un viaje cancelado en el periodo y aun así
    // aparece en las opciones (2j/9): la faceta no excluye cancelados.
    assert!(clientes.iter().any(|c| c["nombre"] == "Sur"), "{kpi}");

    // La vista del periodo es solo de monitoreo (2j/1): un rol cliente
    // recibe 403, con y sin formato.
    let token_editor = api.token_de(EDITOR, true);
    let vista_cliente = api
        .pedir(
            axum::http::Method::GET,
            "/api/v2/viajes?vista_informe=kpis&desde=2026-12-16&hasta=2026-12-16",
            Some(&token_editor),
        )
        .await;
    assert_eq!(vista_cliente.estado, 403, "{}", vista_cliente.texto);
    assert_eq!(vista_cliente.error().0, "sin_permiso");
    let categoria_cliente = api
        .pedir(
            axum::http::Method::GET,
            "/api/v2/viajes?vista_informe=ejecutivo&categoria=en_ruta&desde=2026-12-16&hasta=2026-12-16",
            Some(&token_editor),
        )
        .await;
    assert_eq!(categoria_cliente.estado, 403, "{}", categoria_cliente.texto);

    // SQL directo como tracker_app: el editor no ve filas del otro cliente.
    let usuario = Usuario {
        id: EDITOR,
        rol: Rol::ClienteEditor,
        clientes: vec![2],
    };
    let mut tx = tracker_api::db::sesion::transaccion_de_lectura(&pool, &usuario)
        .await
        .unwrap();
    let ajenos: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM viajes WHERE cliente_id = 1 AND eliminado_at IS NULL",
    )
    .fetch_one(tx.conexion())
    .await
    .unwrap();
    assert_eq!(ajenos, 0);
}

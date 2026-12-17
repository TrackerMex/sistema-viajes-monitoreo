//! migracion-lectura-viajes, R11–R18 y R6/R10 en los KPI. Peticiones HTTP al
//! router con el reloj fijo en el mediodía del 11 de diciembre de 2026 (CDMX).
//! Las variantes del escenario se preparan en la base aislada de cada prueba.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use axum::http::StatusCode;
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, escenario};
use serde_json::{Value, json};
use sqlx::PgPool;

async fn preparar(pool: &PgPool, cambios: &'static str) {
    sqlx::raw_sql(cambios).execute(pool).await.unwrap();
}

fn ids(filas: &Value) -> Vec<i64> {
    filas
        .as_array()
        .unwrap()
        .iter()
        .map(|fila| fila["id"].as_i64().unwrap())
        .collect()
}

/// Contrastar cada página con el orden esperado, también la primera vacía.
async fn comprobar_paginas(api: &Api, recurso: &str, campo: &str, esperados: &[i64]) -> Value {
    let ruta = format!("/api/v2/{recurso}");
    let todo = api.ok(&ruta, ADMIN).await;
    assert_eq!(todo["pagina"], 1);
    assert_eq!(todo["limite"], 50);
    assert_eq!(todo["total"], esperados.len());
    assert_eq!(ids(&todo[campo]), esperados, "{ruta}");
    for limite in [1, 2, 3] {
        for pagina in 1..=esperados.len().div_ceil(limite) + 1 {
            let url = format!("{ruta}?limite={limite}&pagina={pagina}");
            let cuerpo = api.ok(&url, ADMIN).await;
            let inicio = ((pagina - 1) * limite).min(esperados.len());
            let fin = (inicio + limite).min(esperados.len());
            assert_eq!(cuerpo["pagina"], pagina, "{url}");
            assert_eq!(cuerpo["limite"], limite, "{url}");
            assert_eq!(cuerpo["total"], esperados.len(), "{url}");
            assert_eq!(
                cuerpo[campo].as_array().unwrap().as_slice(),
                &todo[campo].as_array().unwrap()[inicio..fin],
                "{url}"
            );
        }
    }
    todo
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_resumen_de_todas_las_paginas_y_facetas_sin_el_filtro_unidad(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool).await;
    let todos = api
        .ok(
            "/api/v2/viajes?incluir_resumen=true&limite=1&pagina=9",
            ADMIN,
        )
        .await;
    assert_eq!(todos["viajes"], json!([]));
    assert_eq!(
        todos["resumen"],
        json!({
            "total": 8, "planificados": 3, "en_curso": 2, "completados": 2, "cancelados": 1,
            "activos": 5, "en_curso_con_retraso": 2, "completados_con_retraso": 2,
            "activos_con_incidencias": 2
        })
    );

    // El 3 (LB-201, completado) queda fuera por fecha. El 6 (LB-202)
    // desaparece del resumen por unidad, pero sigue en las facetas.
    let filtrado = api
        .ok(
            "/api/v2/viajes?clientes=2&desde=2026-12-11&unidad=3&incluir_resumen=true",
            ADMIN,
        )
        .await;
    assert_eq!(ids(&filtrado["viajes"]), [5]);
    assert_eq!(
        filtrado["resumen"],
        json!({
            "total": 1, "planificados": 0, "en_curso": 1, "completados": 0, "cancelados": 0,
            "activos": 1, "en_curso_con_retraso": 1, "completados_con_retraso": 0,
            "activos_con_incidencias": 1
        })
    );
    assert_eq!(
        filtrado["facetas"]["unidades"],
        json!([
            {"unidad_id": 3, "economico": "LB-201", "cliente_nombre": "Logística Bajío", "viajes": 1},
            {"unidad_id": 4, "economico": "LB-202", "cliente_nombre": "Logística Bajío", "viajes": 1}
        ])
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_facetas_limitadas_a_las_primeras_dos_mil_unidades_en_orden(pool: PgPool) {
    escenario(&pool).await;
    // El orden por económico es el inverso del id.
    preparar(
        &pool,
        "
        INSERT INTO unidades (id, cliente_id, economico)
        SELECT n, 1, 'U-' || (13000 - n) FROM generate_series(1000, 3000) n;
        INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio)
        SELECT n, 1, n, 'FAC-' || n, '2027-02-01' FROM generate_series(1000, 3000) n;
        INSERT INTO viaje_tramos (id, viaje_id)
        SELECT n, n FROM generate_series(1000, 3000) n;
    ",
    )
    .await;
    let api = Api::nueva(pool).await;
    let cuerpo = api
        .ok(
            "/api/v2/viajes?desde=2027-02-01&incluir_resumen=true&limite=1",
            ADMIN,
        )
        .await;
    assert_eq!(cuerpo["resumen"]["total"], 2001);
    let filas = cuerpo["facetas"]["unidades"].as_array().unwrap();
    assert_eq!(filas.len(), 2000);
    for (i, fila) in filas.iter().enumerate() {
        assert_eq!(fila["unidad_id"], 3000 - i);
        assert_eq!(fila["viajes"], 1);
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_tramo_completo_catalogo_unicode_e_incidencias_por_fecha_e_id(pool: PgPool) {
    escenario(&pool).await;
    preparar(
        &pool,
        "
        UPDATE viaje_tramos SET destino = '  PATIO QUERÉTARO  ',
            created_at = '2026-12-10 10:00-06', updated_at = '2026-12-11 11:45-06'
            WHERE id = 12;
        UPDATE tramos_catalogo SET veces_usada = 4 WHERE cliente_id = 2 AND ruta = 'QRO-LEO';
        INSERT INTO viaje_incidencias (id, viaje_id, tramo_id, tipo, fecha)
        VALUES (42, 5, 12, 'Segunda', '2026-12-11 09:00-06'),
               (41, 5, 12, 'Primera', '2026-12-11 09:00-06');
    ",
    )
    .await;
    let api = Api::nueva(pool).await;
    let listado = api.ok("/api/v2/viajes?q=LB-0202", ADMIN).await;
    let detalle = api.ok("/api/v2/viajes/5", ADMIN).await;
    // R7–R9 de monitoreo amplían solo el detalle, no el listado.
    let mut comun = detalle["viaje"].as_object().unwrap().clone();
    assert!(comun.remove("version").unwrap().is_string());
    assert_eq!(
        comun.remove("eventos").unwrap(),
        json!({"pagina": 1, "limite": 50, "total": 0, "eventos": []})
    );
    // R43 de migracion-portal-cliente: el día de captura, también ahí.
    let dias: Vec<Value> = comun["tramos"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .map(|t| t.as_object_mut().unwrap().remove("dia_captura").unwrap())
        .collect();
    assert_eq!(dias, [json!("2026-12-11"), Value::Null]);
    let tramos = &comun["tramos"];
    assert_eq!(listado["viajes"], json!([comun]));
    assert_eq!(ids(tramos), [12, 13]);
    let mut primero = tramos[0].clone();
    let incidencias = primero
        .as_object_mut()
        .unwrap()
        .remove("incidencias")
        .unwrap();
    assert_eq!(
        primero,
        json!({
            "id": 12, "viaje_id": 5, "tramo_numero": 1, "despacho_id": 12,
            "origen": "Patio León", "lugar_carga": "Planta Silao", "destino": "  PATIO QUERÉTARO  ",
            "ruta": "LEO-QRO", "instrucciones": "Entregar en andén 2.", "operador_monitoreo": "GEO-02",
            "gps_estado": "Carr. 45D km 120, Gto.", "gps_timestamp": "2026-12-11T11:45:00-06:00",
            "salida_patio": "2026-12-11T08:00:00-06:00", "salida_patio_real": "2026-12-11T08:05:00-06:00",
            "cita_carga": "2026-12-11T09:00:00-06:00", "cita_carga_real": "2026-12-11T09:10:00-06:00",
            "salida_carga": "2026-12-11T10:00:00-06:00", "salida_carga_real": "2026-12-11T10:20:00-06:00",
            "descarga_programada": "2026-12-11T18:00:00-06:00", "descarga_real": null, "vacio_real": null,
            "requiere_regreso_origen": false, "regreso_origen_programado": null, "regreso_origen_real": null,
            "estado": "en_curso", "con_retraso": true, "veces_usada": 5, "es_favorito": true,
            "es_ruta_frecuente": true, "created_at": "2026-12-10T10:00:00-06:00",
            "updated_at": "2026-12-11T11:45:00-06:00"
        })
    );
    assert_eq!(ids(&incidencias), [41, 42, 3]);
    assert_eq!(
        incidencias[2],
        json!({
            "estado":"abierta", "importada":true,"version":incidencias[2]["version"],
            "id": 3, "tramo_id": 12, "tipo": "Falla mecánica", "severidad": "alta",
            "fecha": "2026-12-11T09:30:00-06:00", "direccion": "Carr. 45D km 110, Gto.",
            "notas": "Cambio de llanta", "created_at": "2026-12-11T12:00:00-06:00"
        })
    );
    assert_eq!(tramos[1].get("despacho_id"), Some(&Value::Null));
    assert_eq!(tramos[1]["veces_usada"], 4);
    assert_eq!(tramos[1]["es_favorito"], false);
    assert_eq!(tramos[1]["es_ruta_frecuente"], false);
    assert_eq!(tramos[1]["incidencias"], json!([]));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_despacho_por_dia_local_o_inicio_aun_en_papelera_y_sin_firma(pool: PgPool) {
    escenario(&pool).await;
    // Las 20:00 del tramo 14 son ya el día siguiente en UTC. El 15 pasa
    // a depender del inicio del viaje en vez de su salida de mañana.
    preparar(
        &pool,
        "
        UPDATE despachos SET eliminado_at = '2026-12-11 12:00-06' WHERE id = 14;
        UPDATE viaje_tramos SET salida_patio = NULL, origen = NULL, lugar_carga = '', destino = ' '
            WHERE id = 15;
        INSERT INTO tramos_catalogo (cliente_id, etiqueta, firma_ruta, veces_usada, es_favorito)
        VALUES (2, 'Sin lugares', '||', 9, true);
        INSERT INTO despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero)
        VALUES (81, 2, 4, 'LB-0203', '2026-12-11', 2),
               (82, 2, 4, 'LB-0203', '2026-12-12', 1);
    ",
    )
    .await;
    let api = Api::nueva(pool).await;
    let detalle = api.ok("/api/v2/viajes/6", ADMIN).await;
    let tramos = &detalle["viaje"]["tramos"];
    assert_eq!(tramos[0]["despacho_id"], 14);
    assert_eq!(tramos[1]["despacho_id"], 81);
    assert_eq!(tramos[1]["veces_usada"], 0);
    assert_eq!(tramos[1]["es_favorito"], false);
    assert_eq!(tramos[1]["es_ruta_frecuente"], false);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_detalle_incluye_cancelados_pero_los_excluye_de_agregados(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let detalle = api.ok("/api/v2/viajes/6", LECTOR_BAJIO).await;
    let viaje = &detalle["viaje"];
    assert_eq!(ids(&viaje["tramos"]), [14, 15]);
    assert_eq!(viaje["tramos"][1]["estado"], "cancelado");
    assert_eq!(viaje["total_tramos"], 1);
    assert_eq!(viaje["tramos_completados"], 0);
    assert_eq!(viaje["primera_salida"], "2026-12-11T20:00:00-06:00");
    assert_eq!(viaje["ultima_descarga"], "2026-12-12T02:00:00-06:00");

    preparar(
        &pool,
        "
        UPDATE viaje_tramos SET estado = 'cancelado' WHERE id = 14;
        UPDATE viajes SET estado = 'cancelado' WHERE id = 6;
    ",
    )
    .await;
    let cancelado = api.ok("/api/v2/viajes/6", ADMIN).await;
    let viaje = &cancelado["viaje"];
    assert_eq!(ids(&viaje["tramos"]), [14, 15]);
    assert_eq!(viaje["total_tramos"], 0);
    assert_eq!(viaje.get("primera_salida"), Some(&Value::Null));
    assert_eq!(viaje.get("ultima_descarga"), Some(&Value::Null));

    preparar(
        &pool,
        "UPDATE viaje_tramos SET eliminado_at = '2026-12-11 12:00-06' WHERE viaje_id = 6",
    )
    .await;
    let vacio = api.ok("/api/v2/viajes/6", ADMIN).await;
    assert_eq!(vacio["viaje"]["tramos"], json!([]));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_mismo_404_para_id_invalido_ausente_eliminado_invisible_o_ajeno(pool: PgPool) {
    escenario(&pool).await;
    preparar(
        &pool,
        "UPDATE viaje_tramos SET eliminado_at = '2026-12-11 12:00-06' WHERE viaje_id = 9",
    )
    .await;
    let api = Api::nueva(pool).await;
    for (id, usuario) in [
        ("0", ADMIN),
        ("-1", ADMIN),
        ("abc", ADMIN),
        ("9223372036854775808", ADMIN),
        ("9999", ADMIN),
        ("7", ADMIN),
        ("9", ADMIN),
        ("11", ADMIN),
        ("2", LECTOR_BAJIO),
        ("2", EDITOR_BAJIO),
    ] {
        let respuesta = api.get(&format!("/api/v2/viajes/{id}"), usuario).await;
        assert_eq!(
            respuesta.estado,
            StatusCode::NOT_FOUND,
            "{id} como {usuario}"
        );
        assert_eq!(
            respuesta.json(),
            json!({"error": {
                "code": "no_encontrado", "message": "No encontramos ese viaje."
            }}),
            "{id} como {usuario}"
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_unidades_activas_por_economico_cliente_obligatorio_y_lista_vacia(pool: PgPool) {
    escenario(&pool).await;
    preparar(
        &pool,
        "INSERT INTO unidades (id, cliente_id, economico) VALUES (80, 2, 'LB-100')",
    )
    .await;
    let api = Api::nueva(pool).await;
    let mut propias = api.ok("/api/v2/unidades?cliente=2", LECTOR_BAJIO).await;
    // R36 de migracion-portal-cliente: cada unidad lleva su versión.
    for unidad in propias["unidades"].as_array_mut().unwrap() {
        let version = unidad.as_object_mut().unwrap().remove("version").unwrap();
        assert_eq!(version.as_str().unwrap().len(), 64);
    }
    assert_eq!(
        propias,
        json!({"unidades": [
            {"id": 80, "economico": "LB-100", "placas": null, "operador": null,
             "operador_id": null, "telefonos": null, "equipos": null},
            {"id": 3, "economico": "LB-201", "placas": "GTO2015", "operador": "Carlos Ramírez Vega",
             "operador_id": 2, "telefonos": "4775550101", "equipos": "GPS-77120"},
            {"id": 4, "economico": "LB-202", "placas": "GTO2026", "operador": "Alberto Nava Ruiz",
             "operador_id": 3, "telefonos": null, "equipos": "GPS-77121"}
        ]})
    );
    for (id, usuario) in [(1, EDITOR_BAJIO), (9999, ADMIN)] {
        let vacia = api
            .ok(&format!("/api/v2/unidades?cliente={id}"), usuario)
            .await;
        assert_eq!(vacia, json!({"unidades": []}));
    }
    let falta = api.get("/api/v2/unidades", ADMIN).await;
    assert_eq!(falta.estado, StatusCode::BAD_REQUEST);
    assert_eq!(falta.error().0, "datos_invalidos");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_r10_r15_kpis_del_dia_solo_tramos_visibles_y_retrasos_al_mediodia(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let hoy = api.ok("/api/v2/kpis/hoy", ADMIN).await;
    assert_eq!(
        hoy,
        json!({
            "fecha": "2026-12-11",
            "viajes": {"total": 3, "planificados": 1, "en_curso": 2, "completados": 0, "cancelados": 0,
                "activos": 3, "en_curso_con_retraso": 2, "completados_con_retraso": 0,
                "activos_con_incidencias": 2},
            "tramos_en_curso": 2, "incidencias": {"total": 2, "alta": 1, "media": 1, "baja": 0}
        })
    );

    // El 5 cruza desde ayer. El 12 queda justo a tiempo. Solo el tramo
    // 13 añade una incidencia visible. El 15 está cancelado, el 16 en
    // papelera, el viaje 7 está eliminado y el 11 tiene unidad inactiva.
    preparar(
        &pool,
        "
        UPDATE viajes SET fecha_inicio = '2026-12-10' WHERE id = 5;
        UPDATE viajes SET fecha_inicio = '2026-12-11', fecha_fin = '2026-12-11' WHERE id IN (7, 11);
        UPDATE viaje_tramos SET salida_patio_real = salida_patio, cita_carga_real = cita_carga
            WHERE id = 12;
        UPDATE viaje_tramos SET estado = 'en_curso', salida_patio = '2026-12-11 05:00-06'
            WHERE id = 16 OR viaje_id IN (7, 11);
        INSERT INTO viaje_incidencias (viaje_id, tramo_id, tipo, severidad, fecha)
        SELECT viaje_id, id, 'Prueba', 'baja', '2026-12-11 10:00-06' FROM viaje_tramos
            WHERE id IN (13, 15, 16) OR viaje_id IN (7, 11);
    ",
    )
    .await;
    let bajio = api.ok("/api/v2/kpis/hoy?clientes=2", ADMIN).await;
    assert_eq!(
        bajio,
        json!({
            "fecha": "2026-12-11",
            "viajes": {"total": 2, "planificados": 1, "en_curso": 1, "completados": 0, "cancelados": 0,
                "activos": 2, "en_curso_con_retraso": 0, "completados_con_retraso": 0,
                "activos_con_incidencias": 1},
            "tramos_en_curso": 1, "incidencias": {"total": 2, "alta": 1, "media": 0, "baja": 1}
        })
    );
    assert_eq!(api.ok("/api/v2/kpis/hoy", LECTOR_BAJIO).await, bajio);
    let listado = api.ok("/api/v2/viajes?clientes=2&desde=2026-12-11&hasta=2026-12-11&incluir_resumen=true&limite=1", ADMIN).await;
    assert_eq!(bajio["viajes"], listado["resumen"]);
    // Un segundo de retraso basta, sin alterar los conteos de incidencias.
    preparar(
        &pool,
        "UPDATE viaje_tramos SET cita_carga_real = cita_carga + interval '1 second' WHERE id = 12",
    )
    .await;
    let mut esperado = bajio;
    esperado["viajes"]["en_curso_con_retraso"] = json!(1);
    assert_eq!(api.ok("/api/v2/kpis/hoy?clientes=2", ADMIN).await, esperado);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_despachos_visibles_orden_filtros_y_lectores_por_usuario(pool: PgPool) {
    escenario(&pool).await;
    preparar(
        &pool,
        "
        UPDATE usuarios SET email = 'zeta@bitacora.local' WHERE id = 3;
        INSERT INTO despacho_lectores (despacho_id, usuario_id) VALUES (12, 4), (12, 3);
        INSERT INTO despachos (id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero)
        VALUES (81, 2, 3, 'OTRO', '2026-12-11', 1);
    ",
    )
    .await;
    let api = Api::nueva(pool.clone()).await;
    let todos = comprobar_paginas(
        &api,
        "despachos",
        "despachos",
        &[19, 15, 1, 2, 12, 81, 14, 3, 4, 5, 20, 6, 7, 10, 11, 8, 9],
    )
    .await;
    let despacho = &todos["despachos"][4];
    assert_eq!(
        despacho,
        &json!({
            "id": 12, "cliente_id": 2, "cliente_nombre": "Logística Bajío", "unidad_id": 3,
            "economico": "LB-201", "placas": "GTO2015", "equipos": "GPS-77120",
            "operador": "Carlos Ramírez Vega", "telefonos": "4775550101", "folio": "LB-0202",
            "fecha_programada": "2026-12-11", "tramo_numero": 1, "ruta": "LEO-QRO",
            "origen": "Patio León", "lugar_carga": "Planta Silao", "destino": "Patio Querétaro",
            "instrucciones": "Entregar en andén 2.", "salida_patio_programada": "2026-12-11T08:00:00-06:00",
            "cita_carga": "2026-12-11T09:00:00-06:00", "salida_carga_programada": "2026-12-11T10:00:00-06:00",
            "descarga_programada": "2026-12-11T18:00:00-06:00",
            "lectores": ["lector.bajio@bitacora.local", "zeta@bitacora.local"]
        })
    );
    for (filtros, esperados) in [
        ("lector=ZETA%40BITACORA.LOCAL", vec![12, 3, 4]),
        (
            "clientes=1&desde=2026-12-11&hasta=2026-12-11",
            vec![3, 4, 5],
        ),
        (
            "clientes=2&desde=2026-12-11&lector=lector.bajio%40bitacora.local",
            vec![12],
        ),
        ("hasta=2026-12-09", vec![6, 7, 10, 11, 8, 9]),
    ] {
        let pagina = api
            .ok(&format!("/api/v2/despachos?{filtros}"), MONITORISTA)
            .await;
        assert_eq!(ids(&pagina["despachos"]), esperados, "{filtros}");
        assert_eq!(pagina["total"], esperados.len());
    }
    for (usuario, lectores) in [
        (LECTOR_BAJIO, json!(["lector.bajio@bitacora.local"])),
        (EDITOR_BAJIO, json!([])),
    ] {
        let pagina = api
            .ok(
                "/api/v2/despachos?desde=2026-12-11&hasta=2026-12-11",
                usuario,
            )
            .await;
        assert_eq!(ids(&pagina["despachos"]), [12, 81, 14]);
        assert_eq!(pagina["despachos"][0]["lectores"], lectores);
    }
    preparar(&pool, "UPDATE clientes SET activo = false WHERE id = 2").await;
    let inactivo = api.ok("/api/v2/despachos?clientes=2", ADMIN).await;
    assert_eq!(inactivo["total"], 0);
    assert_eq!(inactivo["despachos"], json!([]));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_seguimiento_por_cliente_efectivo_despachos_fechas_e_incidencias(pool: PgPool) {
    escenario(&pool).await;
    preparar(
        &pool,
        "
        INSERT INTO seguimiento_despacho (id, cliente_id, folio, unidad, fecha_programada)
        VALUES (90, 2, 'LB-OTRO', 'LB-201', '2026-12-11');
        INSERT INTO seguimiento_incidencias (id, seguimiento_id, tipo, severidad, fecha)
        VALUES (52, 2, 'Segunda', 'media', '2026-12-09 15:00-06'),
               (51, 2, 'Primera', 'alta', '2026-12-09 15:00-06');
    ",
    )
    .await;
    let api = Api::nueva(pool).await;
    let todo = comprobar_paginas(&api, "seguimiento", "seguimientos", &[90, 3, 1, 4, 2]).await;
    let filas = &todo["seguimientos"];
    assert_eq!(filas[1]["cliente_id"], 2);
    assert_eq!(filas[1]["despacho_id"], 12);
    assert_eq!(filas[1]["tramo_numero"], 1);
    assert_eq!(filas[1]["incidencias"], json!([]));
    for campo in ["cliente_id", "despacho_id", "tramo_numero"] {
        assert_eq!(filas[3].get(campo), Some(&Value::Null), "{campo}");
    }
    assert_eq!(
        filas[4],
        json!({
            "id": 2, "cliente_id": 2, "despacho_id": 6, "tramo_numero": 1, "folio": "LB-0201",
            "unidad": "LB-201", "fecha_programada": "2026-12-09", "operador_monitoreo": "GEO-02",
            "gps_estado": "Llegó a destino", "gps_timestamp": "2026-12-09T12:15:00-06:00",
            "real_salida_unidad": "2026-12-09T06:00:00-06:00", "real_carga": "2026-12-09T07:10:00-06:00",
            "real_salida": "2026-12-09T08:45:00-06:00", "real_descarga": "2026-12-09T12:20:00-06:00",
            "real_vacio": "2026-12-09T13:00:00-06:00", "requiere_regreso_origen": true,
            "regreso_origen_programado": "2026-12-09T19:00:00-06:00", "regreso_origen_real": "2026-12-09T19:20:00-06:00",
            "cita_salida_unidad": "2026-12-09T06:00:00-06:00", "cita_carga": "2026-12-09T07:00:00-06:00",
            "cita_salida": "2026-12-09T08:30:00-06:00", "cita_descarga": "2026-12-09T12:00:00-06:00",
            "confirmacion_entrega": "Recibido por almacén", "estatus": "Despacho realizado",
            "estatus_especial": "Regreso a origen", "observaciones": "Sin novedades",
            "incidencias": [
                {"id":51,"estado":"abierta","importada":true,"version":filas[4]["incidencias"][0]["version"],"tipo": "Primera", "severidad": "alta", "fecha": "2026-12-09T15:00:00-06:00", "direccion": null},
                {"id":52,"estado":"abierta","importada":true,"version":filas[4]["incidencias"][1]["version"],"tipo": "Segunda", "severidad": "media", "fecha": "2026-12-09T15:00:00-06:00", "direccion": null},
                {"id":2,"estado":"abierta","importada":true,"version":filas[4]["incidencias"][2]["version"],"tipo": "Retén de revisión", "severidad": "baja", "fecha": "2026-12-09T16:00:00-06:00", "direccion": "Carr. 45 km 80, Ags."}
            ]
        })
    );
    for (filtros, esperados) in [
        ("clientes=2", vec![90, 3, 2]),
        ("despachos=6,12", vec![3, 2]),
        ("desde=2026-12-10&hasta=2026-12-10", vec![4]),
        (
            "clientes=2&despachos=3,6,12&desde=2026-12-11&hasta=2026-12-11",
            vec![3],
        ),
    ] {
        let pagina = api
            .ok(&format!("/api/v2/seguimiento?{filtros}"), ADMIN)
            .await;
        assert_eq!(ids(&pagina["seguimientos"]), esperados, "{filtros}");
        assert_eq!(pagina["total"], esperados.len());
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_origen_destino_orden_desempates_y_despacho_en_papelera(pool: PgPool) {
    escenario(&pool).await;
    preparar(
        &pool,
        "
        INSERT INTO despacho_origen_destino (id, folio, unidad, fecha_programada)
        VALUES (80, 'ZZ-OTRO', 'ZZ-001', '2026-12-10'),
               (81, 'LB-OTRO', 'LB-201', '2026-12-10');
        UPDATE despachos SET eliminado_at = '2026-12-11 12:00-06' WHERE id = 6;
    ",
    )
    .await;
    let api = Api::nueva(pool).await;
    comprobar_paginas(&api, "origen-destino", "registros", &[1, 81, 3, 80, 2]).await;
    let bajio = api.ok("/api/v2/origen-destino", LECTOR_BAJIO).await;
    assert_eq!(
        bajio,
        json!({
            "total": 1, "pagina": 1, "limite": 50,
            "registros": [{"id": 2, "folio": "LB-0201", "unidad": "LB-201", "fecha_programada": "2026-12-09",
            "origen": "Patio León", "lugar_carga": null, "destino": "Almacén Aguascalientes"}]
        })
    );
}

// migracion-escritura-monitoreo: ampliación del detalle de la feature 5.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_version_estable_entre_relojes_y_sensible_a_cada_entidad(pool: PgPool) {
    use comun::clerk::{JwksLocal, RelojDePrueba, RelojFijo, estado};
    use tracker_api::db::{sesion::transaccion_de_usuario, version};
    use tracker_api::domain::roles::{Rol, Usuario};
    use tracker_api::routes::router;

    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let ruta = "/api/v2/viajes/5";
    let original = api.ok(ruta, ADMIN).await;
    let mut anterior = original["viaje"]["version"].as_str().unwrap().to_owned();
    let jwks = JwksLocal::con_la_principal().await;
    let mut estado = estado(pool.clone(), jwks.verificador(RelojDePrueba::nuevo()));
    estado.reloj = std::sync::Arc::new(RelojFijo(
        estado.reloj.ahora() + std::time::Duration::from_secs(86_400),
    ));
    let otro = Api::con_router(router(estado), jwks);
    let posterior = otro.ok(ruta, MONITORISTA).await;
    assert_eq!(posterior["viaje"]["version"], anterior);
    assert_eq!(original["viaje"]["tramos"][1]["con_retraso"], false);
    assert_eq!(posterior["viaje"]["tramos"][1]["con_retraso"], true);

    // El cálculo que usará la escritura puede ejecutarse en UTC, sin la
    // zona configurada para las respuestas de lectura.
    let usuario = Usuario {
        id: ADMIN,
        rol: Rol::Admin,
        clientes: vec![],
    };
    let mut tx = transaccion_de_usuario(&pool, &usuario).await.unwrap();
    sqlx::query("SET LOCAL TIME ZONE 'UTC'")
        .execute(tx.conexion())
        .await
        .unwrap();
    assert_eq!(version::viaje(&mut tx, 5).await.unwrap().unwrap(), anterior);
    tx.rollback().await.unwrap();

    preparar(
        &pool,
        "UPDATE despachos SET instrucciones='Fuera' WHERE id=14",
    )
    .await;
    assert_eq!(api.ok(ruta, ADMIN).await["viaje"]["version"], anterior);
    for cambio in [
        "UPDATE viaje_tramos SET salida_patio_real = salida_patio WHERE id=12",
        "UPDATE despachos SET instrucciones='Revisar' WHERE id=12",
        "UPDATE viaje_incidencias SET notas='Revisar' WHERE viaje_id=5 AND tramo_id=12",
        "UPDATE viaje_tramos SET eliminado_at='2026-12-11 11:00-06' WHERE id=13",
        "UPDATE viaje_tramos SET eliminado_at=NULL WHERE id=13",
        "UPDATE viajes SET estado='completado' WHERE id=5",
    ] {
        preparar(&pool, cambio).await;
        let detalle = api.ok(ruta, ADMIN).await;
        let actual = detalle["viaje"]["version"].as_str().unwrap();
        assert_ne!(actual, anterior, "{cambio}");
        anterior = actual.to_owned();
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_r8_r9_eventos_del_viaje_con_autor_nota_regla_y_desempate(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let ruta = "/api/v2/viajes/5";
    let antes = api.ok(ruta, MONITORISTA).await;
    // El nombre del autor y el folio se toman de la instantánea histórica.
    // El segundo viaje y la fila sin viaje comparten folio a propósito. Un
    // evento administrativo no puede llevar viaje ni folio: lo impide la base
    // (administracion_base, R16 de migracion-administracion).
    preparar(&pool, r#"
        INSERT INTO bitacora_eventos
          (id, operacion_id, instante, actor_id, actor_nombre, accion, entidad, entidad_id,
           cliente_id, viaje_id, folio, tramo_numero, antes, despues, motivo, regla_proponente)
          OVERRIDING SYSTEM VALUE VALUES
          (11, gen_random_uuid(), '2026-12-12 10:10-06', 2, 'Luz', 'nota_agregada', 'viaje', 5,
           2, 5, 'ANTERIOR', NULL, NULL, '{"texto":"Avisar a GEO-04"}', NULL, NULL),
          (12, gen_random_uuid(), '2026-12-12 10:10-06', 1, 'Ana', 'cambio_estado', 'tramo', 12,
           2, 5, 'ANTERIOR', 1, '{"estado":"pendiente"}', '{"estado":"en_curso"}', 'Avance', 'inicio'),
          (13, gen_random_uuid(), '2026-12-11 08:00-06', 1, 'Ana', 'nota_agregada', 'viaje', 5,
           2, 5, 'ANTERIOR', NULL, NULL, '{"texto":"Carga"}', NULL, NULL),
          (14, gen_random_uuid(), '2026-12-13 10:00-06', 1, 'Ana', 'nota_agregada', 'viaje', 3,
           2, 3, 'LB-0202', NULL, NULL, '{"texto":"Otro viaje"}', NULL, NULL),
          (15, gen_random_uuid(), '2026-12-13 10:00-06', 1, 'Ana', 'alta', 'otra', 2,
           2, NULL, 'LB-0202', NULL, NULL, '{}', NULL, NULL),
          (16, gen_random_uuid(), '2026-12-13 10:00-06', 1, 'Ana', 'alta', 'otra', 2,
           2, 5, 'LB-0202', NULL, NULL, '{}', NULL, NULL)
    "#).await;
    let uno = api
        .ok("/api/v2/viajes/5?limite_eventos=2", MONITORISTA)
        .await;
    let eventos = &uno["viaje"]["eventos"];
    assert_eq!(eventos["total"], 3);
    assert_eq!(eventos["pagina"], 1);
    assert_eq!(eventos["limite"], 2);
    assert_eq!(ids(&eventos["eventos"]), [12, 11]);
    assert_eq!(
        eventos["eventos"][0],
        json!({
            "id":12, "instante":"2026-12-12T10:10:00-06:00", "actor_nombre":"Ana",
            "accion":"cambio_estado", "entidad":"tramo", "tramo_numero":1,
            "antes":{"estado":"pendiente"}, "despues":{"estado":"en_curso"},
            "motivo":"Avance", "regla_proponente":"inicio"
        })
    );
    assert_eq!(eventos["eventos"][1]["despues"]["texto"], "Avisar a GEO-04");
    assert_eq!(eventos["eventos"][1]["actor_nombre"], "Luz");
    assert_ne!(uno["viaje"]["version"], antes["viaje"]["version"]);
    for (pagina, esperados) in [(2, vec![13]), (3, vec![])] {
        let detalle = api
            .ok(
                &format!("{ruta}?pagina_eventos={pagina}&limite_eventos=2"),
                ADMIN,
            )
            .await;
        let viaje = &detalle["viaje"];
        assert_eq!(viaje["version"], uno["viaje"]["version"]);
        assert_eq!(viaje["eventos"]["pagina"], pagina);
        assert_eq!(viaje["eventos"]["total"], 3);
        assert_eq!(ids(&viaje["eventos"]["eventos"]), esperados);
    }
    // R6 y R9. Cambios operativos con vínculo explícito siguen en la
    // bitácora aunque la entidad afectada no sea el viaje o un tramo.
    preparar(
        &pool,
        r#"
        INSERT INTO bitacora_eventos
          (id, operacion_id, instante, actor_id, actor_nombre, accion, entidad, entidad_id,
           cliente_id, viaje_id, folio)
          OVERRIDING SYSTEM VALUE VALUES
          (17, gen_random_uuid(), '2026-12-13 10:00-06', 2, 'Luz', 'alta', 'incidencia', 2,
           2, 5, 'LB-0202'),
          (18, gen_random_uuid(), '2026-12-13 10:00-06', 1, 'Ana', 'aplicada', 'solicitud', 3,
           2, 5, 'LB-0202'),
          (19, gen_random_uuid(), '2026-12-13 10:00-06', 1, 'Ana', 'cambio', 'despacho', 12,
           2, 5, 'LB-0202'),
          (20, gen_random_uuid(), '2026-12-13 10:00-06', 1, 'Ana', 'cambio', 'despacho', 12,
           1, 5, 'LB-0202')
    "#,
    )
    .await;
    let actual = api.ok(ruta, ADMIN).await;
    assert_ne!(actual["viaje"]["version"], uno["viaje"]["version"]);
    assert_eq!(
        ids(&actual["viaje"]["eventos"]["eventos"]),
        [19, 18, 17, 12, 11, 13]
    );
    for cliente in [LECTOR_BAJIO, EDITOR_BAJIO] {
        let detalle = api
            .ok(
                "/api/v2/viajes/5?pagina_eventos=2&limite_eventos=1",
                cliente,
            )
            .await;
        assert_eq!(detalle, api.ok(ruta, cliente).await);
        assert!(detalle["viaje"].get("eventos").is_none());
        // Solo el que corrige necesita la versión (R9 y R43 de
        // migracion-portal-cliente). La bitácora no cambia la suya: no la ve.
        assert_eq!(
            detalle["viaje"].get("version").is_some(),
            cliente == EDITOR_BAJIO
        );
        assert_eq!(
            detalle["viaje"]["tramos"][0]["salida_patio_real"],
            "2026-12-11T08:05:00-06:00"
        );
        for url in [
            "/api/v2/viajes?incluir_resumen=true",
            ruta,
            "/api/v2/seguimiento",
        ] {
            let texto = api.ok(url, cliente).await.to_string();
            assert!(!texto.contains("GEO-"));
            assert!(!texto.contains("Avisar a"));
            assert!(!texto.contains("\"eventos\""));
        }
        let filtro = api
            .get(
                "/api/v2/viajes?monitorista=GEO-04&incluir_resumen=true",
                cliente,
            )
            .await;
        assert_eq!(filtro.estado, StatusCode::FORBIDDEN);
        assert!(filtro.json().get("total").is_none());
    }
}

//! Programar un viaje desde el portal (specs/migracion-portal-cliente,
//! R3–R9, R11–R22).
#![allow(clippy::unwrap_used)]

mod comun;

use axum::http::{StatusCode, header};
use comun::lectura::{Api, EDITOR_BAJIO, LECTOR_BAJIO};
use comun::portal::{Envio, esperar, eventos, mandar, mandar_texto, rechazo};
use comun::programar::{
    ANA, HOY, JUAN, LUIS, OTRA_UNIDAD, SIN_OPERADOR, UNIDAD, al_tope, api_a_las, con, ejecutar,
    escapado, filas, foto, heredado, jornada, montar, relleno, tramo, tramo_al_tope, viaje,
};
use serde_json::{Value, json};
use sqlx::PgPool;

fn alta(cuerpo: Value) -> Envio<'static> {
    Envio::alta("viajes", cuerpo)
}

async fn programar(api: &Api, cuerpo: Value) -> Value {
    esperar(api, alta(cuerpo), 201).await["viaje"].take()
}

/// Un rechazo que además no cambia la base.
async fn sin_cambios(pool: &PgPool, api: &Api, envio: Envio<'_>, estado: u16) -> (String, String) {
    let antes = foto(pool).await;
    let error = rechazo(api, envio, estado).await;
    assert_eq!(foto(pool).await, antes, "la base cambió: {error:?}");
    error
}

fn error(codigo: &str, mensaje: &str) -> (String, String) {
    (codigo.to_owned(), mensaje.to_owned())
}

const FUERA_DEL_CALENDARIO: &str =
    "debe ser de un año entre el 1 y el 9999 en hora de Ciudad de México";

fn invalido(campo: &str, regla: &str) -> (String, String) {
    error("datos_invalidos", &format!("Revisa «{campo}»: {regla}."))
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_r20_r21_r22_guarda_el_viaje_completo_en_una_operacion(pool: PgPool) {
    let api = montar(&pool).await;
    // Dos días y un regreso al tercero; el folio y los textos con espacios.
    let primero = con(
        jornada(HOY),
        json!({
            "ruta": "  León - Querétaro ",
            "lugar_carga": "Planta 2",
            "instrucciones": "Llamar al llegar.\nPedir sello.",
        }),
    );
    let segundo = con(
        tramo("2026-12-17", ["22:00", "23:30", "23:45", "23:50"]),
        json!({
            "origen": "Patio Querétaro",
            "destino": "Patio León",
            "ruta": "",
            "requiere_regreso_origen": true,
            "regreso_origen_programado": "2026-12-18T07:00:00Z",
        }),
    );
    let respuesta = mandar(
        &api,
        alta(viaje("  TN-100 ", UNIDAD, JUAN, vec![primero, segundo])),
    )
    .await;
    assert_eq!(respuesta.estado, StatusCode::CREATED, "{}", respuesta.texto);
    assert_eq!(respuesta.cabecera(header::LOCATION), "/api/v2/viajes/1000");
    let cuerpo = respuesta.json();
    // R11: la misma forma que el detalle, con su versión y sus días de captura.
    assert_eq!(cuerpo, api.ok("/api/v2/viajes/1000", EDITOR_BAJIO).await);
    let v = &cuerpo["viaje"];
    for (campo, valor) in [
        ("folio", json!("TN-100")),
        ("cliente_id", json!(2)),
        ("unidad_id", json!(UNIDAD)),
        ("operador", json!("Juan Pérez")),
        ("estado", json!("planificado")),
        ("notas", Value::Null),
        ("fecha_inicio", json!("2026-12-16")),
        ("fecha_fin", json!("2026-12-18")),
        ("total_tramos", json!(2)),
    ] {
        assert_eq!(v[campo], valor, "{campo}");
    }
    let t = &v["tramos"][1];
    for (campo, valor) in [
        ("tramo_numero", json!(2)),
        ("estado", json!("pendiente")),
        ("ruta", Value::Null),
        ("salida_patio", json!("2026-12-17T22:00:00-06:00")),
        (
            "regreso_origen_programado",
            json!("2026-12-18T01:00:00-06:00"),
        ),
        ("dia_captura", json!("2026-12-16")),
        ("despacho_id", json!(3001)),
    ] {
        assert_eq!(t[campo], valor, "{campo}");
    }

    // Solo las columnas programadas: lo real, el GPS y el monitorista, nulos.
    assert_eq!(
        filas(
            &pool,
            "SELECT created_by_usuario_id, eliminado_at FROM viajes"
        )
        .await,
        [json!({ "created_by_usuario_id": EDITOR_BAJIO, "eliminado_at": null })]
    );
    assert_eq!(
        filas(
            &pool,
            "SELECT count(*) FROM viaje_tramos WHERE num_nonnulls(salida_patio_real, \
                cita_carga_real, salida_carga_real, descarga_real, vacio_real, \
                regreso_origen_real, gps_estado, gps_timestamp, operador_monitoreo) = 0",
        )
        .await,
        [json!({ "count": 2 })]
    );
    // R20: un despacho por tramo, con la fecha local de su salida de patio.
    assert_eq!(
        filas(
            &pool,
            "SELECT cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, \
                lugar_carga, destino, instrucciones, source_system, created_by, legacy_key, \
                planificador_creado_at = '2026-12-16T12:00:00-06:00' AS creado_ahora \
             FROM despachos ORDER BY id",
        )
        .await,
        [
            json!({
                "cliente_id": 2, "unidad_id": UNIDAD, "folio": "TN-100",
                "fecha_programada": "2026-12-16", "tramo_numero": 1,
                "ruta": "León - Querétaro", "origen": "Patio León", "lugar_carga": "Planta 2",
                "destino": "Patio Querétaro",
                "instrucciones": "Llamar al llegar.\nPedir sello.",
                "source_system": "planificador", "created_by": EDITOR_BAJIO, "legacy_key": null,
                "creado_ahora": true
            }),
            json!({
                "cliente_id": 2, "unidad_id": UNIDAD, "folio": "TN-100",
                "fecha_programada": "2026-12-17", "tramo_numero": 2,
                "ruta": null, "origen": "Patio Querétaro", "lugar_carga": null,
                "destino": "Patio León", "instrucciones": null,
                "source_system": "planificador", "created_by": EDITOR_BAJIO, "legacy_key": null,
                "creado_ahora": true
            }),
        ]
    );
    assert_eq!(
        filas(
            &pool,
            "SELECT count(*) FROM despachos d JOIN viaje_tramos t USING (tramo_numero) \
             WHERE (d.salida_patio_programada, d.cita_carga, d.salida_carga_programada, \
                d.descarga_programada) = (t.salida_patio, t.cita_carga, t.salida_carga, \
                t.descarga_programada)",
        )
        .await,
        [json!({ "count": 2 })]
    );
    // R21: las dos rutas, sin sumar usos.
    assert_eq!(
        filas(
            &pool,
            "SELECT etiqueta, ruta, origen_tipo, veces_usada, activo, ultima_vez_usada \
             FROM tramos_catalogo ORDER BY id"
        )
        .await,
        [
            json!({
                "etiqueta": "Patio León → Patio Querétaro", "ruta": "León - Querétaro",
                "origen_tipo": "historial", "veces_usada": 0, "activo": true,
                "ultima_vez_usada": null
            }),
            json!({
                "etiqueta": "Patio Querétaro → Patio León", "ruta": null,
                "origen_tipo": "historial", "veces_usada": 0, "activo": true,
                "ultima_vez_usada": null
            }),
        ]
    );
    // R7: un evento por entidad, del editor y con la misma operación.
    let guardados = eventos(&pool).await;
    let resumen: Vec<Value> = guardados
        .iter()
        .map(|e| {
            json!([
                e["accion"],
                e["entidad_id"],
                e["viaje_id"],
                e["folio"],
                e["tramo_numero"]
            ])
        })
        .collect();
    assert_eq!(
        resumen,
        [
            json!(["viaje_creado", 1000, 1000, "TN-100", null]),
            json!(["tramo_creado", 2000, 1000, "TN-100", 1]),
            json!(["despacho_creado", 3000, 1000, "TN-100", 1]),
            json!(["ruta_agregada", 4000, null, null, null]),
            json!(["tramo_creado", 2001, 1000, "TN-100", 2]),
            json!(["despacho_creado", 3001, 1000, "TN-100", 2]),
            json!(["ruta_agregada", 4001, null, null, null]),
        ]
    );
    for evento in &guardados {
        assert_eq!(evento["actor_id"], EDITOR_BAJIO);
        assert_eq!(evento["actor_nombre"], "Eva Editora");
        assert_eq!(evento["cliente_id"], 2);
        assert_eq!(evento["motivo"], Value::Null);
        assert_eq!(evento["regla_proponente"], Value::Null);
    }
    assert_eq!(
        filas(
            &pool,
            "SELECT count(DISTINCT operacion_id) FROM bitacora_eventos"
        )
        .await,
        [json!({ "count": 1 })]
    );
    // El lector ve el viaje, sin la versión: no escribe.
    let lector = api.ok("/api/v2/viajes/1000", LECTOR_BAJIO).await;
    assert_eq!(lector["viaje"]["version"], Value::Null);
    assert_eq!(lector["viaje"]["tramos"][0]["dia_captura"], "2026-12-16");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_lo_que_no_es_del_cliente_responde_igual_que_lo_que_no_existe(pool: PgPool) {
    let api = montar(&pool).await;
    let cuerpo = |cambios: Value| con(viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)]), cambios);
    // Ajeno, dado de baja y que no existe.
    for (campo, ids, mensaje) in [
        ("cliente_id", [1, 3, 99], "No encontramos ese cliente."),
        ("unidad_id", [101, 204, 999], "No encontramos esa unidad."),
        ("operador_id", [11, 24, 999], "No encontramos ese operador."),
    ] {
        for id in ids {
            let envio = alta(cuerpo(json!({ campo: id })));
            assert_eq!(
                sin_cambios(&pool, &api, envio, 404).await,
                error("no_encontrado", mensaje),
                "{campo} {id}"
            );
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_un_campo_de_monitoreo_es_403_antes_que_cualquier_400(pool: PgPool) {
    let api = montar(&pool).await;
    let en_el_tramo = con(
        jornada(HOY),
        json!({ "salida_patio_real": null, "otro": 1 }),
    );
    for cuerpo in [
        con(
            viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)]),
            json!({ "notas": "x" }),
        ),
        con(
            viaje("F-1", UNIDAD, JUAN, vec![]),
            json!({ "estado": "en_curso" }),
        ),
        viaje("", UNIDAD, JUAN, vec![jornada(HOY), en_el_tramo]),
    ] {
        assert_eq!(
            sin_cambios(&pool, &api, alta(cuerpo), 403).await,
            error("sin_permiso", "Tu rol no tiene permiso para esta sección.")
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r12_nombra_el_primer_campo_que_falta_o_que_no_cumple(pool: PgPool) {
    let api = montar(&pool).await;
    let base = viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)]);
    let sin = |campo: &str| {
        let mut cuerpo = base.clone();
        cuerpo.as_object_mut().unwrap().remove(campo);
        cuerpo
    };
    let segundo = |cambios: Value| {
        con(
            base.clone(),
            json!({ "tramos": [jornada(HOY), con(jornada("2026-12-17"), cambios)] }),
        )
    };
    let obligatorio = "es obligatorio";
    let mut casos = vec![
        (
            json!([]),
            "cuerpo",
            "usa un objeto JSON no vacío sin claves repetidas",
        ),
        (
            con(base.clone(), json!({ "folio": "  " })),
            "folio",
            obligatorio,
        ),
        (
            con(base.clone(), json!({ "folio": "F".repeat(101) })),
            "folio",
            "debe tener como máximo 100 caracteres",
        ),
        (
            con(base.clone(), json!({ "unidad_id": "201" })),
            "unidad_id",
            "debe ser un número entero positivo",
        ),
        (
            con(base.clone(), json!({ "color": "dato privado" })),
            "color",
            "no es un campo de esta ruta",
        ),
        (
            con(base.clone(), json!({ "tramos": {} })),
            "tramos",
            "debe ser una lista",
        ),
        (
            con(base.clone(), json!({ "tramos": [] })),
            "tramos",
            "debe traer al menos un tramo",
        ),
        (
            segundo(json!({ "id": 7 })),
            "tramos[2].id",
            "no es un campo de esta ruta",
        ),
        (
            segundo(json!({ "cita_carga": "2026-12-17T09:00:00" })),
            "tramos[2].cita_carga",
            "debe ser fecha y hora RFC 3339 con segundos y zona",
        ),
        (
            segundo(json!({ "ruta": "R".repeat(101) })),
            "tramos[2].ruta",
            "debe tener como máximo 100 caracteres",
        ),
        (
            segundo(json!({ "lugar_carga": "L".repeat(256) })),
            "tramos[2].lugar_carga",
            "debe tener como máximo 255 caracteres",
        ),
        (
            segundo(json!({ "instrucciones": "I".repeat(2001) })),
            "tramos[2].instrucciones",
            "debe tener como máximo 2000 caracteres",
        ),
        (
            segundo(json!({ "requiere_regreso_origen": "si" })),
            "tramos[2].requiere_regreso_origen",
            "debe ser verdadero o falso",
        ),
    ];
    for campo in ["cliente_id", "folio", "unidad_id", "operador_id", "tramos"] {
        casos.push((sin(campo), campo, obligatorio));
    }
    let faltantes = [
        "origen",
        "destino",
        "salida_patio",
        "cita_carga",
        "salida_carga",
        "descarga_programada",
    ]
    .map(|campo| (campo, format!("tramos[2].{campo}")));
    for (campo, nombre) in &faltantes {
        casos.push((segundo(json!({ *campo: null })), nombre, obligatorio));
        casos.push((segundo(json!({ *campo: "" })), nombre, obligatorio));
    }
    let antes = foto(&pool).await;
    for (cuerpo, campo, regla) in casos {
        let recibido = rechazo(&api, alta(cuerpo.clone()), 400).await;
        assert_eq!(recibido, invalido(campo, regla), "{cuerpo}");
    }
    assert_eq!(foto(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_r14_r15_los_horarios_van_en_orden_y_los_tramos_encadenados(pool: PgPool) {
    let api = montar(&pool).await;
    let manana = "2026-12-17";
    let con_regreso = |hora: &str| {
        json!({
            "requiere_regreso_origen": true,
            "regreso_origen_programado": format!("{manana}T{hora}:00-06:00"),
        })
    };
    // Los textos completos: la pantalla los enseña como vienen.
    for (tramos, campo, regla) in [
        (
            vec![
                jornada(HOY),
                tramo(manana, ["09:00", "09:00", "10:00", "18:00"]),
            ],
            "tramos[2].cita_carga",
            "debe ser posterior a la salida de patio del tramo",
        ),
        (
            vec![tramo(HOY, ["08:00", "09:00", "08:59", "18:00"])],
            "tramos[1].salida_carga",
            "debe ser posterior a la cita de carga del tramo",
        ),
        (
            vec![tramo(HOY, ["08:00", "09:00", "10:00", "10:00"])],
            "tramos[1].descarga_programada",
            "debe ser posterior a la salida de carga del tramo",
        ),
        (
            vec![
                jornada(HOY),
                tramo(HOY, ["18:00", "19:00", "20:00", "21:00"]),
            ],
            "tramos[2].salida_patio",
            "debe ser posterior a la descarga del tramo anterior",
        ),
        (
            vec![con(jornada(manana), con_regreso("18:00"))],
            "tramos[1].regreso_origen_programado",
            "debe ser posterior a la descarga del tramo",
        ),
        (
            vec![con(
                jornada(manana),
                json!({ "regreso_origen_programado": "2026-12-17T20:00:00-06:00" }),
            )],
            "tramos[1].regreso_origen_programado",
            "solo se captura si el tramo requiere regreso a origen",
        ),
    ] {
        let envio = alta(viaje("F-1", UNIDAD, JUAN, tramos));
        assert_eq!(
            sin_cambios(&pool, &api, envio, 400).await,
            invalido(campo, regla)
        );
    }
    // Un segundo después, y con regreso pero sin su hora, se acepta.
    let siguiente = con(
        tramo(HOY, ["18:00", "19:00", "20:00", "21:00"]),
        json!({
            "salida_patio": "2026-12-16T18:00:01-06:00",
            "requiere_regreso_origen": true,
        }),
    );
    let v = programar(
        &api,
        viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY), siguiente]),
    )
    .await;
    assert_eq!(v["tramos"][1]["requiere_regreso_origen"], true);
    assert_eq!(v["tramos"][1]["regreso_origen_programado"], Value::Null);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_hoy_es_el_dia_de_mexico_hasta_la_medianoche(pool: PgPool) {
    montar(&pool).await;
    // 23:59:59 en Ciudad de México ya es el día siguiente en UTC.
    let antes = api_a_las(&pool, "2026-12-16T23:59:59-06:00").await;
    let despues = api_a_las(&pool, "2026-12-17T00:00:00-06:00").await;
    let ayer = viaje("F-1", UNIDAD, JUAN, vec![jornada("2026-12-15")]);
    assert_eq!(
        sin_cambios(&pool, &antes, alta(ayer), 400).await,
        invalido(
            "tramos[1].salida_patio",
            "no puede ser de un día anterior a hoy"
        )
    );
    let de_hoy = viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)]);
    assert_eq!(
        sin_cambios(&pool, &despues, alta(de_hoy.clone()), 400).await,
        invalido(
            "tramos[1].salida_patio",
            "no puede ser de un día anterior a hoy"
        )
    );
    // Horas que ya pasaron, pero de hoy: se aceptan como en el PHP.
    let v = programar(&antes, de_hoy).await;
    assert_eq!(v["tramos"][0]["dia_captura"], "2026-12-16");
    let v = programar(
        &despues,
        viaje("F-2", OTRA_UNIDAD, ANA, vec![jornada("2026-12-17")]),
    )
    .await;
    assert_eq!(v["tramos"][0]["dia_captura"], "2026-12-17");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_un_empalme_de_la_unidad_o_del_operador_es_409(pool: PgPool) {
    let api = montar(&pool).await;
    // La marca del cliente no cambia la regla (producto §6).
    ejecutar(
        &pool,
        "UPDATE clientes SET permite_viajes_simultaneos = true WHERE id = 2",
    )
    .await;
    programar(&api, viaje("TN-1", UNIDAD, JUAN, vec![jornada(HOY)])).await;
    let tarde = tramo(HOY, ["17:59", "19:00", "20:00", "21:00"]);
    assert_eq!(
        sin_cambios(
            &pool,
            &api,
            alta(viaje("TN-2", UNIDAD, JUAN, vec![tarde.clone()])),
            409
        )
        .await,
        error(
            "empalme",
            "La unidad B-201 ya tiene el viaje TN-1 en ese horario."
        )
    );
    // El mismo operador en otra unidad: tampoco queda asignado.
    assert_eq!(
        sin_cambios(
            &pool,
            &api,
            alta(viaje("TN-2", OTRA_UNIDAD, JUAN, vec![tarde])),
            409
        )
        .await,
        error(
            "empalme",
            "El operador Juan Pérez ya tiene el viaje TN-1 en ese horario."
        )
    );
    // Dos intervalos que solo se tocan no se empalman.
    let pegado = tramo(HOY, ["18:00", "19:00", "20:00", "21:00"]);
    programar(&api, viaje("TN-2", UNIDAD, JUAN, vec![pegado])).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_el_operador_del_viaje_queda_asignado_a_la_unidad(pool: PgPool) {
    let api = montar(&pool).await;
    let antes = api.ok("/api/v2/unidades?cliente=2", EDITOR_BAJIO).await;
    let v = programar(&api, viaje("TN-1", UNIDAD, LUIS, vec![jornada(HOY)])).await;
    assert_eq!(v["operador"], "Luis Mora");
    // El texto libre del PHP no estorba; lo demás de la unidad se conserva.
    let despues = api.ok("/api/v2/unidades?cliente=2", EDITOR_BAJIO).await;
    let unidad = |lista: &Value| comun::portal::con_id(&lista["unidades"], UNIDAD);
    let (antes, despues) = (unidad(&antes), unidad(&despues));
    assert_eq!(despues["operador"], "Luis Mora");
    assert_eq!(despues["operador_id"], LUIS);
    assert_eq!(despues["telefonos"], "4771112233");
    assert_ne!(despues["version"], antes["version"]);
    let guardados = eventos(&pool).await;
    assert_eq!(guardados[0]["accion"], "unidad_cambiada");
    assert_eq!(guardados[0]["entidad_id"], UNIDAD);
    assert_eq!(guardados[0]["viaje_id"], Value::Null);
    assert_eq!(
        guardados[0]["antes"],
        json!({ "operador_id": JUAN, "operador": "Juan Pérez" })
    );
    assert_eq!(
        guardados[0]["despues"],
        json!({ "operador_id": LUIS, "operador": "Luis Mora" })
    );

    // Ana tiene un viaje mañana con su unidad. La 201 también sale mañana:
    // ponerle a Ana empalmaría ese otro viaje, aunque el nuevo sea de otro día.
    programar(
        &api,
        viaje("TN-2", OTRA_UNIDAD, ANA, vec![jornada("2026-12-17")]),
    )
    .await;
    programar(
        &api,
        viaje("TN-3", UNIDAD, LUIS, vec![jornada("2026-12-17")]),
    )
    .await;
    assert_eq!(
        sin_cambios(
            &pool,
            &api,
            alta(viaje("TN-4", UNIDAD, ANA, vec![jornada("2026-12-19")])),
            409
        )
        .await,
        error(
            "empalme",
            "El operador Ana Ruiz ya tiene el viaje TN-2 en ese horario."
        )
    );
    // Una unidad sin operador recibe al suyo.
    let v = programar(
        &api,
        viaje("TN-4", SIN_OPERADOR, ANA, vec![jornada("2026-12-19")]),
    )
    .await;
    assert_eq!(v["operador"], "Ana Ruiz");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_r20_un_folio_no_se_repite_ni_pisa_un_despacho(pool: PgPool) {
    let api = montar(&pool).await;
    heredado(
        &pool,
        900,
        (" Águila-7 ", UNIDAD),
        (HOY, None),
        &[jornada(HOY)],
        None,
    )
    .await;
    let otro_dia = |folio: &str| viaje(folio, UNIDAD, JUAN, vec![jornada("2026-12-20")]);
    assert_eq!(
        sin_cambios(&pool, &api, alta(otro_dia(" aguila-7")), 409).await,
        error(
            "folio_repetido",
            "Ya hay un viaje con el folio aguila-7. Usa otro folio."
        )
    );
    // En la papelera el folio queda libre, pero no su despacho.
    ejecutar(
        &pool,
        "UPDATE viajes SET eliminado_at = now(), folio = 'Águila-7' WHERE id = 900;
         INSERT INTO despachos (cliente_id, unidad_id, folio, fecha_programada, tramo_numero,
            source_system, eliminado_at)
         VALUES (2, 201, 'Águila-7', '2026-12-20', 1, 'bitacora', now());",
    )
    .await;
    assert_eq!(
        sin_cambios(&pool, &api, alta(otro_dia("aguila-7")), 409).await,
        error(
            "folio_repetido",
            "Ya hay un viaje con el folio aguila-7. Usa otro folio."
        )
    );
    ejecutar(&pool, "UPDATE despachos SET folio = 'otro'").await;
    // Con su misma fecha, unidad y tramo, el viaje de la papelera dejaría sin
    // vínculo al despacho nuevo (R20).
    assert_eq!(
        sin_cambios(
            &pool,
            &api,
            alta(viaje("aguila-7", UNIDAD, JUAN, vec![jornada(HOY)])),
            409
        )
        .await
        .0,
        "folio_repetido"
    );
    programar(&api, otro_dia("aguila-7")).await;
    // El folio de otro cliente no estorba.
    ejecutar(
        &pool,
        "INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio)
         VALUES (1, 101, 'N-1', '2026-12-16')",
    )
    .await;
    programar(
        &api,
        viaje("N-1", UNIDAD, JUAN, vec![jornada("2026-12-21")]),
    )
    .await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_completa_la_ruta_del_catalogo_y_no_reactiva_la_oculta(pool: PgPool) {
    let api = montar(&pool).await;
    ejecutar(
        &pool,
        "INSERT INTO tramos_catalogo (id, cliente_id, etiqueta, ruta, origen, lugar_carga, destino,
            instrucciones, firma_ruta, origen_tipo, veces_usada, activo)
         SELECT x.id, 2, 'Mía ' || x.id, x.ruta, x.origen, NULL, x.destino, 'Guardada',
            tracker_prog_firma(x.origen, NULL, x.destino), 'manual', 5, x.activo
           FROM (VALUES (51, NULL, 'PATIO LEON', 'Patio Querétaro', true),
                        (52, 'Vieja', 'Patio Querétaro', 'Patio León', false))
                AS x (id, ruta, origen, destino, activo)",
    )
    .await;
    let ida = con(jornada(HOY), json!({ "ruta": "R-1" }));
    let vuelta = con(
        jornada("2026-12-17"),
        json!({ "ruta": "R-2", "origen": "Patio Querétaro", "destino": "Patio León" }),
    );
    let otra_ida = con(jornada("2026-12-18"), json!({ "ruta": "R-1" }));
    programar(
        &api,
        viaje("F-1", UNIDAD, JUAN, vec![ida, vuelta, otra_ida]),
    )
    .await;
    assert_eq!(
        filas(
            &pool,
            "SELECT id, ruta, origen, instrucciones, veces_usada, activo FROM tramos_catalogo \
             ORDER BY id"
        )
        .await,
        [
            json!({ "id": 51, "ruta": "R-1", "origen": "Patio León", "instrucciones": "Guardada",
                "veces_usada": 5, "activo": true }),
            json!({ "id": 52, "ruta": "Vieja", "origen": "Patio Querétaro",
                "instrucciones": "Guardada", "veces_usada": 5, "activo": false }),
        ]
    );
    // Un evento por la ruta que cambió; la repetida y la oculta, ninguno.
    let rutas: Vec<Value> = eventos(&pool)
        .await
        .into_iter()
        .filter(|e| e["entidad"] == "ruta")
        .map(|e| json!([e["accion"], e["entidad_id"], e["antes"], e["despues"]]))
        .collect();
    let campos = |ruta: Value, origen: &str| {
        json!({
            "ruta": ruta, "origen": origen, "lugar_carga": null,
            "destino": "Patio Querétaro", "instrucciones": "Guardada",
        })
    };
    let antes = campos(Value::Null, "PATIO LEON");
    let despues = campos(json!("R-1"), "Patio León");
    assert_eq!(rutas, [json!(["ruta_cambiada", 51, antes, despues])]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_un_viaje_admite_veinte_tramos_y_no_veintiuno(pool: PgPool) {
    let api = montar(&pool).await;
    let tramos = |cuantos: u32| {
        (0..cuantos)
            .map(|i| jornada(&format!("2027-01-{:02}", i + 1)))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        sin_cambios(
            &pool,
            &api,
            alta(viaje("F-1", UNIDAD, JUAN, tramos(21))),
            400
        )
        .await,
        invalido("tramos", "un viaje no puede tener más de 20 tramos")
    );
    let v = programar(&api, viaje("F-1", UNIDAD, JUAN, tramos(20))).await;
    assert_eq!(v["total_tramos"], 20);
    assert_eq!(v["tramos"][19]["tramo_numero"], 20);
    assert_eq!(v["fecha_fin"], "2027-01-20");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r11_el_viaje_valido_mas_grande_se_guarda_y_un_byte_mas_es_413(pool: PgPool) {
    const LIMITE: usize = 1024 * 1024;
    let api = montar(&pool).await;
    let tramos = (1..=20)
        .map(|dia| {
            let dia = format!("2027-01-{dia:02}");
            tramo_al_tope(jornada(&dia), &dia)
        })
        .collect();
    let cuerpo = viaje(&al_tope(100), UNIDAD, JUAN, tramos);
    // El límite es la potencia de 2 que sigue al cuerpo más grande.
    let texto = escapado(&cuerpo);
    assert!(
        (LIMITE / 2..=LIMITE).contains(&texto.len()),
        "{}",
        texto.len()
    );
    let antes = foto(&pool).await;
    let de_mas = relleno(&texto, LIMITE + 1);
    let respuesta = mandar_texto(&api, alta(Value::Null), Some(de_mas)).await;
    assert_eq!(respuesta.estado, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(
        respuesta.error(),
        error(
            "cuerpo_demasiado_grande",
            "La petición supera el tamaño permitido."
        )
    );
    assert_eq!(foto(&pool).await, antes);
    let justo = relleno(&texto, LIMITE);
    let respuesta = mandar_texto(&api, alta(Value::Null), Some(justo)).await;
    assert_eq!(respuesta.estado, StatusCode::CREATED);
    let guardado = respuesta.json();
    assert_eq!(guardado["viaje"]["folio"], cuerpo["folio"]);
    assert_eq!(
        guardado["viaje"]["tramos"][19]["instrucciones"],
        cuerpo["tramos"][19]["instrucciones"]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r16_un_horario_fuera_del_calendario_es_400_y_no_guarda_nada(pool: PgPool) {
    let api = montar(&pool).await;
    // RFC 3339 bien escrito cuyo día en Ciudad de México es del año 0 o del
    // 10000.
    let antiguo = json!({
        "salida_patio": "0001-01-01T01:00:00+14:00", "cita_carga": "0001-01-01T02:00:00+14:00",
        "salida_carga": "0001-01-01T03:00:00+14:00",
        "descarga_programada": "0001-01-01T04:00:00+14:00",
    });
    let lejano = json!({
        "salida_patio": "9999-12-31T20:00:00-15:00", "cita_carga": "9999-12-31T21:00:00-15:00",
        "salida_carga": "9999-12-31T22:00:00-15:00",
        "descarga_programada": "9999-12-31T23:00:00-15:00",
    });
    let solo_el_regreso = json!({
        "requiere_regreso_origen": true,
        "regreso_origen_programado": "9999-12-31T23:00:00-15:00",
    });
    for (cambios, campo) in [
        (antiguo, "salida_patio"),
        (lejano, "salida_patio"),
        (solo_el_regreso, "regreso_origen_programado"),
    ] {
        let tramo = con(jornada("2026-12-17"), cambios);
        for (tramos, numero) in [(vec![tramo.clone()], 1), (vec![jornada(HOY), tramo], 2)] {
            // Un tramo del año 0 tampoco puede ir después de otro.
            if numero == 2 && tramos[1]["salida_patio"].as_str().unwrap() < "2026" {
                continue;
            }
            assert_eq!(
                sin_cambios(&pool, &api, alta(viaje("F-1", UNIDAD, JUAN, tramos)), 400).await,
                invalido(&format!("tramos[{numero}].{campo}"), FUERA_DEL_CALENDARIO)
            );
        }
    }
    // El último día del calendario sí es válido.
    let ultimo = tramo("9999-12-31", ["20:00", "21:00", "22:00", "23:59"]);
    let v = programar(&api, viaje("F-1", UNIDAD, JUAN, vec![ultimo])).await;
    assert_eq!(
        (&v["fecha_inicio"], &v["fecha_fin"]),
        (&json!("9999-12-31"), &json!("9999-12-31"))
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_r30_una_firma_de_mas_de_700_caracteres_no_entra_al_catalogo(pool: PgPool) {
    let api = montar(&pool).await;
    // Dos lugares de 255 y dos separadores: faltan 188 para 700.
    let lugares = |destino: usize| {
        json!({
            "origen": "a".repeat(255), "lugar_carga": "b".repeat(255),
            "destino": "c".repeat(destino),
        })
    };
    let tramos = vec![
        con(jornada(HOY), lugares(189)),
        con(jornada("2026-12-17"), lugares(188)),
    ];
    let v = programar(&api, viaje("F-1", UNIDAD, JUAN, tramos)).await;
    assert_eq!(v["tramos"][0]["destino"], "c".repeat(189));
    let catalogo = "SELECT length(firma_ruta) AS firma, activo FROM tramos_catalogo";
    let rutas = filas(&pool, catalogo).await;
    assert_eq!(rutas, [json!({ "firma": 700, "activo": true })]);
    // Ocultarla responde igual que una ya oculta: 204, sin fila ni evento.
    let antes = foto(&pool).await;
    let larga = con(lugares(189), json!({ "cliente_id": 2 }));
    let envio = Envio::alta("rutas-frecuentes/ocultar", larga);
    let respuesta = mandar(&api, envio).await;
    assert_eq!(respuesta.estado, StatusCode::NO_CONTENT);
    let sin_recibo = |foto: Vec<Value>| -> Vec<Value> {
        foto.into_iter()
            .filter(|fila| fila["tabla"] != "recibos_escritura")
            .collect()
    };
    assert_eq!(sin_recibo(foto(&pool).await), sin_recibo(antes));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_r30_una_firma_de_mas_de_2600_bytes_no_entra_al_catalogo(pool: PgPool) {
    let api = montar(&pool).await;
    // Emojis de 4 bytes sin repetir: repetidos, PostgreSQL los comprime y sí
    // caben en el índice.
    let emojis = |desde: u32, cuantos: u32| -> String {
        (desde..desde + cuantos)
            .map(|n| char::from_u32(0x1F300 + n).unwrap())
            .collect()
    };
    // Dos lugares de 255 emojis y dos separadores: 2 042 bytes.
    let lugares = |destino: String| {
        json!({
            "origen": emojis(0, 255), "lugar_carga": emojis(255, 255), "destino": destino,
        })
    };
    let de_700_caracteres = emojis(510, 188);
    let justo = format!("{}ab", emojis(510, 139));
    let uno_de_mas = format!("{}abc", emojis(510, 139));
    let tramos = vec![
        con(jornada(HOY), lugares(de_700_caracteres.clone())),
        con(jornada("2026-12-17"), lugares(uno_de_mas.clone())),
        con(jornada("2026-12-18"), lugares(justo)),
    ];
    let v = programar(&api, viaje("F-1", UNIDAD, JUAN, tramos)).await;
    assert_eq!(v["tramos"][0]["destino"], de_700_caracteres);
    let catalogo = "SELECT octet_length(firma_ruta) AS firma, activo FROM tramos_catalogo";
    let rutas = filas(&pool, catalogo).await;
    assert_eq!(rutas, [json!({ "firma": 2600, "activo": true })]);
    for destino in [de_700_caracteres, uno_de_mas] {
        let larga = con(lugares(destino), json!({ "cliente_id": 2 }));
        let respuesta = mandar(&api, Envio::alta("rutas-frecuentes/ocultar", larga)).await;
        assert_eq!(respuesta.estado, StatusCode::NO_CONTENT);
    }
    assert_eq!(filas(&pool, catalogo).await, rutas);
    let ocultas = eventos(&pool).await;
    assert!(ocultas.iter().all(|e| e["accion"] != "ruta_oculta"));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_repetir_un_envio_confirmado_da_lo_mismo_aunque_ya_sea_otro_dia(pool: PgPool) {
    let api = montar(&pool).await;
    let clave = "AAAAAAAA-0000-4000-8000-00000000000A";
    let cuerpo = viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)]);
    let primera = mandar(&api, alta(cuerpo.clone()).con_clave(clave)).await;
    assert_eq!(primera.estado, StatusCode::CREATED);
    let antes = foto(&pool).await;
    // Al día siguiente sus horarios ya son de ayer y la unidad está ocupada
    // por el propio viaje: ni R16 ni R17 se vuelven a revisar.
    let manana = api_a_las(&pool, "2026-12-17T00:00:01-06:00").await;
    for api in [&api, &manana] {
        let repetida = mandar(api, alta(cuerpo.clone()).con_clave(&clave.to_lowercase())).await;
        assert_eq!(repetida.estado, StatusCode::CREATED, "{}", repetida.texto);
        assert_eq!(repetida.json(), primera.json());
        assert_eq!(repetida.cabecera(header::LOCATION), "/api/v2/viajes/1000");
    }
    assert_eq!(foto(&pool).await, antes);
    // La misma clave con otro cuerpo.
    let otro = viaje("F-2", UNIDAD, JUAN, vec![jornada("2026-12-20")]);
    assert_eq!(
        sin_cambios(&pool, &api, alta(otro).con_clave(clave), 409).await,
        error(
            "conflicto",
            "Alguien cambió estos datos mientras los editabas. Vuelve a cargarlos y revisa tus \
             cambios."
        )
    );
    // Repetir vuelve a autorizar: sin el cliente ya no hay nada que devolver.
    ejecutar(
        &pool,
        "DELETE FROM usuario_clientes WHERE usuario_id = 5; \
                     INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (5, 1)",
    )
    .await;
    assert_eq!(
        sin_cambios(&pool, &api, alta(cuerpo).con_clave(clave), 404).await,
        error("no_encontrado", "No encontramos ese cliente.")
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_r7_si_falla_un_evento_se_revierte_todo_sin_contar_el_error(pool: PgPool) {
    let api = montar(&pool).await;
    ejecutar(
        &pool,
        "CREATE FUNCTION falla() RETURNS trigger LANGUAGE plpgsql AS
            $$ BEGIN RAISE EXCEPTION 'texto interno %', NEW.accion; END $$;
         CREATE TRIGGER falla BEFORE INSERT ON bitacora_eventos FOR EACH ROW
            WHEN (NEW.accion = 'despacho_creado' AND NEW.tramo_numero = 2)
            EXECUTE FUNCTION falla();",
    )
    .await;
    let cuerpo = viaje(
        "F-1",
        UNIDAD,
        LUIS,
        vec![jornada(HOY), jornada("2026-12-17")],
    );
    let (codigo, mensaje) = sin_cambios(&pool, &api, alta(cuerpo.clone()), 500).await;
    assert_eq!(codigo, "error_interno");
    assert!(!mensaje.contains("texto interno"), "{mensaje}");
    ejecutar(&pool, "DROP TRIGGER falla ON bitacora_eventos").await;
    programar(&api, cuerpo).await;
}

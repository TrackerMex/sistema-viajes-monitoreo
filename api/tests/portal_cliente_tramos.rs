//! Agregar tramos y corregir la programación desde el portal
//! (specs/migracion-portal-cliente, R3–R9, R20–R27 y R43).
#![allow(clippy::unwrap_used)]

mod comun;

use comun::lectura::{Api, EDITOR_BAJIO, MONITORISTA};
use comun::portal::{Envio, esperar, eventos, mandar_texto, rechazo, version};
use comun::programar::{
    ANA, HOY, JUAN, OTRA_UNIDAD, SIN_OPERADOR, UNIDAD, al_tope, api_a_las, con, ejecutar, escapado,
    filas, foto, heredado, jornada, montar, relleno, tramo, tramo_al_tope, viaje,
};
use serde_json::{Value, json};
use sqlx::PgPool;

const MANANA: &str = "2026-12-17";
const PASADO: &str = "2026-12-18";

async fn programar(api: &Api, cuerpo: Value) -> Value {
    esperar(api, Envio::alta("viajes", cuerpo), 201).await["viaje"].take()
}

async fn leer(api: &Api, id: i64) -> Value {
    api.ok(&format!("/api/v2/viajes/{id}"), EDITOR_BAJIO).await["viaje"].take()
}

/// Agrega un tramo con la versión vigente del viaje.
async fn agregar(api: &Api, id: i64, tramo: Value, estado: u16) -> Value {
    let vigente = version(&leer(api, id).await);
    let ruta = format!("viajes/{id}/tramos");
    let envio = Envio {
        version: Some(&vigente),
        ..Envio::alta(&ruta, tramo)
    };
    esperar(api, envio, estado).await
}

/// Corrige con la versión vigente del viaje.
async fn corregir(api: &Api, id: i64, cuerpo: Value, estado: u16) -> Value {
    let vigente = version(&leer(api, id).await);
    esperar(
        api,
        Envio::cambio(&format!("viajes/{id}"), &vigente, cuerpo),
        estado,
    )
    .await
}

fn error(cuerpo: &Value) -> (&str, &str) {
    (
        cuerpo["error"]["code"].as_str().unwrap_or_default(),
        cuerpo["error"]["message"].as_str().unwrap_or_default(),
    )
}

fn invalido(campo: &str, regla: &str) -> String {
    format!("Revisa «{campo}»: {regla}.")
}

const TRAMO_CERRADO: (&str, &str) = (
    "estado_no_permite",
    "Este tramo ya terminó o se canceló: no se puede corregir.",
);
const VIAJE_CERRADO: (&str, &str) = (
    "estado_no_permite",
    "Este viaje ya terminó o se canceló: no se le pueden agregar tramos.",
);
const SIN_DESPACHO: (&str, &str) = (
    "sin_despacho",
    "Este tramo no tiene un despacho que se pueda corregir. Avísale a monitoreo.",
);
const OTRO_DIA: (&str, &str) = (
    "fuera_de_ventana",
    "Este tramo se capturó otro día. Pide una solicitud de edición del tramo.",
);
const CONFLICTO: (&str, &str) = (
    "conflicto",
    "Alguien cambió estos datos mientras los editabas. Vuelve a cargarlos y revisa tus cambios.",
);

// ── Agregar y corregir ──────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r16_un_horario_fuera_del_calendario_es_400_al_agregar_y_al_corregir(pool: PgPool) {
    const REGLA: &str = "debe ser de un año entre el 1 y el 9999 en hora de Ciudad de México";
    let api = montar(&pool).await;
    programar(&api, viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)])).await;
    let antes = foto(&pool).await;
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
    let regreso = json!({
        "requiere_regreso_origen": true,
        "regreso_origen_programado": "9999-12-31T23:00:00-15:00",
    });
    for (cambios, campo) in [
        (&antiguo, "salida_patio"),
        (&lejano, "salida_patio"),
        (&regreso, "regreso_origen_programado"),
    ] {
        let tramo = con(json!({ "id": 2000 }), cambios.clone());
        let cuerpo = corregir(&api, 1000, json!({ "tramos": [tramo] }), 400).await;
        let esperado = invalido(&format!("tramos[1].{campo}"), REGLA);
        assert_eq!(error(&cuerpo), ("datos_invalidos", esperado.as_str()));
    }
    for (cambios, campo) in [
        (&lejano, "salida_patio"),
        (&regreso, "regreso_origen_programado"),
    ] {
        let tramo = con(jornada(MANANA), cambios.clone());
        let cuerpo = agregar(&api, 1000, tramo, 400).await;
        let esperado = invalido(campo, REGLA);
        assert_eq!(error(&cuerpo), ("datos_invalidos", esperado.as_str()));
    }
    // Uno del año 0 ya no puede ir después del tramo que existe.
    let cuerpo = agregar(&api, 1000, con(jornada(MANANA), antiguo), 400).await;
    assert_eq!(error(&cuerpo).0, "datos_invalidos");
    assert_eq!(foto(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r25_la_correccion_valida_mas_grande_se_guarda_y_un_byte_mas_es_413(pool: PgPool) {
    const LIMITE: usize = 1024 * 1024;
    let api = montar(&pool).await;
    let dia = |tramo: i64| format!("2027-01-{:02}", tramo + 1);
    let tramos = (0..20).map(|tramo| jornada(&dia(tramo))).collect();
    programar(&api, viaje("F-1", UNIDAD, JUAN, tramos)).await;
    let tramos: Vec<Value> = (0..20)
        .map(|tramo| {
            let base = con(jornada(&dia(tramo)), json!({ "id": 2000 + tramo }));
            tramo_al_tope(base, &dia(tramo))
        })
        .collect();
    let cuerpo = json!({ "folio": al_tope(100), "tramos": tramos });
    let texto = escapado(&cuerpo);
    assert!(
        (LIMITE / 2..=LIMITE).contains(&texto.len()),
        "{}",
        texto.len()
    );
    let vigente = version(&leer(&api, 1000).await);
    let envio = || Envio::cambio("viajes/1000", &vigente, Value::Null);
    let antes = foto(&pool).await;
    let respuesta = mandar_texto(&api, envio(), Some(relleno(&texto, LIMITE + 1))).await;
    assert_eq!(respuesta.estado, 413);
    assert_eq!(respuesta.error().0, "cuerpo_demasiado_grande");
    assert_eq!(foto(&pool).await, antes);
    let respuesta = mandar_texto(&api, envio(), Some(relleno(&texto, LIMITE))).await;
    assert_eq!(respuesta.estado, 200);
    let guardado = respuesta.json();
    assert_eq!(guardado["viaje"]["folio"], cuerpo["folio"]);
    assert_eq!(
        guardado["viaje"]["tramos"][19]["instrucciones"],
        cuerpo["tramos"][19]["instrucciones"]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_r23_el_tramo_valido_mas_grande_cabe_en_64_kib(pool: PgPool) {
    const LIMITE: usize = 64 * 1024;
    let api = montar(&pool).await;
    programar(&api, viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)])).await;
    let vigente = version(&leer(&api, 1000).await);
    let envio = || Envio {
        version: Some(&vigente),
        ..Envio::alta("viajes/1000/tramos", Value::Null)
    };
    let texto = escapado(&tramo_al_tope(jornada(MANANA), MANANA));
    let respuesta = mandar_texto(&api, envio(), Some(relleno(&texto, LIMITE + 1))).await;
    assert_eq!(respuesta.estado, 413);
    let respuesta = mandar_texto(&api, envio(), Some(relleno(&texto, LIMITE))).await;
    assert_eq!(respuesta.estado, 201, "{}", respuesta.texto);
}

// ── Agregar ─────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r23_agrega_un_tramo_al_final_con_su_despacho_su_ruta_y_sus_fechas(pool: PgPool) {
    let api = montar(&pool).await;
    programar(
        &api,
        viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY), jornada(MANANA)]),
    )
    .await;
    // El 2 está en la papelera: su número no se reutiliza y no estorba.
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET eliminado_at = now() WHERE tramo_numero = 2",
    )
    .await;
    let previos = eventos(&pool).await.len();
    let nuevo = con(
        jornada(PASADO),
        json!({
            "ruta": "R-3",
            "requiere_regreso_origen": true,
            "regreso_origen_programado": "2026-12-19T02:00:00-06:00",
        }),
    );
    let v = agregar(&api, 1000, nuevo, 201).await["viaje"].take();
    assert_eq!(v, leer(&api, 1000).await);
    assert_eq!(v["total_tramos"], 2);
    let t = &v["tramos"][1];
    assert_eq!(t["tramo_numero"], 3);
    assert_eq!(t["estado"], "pendiente");
    assert_eq!(t["dia_captura"], HOY);
    assert_eq!(v["fecha_inicio"], HOY);
    assert_eq!(v["fecha_fin"], "2026-12-19");
    assert_eq!(
        filas(
            &pool,
            "SELECT folio, unidad_id, fecha_programada, tramo_numero, ruta, source_system, created_by \
             FROM despachos ORDER BY id DESC LIMIT 1"
        )
        .await,
        [json!({
            "folio": "F-1", "unidad_id": UNIDAD, "fecha_programada": PASADO, "tramo_numero": 3,
            "ruta": "R-3", "source_system": "planificador", "created_by": EDITOR_BAJIO
        })]
    );
    let nuevos: Vec<Value> = eventos(&pool).await.split_off(previos);
    let resumen: Vec<Value> = nuevos
        .iter()
        .map(|e| json!([e["accion"], e["tramo_numero"]]))
        .collect();
    assert_eq!(
        resumen,
        [
            json!(["tramo_creado", 3]),
            json!(["despacho_creado", 3]),
            json!(["ruta_cambiada", null]),
            json!(["viaje_corregido", null]),
        ]
    );
    // La fecha final incluía el tramo que hoy está en la papelera.
    assert_eq!(
        nuevos[3]["antes"],
        json!({ "fecha_inicio": HOY, "fecha_fin": MANANA })
    );
    assert_eq!(
        nuevos[3]["despues"],
        json!({ "fecha_inicio": HOY, "fecha_fin": "2026-12-19" })
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r23_valida_el_tramo_nuevo_contra_el_ultimo_y_contra_los_empalmes(pool: PgPool) {
    let api = montar(&pool).await;
    programar(
        &api,
        viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY), jornada(MANANA)]),
    )
    .await;
    programar(
        &api,
        viaje("F-2", UNIDAD, JUAN, vec![jornada("2026-12-20")]),
    )
    .await;
    let antes = foto(&pool).await;
    for (tramo, campo, regla) in [
        (
            con(jornada(PASADO), json!({ "destino": null })),
            "destino",
            "es obligatorio",
        ),
        (
            tramo(PASADO, ["09:00", "08:00", "10:00", "18:00"]),
            "cita_carga",
            "debe ser posterior a la salida de patio del tramo",
        ),
        (
            tramo(MANANA, ["18:00", "19:00", "20:00", "21:00"]),
            "salida_patio",
            "debe ser posterior a la descarga del tramo anterior",
        ),
        (
            con(jornada(PASADO), json!({ "folio": "F-9" })),
            "folio",
            "no es un campo de esta ruta",
        ),
    ] {
        let cuerpo = agregar(&api, 1000, tramo, 400).await;
        assert_eq!(
            error(&cuerpo),
            ("datos_invalidos", invalido(campo, regla).as_str())
        );
    }
    // El tramo del 21 deja al viaje ocupando también el 20.
    let cuerpo = agregar(&api, 1000, jornada("2026-12-21"), 409).await;
    assert_eq!(
        error(&cuerpo),
        (
            "empalme",
            "La unidad B-201 ya tiene el viaje F-2 en ese horario."
        )
    );
    let cuerpo = agregar(
        &api,
        1000,
        con(jornada(PASADO), json!({ "descarga_real": null })),
        403,
    )
    .await;
    assert_eq!(error(&cuerpo).0, "sin_permiso");
    assert_eq!(foto(&pool).await, antes);

    // Con el 2 cancelado, la comparación es contra el 1.
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET estado = 'cancelado' WHERE tramo_numero = 2",
    )
    .await;
    let cuerpo = agregar(&api, 1000, jornada(MANANA), 201).await;
    assert_eq!(cuerpo["viaje"]["tramos"][2]["tramo_numero"], 3);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_r23_tras_un_tramo_sin_descarga_se_sale_al_dia_siguiente(pool: PgPool) {
    let api = montar(&pool).await;
    // Heredado, sin horarios completos, hasta el 17; la unidad no tiene operador.
    let sin_descarga = con(jornada(HOY), json!({ "descarga_programada": null }));
    heredado(
        &pool,
        900,
        ("H-1", SIN_OPERADOR),
        (HOY, Some(MANANA)),
        &[sin_descarga],
        None,
    )
    .await;
    let cuerpo = agregar(
        &api,
        900,
        tramo(MANANA, ["20:00", "21:00", "22:00", "23:00"]),
        400,
    )
    .await;
    assert_eq!(
        error(&cuerpo).1,
        invalido(
            "salida_patio",
            "debe ser posterior a la descarga del tramo anterior"
        )
    );
    let medianoche = tramo(PASADO, ["00:00", "01:00", "02:00", "03:00"]);
    let v = agregar(&api, 900, medianoche, 201).await["viaje"].take();
    assert_eq!(v["fecha_fin"], PASADO);
    // El heredado no tiene despacho; el nuevo sí.
    assert_eq!(v["tramos"][0]["dia_captura"], Value::Null);
    assert_eq!(v["tramos"][1]["dia_captura"], HOY);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r23_un_viaje_no_pasa_de_veinte_tramos(pool: PgPool) {
    let api = montar(&pool).await;
    let tramos = (1..20)
        .map(|dia| jornada(&format!("2027-01-{dia:02}")))
        .collect();
    programar(&api, viaje("F-1", UNIDAD, JUAN, tramos)).await;
    let v = agregar(&api, 1000, jornada("2027-01-20"), 201).await["viaje"].take();
    assert_eq!(v["total_tramos"], 20);
    let cuerpo = agregar(&api, 1000, jornada("2027-01-21"), 400).await;
    assert_eq!(
        error(&cuerpo).1,
        invalido("tramos", "un viaje no puede tener más de 20 tramos")
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r24_a_un_viaje_terminado_no_se_le_agregan_tramos(pool: PgPool) {
    let api = montar(&pool).await;
    programar(&api, viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)])).await;
    for (sql, deshacer) in [
        (
            "UPDATE viajes SET estado = 'completado'",
            "UPDATE viajes SET estado = 'planificado'",
        ),
        (
            "UPDATE viajes SET estado = 'cancelado'",
            "UPDATE viajes SET estado = 'planificado'",
        ),
        (
            "UPDATE viaje_tramos SET estado = 'cancelado'",
            "UPDATE viaje_tramos SET estado = 'pendiente'",
        ),
    ] {
        ejecutar(&pool, sql).await;
        let antes = foto(&pool).await;
        let cuerpo = agregar(&api, 1000, jornada(MANANA), 409).await;
        assert_eq!(error(&cuerpo), VIAJE_CERRADO, "{sql}");
        assert_eq!(foto(&pool).await, antes);
        ejecutar(&pool, deshacer).await;
    }
    ejecutar(&pool, "UPDATE viajes SET estado = 'en_curso'").await;
    agregar(&api, 1000, jornada(MANANA), 201).await;
}

// ── Corregir ────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r25_corrige_el_viaje_sus_tramos_y_sus_despachos_en_una_operacion(pool: PgPool) {
    let api = montar(&pool).await;
    programar(
        &api,
        viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY), jornada(MANANA)]),
    )
    .await;
    // Monitoreo ya registró lo real del primero, y el despacho ya tenía una
    // corrección del PHP.
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET salida_patio_real = '2026-12-16T08:05:00-06:00',
            estado = 'en_curso', operador_monitoreo = 'GEO-02' WHERE id = 2000;
         UPDATE viajes SET estado = 'en_curso', notas = 'De monitoreo';
         UPDATE despachos SET planificador_campos_editados = '[\"ruta\"]' WHERE id = 3000;",
    )
    .await;
    let previos = eventos(&pool).await.len();
    let cuerpo = json!({
        "folio": " F-1B ",
        "tramos": [
            {
                "id": 2001,
                "salida_patio": "2026-12-17T22:00:00-06:00",
                "cita_carga": "2026-12-17T23:00:00-06:00",
                "salida_carga": "2026-12-18T01:00:00-06:00",
                "descarga_programada": "2026-12-18T06:00:00Z",
                "requiere_regreso_origen": true,
                "regreso_origen_programado": "2026-12-18T09:00:00-06:00",
            },
            { "id": 2000, "destino": "Patio Silao", "instrucciones": "", "origen": "Patio León" },
        ],
    });
    // La descarga queda a medianoche, antes de la salida de carga.
    let rechazado = corregir(&api, 1000, cuerpo.clone(), 400).await;
    assert_eq!(
        error(&rechazado).1,
        invalido(
            "tramos[2].descarga_programada",
            "debe ser posterior a la salida de carga del tramo"
        )
    );
    let mut cuerpo = cuerpo;
    cuerpo["tramos"][0]["descarga_programada"] = json!("2026-12-18T14:00:00Z");
    let v = corregir(&api, 1000, cuerpo, 200).await["viaje"].take();
    assert_eq!(v, leer(&api, 1000).await);
    assert_eq!(v["folio"], "F-1B");
    assert_eq!(v["fecha_fin"], PASADO);
    assert_eq!(v["notas"], "De monitoreo");
    let [primero, segundo] = [&v["tramos"][0], &v["tramos"][1]];
    assert_eq!(primero["destino"], "Patio Silao");
    assert_eq!(primero["salida_patio_real"], "2026-12-16T08:05:00-06:00");
    assert_eq!(primero["estado"], "en_curso");
    assert_eq!(primero["despacho_id"], 3000);
    assert_eq!(primero["dia_captura"], HOY);
    assert_eq!(segundo["descarga_programada"], "2026-12-18T08:00:00-06:00");
    assert_eq!(
        segundo["regreso_origen_programado"],
        "2026-12-18T09:00:00-06:00"
    );

    let despachos = filas(
        &pool,
        "SELECT folio, fecha_programada, destino, \
            salida_patio_programada = '2026-12-17T22:00:00-06:00' AS movido, \
            planificador_campos_editados::json AS campos, \
            planificador_editado_por_usuario_id AS por, \
            planificador_editado_at = '2026-12-16T12:00:00-06:00' AS ahora, \
            planificador_creado_at = '2026-12-16T12:00:00-06:00' AS creado \
         FROM despachos ORDER BY id",
    )
    .await;
    assert_eq!(
        despachos,
        [
            json!({
                "folio": "F-1B", "fecha_programada": HOY, "destino": "Patio Silao",
                "movido": false, "campos": ["ruta", "folio", "destino"], "por": EDITOR_BAJIO,
                "ahora": true, "creado": true
            }),
            json!({
                "folio": "F-1B", "fecha_programada": MANANA, "destino": "Patio Querétaro",
                "movido": true,
                "campos": ["folio", "salida_patio_programada", "cita_carga",
                           "salida_carga_programada", "descarga_programada"],
                "por": EDITOR_BAJIO, "ahora": true, "creado": true
            }),
        ]
    );
    // Las cuatro horas de cada despacho son las de su tramo: el primero no
    // cambió ninguna y el segundo, las cuatro.
    assert_eq!(
        filas(&pool, HORARIOS_IGUALES).await,
        vec![json!({ "iguales": true }); 2]
    );
    let nuevos = eventos(&pool).await.split_off(previos);
    let resumen: Vec<Value> = nuevos
        .iter()
        .map(|e| {
            json!([
                e["accion"],
                e["folio"],
                e["tramo_numero"],
                e["antes"],
                e["despues"]
            ])
        })
        .collect();
    assert_eq!(
        resumen,
        [
            json!(["folio_corregido", "F-1B", null, { "folio": "F-1" }, { "folio": "F-1B" }]),
            json!(["tramo_corregido", "F-1B", 1,
                { "destino": "Patio Querétaro" }, { "destino": "Patio Silao" }]),
            json!(["tramo_corregido", "F-1B", 2,
            {
                "salida_patio": "2026-12-17T08:00:00-06:00",
                "cita_carga": "2026-12-17T09:00:00-06:00",
                "salida_carga": "2026-12-17T10:00:00-06:00",
                "descarga_programada": "2026-12-17T18:00:00-06:00",
                "requiere_regreso_origen": false,
                "regreso_origen_programado": null
            },
            {
                "salida_patio": "2026-12-17T22:00:00-06:00",
                "cita_carga": "2026-12-17T23:00:00-06:00",
                "salida_carga": "2026-12-18T01:00:00-06:00",
                "descarga_programada": "2026-12-18T08:00:00-06:00",
                "requiere_regreso_origen": true,
                "regreso_origen_programado": "2026-12-18T09:00:00-06:00"
            }]),
            json!(["despacho_corregido", "F-1B", 1,
                { "folio": "F-1", "destino": "Patio Querétaro" },
                { "folio": "F-1B", "destino": "Patio Silao" }]),
            json!(["despacho_corregido", "F-1B", 2,
            {
                "folio": "F-1",
                "salida_patio_programada": "2026-12-17T08:00:00-06:00",
                "cita_carga": "2026-12-17T09:00:00-06:00",
                "salida_carga_programada": "2026-12-17T10:00:00-06:00",
                "descarga_programada": "2026-12-17T18:00:00-06:00"
            },
            {
                "folio": "F-1B",
                "salida_patio_programada": "2026-12-17T22:00:00-06:00",
                "cita_carga": "2026-12-17T23:00:00-06:00",
                "salida_carga_programada": "2026-12-18T01:00:00-06:00",
                "descarga_programada": "2026-12-18T08:00:00-06:00"
            }]),
            json!(["ruta_agregada", null, null, null, nuevos[5]["despues"]]),
            json!(["viaje_corregido", "F-1B", null,
                { "fecha_inicio": HOY, "fecha_fin": MANANA },
                { "fecha_inicio": HOY, "fecha_fin": PASADO }]),
        ]
    );
    assert_eq!(nuevos[5]["despues"]["destino"], "Patio Silao");
}

/// Por despacho, si sus cuatro horas son las de su tramo.
const HORARIOS_IGUALES: &str = "
    SELECT (d.salida_patio_programada, d.cita_carga, d.salida_carga_programada,
            d.descarga_programada)
           = (t.salida_patio, t.cita_carga, t.salida_carga, t.descarga_programada) AS iguales
      FROM despachos d JOIN viajes v ON v.folio = d.folio
      JOIN viaje_tramos t ON t.viaje_id = v.id AND t.tramo_numero = d.tramo_numero ORDER BY d.id";

/// Lo que esta corrección puede cambiar del despacho 3000.
async fn despacho(pool: &PgPool) -> Value {
    filas(
        pool,
        "SELECT folio, fecha_programada, ruta, origen, lugar_carga, destino, instrucciones, \
            to_char(salida_patio_programada AT TIME ZONE 'America/Mexico_City', \
                'DD HH24:MI:SS.MS') AS salida_patio, \
            to_char(cita_carga AT TIME ZONE 'America/Mexico_City', 'DD HH24:MI:SS.MS') AS cita, \
            to_char(salida_carga_programada AT TIME ZONE 'America/Mexico_City', \
                'DD HH24:MI:SS.MS') AS salida_carga, \
            to_char(descarga_programada AT TIME ZONE 'America/Mexico_City', \
                'DD HH24:MI:SS.MS') AS descarga, \
            planificador_campos_editados::json AS campos FROM despachos WHERE id = 3000",
    )
    .await
    .remove(0)
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_r25_el_despacho_conserva_lo_que_la_peticion_no_cambia(pool: PgPool) {
    let api = montar(&pool).await;
    heredado(
        &pool,
        900,
        ("H-1", UNIDAD),
        (HOY, Some(HOY)),
        &[jornada(HOY)],
        Some("2026-12-16T08:00:00-06:00"),
    )
    .await;
    // Monitoreo o el PHP cambiaron el despacho sin tocar el tramo.
    ejecutar(
        &pool,
        "UPDATE despachos SET lugar_carga = 'Andén 4', instrucciones = 'Llamar antes',
            cita_carga = cita_carga + interval '15 minutes 250 milliseconds'",
    )
    .await;
    let mut esperado = despacho(&pool).await;
    assert_eq!(esperado["cita"], "16 09:15:00.250");
    let mut anterior = eventos(&pool).await.len();
    // Un PATCH, lo que cambia del despacho y el evento que deja, si deja uno.
    let mut paso = async |cuerpo: Value, cambios: Value, evento: Option<[Value; 2]>| {
        corregir(&api, 900, cuerpo.clone(), 200).await;
        esperado = con(esperado.take(), cambios);
        assert_eq!(despacho(&pool).await, esperado, "{cuerpo}");
        let nuevos = eventos(&pool).await.split_off(anterior);
        anterior += nuevos.len();
        let del_despacho: Vec<[Value; 2]> = nuevos
            .iter()
            .filter(|e| e["accion"] == "despacho_corregido")
            .map(|e| [e["antes"].clone(), e["despues"].clone()])
            .collect();
        assert_eq!(del_despacho, Vec::from_iter(evento), "{cuerpo}");
    };
    let tramo = |cambios: Value| json!({ "tramos": [con(json!({ "id": 2000 }), cambios)] });

    paso(
        json!({ "folio": "F-2" }),
        json!({ "folio": "F-2", "campos": ["folio"] }),
        Some([json!({ "folio": "H-1" }), json!({ "folio": "F-2" })]),
    )
    .await;
    // Lo que cambia sale del despacho, no del tramo: su cita era otra.
    paso(
        tramo(json!({ "destino": "Patio Silao", "cita_carga": "2026-12-16T09:30:00-06:00" })),
        json!({
            "destino": "Patio Silao", "cita": "16 09:30:00.000",
            "campos": ["folio", "destino", "cita_carga"]
        }),
        Some([
            json!({ "destino": "Patio Querétaro", "cita_carga": "2026-12-16T09:15:00-06:00" }),
            json!({ "destino": "Patio Silao", "cita_carga": "2026-12-16T09:30:00-06:00" }),
        ]),
    )
    .await;
    // El despacho ya decía eso: el tramo se pone igual y él no se toca.
    paso(tramo(json!({ "lugar_carga": "Andén 4" })), json!({}), None).await;
    // Con otra salida de patio cambia además de día (R20).
    paso(
        tramo(json!({
            "salida_patio": "2026-12-17T01:00:00-06:00",
            "cita_carga": "2026-12-17T02:00:00-06:00",
            "salida_carga": "2026-12-17T03:00:00-06:00",
            "descarga_programada": "2026-12-17T04:00:00-06:00",
        })),
        json!({
            "fecha_programada": MANANA, "salida_patio": "17 01:00:00.000",
            "cita": "17 02:00:00.000", "salida_carga": "17 03:00:00.000",
            "descarga": "17 04:00:00.000",
            // `fecha_programada` no es un campo que se capture: el PHP tampoco
            // lo apunta aquí.
            "campos": ["folio", "destino", "cita_carga", "salida_patio_programada",
                       "salida_carga_programada", "descarga_programada"]
        }),
        Some([
            json!({
                "fecha_programada": HOY,
                "salida_patio_programada": "2026-12-16T08:00:00-06:00",
                "cita_carga": "2026-12-16T09:30:00-06:00",
                "salida_carga_programada": "2026-12-16T10:00:00-06:00",
                "descarga_programada": "2026-12-16T18:00:00-06:00"
            }),
            json!({
                "fecha_programada": MANANA,
                "salida_patio_programada": "2026-12-17T01:00:00-06:00",
                "cita_carga": "2026-12-17T02:00:00-06:00",
                "salida_carga_programada": "2026-12-17T03:00:00-06:00",
                "descarga_programada": "2026-12-17T04:00:00-06:00"
            }),
        ]),
    )
    .await;
    // Aunque el despacho ya tuviera esa salida, su día se mueve con el tramo:
    // si no, dejarían de estar vinculados (R27).
    ejecutar(
        &pool,
        "UPDATE despachos SET salida_patio_programada = '2026-12-16T13:00:00-06:00'",
    )
    .await;
    paso(
        tramo(json!({ "salida_patio": "2026-12-16T13:00:00-06:00" })),
        json!({ "fecha_programada": HOY, "salida_patio": "16 13:00:00.000" }),
        Some([
            json!({ "fecha_programada": MANANA }),
            json!({ "fecha_programada": HOY }),
        ]),
    )
    .await;
    assert_eq!(esperado["instrucciones"], "Llamar antes");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_r25_un_texto_vacio_heredado_no_borra_el_del_catalogo(pool: PgPool) {
    let api = montar(&pool).await;
    heredado(
        &pool,
        900,
        ("H-1", UNIDAD),
        (HOY, None),
        &[jornada(HOY)],
        Some("2026-12-16T08:00:00-06:00"),
    )
    .await;
    // La importación conserva los textos vacíos que guardaba el PHP.
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET ruta = '', lugar_carga = '  ', instrucciones = '';
         INSERT INTO tramos_catalogo (id, cliente_id, etiqueta, ruta, origen, lugar_carga, destino,
            instrucciones, firma_ruta, origen_tipo, activo)
         VALUES (51, 2, 'Mía', 'R-1', 'Patio León', NULL, 'Patio Querétaro', 'Guardada',
            tracker_prog_firma('Patio León', NULL, 'Patio Querétaro'), 'manual', true);",
    )
    .await;
    let rutas = "SELECT * FROM tramos_catalogo";
    let antes = filas(&pool, rutas).await;
    let tramo = json!({ "id": 2000, "salida_patio": "2026-12-16T07:30:00-06:00" });
    let v = corregir(&api, 900, json!({ "tramos": [tramo] }), 200).await;
    assert_eq!(
        v["viaje"]["tramos"][0]["salida_patio"],
        "2026-12-16T07:30:00-06:00"
    );
    assert_eq!(filas(&pool, rutas).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r25_sin_cambios_responde_200_sin_eventos(pool: PgPool) {
    let api = montar(&pool).await;
    let creado = programar(&api, viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)])).await;
    // Un día después ya no se corrige, pero lo mismo que está no es corregir.
    let manana = api_a_las(&pool, "2026-12-17T09:00:00-06:00").await;
    let antes = filas(&pool, "SELECT count(*) FROM bitacora_eventos").await;
    let igual = json!({
        "folio": " F-1 ",
        "tramos": [{ "id": 2000, "origen": " Patio León ", "ruta": "",
                     "salida_patio": "2026-12-16T14:00:00Z" }],
    });
    for api in [&api, &manana] {
        let v = corregir(api, 1000, igual.clone(), 200).await;
        assert_eq!(v["viaje"]["version"], creado["version"]);
    }
    assert_eq!(
        filas(&pool, "SELECT count(*) FROM bitacora_eventos").await,
        antes
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_la_ventana_de_correccion_termina_a_medianoche_de_mexico(pool: PgPool) {
    montar(&pool).await;
    let captura = api_a_las(&pool, "2026-12-16T23:58:00-06:00").await;
    let antes = api_a_las(&pool, "2026-12-16T23:59:59-06:00").await;
    let despues = api_a_las(&pool, "2026-12-17T00:00:00-06:00").await;
    programar(&captura, viaje("F-1", UNIDAD, JUAN, vec![jornada(MANANA)])).await;
    let cambio = |destino: &str| json!({ "tramos": [{ "id": 2000, "destino": destino }] });
    corregir(&antes, 1000, cambio("Silao"), 200).await;
    let previa = foto(&pool).await;
    for cuerpo in [cambio("Celaya"), json!({ "folio": "F-2" })] {
        let cuerpo = corregir(&despues, 1000, cuerpo, 409).await;
        assert_eq!(error(&cuerpo), OTRO_DIA);
    }
    assert_eq!(foto(&pool).await, previa);
    // Y lo capturado a medianoche se corrige todo ese día, aunque el tramo
    // de ayer siga ahí; el folio no, porque también es del de ayer.
    agregar(&despues, 1000, jornada(PASADO), 201).await;
    let fin_del_dia = api_a_las(&pool, "2026-12-17T23:59:59-06:00").await;
    let nuevo = json!({ "tramos": [{ "id": 2001, "destino": "Celaya" }] });
    corregir(&fin_del_dia, 1000, nuevo, 200).await;
    let cuerpo = corregir(&fin_del_dia, 1000, json!({ "folio": "F-2" }), 409).await;
    assert_eq!(error(&cuerpo), OTRO_DIA);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r26_responde_la_causa_del_primer_tramo_que_no_se_puede_corregir(pool: PgPool) {
    let api = montar(&pool).await;
    let dias = [HOY, MANANA, PASADO].map(jornada);
    // 1: completado; 2: sin despacho; 3: capturado ayer.
    let ids = heredado(
        &pool,
        900,
        ("H-1", UNIDAD),
        (HOY, Some(PASADO)),
        &dias,
        Some("2026-12-15T23:59:59-06:00"),
    )
    .await;
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET estado = 'completado' WHERE tramo_numero = 1;
         UPDATE despachos SET eliminado_at = now() WHERE tramo_numero = 2;",
    )
    .await;
    let cambio = |tramos: &[i64]| {
        let tramos: Vec<Value> = tramos
            .iter()
            .map(|t| json!({ "id": t, "destino": "Silao" }))
            .collect();
        json!({ "tramos": tramos })
    };
    let antes = foto(&pool).await;
    for (cuerpo, causa) in [
        // En el orden del viaje, no en el del cuerpo.
        (cambio(&[ids[2], ids[1], ids[0]]), TRAMO_CERRADO),
        (cambio(&[ids[2], ids[1]]), SIN_DESPACHO),
        (cambio(&[ids[2]]), OTRO_DIA),
        (json!({ "folio": "H-2" }), TRAMO_CERRADO),
    ] {
        let respuesta = corregir(&api, 900, cuerpo.clone(), 409).await;
        assert_eq!(error(&respuesta), causa, "{cuerpo}");
    }
    assert_eq!(foto(&pool).await, antes);

    // Los cancelados no cuentan para el folio, salvo que no quede otro.
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET estado = 'cancelado' WHERE tramo_numero < 3;
         UPDATE despachos SET planificador_creado_at = '2026-12-16T00:00:00-06:00'",
    )
    .await;
    let v = corregir(&api, 900, json!({ "folio": "H-2" }), 200).await["viaje"].take();
    // El despacho del cancelado sigue al viaje: no se queda sin vínculo.
    assert_eq!(v["tramos"][0]["despacho_id"], json!(3000));
    assert_eq!(v["tramos"][0]["dia_captura"], HOY);
    ejecutar(&pool, "UPDATE viaje_tramos SET estado = 'cancelado'").await;
    let respuesta = corregir(&api, 900, json!({ "folio": "H-3" }), 409).await;
    assert_eq!(error(&respuesta), TRAMO_CERRADO);
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET estado = 'pendiente' WHERE tramo_numero = 3;
         UPDATE viajes SET estado = 'cancelado'",
    )
    .await;
    let respuesta = corregir(&api, 900, cambio(&[ids[2]]), 409).await;
    assert_eq!(error(&respuesta), TRAMO_CERRADO);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r27_revisa_lo_que_cambia_y_a_sus_vecinos_pero_no_lo_demas(pool: PgPool) {
    let api = montar(&pool).await;
    // Heredado de ayer a mañana: el primero ya salió y no tiene cita; el
    // despacho de los dos es de hoy.
    let ayer = con(
        jornada("2026-12-15"),
        json!({ "cita_carga": null, "requiere_regreso_origen": true,
                "regreso_origen_programado": "2026-12-15T20:00:00-06:00" }),
    );
    let ids = heredado(
        &pool,
        900,
        ("H-1", UNIDAD),
        ("2026-12-15", Some(MANANA)),
        &[ayer, jornada(MANANA)],
        Some("2026-12-16T08:00:00-06:00"),
    )
    .await;
    let uno = |cambios: Value| json!({ "tramos": [con(json!({ "id": ids[0] }), cambios)] });
    let dos = |cambios: Value| json!({ "tramos": [con(json!({ "id": ids[1] }), cambios)] });
    let cita = json!({ "cita_carga": "2026-12-15T09:00:00-06:00" });
    let pasada = "no puede ser de un día anterior a hoy";
    for (cuerpo, campo, regla) in [
        // R12: al corregir cualquier dato, el tramo debe quedar completo.
        (
            uno(json!({ "destino": "Silao" })),
            "tramos[1].cita_carga",
            "es obligatorio",
        ),
        // R16: la cita que cambia no puede ser de ayer, aunque la salida sí.
        (uno(cita), "tramos[1].cita_carga", pasada),
        (
            dos(json!({ "destino": null })),
            "tramos[2].destino",
            "es obligatorio",
        ),
        (
            dos(json!({ "cita_carga": "2026-12-17T07:00:00-06:00" })),
            "tramos[2].cita_carga",
            "debe ser posterior a la salida de patio del tramo",
        ),
        (
            dos(json!({ "salida_patio": "2026-12-15T18:00:00-06:00" })),
            "tramos[2].salida_patio",
            "debe ser posterior a la descarga del tramo anterior",
        ),
        // R15: quitar el regreso y mandar su hora.
        (
            dos(json!({ "regreso_origen_programado": "2026-12-17T20:00:00-06:00" })),
            "tramos[2].regreso_origen_programado",
            "solo se captura si el tramo requiere regreso a origen",
        ),
    ] {
        let antes = foto(&pool).await;
        let respuesta = corregir(&api, 900, cuerpo.clone(), 400).await;
        assert_eq!(error(&respuesta).1, invalido(campo, regla), "{cuerpo}");
        assert_eq!(foto(&pool).await, antes);
    }
    // El 2 se corrige aunque al 1 le falte la cita y sea de ayer.
    corregir(&api, 900, dos(json!({ "destino": "Silao" })), 200).await;

    // Mover el 1 después del 2 lo dice en el 2, que no cambia.
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET cita_carga = '2026-12-15T09:00:00-06:00' WHERE tramo_numero = 1;
         UPDATE despachos SET cita_carga = '2026-12-15T09:00:00-06:00' WHERE tramo_numero = 1;",
    )
    .await;
    let tarde = json!({ "descarga_programada": "2026-12-17T08:00:00-06:00" });
    let respuesta = corregir(
        &api,
        900,
        uno(con(tarde, json!({ "requiere_regreso_origen": false }))),
        400,
    )
    .await;
    assert_eq!(
        error(&respuesta).1,
        invalido(
            "tramos[2].salida_patio",
            "debe ser posterior a la descarga del tramo anterior"
        )
    );
    // Sus horarios de ayer que no cambian no estorban, y al quitar el regreso
    // se va su hora (R15).
    let cuerpo = uno(json!({ "destino": "Silao", "requiere_regreso_origen": false }));
    let v = corregir(&api, 900, cuerpo, 200).await["viaje"].take();
    assert_eq!(v["tramos"][0]["regreso_origen_programado"], Value::Null);
    // El regreso no es del despacho: no queda entre sus campos editados.
    assert_eq!(
        filas(
            &pool,
            "SELECT planificador_campos_editados::json AS campos FROM despachos ORDER BY id LIMIT 1"
        )
        .await,
        [json!({ "campos": ["destino"] })]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r27_el_viaje_corregido_no_se_empalma_ni_repite_folio_con_otros(pool: PgPool) {
    let api = montar(&pool).await;
    programar(&api, viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)])).await;
    programar(&api, viaje("F-2", UNIDAD, JUAN, vec![jornada(PASADO)])).await;
    let otra = viaje("F-3", OTRA_UNIDAD, ANA, vec![jornada("2026-12-20")]);
    programar(&api, otra).await;
    let descarga = |id: i64, hora: &str| json!({ "tramos": [{ "id": id, "descarga_programada": format!("{hora}:00-06:00") }] });
    let antes = foto(&pool).await;
    let respuesta = corregir(&api, 1000, descarga(2000, "2026-12-18T08:01"), 409).await;
    assert_eq!(
        error(&respuesta),
        (
            "empalme",
            "La unidad B-201 ya tiene el viaje F-2 en ese horario."
        )
    );
    for folio in ["f-2", " F-3"] {
        let respuesta = corregir(&api, 1000, json!({ "folio": folio }), 409).await;
        let folio = folio.trim();
        assert_eq!(
            error(&respuesta),
            (
                "folio_repetido",
                format!("Ya hay un viaje con el folio {folio}. Usa otro folio.").as_str()
            )
        );
    }
    assert_eq!(foto(&pool).await, antes);
    // Consigo mismo no choca: ni por horario ni por folio.
    corregir(&api, 1000, descarga(2000, "2026-12-18T08:00"), 200).await;
    let v = corregir(&api, 1000, json!({ "folio": "f-1" }), 200).await;
    assert_eq!(v["viaje"]["folio"], "f-1");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r27_un_tramo_que_deja_de_tener_despacho_unico_se_revierte(pool: PgPool) {
    let api = montar(&pool).await;
    programar(&api, viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)])).await;
    // Monitoreo tiene un despacho con la misma clave y el folio al que se
    // quiere cambiar, en la papelera o fuera: pisarlo no es una opción.
    ejecutar(
        &pool,
        "INSERT INTO despachos (cliente_id, unidad_id, folio, fecha_programada, tramo_numero,
            source_system)
         VALUES (2, 201, 'F-9', '2026-12-16', 1, 'bitacora')",
    )
    .await;
    let antes = foto(&pool).await;
    let respuesta = corregir(&api, 1000, json!({ "folio": "F-9" }), 409).await;
    assert_eq!(error(&respuesta).0, "folio_repetido");
    assert_eq!(foto(&pool).await, antes);
    ejecutar(&pool, "DELETE FROM despachos WHERE folio = 'F-9'").await;
    // Un viaje de la papelera con la clave nueva volvería ambiguo al despacho.
    heredado(
        &pool,
        900,
        ("F-9", UNIDAD),
        (HOY, None),
        &[jornada(HOY)],
        None,
    )
    .await;
    ejecutar(
        &pool,
        "UPDATE viajes SET eliminado_at = now() WHERE id = 900",
    )
    .await;
    let antes = foto(&pool).await;
    let respuesta = corregir(&api, 1000, json!({ "folio": "F-9" }), 409).await;
    assert_eq!(error(&respuesta), SIN_DESPACHO);
    assert_eq!(foto(&pool).await, antes);

    // Un tramo heredado sin salida de patio se vincula por la fecha de
    // inicio: moverla lo dejaría suelto.
    let sin_salida = con(jornada(MANANA), json!({ "salida_patio": null }));
    let ids = heredado(
        &pool,
        901,
        ("H-1", OTRA_UNIDAD),
        (HOY, Some(PASADO)),
        &[jornada(HOY), sin_salida],
        Some("2026-12-16T08:00:00-06:00"),
    )
    .await;
    let mover = json!({ "id": ids[0], "salida_patio": "2026-12-17T01:00:00-06:00",
                        "cita_carga": "2026-12-17T02:00:00-06:00",
                        "salida_carga": "2026-12-17T03:00:00-06:00",
                        "descarga_programada": "2026-12-17T04:00:00-06:00" });
    let respuesta = corregir(&api, 901, json!({ "tramos": [mover] }), 409).await;
    assert_eq!(error(&respuesta), SIN_DESPACHO);
    // Con la salida que le falta, sí.
    let completo = json!({ "id": ids[1], "salida_patio": "2026-12-17T08:00:00-06:00" });
    corregir(&api, 901, json!({ "tramos": [mover, completo] }), 200).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_los_errores_de_una_correccion_usan_el_numero_del_tramo(pool: PgPool) {
    let api = montar(&pool).await;
    let dias = [HOY, MANANA, PASADO].map(jornada);
    programar(&api, viaje("F-1", UNIDAD, JUAN, dias.to_vec())).await;
    let antes = foto(&pool).await;
    // El tercero va primero en la lista: formato y regla lo llaman igual.
    for (cambio, campo, regla) in [
        (
            json!({ "id": 2002, "cita_carga": "mañana" }),
            "tramos[3].cita_carga",
            "debe ser fecha y hora RFC 3339 con segundos y zona",
        ),
        (
            json!({ "id": 2002, "cita_carga": "2026-12-18T07:00:00-06:00" }),
            "tramos[3].cita_carga",
            "debe ser posterior a la salida de patio del tramo",
        ),
        (
            json!({ "id": 2002, "destino": "D".repeat(256) }),
            "tramos[3].destino",
            "debe tener como máximo 255 caracteres",
        ),
        (
            json!({ "id": 2002, "tramo_numero": 1 }),
            "tramos[3].tramo_numero",
            "no es un campo de esta ruta",
        ),
        (
            json!({ "id": 2002, "destino": "" }),
            "tramos[3].destino",
            "es obligatorio",
        ),
        // Sin un id del viaje no hay número: queda su lugar en la lista.
        (
            json!({ "destino": "Silao" }),
            "tramos[1].id",
            "es obligatorio",
        ),
        (
            json!({ "id": "2002" }),
            "tramos[1].id",
            "debe ser un número entero positivo",
        ),
        (
            json!({ "id": 2001, "destino": "Silao" }),
            "tramos[2].id",
            "está repetido",
        ),
    ] {
        let cuerpo = json!({ "tramos": [cambio, { "id": 2001, "ruta": "R-2" }] });
        let respuesta = corregir(&api, 1000, cuerpo.clone(), 400).await;
        assert_eq!(error(&respuesta).1, invalido(campo, regla), "{cuerpo}");
    }
    for (cuerpo, campo, regla) in [
        (json!({ "folio": null }), "folio", "es obligatorio"),
        (
            json!({ "tramos": [] }),
            "tramos",
            "debe traer al menos un tramo",
        ),
        (
            json!({ "unidad_id": 202 }),
            "unidad_id",
            "no es un campo de esta ruta",
        ),
    ] {
        let respuesta = corregir(&api, 1000, cuerpo, 400).await;
        assert_eq!(error(&respuesta).1, invalido(campo, regla));
    }
    let reservado = json!({ "tramos": [{ "id": 2000, "gps_estado": null, "x": 1 }] });
    assert_eq!(
        error(&corregir(&api, 1000, reservado, 403).await).0,
        "sin_permiso"
    );
    assert_eq!(foto(&pool).await, antes);
}

// ── Las dos ─────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_un_viaje_o_un_tramo_que_no_puede_ver_es_404(pool: PgPool) {
    let api = montar(&pool).await;
    programar(&api, viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)])).await;
    heredado(&pool, 901, ("N-1", 101), (HOY, None), &[jornada(HOY)], None).await;
    heredado(
        &pool,
        902,
        ("F-X", UNIDAD),
        (MANANA, None),
        &[jornada(MANANA)],
        None,
    )
    .await;
    ejecutar(
        &pool,
        "UPDATE viajes SET eliminado_at = now() WHERE id = 902",
    )
    .await;
    let antes = foto(&pool).await;
    for id in ["0", "01", "x", "9223372036854775808"] {
        let ruta = format!("viajes/{id}");
        let envio = Envio::cambio(&ruta, "v1", json!({ "folio": "F-2" }));
        assert_eq!(
            rechazo(&api, envio, 404).await.1,
            "No encontramos ese viaje."
        );
    }
    for id in ["901", "902", "999"] {
        let ruta = format!("viajes/{id}");
        for (envio, tramos) in [
            (
                Envio::cambio(&ruta, "v1", json!({ "folio": "F-2" })),
                format!("{ruta}/tramos"),
            ),
            (
                Envio::cambio(&ruta, "v1", json!({ "tramos": [{ "id": 1, "ruta": 5 }] })),
                format!("{ruta}/tramos"),
            ),
        ] {
            // Un cuerpo inválido no dice si el viaje existe: es 400 en todos.
            let esperado = if envio.cuerpo.as_ref().unwrap()["tramos"].is_array() {
                (
                    400,
                    "datos_invalidos",
                    "Revisa «tramos[1].ruta»: debe ser un texto.",
                )
            } else {
                (404, "no_encontrado", "No encontramos ese viaje.")
            };
            let (codigo, mensaje) = rechazo(&api, envio, esperado.0).await;
            assert_eq!(
                (codigo.as_str(), mensaje.as_str()),
                (esperado.1, esperado.2)
            );
            let agregado = Envio {
                version: Some("v1"),
                ..Envio::alta(&tramos, jornada(PASADO))
            };
            let (codigo, mensaje) = rechazo(&api, agregado, 404).await;
            assert_eq!(codigo, "no_encontrado");
            assert_eq!(mensaje, "No encontramos ese viaje.");
        }
    }
    // Un tramo de otro viaje, uno en la papelera y uno que no existe.
    ejecutar(
        &pool,
        "INSERT INTO viaje_tramos (id, viaje_id, tramo_numero, eliminado_at) VALUES (50, 1000, 9, now())",
    )
    .await;
    let ajeno = filas(&pool, "SELECT id FROM viaje_tramos WHERE viaje_id = 901").await[0]["id"]
        .as_i64()
        .unwrap();
    for id in [ajeno, 50, 9999] {
        let cuerpo = json!({ "tramos": [{ "id": 2000, "ruta": "R" }, { "id": id, "ruta": "R" }] });
        let respuesta = corregir(&api, 1000, cuerpo, 404).await;
        assert_eq!(
            error(&respuesta),
            ("no_encontrado", "No encontramos ese tramo.")
        );
    }
    ejecutar(&pool, "DELETE FROM viaje_tramos WHERE id = 50").await;
    assert_eq!(foto(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_r9_una_repeticion_se_responde_antes_de_comparar_la_version(pool: PgPool) {
    let api = montar(&pool).await;
    let creado = programar(&api, viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)])).await;
    let primera = version(&creado);
    let cambio = json!({ "tramos": [{ "id": 2000, "destino": "Silao" }] });
    let corregido = |version: &str, clave: &str, cuerpo: Value| {
        let (version, clave) = (version.to_owned(), clave.to_owned());
        let api = &api;
        async move {
            let envio = Envio::cambio("viajes/1000", &version, cuerpo).con_clave(&clave);
            comun::portal::mandar(api, envio).await
        }
    };
    let clave = comun::portal::clave_nueva();
    let uno = corregido(&primera, &clave, cambio.clone()).await;
    assert_eq!(uno.estado, 200);
    let vigente = version(&uno.json()["viaje"]);
    assert_ne!(vigente, primera);

    // El tramo se agrega con la versión vigente y se repite tal cual.
    let agregado = || Envio {
        version: Some(&vigente),
        ..Envio::alta("viajes/1000/tramos", jornada(MANANA))
    };
    let clave_del_tramo = comun::portal::clave_nueva();
    let dos = esperar(&api, agregado().con_clave(&clave_del_tramo), 201).await;
    let antes = foto(&pool).await;
    // Al día siguiente: ni la versión, ni el día de captura, ni R16.
    let manana = api_a_las(&pool, "2026-12-18T09:00:00-06:00").await;
    let vigente_hoy = json!({ "viaje": leer(&manana, 1000).await });
    assert_eq!(vigente_hoy["viaje"]["version"], dos["viaje"]["version"]);
    assert_eq!(
        esperar(&manana, agregado().con_clave(&clave_del_tramo), 201).await,
        vigente_hoy
    );
    let repetida = Envio::cambio("viajes/1000", &primera, cambio.clone()).con_clave(&clave);
    // El resultado es el viaje como está hoy, con lo que siguió después.
    assert_eq!(esperar(&manana, repetida, 200).await, vigente_hoy);

    // La misma clave con otra versión u otro cuerpo, y una versión vencida
    // con clave nueva.
    for (version, clave, cuerpo) in [
        (&vigente, clave.clone(), cambio.clone()),
        (&primera, clave.clone(), json!({ "folio": "F-2" })),
        (&primera, comun::portal::clave_nueva(), cambio.clone()),
    ] {
        let respuesta = corregido(version, &clave, cuerpo).await;
        assert_eq!(respuesta.estado, 409);
        assert_eq!(error(&respuesta.json()), CONFLICTO);
    }
    let vencido = Envio {
        version: Some(&primera),
        ..Envio::alta("viajes/1000/tramos", jornada(PASADO))
    };
    assert_eq!(error(&esperar(&api, vencido, 409).await), CONFLICTO);
    assert_eq!(foto(&pool).await, antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_un_cambio_de_monitoreo_vence_la_version_del_cliente(pool: PgPool) {
    let api = montar(&pool).await;
    let creado = programar(&api, viaje("F-1", UNIDAD, JUAN, vec![jornada(HOY)])).await;
    let leida = version(&creado);
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET salida_patio_real = now(), updated_at = now()",
    )
    .await;
    let envio = Envio::cambio("viajes/1000", &leida, json!({ "folio": "F-2" }));
    assert_eq!(error(&esperar(&api, envio, 409).await), CONFLICTO);
    for (version, campo, regla) in [
        (None, "if-match", "se requiere una sola cabecera"),
        (
            Some("con espacios"),
            "If-Match",
            "se requiere una versión entre comillas",
        ),
    ] {
        let envio = Envio {
            version,
            ..Envio::cambio("viajes/1000", "", json!({ "folio": "F-2" }))
        };
        let respuesta = esperar(&api, envio, 400).await;
        assert_eq!(error(&respuesta).1, invalido(campo, regla));
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r43_cada_tramo_trae_su_dia_de_captura_en_hora_de_mexico(pool: PgPool) {
    let api = montar(&pool).await;
    let ids = heredado(
        &pool,
        900,
        ("H-1", UNIDAD),
        (HOY, Some(PASADO)),
        &[HOY, MANANA, PASADO].map(jornada),
        // Todavía es el 15 en Ciudad de México.
        Some("2026-12-16T05:59:59Z"),
    )
    .await;
    // El 2, en la papelera; el 3 se capturó un segundo después.
    ejecutar(
        &pool,
        "UPDATE despachos SET eliminado_at = now() WHERE tramo_numero = 2;
         UPDATE despachos SET planificador_creado_at = '2026-12-16T06:00:00Z' WHERE tramo_numero = 3",
    )
    .await;
    for usuario in [EDITOR_BAJIO, comun::lectura::LECTOR_BAJIO, MONITORISTA] {
        let v = api.ok("/api/v2/viajes/900", usuario).await["viaje"].take();
        let dias: Vec<&Value> = v["tramos"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| &t["dia_captura"])
            .collect();
        assert_eq!(dias, [&json!("2026-12-15"), &Value::Null, &json!(HOY)]);
        assert_eq!(v["tramos"][0]["id"], ids[0]);
    }
    // El listado no lo calcula y no lo enseña.
    let lista = api
        .ok(
            "/api/v2/viajes?desde=2026-12-01&hasta=2026-12-31",
            EDITOR_BAJIO,
        )
        .await;
    assert_eq!(lista["viajes"][0]["tramos"][0].get("dia_captura"), None);
}

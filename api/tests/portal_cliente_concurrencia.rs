//! Dos peticiones a la vez sobre el mismo recurso
//! (specs/migracion-portal-cliente, R8–R10, R16 y R26). En cada caso las dos
//! están dentro de su transacción antes de que una pase: la prueba retiene el
//! bloqueo y comprueba en PostgreSQL que las dos esperan.
#![allow(clippy::unwrap_used)]

mod comun;

use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use comun::clerk::{JwksLocal, RelojDePrueba};
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO, MONITORISTA, Respuesta};
use comun::portal::{Envio, clave_nueva, con_id, esperar, mandar, rechazo, version};
use comun::programar::{
    ANA, HOY, JUAN, LUIS, OTRA_UNIDAD, SIN_OPERADOR, UNIDAD, a_la_vez, con, ejecutar, filas, foto,
    heredado, jornada, mientras_espera, montar, viaje,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tracker_api::domain::horarios::segundos_de;
use tracker_api::routes::{AppState, router};

const MANANA: &str = "2026-12-17";
const PASADO: &str = "2026-12-18";

fn alta(cuerpo: Value) -> Envio<'static> {
    Envio::alta("viajes", cuerpo)
}

fn de_un_dia(folio: &str, unidad: i64, operador: i64, dia: &str) -> Envio<'static> {
    alta(viaje(folio, unidad, operador, vec![jornada(dia)]))
}

/// El código de error y su mensaje.
fn error(respuesta: &Respuesta) -> (String, String) {
    assert_eq!(respuesta.estado, 409, "{}", respuesta.texto);
    respuesta.error()
}

async fn folios(pool: &PgPool) -> Vec<Value> {
    filas(
        pool,
        "SELECT folio FROM viajes WHERE eliminado_at IS NULL ORDER BY id",
    )
    .await
    .into_iter()
    .map(|mut fila| fila["folio"].take())
    .collect()
}

async fn leer(api: &Api, id: i64) -> Value {
    api.ok(&format!("/api/v2/viajes/{id}"), MONITORISTA).await["viaje"].take()
}

/// Un POST de monitoreo, con su versión.
fn de_monitoreo<'a>(ruta: &'a str, version: &'a str, cuerpo: Value) -> Envio<'a> {
    Envio {
        version: Some(version),
        ..Envio::alta(ruta, cuerpo).como(ADMIN)
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_dos_viajes_de_la_misma_unidad_solo_confirman_uno(pool: PgPool) {
    let api = montar(&pool).await;
    let (a, b) = a_la_vez(
        &pool,
        "unidad:201",
        mandar(&api, de_un_dia("TN-1", UNIDAD, JUAN, HOY)),
        mandar(&api, de_un_dia("TN-2", UNIDAD, LUIS, HOY)),
    )
    .await;
    assert_eq!(a.estado, 201, "{}", a.texto);
    assert_eq!(
        error(&b),
        (
            "empalme".to_owned(),
            "La unidad B-201 ya tiene el viaje TN-1 en ese horario.".to_owned()
        )
    );
    assert_eq!(folios(&pool).await, ["TN-1"]);
    // El operador de la que no pasó tampoco quedó en la unidad.
    assert_eq!(
        filas(&pool, "SELECT operador_id FROM unidades WHERE id = 201").await,
        [json!({ "operador_id": JUAN })]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_el_mismo_operador_en_dos_unidades_solo_confirma_una(pool: PgPool) {
    let api = montar(&pool).await;
    let (a, b) = a_la_vez(
        &pool,
        "operador:23",
        mandar(&api, de_un_dia("TN-1", SIN_OPERADOR, LUIS, HOY)),
        mandar(&api, de_un_dia("TN-2", UNIDAD, LUIS, HOY)),
    )
    .await;
    assert_eq!(a.estado, 201, "{}", a.texto);
    assert_eq!(
        error(&b),
        (
            "empalme".to_owned(),
            "El operador Luis Mora ya tiene el viaje TN-1 en ese horario.".to_owned()
        )
    );
    assert_eq!(folios(&pool).await, ["TN-1"]);
    assert_eq!(
        filas(
            &pool,
            "SELECT operador_id FROM unidades WHERE id IN (201, 203) ORDER BY id"
        )
        .await,
        [
            json!({ "operador_id": JUAN }),
            json!({ "operador_id": LUIS })
        ]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_el_mismo_folio_en_dos_unidades_solo_confirma_uno(pool: PgPool) {
    let api = montar(&pool).await;
    // Unidades, operadores y días distintos: solo comparten el folio, escrito
    // de dos formas.
    let (a, b) = a_la_vez(
        &pool,
        "folio:2:CAFE-1",
        mandar(&api, de_un_dia("Café-1", UNIDAD, JUAN, HOY)),
        mandar(
            &api,
            de_un_dia("  cafe\u{301}-1 ", OTRA_UNIDAD, ANA, PASADO),
        ),
    )
    .await;
    assert_eq!(a.estado, 201, "{}", a.texto);
    assert_eq!(error(&b).0, "folio_repetido");
    assert_eq!(folios(&pool).await, ["Café-1"]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_intercambiar_operadores_a_la_vez_no_se_interbloquea(pool: PgPool) {
    let api = montar(&pool).await;
    // Cada una toma a los dos operadores, en el mismo orden.
    let (a, b) = a_la_vez(
        &pool,
        "operador:21",
        mandar(&api, de_un_dia("TN-1", UNIDAD, ANA, HOY)),
        mandar(&api, de_un_dia("TN-2", OTRA_UNIDAD, JUAN, HOY)),
    )
    .await;
    assert_eq!(a.estado, 201, "{}", a.texto);
    assert_eq!(b.estado, 201, "{}", b.texto);
    assert_eq!(
        filas(
            &pool,
            "SELECT operador FROM unidades WHERE id < 203 AND cliente_id = 2 ORDER BY id"
        )
        .await,
        [
            json!({ "operador": "Ana Ruiz" }),
            json!({ "operador": "Juan Pérez" })
        ]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_reasignar_un_operador_contra_una_reapertura(pool: PgPool) {
    let api = montar(&pool).await;
    // Ana tiene dos viajes cerrados, uno por cada orden de llegada.
    let mut tramos = Vec::new();
    for (id, folio, dia) in [(900, "H-1", HOY), (901, "H-2", PASADO)] {
        tramos.extend(
            heredado(
                &pool,
                id,
                (folio, OTRA_UNIDAD),
                (dia, None),
                &[jornada(dia)],
                None,
            )
            .await,
        );
    }
    ejecutar(
        &pool,
        "UPDATE viajes SET estado = 'completado'; UPDATE viaje_tramos SET estado = 'completado';",
    )
    .await;
    let version_900 = version(&leer(&api, 900).await);
    let version_901 = version(&leer(&api, 901).await);
    let reabrir = |ruta, version, tramo: i64| {
        de_monitoreo(
            ruta,
            version,
            json!({ "motivo": "Se cerró por error", "tramos": [tramo] }),
        )
    };
    // Gana la reapertura: Ana ya está ocupada hoy.
    let (a, b) = a_la_vez(
        &pool,
        "operador:22",
        mandar(
            &api,
            reabrir("viajes/900/reaperturas", &version_900, tramos[0]),
        ),
        mandar(&api, de_un_dia("TN-1", UNIDAD, ANA, HOY)),
    )
    .await;
    assert_eq!(a.estado, 201, "{}", a.texto);
    assert_eq!(
        error(&b),
        (
            "empalme".to_owned(),
            "El operador Ana Ruiz ya tiene el viaje H-1 en ese horario.".to_owned()
        )
    );
    // Gana la reasignación: el viaje de pasado mañana ya no se reabre.
    let (a, b) = a_la_vez(
        &pool,
        "operador:22",
        mandar(&api, de_un_dia("TN-2", UNIDAD, ANA, PASADO)),
        mandar(
            &api,
            reabrir("viajes/901/reaperturas", &version_901, tramos[1]),
        ),
    )
    .await;
    assert_eq!(a.estado, 201, "{}", a.texto);
    assert_eq!(b.estado, 409, "{}", b.texto);
    assert_eq!(leer(&api, 901).await["estado"], "completado");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_un_alta_contra_la_restauracion_de_la_papelera(pool: PgPool) {
    let api = montar(&pool).await;
    let mut bajas = Vec::new();
    for (folio, dia) in [("TN-1", HOY), ("TN-2", PASADO)] {
        let creado = esperar(&api, de_un_dia(folio, UNIDAD, JUAN, dia), 201).await;
        let id = creado["viaje"]["id"].as_i64().unwrap();
        let vigente = version(&leer(&api, id).await);
        let ruta = format!("viajes/{id}/papelera");
        let baja = mandar(
            &api,
            de_monitoreo(&ruta, &vigente, json!({ "motivo": "Duplicado" })),
        )
        .await;
        assert!(baja.estado.is_success(), "{}", baja.texto);
        let baja = baja.json();
        bajas.push((
            format!(
                "papelera/{}/restauraciones",
                baja["operacion"].as_str().unwrap()
            ),
            version(&baja),
            json!({ "operacion": baja["operacion"] }),
        ));
    }
    let restaurar = |cual: usize| {
        let (ruta, version, cuerpo) = &bajas[cual];
        de_monitoreo(ruta, version, cuerpo.clone())
    };
    // Gana la restauración.
    let (a, b) = a_la_vez(
        &pool,
        "unidad:201",
        mandar(&api, restaurar(0)),
        mandar(&api, de_un_dia("TN-3", UNIDAD, JUAN, HOY)),
    )
    .await;
    assert!(a.estado.is_success(), "{}", a.texto);
    assert_eq!(
        error(&b),
        (
            "empalme".to_owned(),
            "La unidad B-201 ya tiene el viaje TN-1 en ese horario.".to_owned()
        )
    );
    // Gana el alta.
    let (a, b) = a_la_vez(
        &pool,
        "unidad:201",
        mandar(&api, de_un_dia("TN-4", UNIDAD, JUAN, PASADO)),
        mandar(&api, restaurar(1)),
    )
    .await;
    assert_eq!(a.estado, 201, "{}", a.texto);
    assert_eq!(b.estado, 409, "{}", b.texto);
    assert_eq!(folios(&pool).await, ["TN-1", "TN-4"]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_corregir_o_agregar_contra_un_alta_de_la_misma_unidad(pool: PgPool) {
    let api = montar(&pool).await;
    esperar(&api, de_un_dia("TN-1", UNIDAD, JUAN, HOY), 201).await;
    let vigente = version(&leer_como_editor(&api, 1000).await);
    let alargar = json!({ "tramos": [
        { "id": 2000, "descarga_programada": "2026-12-17T12:00:00-06:00" }
    ] });
    let (a, b) = a_la_vez(
        &pool,
        "unidad:201",
        mandar(&api, Envio::cambio("viajes/1000", &vigente, alargar)),
        mandar(&api, de_un_dia("TN-2", UNIDAD, JUAN, MANANA)),
    )
    .await;
    assert_eq!(a.estado, 200, "{}", a.texto);
    assert_eq!(error(&b).0, "empalme");

    let vigente = version(&a.json()["viaje"]);
    let agregar = Envio {
        version: Some(&vigente),
        ..Envio::alta("viajes/1000/tramos", jornada(PASADO))
    };
    let (a, b) = a_la_vez(
        &pool,
        "unidad:201",
        mandar(&api, de_un_dia("TN-3", UNIDAD, JUAN, PASADO)),
        mandar(&api, agregar),
    )
    .await;
    assert_eq!(a.estado, 201, "{}", a.texto);
    assert_eq!(
        error(&b),
        (
            "empalme".to_owned(),
            "La unidad B-201 ya tiene el viaje TN-3 en ese horario.".to_owned()
        )
    );
}

async fn leer_como_editor(api: &Api, id: i64) -> Value {
    api.ok(
        &format!("/api/v2/viajes/{id}"),
        comun::lectura::EDITOR_BAJIO,
    )
    .await["viaje"]
        .take()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_dos_correcciones_con_la_misma_version_solo_confirman_una(pool: PgPool) {
    let api = montar(&pool).await;
    let creado = esperar(&api, de_un_dia("TN-1", UNIDAD, JUAN, HOY), 201).await;
    let vigente = version(&creado["viaje"]);
    let cambio = |destino: &str| {
        let cuerpo = json!({ "tramos": [{ "id": 2000, "destino": destino }] });
        Envio::cambio("viajes/1000", &vigente, cuerpo)
    };
    let (a, b) = a_la_vez(
        &pool,
        "unidad:201",
        mandar(&api, cambio("Silao")),
        mandar(&api, cambio("Celaya")),
    )
    .await;
    assert_eq!(a.estado, 200, "{}", a.texto);
    assert_eq!(error(&b).0, "conflicto");
    assert_eq!(
        leer(&api, 1000).await["tramos"][0]["destino"],
        json!("Silao")
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_el_mismo_envio_dos_veces_a_la_vez_crea_un_solo_viaje(pool: PgPool) {
    let api = montar(&pool).await;
    let clave = clave_nueva();
    let envio = || de_un_dia("TN-1", UNIDAD, JUAN, HOY).con_clave(&clave);
    let (a, b) = a_la_vez(
        &pool,
        "unidad:201",
        mandar(&api, envio()),
        mandar(&api, envio()),
    )
    .await;
    assert_eq!(a.estado, 201, "{}", a.texto);
    assert_eq!(b.estado, 201, "{}", b.texto);
    assert_eq!(a.json(), b.json());
    assert_eq!(folios(&pool).await, ["TN-1"]);
    assert_eq!(
        filas(&pool, "SELECT count(*) FROM bitacora_eventos").await,
        [json!({ "count": 4 })]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_relee_lo_que_cambio_mientras_esperaba_el_bloqueo(pool: PgPool) {
    let api = montar(&pool).await;
    esperar(&api, de_un_dia("TN-1", UNIDAD, JUAN, HOY), 201).await;
    esperar(&api, de_un_dia("TN-2", OTRA_UNIDAD, ANA, MANANA), 201).await;
    ejecutar(&pool, "UPDATE unidades SET operador_id = 23 WHERE id = 202").await;

    // Mientras la corrección espera, la unidad pasa a Luis, que mañana ya
    // tiene el TN-2. Vuelve a empezar y se compara con él, no con Juan.
    let vigente = version(&leer_como_editor(&api, 1000).await);
    let alargar = json!({ "tramos": [
        { "id": 2000, "descarga_programada": "2026-12-17T12:00:00-06:00" }
    ] });
    let respuesta = mientras_espera(
        &pool,
        "unidad:201",
        mandar(&api, Envio::cambio("viajes/1000", &vigente, alargar)),
        async |conexion| {
            sqlx::query("UPDATE unidades SET operador_id = 23, updated_at = now() WHERE id = 201")
                .execute(conexion)
                .await
                .unwrap();
        },
    )
    .await;
    assert_eq!(
        error(&respuesta),
        (
            "empalme".to_owned(),
            "El operador Luis Mora ya tiene el viaje TN-2 en ese horario.".to_owned()
        )
    );

    // Y un alta cuya unidad se da de baja mientras espera es un 404.
    let respuesta = mientras_espera(
        &pool,
        "unidad:203",
        mandar(&api, de_un_dia("TN-3", SIN_OPERADOR, JUAN, PASADO)),
        async |conexion| {
            sqlx::query("UPDATE unidades SET activo = false WHERE id = 203")
                .execute(conexion)
                .await
                .unwrap();
        },
    )
    .await;
    assert_eq!(respuesta.estado, 404, "{}", respuesta.texto);
    assert_eq!(respuesta.error().1, "No encontramos esa unidad.");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_r21_el_alta_espera_al_cierre_que_suma_el_uso_de_sus_rutas(pool: PgPool) {
    let api = montar(&pool).await;
    let ida = jornada(HOY);
    let vuelta = con(
        jornada(MANANA),
        json!({ "origen": "Patio Querétaro", "destino": "Patio León" }),
    );
    let cuerpo = viaje("TN-1", UNIDAD, JUAN, vec![ida.clone(), vuelta.clone()]);
    esperar(&api, alta(cuerpo), 201).await;
    // Un cierre toma el catálogo y va sumando ruta por ruta; el alta completa
    // las mismas dos en el orden contrario. Sin el bloqueo común se
    // interbloquearían.
    let con_ruta = |tramo: Value, ruta: &str| con(tramo, json!({ "ruta": ruta }));
    let cuerpo = viaje(
        "TN-2",
        OTRA_UNIDAD,
        ANA,
        vec![
            con(
                con_ruta(vuelta, "VTA"),
                json!({ "salida_patio": "2026-12-17T07:00:00-06:00" }),
            ),
            con_ruta(con(ida, json!(jornada(PASADO))), "IDA"),
        ],
    );
    let respuesta = mientras_espera(
        &pool,
        "catalogo_rutas:2",
        mandar(&api, alta(cuerpo)),
        async |conexion| {
            sqlx::query("UPDATE tramos_catalogo SET veces_usada = veces_usada + 1")
                .execute(conexion)
                .await
                .unwrap();
        },
    )
    .await;
    assert_eq!(respuesta.estado, 201, "{}", respuesta.texto);
    assert_eq!(
        filas(
            &pool,
            "SELECT ruta, veces_usada FROM tramos_catalogo ORDER BY id"
        )
        .await,
        [
            json!({ "ruta": "IDA", "veces_usada": 1 }),
            json!({ "ruta": "VTA", "veces_usada": 1 }),
        ]
    );
}

/// La API con un reloj que la prueba adelanta a media petición.
async fn api_con_reloj(pool: &PgPool, instante: &str) -> (Api, Arc<RelojDePrueba>) {
    let reloj = RelojDePrueba::nuevo();
    reloj.poner(UNIX_EPOCH + Duration::from_secs(segundos_de(instante).unwrap().unsigned_abs()));
    let jwks = JwksLocal::con_la_principal().await;
    let reloj_de_tokens = RelojDePrueba::nuevo();
    let app = router(AppState {
        pool: pool.clone(),
        verificador: jwks.verificador(reloj_de_tokens.clone()),
        reloj: reloj.clone(),
        gps: Arc::new(tracker_api::gps::ConfigGpsRuntime::apagado()),
        eventos: tokio::sync::broadcast::channel(16).0,
    });
    let api = Api {
        app,
        jwks,
        reloj_de_tokens,
    };
    (api, reloj)
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_r26_la_medianoche_que_pasa_mientras_espera_cuenta(pool: PgPool) {
    montar(&pool).await;
    let (api, reloj) = api_con_reloj(&pool, "2026-12-16T23:59:59-06:00").await;
    esperar(&api, de_un_dia("TN-1", UNIDAD, JUAN, HOY), 201).await;
    let vigente = version(&leer_como_editor(&api, 1000).await);
    let cambio = json!({ "tramos": [{ "id": 2000, "destino": "Silao" }] });
    let un_segundo = Duration::from_secs(1);

    let respuesta = mientras_espera(
        &pool,
        "unidad:201",
        mandar(&api, Envio::cambio("viajes/1000", &vigente, cambio)),
        async |_| reloj.avanzar(un_segundo),
    )
    .await;
    assert_eq!(error(&respuesta).0, "fuera_de_ventana");

    let (api, reloj) = api_con_reloj(&pool, "2026-12-16T23:59:59-06:00").await;
    let respuesta = mientras_espera(
        &pool,
        "unidad:202",
        mandar(&api, de_un_dia("TN-2", OTRA_UNIDAD, ANA, HOY)),
        async |_| reloj.avanzar(un_segundo),
    )
    .await;
    assert_eq!(respuesta.estado, 400, "{}", respuesta.texto);
    assert_eq!(
        respuesta.error().1,
        "Revisa «tramos[1].salida_patio»: no puede ser de un día anterior a hoy."
    );
}

/// El viaje 1000 del editor, el contacto 700 y las versiones que leyó: del
/// viaje, de la unidad 203, del operador 23 y del contacto.
async fn con_sus_versiones(pool: &PgPool) -> (Api, [String; 4]) {
    let api = montar(pool).await;
    esperar(&api, de_un_dia("F-1", UNIDAD, JUAN, HOY), 201).await;
    ejecutar(
        pool,
        "INSERT INTO directorio_monitoreo (id, cliente_id, nombre, telefonos, correos)
         VALUES (700, 2, 'Contacto', '[]', '[]')",
    )
    .await;
    let lista = async |ruta: &str, campo: &str, id: i64| {
        let mut lista = api.ok(&format!("/api/v2/{ruta}"), EDITOR_BAJIO).await;
        version(&con_id(&lista[campo].take(), id))
    };
    let versiones = [
        version(&leer_como_editor(&api, 1000).await),
        lista("unidades?cliente=2", "unidades", SIN_OPERADOR).await,
        lista("operadores?cliente=2", "operadores", LUIS).await,
        lista("contactos?cliente=2", "contactos", 700).await,
    ];
    (api, versiones)
}

/// Las doce escrituras del editor, todas válidas.
fn escrituras([viaje_1000, unidad, operador, contacto]: &[String; 4]) -> Vec<Envio<'_>> {
    let un_viaje = viaje("F-2", OTRA_UNIDAD, ANA, vec![jornada(HOY)]);
    vec![
        alta(un_viaje),
        Envio {
            version: Some(viaje_1000),
            ..Envio::alta("viajes/1000/tramos", jornada(MANANA))
        },
        Envio::cambio("viajes/1000", viaje_1000, json!({ "folio": "F-9" })),
        Envio::alta("unidades", json!({ "cliente_id": 2, "economico": "B-299" })),
        Envio::cambio("unidades/203", unidad, json!({ "placas": "X-1" })),
        Envio::alta("operadores", json!({ "cliente_id": 2, "nombre": "Nuevo" })),
        Envio::cambio("operadores/23", operador, json!({ "nombre": "Otro" })),
        Envio::baja("operadores/23", operador),
        Envio::alta(
            "contactos",
            json!({ "cliente_id": 2, "nombre": "Nuevo", "telefonos": ["4775550001"] }),
        ),
        Envio::cambio("contactos/700", contacto, json!({ "cargo": "Jefa" })),
        Envio::baja("contactos/700", contacto),
        Envio::alta(
            "rutas-frecuentes/ocultar",
            json!({ "cliente_id": 2, "origen": "Patio León", "lugar_carga": null,
                    "destino": "Patio Querétaro" }),
        ),
    ]
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_r3_r6_quien_pierde_el_acceso_a_media_peticion_recibe_el_error_de_su_rol(pool: PgPool) {
    let (api, versiones) = con_sus_versiones(&pool).await;
    let antes = foto(&pool).await;
    let rol = (
        "UPDATE decisiones_rol SET rol = 'cliente_lector' WHERE usuario_id = 5",
        "UPDATE decisiones_rol SET rol = 'cliente_editor' WHERE usuario_id = 5",
    );
    let sin_permiso = (
        403,
        "sin_permiso",
        "Tu rol no tiene permiso para esta sección.",
    );
    let sin_acceso = (
        403,
        "sin_acceso",
        "Tu cuenta no tiene acceso a Tracker. Pide a un administrador de monitoreo que la revise.",
    );
    for (a_medias, (quitar, devolver), esperado) in [
        // Antes de escribir: PostgreSQL niega el alta, y un cambio no toca
        // ninguna fila.
        (false, rol, sin_permiso),
        // Con lo suyo ya escrito, al guardar su evento.
        (true, rol, sin_permiso),
        (
            true,
            (
                "UPDATE usuarios SET activo = false WHERE id = 5",
                "UPDATE usuarios SET activo = true WHERE id = 5",
            ),
            sin_acceso,
        ),
        (
            true,
            (
                "DELETE FROM usuario_clientes WHERE usuario_id = 5",
                "INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (5, 2)",
            ),
            (404, "no_encontrado", "No encontramos ese cliente."),
        ),
    ] {
        for envio in escrituras(&versiones) {
            let caso = format!("{} {}: {quitar}", envio.metodo, envio.ruta);
            let espera = if a_medias {
                "tabla:bitacora_eventos".to_owned()
            } else {
                format!("envio:{EDITOR_BAJIO}:{}", envio.clave)
            };
            let respuesta = mientras_espera(
                &pool,
                &espera,
                mandar(&api, envio),
                async |conexion: &mut sqlx::PgConnection| {
                    sqlx::raw_sql(quitar).execute(conexion).await.unwrap();
                },
            )
            .await;
            let (codigo, mensaje) = respuesta.error();
            assert_eq!(
                (respuesta.estado.as_u16(), codigo.as_str(), mensaje.as_str()),
                esperado,
                "{caso}"
            );
            assert_eq!(foto(&pool).await, antes, "{caso}");
            ejecutar(&pool, devolver).await;
        }
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_r9_con_dos_clientes_solo_cuenta_perder_el_de_la_peticion(pool: PgPool) {
    let (api, versiones) = con_sus_versiones(&pool).await;
    ejecutar(
        &pool,
        "INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (5, 1)",
    )
    .await;
    // Todo lo del editor es del cliente 2. Un envío con la versión de otro
    // momento, o un alta con una clave ya usada, es un 409 verdadero.
    let usada = clave_nueva();
    let unidad = json!({ "cliente_id": 2, "economico": "B-300" });
    esperar(&api, Envio::alta("unidades", unidad).con_clave(&usada), 201).await;
    let viejas = versiones.clone().map(|_| "de-otro-momento".to_owned());
    let antes = foto(&pool).await;
    let pierde = async |envio: Envio<'_>, cliente: i64, espera: String| {
        let respuesta = mientras_espera(
            &pool,
            &espera,
            mandar(&api, envio),
            async |conexion: &mut sqlx::PgConnection| {
                sqlx::query(
                    "DELETE FROM usuario_clientes WHERE usuario_id = 5 AND cliente_id = $1",
                )
                .bind(cliente)
                .execute(conexion)
                .await
                .unwrap();
            },
        )
        .await;
        sqlx::query("INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (5, $1)")
            .bind(cliente)
            .execute(&pool)
            .await
            .unwrap();
        (respuesta.estado.as_u16(), respuesta.error())
    };
    for envio in escrituras(&viejas) {
        let caso = format!("{} {}", envio.metodo, envio.ruta);
        let envio = match envio.version {
            Some(_) => envio,
            None => envio.con_clave(&usada),
        };
        let espera = format!("envio:{EDITOR_BAJIO}:{}", envio.clave);
        let (estado, (codigo, mensaje)) = pierde(envio, 1, espera).await;
        assert_eq!(
            (estado, codigo.as_str()),
            (409, "conflicto"),
            "{caso}: {mensaje}"
        );
        assert_eq!(foto(&pool).await, antes, "{caso}");
    }
    // Conservar otro cliente no le deja escribir en el que perdió, ni con lo
    // suyo ya escrito, al guardar su evento.
    for envio in escrituras(&versiones) {
        let caso = format!("{} {}", envio.metodo, envio.ruta);
        let (estado, (codigo, mensaje)) =
            pierde(envio, 2, "tabla:bitacora_eventos".to_owned()).await;
        assert_eq!(
            (estado, codigo.as_str()),
            (404, "no_encontrado"),
            "{caso}: {mensaje}"
        );
        assert_eq!(mensaje, "No encontramos ese cliente.", "{caso}");
        assert_eq!(foto(&pool).await, antes, "{caso}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_un_permiso_que_falta_en_la_base_sigue_siendo_un_500(pool: PgPool) {
    let (api, versiones) = con_sus_versiones(&pool).await;
    // El editor conserva su acceso: si PostgreSQL le niega algo, el error es
    // nuestro y no se disfraza de 403.
    ejecutar(
        &pool,
        "REVOKE INSERT ON bitacora_eventos FROM tracker_app;
         DROP POLICY evento_portal ON bitacora_eventos;",
    )
    .await;
    let antes = foto(&pool).await;
    for envio in escrituras(&versiones) {
        let caso = format!("{} {}", envio.metodo, envio.ruta);
        let (codigo, mensaje) = rechazo(&api, envio, 500).await;
        assert_eq!(codigo, "error_interno", "{caso}");
        assert!(!mensaje.contains("bitacora_eventos"), "{mensaje}");
    }
    assert_eq!(foto(&pool).await, antes);
}

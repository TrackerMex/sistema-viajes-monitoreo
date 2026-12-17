//! Escrituras de los catálogos del cliente: operadores, unidades, contactos
//! y rutas ocultas (specs/migracion-portal-cliente, R1–R9, R30, R32–R35,
//! R37, R39 y R40).
#![allow(clippy::unwrap_used)]

mod comun;

use std::time::Duration;

use comun::lectura::{ADMIN, Api, BAJIO, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, NORTE};
use comun::portal::{
    Envio, clave_nueva, con_id, esperar, eventos, mandar, preparar, rechazo, resumen, version,
};
use serde_json::{Value, json};
use sqlx::{Connection, PgConnection, PgPool};
use tracker_api::casos::catalogos;
use tracker_api::domain::roles::{Rol, Usuario};
use tracker_api::error::AppError;

const NO_ES_SUYO: &str = "no_encontrado";

async fn operadores(api: &Api) -> Value {
    api.ok("/api/v2/operadores?cliente=2", EDITOR_BAJIO).await["operadores"].take()
}

async fn unidades(api: &Api) -> Value {
    api.ok("/api/v2/unidades?cliente=2", EDITOR_BAJIO).await["unidades"].take()
}

async fn contactos(api: &Api) -> Value {
    api.ok("/api/v2/contactos?cliente=2", EDITOR_BAJIO).await["contactos"].take()
}

/// Una fila de una tabla, como la ve el dueño de la base.
async fn fila(pool: &PgPool, tabla: &str, id: i64) -> Value {
    let texto: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT to_jsonb(t)::text FROM {tabla} t WHERE id = $1"
    )))
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap();
    serde_json::from_str(&texto).unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r32_da_de_alta_un_operador_con_su_evento_sin_telefonos(pool: PgPool) {
    let api = preparar(&pool).await;
    let creado = esperar(
        &api,
        Envio::alta(
            "operadores",
            json!({"cliente_id": BAJIO, "nombre": "  Rosa Íñiguez ", "telefonos": "477 555 0199"}),
        ),
        201,
    )
    .await["operador"]
        .take();
    assert_eq!(creado["nombre"], "Rosa Íñiguez");
    assert_eq!(creado["telefonos"], "477 555 0199");
    let id = creado["id"].as_i64().unwrap();
    assert_eq!(con_id(&operadores(&api).await, id), creado);

    let anotados = eventos(&pool).await;
    assert_eq!(anotados.len(), 1);
    assert_eq!(
        resumen(&anotados[0]),
        json!([
            "operador_creado", "operador", id, BAJIO, null,
            {"nombre": "Rosa Íñiguez", "campos_cambiados": ["telefonos"]}
        ])
    );
    assert_eq!(anotados[0]["actor_id"], EDITOR_BAJIO);
    assert!(!anotados[0].to_string().contains("0199"));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r32_un_nombre_repetido_es_409_y_el_de_uno_dado_de_baja_se_acepta(pool: PgPool) {
    let api = preparar(&pool).await;
    let alta =
        |nombre: &str| Envio::alta("operadores", json!({"cliente_id": BAJIO, "nombre": nombre}));
    for nombre in ["Alberto Nava Ruiz", " ALBERTO NÁVA RUIZ "] {
        assert_eq!(
            rechazo(&api, alta(nombre), 409).await,
            (
                "operador_repetido".to_owned(),
                "Ya hay un operador con ese nombre.".to_owned()
            )
        );
    }
    assert!(eventos(&pool).await.is_empty());
    let nuevo = esperar(&api, alta("Operador Dado de Baja"), 201).await;
    assert_eq!(nuevo["operador"]["telefonos"], Value::Null);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r33_renombrar_un_operador_copia_su_nombre_a_sus_unidades(pool: PgPool) {
    let api = preparar(&pool).await;
    let antes = con_id(&operadores(&api).await, 3);
    let unidad = con_id(&unidades(&api).await, 4);
    let cambiado = esperar(
        &api,
        Envio::cambio(
            "operadores/3",
            &version(&antes),
            json!({"nombre": "Alberto Nava", "telefonos": "4775550133"}),
        ),
        200,
    )
    .await["operador"]
        .take();
    assert_eq!(cambiado["nombre"], "Alberto Nava");
    assert_eq!(cambiado["telefonos"], "4775550133");
    assert_ne!(version(&cambiado), version(&antes));

    let despues = con_id(&unidades(&api).await, 4);
    assert_eq!(despues["operador"], "Alberto Nava");
    assert_ne!(version(&despues), version(&unidad));
    // El teléfono de la unidad es suyo: no cambia con el del operador.
    assert_eq!(despues["telefonos"], unidad["telefonos"]);

    let anotados = eventos(&pool).await;
    let resumenes: Vec<Value> = anotados.iter().map(resumen).collect();
    assert_eq!(
        json!(resumenes),
        json!([
            ["operador_cambiado", "operador", 3, BAJIO,
             {"nombre": "Alberto Nava Ruiz"},
             {"nombre": "Alberto Nava", "campos_cambiados": ["telefonos"]}],
            ["unidad_cambiada", "unidad", 4, BAJIO,
             {"operador": "Alberto Nava Ruiz"}, {"operador": "Alberto Nava"}]
        ])
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r33_el_nombre_de_otro_operador_es_409_y_sin_cambios_no_hay_evento(pool: PgPool) {
    let api = preparar(&pool).await;
    let antes = con_id(&operadores(&api).await, 3);
    let cambio = |cuerpo| Envio::cambio("operadores/3", antes["version"].as_str().unwrap(), cuerpo);
    assert_eq!(
        rechazo(&api, cambio(json!({"nombre": "carlos ramirez vega"})), 409)
            .await
            .0,
        "operador_repetido"
    );
    let igual = esperar(&api, cambio(json!({"nombre": " Alberto Nava Ruiz "})), 200).await;
    assert_eq!(igual["operador"], antes);
    // Cambiar solo acentos o mayúsculas del propio nombre no choca consigo.
    esperar(&api, cambio(json!({"nombre": "ALBERTO NAVA RUIZ"})), 200).await;
    assert_eq!(eventos(&pool).await.len(), 2);
    // Un nombre nulo o vacío no lo borra.
    for nombre in [json!(null), json!("  ")] {
        let (codigo, mensaje) = rechazo(&api, cambio(json!({"nombre": nombre})), 400).await;
        assert_eq!(codigo, "datos_invalidos");
        assert_eq!(mensaje, "Revisa «nombre»: es obligatorio.");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r34_un_operador_asignado_no_se_da_de_baja(pool: PgPool) {
    let api = preparar(&pool).await;
    let lista = operadores(&api).await;
    let asignado = con_id(&lista, 3);
    assert_eq!(
        rechazo(&api, Envio::baja("operadores/3", &version(&asignado)), 409).await,
        (
            "operador_asignado".to_owned(),
            "El operador está asignado a la unidad LB-202. Asígnale otro operador a la unidad \
             antes de darlo de baja."
                .to_owned()
        )
    );
    assert_eq!(operadores(&api).await, lista);
    assert!(eventos(&pool).await.is_empty());

    let libre = esperar(
        &api,
        Envio::alta(
            "operadores",
            json!({"cliente_id": BAJIO, "nombre": "Libre"}),
        ),
        201,
    )
    .await["operador"]
        .take();
    let id = libre["id"].as_i64().unwrap();
    let ruta = format!("operadores/{id}");
    esperar(&api, Envio::baja(&ruta, &version(&libre)), 204).await;
    assert_eq!(operadores(&api).await, lista);
    assert_eq!(fila(&pool, "operadores", id).await["activo"], false);
    assert_eq!(
        resumen(eventos(&pool).await.last().unwrap()),
        json!(["operador_baja", "operador", id, BAJIO, {"activo": true}, {"activo": false}])
    );
    // Dado de baja ya no existe para el portal.
    let (codigo, _) = rechazo(&api, Envio::baja(&ruta, &version(&libre)), 404).await;
    assert_eq!(codigo, NO_ES_SUYO);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_repetir_un_envio_da_la_misma_respuesta_y_no_escribe_dos_veces(pool: PgPool) {
    let api = preparar(&pool).await;
    let clave = clave_nueva();
    let alta = |nombre: &str| {
        Envio::alta("operadores", json!({"cliente_id": BAJIO, "nombre": nombre})).con_clave(&clave)
    };
    let creado = esperar(&api, alta("Rosa"), 201).await;
    assert_eq!(esperar(&api, alta("Rosa"), 201).await, creado);
    assert_eq!(rechazo(&api, alta("Otra"), 409).await.0, "conflicto");

    let id = creado["operador"]["id"].as_i64().unwrap();
    let ruta = format!("operadores/{id}");
    let leida = version(&creado["operador"]);
    let clave = clave_nueva();
    let cambio =
        || Envio::cambio(&ruta, &leida, json!({"telefonos": "4775550133"})).con_clave(&clave);
    let cambiado = esperar(&api, cambio(), 200).await;
    assert_eq!(esperar(&api, cambio(), 200).await, cambiado);

    let leida = version(&cambiado["operador"]);
    let clave = clave_nueva();
    for _ in 0..2 {
        esperar(&api, Envio::baja(&ruta, &leida).con_clave(&clave), 204).await;
    }
    let acciones: Vec<Value> = eventos(&pool)
        .await
        .iter()
        .map(|evento| evento["accion"].clone())
        .collect();
    assert_eq!(
        json!(acciones),
        json!(["operador_creado", "operador_cambiado", "operador_baja"])
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_con_una_version_vieja_responde_conflicto_sin_cambiar_nada(pool: PgPool) {
    let api = preparar(&pool).await;
    let operador = con_id(&operadores(&api).await, 3);
    let unidad = con_id(&unidades(&api).await, 4);
    let contacto = contactos(&api).await[0].take();
    let ruta_contacto = format!("contactos/{}", contacto["id"]);
    esperar(
        &api,
        Envio::cambio(
            "operadores/3",
            &version(&operador),
            json!({"nombre": "Beto"}),
        ),
        200,
    )
    .await;
    esperar(
        &api,
        Envio::cambio(
            &ruta_contacto,
            &version(&contacto),
            json!({"cargo": "Jefa"}),
        ),
        200,
    )
    .await;
    let antes = eventos(&pool).await.len();
    // Renombrar al operador también cambió la versión de su unidad.
    for envio in [
        Envio::cambio("operadores/3", &version(&operador), json!({"nombre": "X"})),
        Envio::baja("operadores/3", &version(&operador)),
        Envio::cambio("unidades/4", &version(&unidad), json!({"placas": "X"})),
        Envio::cambio(&ruta_contacto, &version(&contacto), json!({"cargo": "X"})),
        Envio::baja(&ruta_contacto, &version(&contacto)),
    ] {
        let ruta = envio.ruta;
        let (codigo, mensaje) = rechazo(&api, envio, 409).await;
        assert_eq!(codigo, "conflicto", "{ruta}");
        assert!(!mensaje.is_empty());
    }
    assert_eq!(eventos(&pool).await.len(), antes);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_r2_solo_el_editor_escribe_y_con_la_escritura_encendida(pool: PgPool) {
    let api = preparar(&pool).await;
    let casos = || {
        [
            Envio::alta("operadores", json!({"cliente_id": BAJIO, "nombre": "X"})),
            Envio::cambio("operadores/3", "v", json!({"nombre": "X"})),
            Envio::baja("operadores/3", "v"),
            Envio::alta("unidades", json!({"cliente_id": BAJIO, "economico": "X"})),
            Envio::cambio("unidades/4", "v", json!({"placas": "X"})),
            Envio::alta(
                "contactos",
                json!({"cliente_id": BAJIO, "nombre": "X", "telefonos": ["4775550133"]}),
            ),
            Envio::cambio("contactos/2", "v", json!({"nombre": "X"})),
            Envio::baja("contactos/2", "v"),
            Envio::alta(
                "rutas-frecuentes/ocultar",
                json!({"cliente_id": BAJIO, "origen": "X"}),
            ),
        ]
    };
    for usuario in [ADMIN, MONITORISTA, LECTOR_BAJIO] {
        for envio in casos() {
            let ruta = format!("{} {} como {usuario}", envio.metodo, envio.ruta);
            assert_eq!(
                rechazo(&api, envio.como(usuario), 403).await.0,
                "sin_permiso",
                "{ruta}"
            );
        }
    }
    sqlx::query("SELECT tracker_cambiar_fase(false, 'Prueba del portal')")
        .execute(&pool)
        .await
        .unwrap();
    for envio in casos() {
        let ruta = envio.ruta;
        assert_eq!(rechazo(&api, envio, 503).await.0, "solo_lectura", "{ruta}");
    }
    assert!(eventos(&pool).await.is_empty());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_un_id_ajeno_responde_igual_que_uno_que_no_existe(pool: PgPool) {
    let api = preparar(&pool).await;
    // Del cliente 1: unidad 1, operador 1 y contacto 1.
    for (ruta, ajeno, inexistente) in [
        ("operadores", 1, 999_999),
        ("unidades", 1, 999_999),
        ("contactos", 1, 999_999),
    ] {
        let mut respuestas = vec![];
        for id in [ajeno, inexistente] {
            let ruta = format!("{ruta}/{id}");
            let cambio = if ruta.starts_with("unidades") {
                json!({"placas": "X"})
            } else {
                json!({"nombre": "X"})
            };
            let mut textos = vec![rechazo(&api, Envio::cambio(&ruta, "v", cambio), 404).await];
            if !ruta.starts_with("unidades") {
                textos.push(rechazo(&api, Envio::baja(&ruta, "v"), 404).await);
            }
            respuestas.push(textos);
        }
        assert_eq!(respuestas[0], respuestas[1], "{ruta}");
        assert_eq!(respuestas[0][0].0, NO_ES_SUYO);
    }
    // Un cliente ajeno en el cuerpo, igual que uno que no existe.
    for cuerpo in [
        ("operadores", json!({"nombre": "X"})),
        ("unidades", json!({"economico": "X"})),
        (
            "contactos",
            json!({"nombre": "X", "telefonos": ["4775550133"]}),
        ),
        ("rutas-frecuentes/ocultar", json!({"origen": "X"})),
    ] {
        let mut respuestas = vec![];
        for cliente in [NORTE, 999_999] {
            let mut datos = cuerpo.1.clone();
            datos["cliente_id"] = json!(cliente);
            respuestas.push(rechazo(&api, Envio::alta(cuerpo.0, datos), 404).await);
        }
        assert_eq!(respuestas[0], respuestas[1], "{}", cuerpo.0);
    }
    // Un id que no es un número tampoco nombra un recurso.
    let respuesta = mandar(&api, Envio::baja("operadores/abc", "v")).await;
    assert_eq!(respuesta.estado, 404);
}

fn unidad_nueva(economico: &str) -> Envio<'static> {
    Envio::alta(
        "unidades",
        json!({"cliente_id": BAJIO, "economico": economico}),
    )
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r35_da_de_alta_una_unidad_con_el_nombre_de_su_operador(pool: PgPool) {
    let api = preparar(&pool).await;
    let creada = esperar(
        &api,
        Envio::alta(
            "unidades",
            json!({
                "cliente_id": BAJIO, "economico": " LB-300 ", "placas": "GTO3000",
                "operador_id": 3, "telefonos": "4775550133", "equipos": "GPS-1",
            }),
        ),
        201,
    )
    .await["unidad"]
        .take();
    let id = creada["id"].as_i64().unwrap();
    assert_eq!(
        creada,
        json!({
            "id": id, "economico": "LB-300", "placas": "GTO3000", "operador_id": 3,
            "operador": "Alberto Nava Ruiz", "telefonos": "4775550133", "equipos": "GPS-1",
            "version": creada["version"],
        })
    );
    assert_eq!(con_id(&unidades(&api).await, id), creada);
    let anotados = eventos(&pool).await;
    assert_eq!(
        resumen(&anotados[0]),
        json!([
            "unidad_creada", "unidad", id, BAJIO, null,
            {
                "economico": "LB-300", "placas": "GTO3000", "operador_id": 3,
                "operador": "Alberto Nava Ruiz", "equipos": "GPS-1",
                "campos_cambiados": ["telefonos"],
            }
        ])
    );
    for (economico, regla) in [(" lb-300", "activa"), ("LB-201", "del seed")] {
        assert_eq!(
            rechazo(&api, unidad_nueva(economico), 409).await,
            (
                "unidad_repetida".to_owned(),
                "Ya hay una unidad con ese económico.".to_owned()
            ),
            "{regla}"
        );
    }
    // Un operador de otro cliente, dado de baja o inexistente es 404.
    for operador in [1, 4, 999_999] {
        let cuerpo = json!({"cliente_id": BAJIO, "economico": "LB-301", "operador_id": operador});
        assert_eq!(
            rechazo(&api, Envio::alta("unidades", cuerpo), 404).await.0,
            NO_ES_SUYO
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r35_el_economico_de_una_unidad_dada_de_baja_la_reactiva(pool: PgPool) {
    let api = preparar(&pool).await;
    let cuerpo = json!({"cliente_id": BAJIO, "economico": "lb-209", "placas": "NUEVA-1"});
    let reactivada = esperar(&api, Envio::alta("unidades", cuerpo), 201).await["unidad"].take();
    assert_eq!(
        reactivada,
        json!({
            "id": 5, "economico": "LB-209", "placas": "NUEVA-1",
            // Su operador está dado de baja: no vuelve con ella.
            "operador_id": null, "operador": null,
            "telefonos": "4770000000", "equipos": "GPS-77129", "version": reactivada["version"],
        })
    );
    assert_eq!(con_id(&unidades(&api).await, 5), reactivada);
    assert_eq!(
        resumen(&eventos(&pool).await[0]),
        json!([
            "unidad_reactivada", "unidad", 5, BAJIO,
            {
                "activo": false, "placas": "GTO2099", "operador_id": 4,
                "operador": "Operador Dado de Baja",
            },
            {"activo": true, "placas": "NUEVA-1", "operador_id": null, "operador": null}
        ])
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r37_cambia_lo_que_viene_y_conserva_lo_demas(pool: PgPool) {
    let api = preparar(&pool).await;
    let antes = con_id(&unidades(&api).await, 4);
    let cambiada = esperar(
        &api,
        Envio::cambio(
            "unidades/4",
            &version(&antes),
            json!({"economico": "LB-212", "placas": null, "telefonos": "4775550133"}),
        ),
        200,
    )
    .await["unidad"]
        .take();
    let mut esperada = antes.clone();
    esperada["economico"] = json!("LB-212");
    esperada["placas"] = Value::Null;
    esperada["telefonos"] = json!("4775550133");
    esperada["version"] = cambiada["version"].clone();
    assert_eq!(cambiada, esperada);
    assert_ne!(cambiada["version"], antes["version"]);
    assert_eq!(
        resumen(&eventos(&pool).await[0]),
        json!([
            "unidad_cambiada", "unidad", 4, BAJIO,
            {"economico": "LB-202", "placas": "GTO2026"},
            {"economico": "LB-212", "placas": null, "campos_cambiados": ["telefonos"]}
        ])
    );
    // El económico de otra unidad, activa o dada de baja.
    let leida = version(&cambiada);
    for economico in ["lb-201", " LB-209"] {
        let envio = Envio::cambio("unidades/4", &leida, json!({"economico": economico}));
        assert_eq!(rechazo(&api, envio, 409).await.0, "unidad_repetida");
    }
    // Sin cambios no hay evento ni versión nueva.
    let igual = Envio::cambio("unidades/4", &leida, json!({"economico": "LB-212"}));
    assert_eq!(esperar(&api, igual, 200).await["unidad"], cambiada);
    assert_eq!(eventos(&pool).await.len(), 1);
    // Una unidad dada de baja no se cambia.
    let baja = Envio::cambio("unidades/5", &leida, json!({"placas": "X"}));
    assert_eq!(rechazo(&api, baja, 404).await.0, NO_ES_SUYO);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r37_el_operador_de_una_unidad_con_viajes_no_se_empalma_ni_se_quita(pool: PgPool) {
    let api = preparar(&pool).await;
    let lista = unidades(&api).await;
    let unidad = con_id(&lista, 3);
    let cambio = |cuerpo| Envio::cambio("unidades/3", unidad["version"].as_str().unwrap(), cuerpo);
    // El viaje 5 de LB-201 comparte la noche de hoy con el 6, de LB-202.
    let (codigo, mensaje) = rechazo(&api, cambio(json!({"operador_id": 3})), 409).await;
    assert_eq!(codigo, "empalme");
    assert!(mensaje.contains("Alberto Nava Ruiz"), "{mensaje}");
    assert!(mensaje.contains("LB-0203"), "{mensaje}");
    assert_eq!(
        rechazo(&api, cambio(json!({"operador_id": null})), 409).await,
        (
            "operador_requerido".to_owned(),
            "La unidad tiene viajes activos: asígnale otro operador en vez de quitarlo.".to_owned()
        )
    );
    for operador in [1, 4, 999_999] {
        let envio = cambio(json!({"operador_id": operador}));
        assert_eq!(rechazo(&api, envio, 404).await.0, NO_ES_SUYO);
    }
    assert_eq!(unidades(&api).await, lista);
    assert!(eventos(&pool).await.is_empty());

    // Uno libre sí, y su nombre queda en la unidad.
    let libre = esperar(
        &api,
        Envio::alta(
            "operadores",
            json!({"cliente_id": BAJIO, "nombre": "Rosa Vera"}),
        ),
        201,
    )
    .await["operador"]["id"]
        .as_i64()
        .unwrap();
    let cambiada = esperar(&api, cambio(json!({"operador_id": libre})), 200).await["unidad"].take();
    assert_eq!(cambiada["operador_id"], libre);
    assert_eq!(cambiada["operador"], "Rosa Vera");
    assert_eq!(
        resumen(eventos(&pool).await.last().unwrap()),
        json!([
            "unidad_cambiada", "unidad", 3, BAJIO,
            {"operador_id": 2, "operador": "Carlos Ramírez Vega"},
            {"operador_id": libre, "operador": "Rosa Vera"}
        ])
    );

    // Sin viajes activos se puede quedar sin operador.
    sqlx::query("UPDATE viajes SET estado = 'completado' WHERE unidad_id = 3")
        .execute(&pool)
        .await
        .unwrap();
    let envio = Envio::cambio(
        "unidades/3",
        cambiada["version"].as_str().unwrap(),
        json!({"operador_id": null}),
    );
    let sin_operador = esperar(&api, envio, 200).await["unidad"].take();
    assert_eq!(sin_operador["operador_id"], Value::Null);
    assert_eq!(sin_operador["operador"], Value::Null);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r39_da_de_alta_y_cambia_un_contacto_sin_duplicarlo(pool: PgPool) {
    let api = preparar(&pool).await;
    let antes = contactos(&api).await.as_array().unwrap().len();
    let creado = esperar(
        &api,
        Envio::alta(
            "contactos",
            json!({
                "cliente_id": BAJIO, "nombre": "Julia Vera", "cargo": "Jefa de turno",
                "telefonos": ["477 555 0199", "+52 (477) 555-0133"],
                "correos": ["Julia.Vera@Example.com"], "acciones": "Llamar\nAvisar",
            }),
        ),
        201,
    )
    .await["contacto"]
        .take();
    let id = creado["id"].as_i64().unwrap();
    assert_eq!(
        creado,
        json!({
            "id": id, "cliente_id": BAJIO, "cliente": "Logística Bajío", "nombre": "Julia Vera",
            "cargo": "Jefa de turno", "area": null, "prioridad": "Normal",
            "telefonos": ["477 555 0199", "+52 (477) 555-0133"],
            "correos": ["julia.vera@example.com"], "acciones": "Llamar\nAvisar",
            "observaciones": null, "version": creado["version"],
        })
    );

    // Una lista sustituye a la guardada.
    let ruta = format!("contactos/{id}");
    let cambiado = esperar(
        &api,
        Envio::cambio(
            &ruta,
            &version(&creado),
            json!({"prioridad": "Alta", "telefonos": ["4775550144"], "correos": []}),
        ),
        200,
    )
    .await["contacto"]
        .take();
    assert_eq!(cambiado["telefonos"], json!(["4775550144"]));
    assert_eq!(cambiado["correos"], json!([]));
    assert_eq!(cambiado["prioridad"], "Alta");
    assert_eq!(cambiado["cargo"], "Jefa de turno");
    let lista = contactos(&api).await;
    assert_eq!(lista.as_array().unwrap().len(), antes + 1);
    assert_eq!(con_id(&lista, id), cambiado);

    let anotados = eventos(&pool).await;
    let resumenes: Vec<Value> = anotados.iter().map(resumen).collect();
    assert_eq!(
        json!(resumenes),
        json!([
            ["contacto_creado", "contacto", id, BAJIO, null,
             {"nombre": "Julia Vera", "cargo": "Jefa de turno", "acciones": "Llamar\nAvisar",
              "campos_cambiados": ["telefonos", "correos"]}],
            ["contacto_cambiado", "contacto", id, BAJIO, {"prioridad": null},
             {"prioridad": "Alta", "campos_cambiados": ["telefonos", "correos"]}]
        ])
    );
    // Ni teléfonos ni correos, en ningún campo del evento.
    let texto = json!(anotados).to_string();
    for dato in ["0199", "0133", "0144", "example.com"] {
        assert!(!texto.contains(dato), "{dato}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r39_un_contacto_necesita_nombre_y_un_telefono_o_un_correo(pool: PgPool) {
    let api = preparar(&pool).await;
    let alta = |datos: Value| {
        let mut cuerpo = json!({"cliente_id": BAJIO});
        for (campo, valor) in datos.as_object().unwrap() {
            cuerpo[campo] = valor.clone();
        }
        Envio::alta("contactos", cuerpo)
    };
    let once: Vec<String> = (0..11).map(|i| format!("47755501{i:02}")).collect();
    for (datos, campo) in [
        (json!({"telefonos": ["4775550133"]}), "nombre"),
        (json!({"nombre": "X"}), "telefonos"),
        (
            json!({"nombre": "X", "telefonos": [], "correos": []}),
            "telefonos",
        ),
        (
            json!({"nombre": "X", "telefonos": "4775550133"}),
            "telefonos",
        ),
        (json!({"nombre": "X", "telefonos": once}), "telefonos"),
        (
            json!({"nombre": "X", "telefonos": ["4775550133", "123"]}),
            "telefonos[2]",
        ),
        (json!({"nombre": "X", "telefonos": [null]}), "telefonos[1]"),
        (
            json!({"nombre": "X", "correos": ["sin arroba"]}),
            "correos[1]",
        ),
    ] {
        let (codigo, mensaje) = rechazo(&api, alta(datos), 400).await;
        assert_eq!(codigo, "datos_invalidos");
        assert!(
            mensaje.starts_with(&format!("Revisa «{campo}»: ")),
            "{mensaje}"
        );
        assert!(
            !mensaje.contains("4775550133") && !mensaje.contains("123"),
            "{mensaje}"
        );
    }
    // Al cambiarlo cuenta cómo queda, no solo lo que viene.
    let contacto = contactos(&api).await[0].take();
    let ruta = format!("contactos/{}", contacto["id"]);
    let cambio = |cuerpo| Envio::cambio(&ruta, contacto["version"].as_str().unwrap(), cuerpo);
    let (codigo, _) = rechazo(&api, cambio(json!({"telefonos": [], "correos": []})), 400).await;
    assert_eq!(codigo, "datos_invalidos");
    esperar(&api, cambio(json!({"telefonos": []})), 200).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r40_da_de_baja_un_contacto(pool: PgPool) {
    let api = preparar(&pool).await;
    let contacto = contactos(&api).await[0].take();
    let id = contacto["id"].as_i64().unwrap();
    let ruta = format!("contactos/{id}");
    esperar(&api, Envio::baja(&ruta, &version(&contacto)), 204).await;
    assert!(
        contactos(&api)
            .await
            .as_array()
            .unwrap()
            .iter()
            .all(|contacto| contacto["id"] != id)
    );
    assert_eq!(
        fila(&pool, "directorio_monitoreo", id).await["activo"],
        false
    );
    assert_eq!(
        resumen(&eventos(&pool).await[0]),
        json!(["contacto_baja", "contacto", id, BAJIO, {"activo": true}, {"activo": false}])
    );
    assert_eq!(
        rechazo(&api, Envio::baja(&ruta, &version(&contacto)), 404)
            .await
            .0,
        NO_ES_SUYO
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r30_ocultar_una_ruta_la_saca_de_las_frecuentes(pool: PgPool) {
    let api = preparar(&pool).await;
    let rutas = async || {
        api.ok("/api/v2/rutas-frecuentes?cliente=2", EDITOR_BAJIO)
            .await["rutas"]
            .take()
    };
    let ocultar = |ruta: &Value| {
        Envio::alta(
            "rutas-frecuentes/ocultar",
            json!({
                "cliente_id": BAJIO, "origen": ruta["origen"],
                "lugar_carga": ruta["lugar_carga"], "destino": ruta["destino"],
            }),
        )
    };
    let antes = rutas().await;
    let lista = antes.as_array().unwrap();
    let del_catalogo = lista.iter().find(|ruta| ruta["id"].is_i64()).unwrap();
    let de_los_tramos = lista.iter().find(|ruta| ruta["id"].is_null()).unwrap();
    for ruta in [del_catalogo, de_los_tramos] {
        esperar(&api, ocultar(ruta), 204).await;
        assert!(
            !rutas()
                .await
                .as_array()
                .unwrap()
                .iter()
                .any(|otra| otra["etiqueta"] == ruta["etiqueta"]),
            "{}",
            ruta["etiqueta"]
        );
        // Otra vez, con otra clave: 204 y sin más eventos.
        let anotados = eventos(&pool).await.len();
        esperar(&api, ocultar(ruta), 204).await;
        assert_eq!(eventos(&pool).await.len(), anotados);
    }
    let anotados = eventos(&pool).await;
    assert_eq!(anotados.len(), 2);
    for evento in &anotados {
        assert_eq!(evento["accion"], "ruta_oculta");
        assert_eq!(evento["entidad"], "ruta");
        assert_eq!(evento["cliente_id"], BAJIO);
    }
    let (codigo, _) = rechazo(
        &api,
        Envio::alta(
            "rutas-frecuentes/ocultar",
            json!({"cliente_id": BAJIO, "origen": " ", "destino": null}),
        ),
        400,
    )
    .await;
    assert_eq!(codigo, "datos_invalidos");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_r5_r6_el_cuerpo_se_rechaza_sin_repetir_lo_recibido(pool: PgPool) {
    let api = preparar(&pool).await;
    // Un campo de monitoreo es 403, también junto a un campo inválido.
    let (codigo, _) = rechazo(
        &api,
        Envio::cambio(
            "unidades/4",
            "v",
            json!({"gps_estado": "si", "economico": 5}),
        ),
        403,
    )
    .await;
    assert_eq!(codigo, "sin_permiso");
    let largo = "dato-privado".repeat(30);
    for (ruta, cuerpo, campo) in [
        (
            "operadores",
            json!({"cliente_id": BAJIO, "nombre": "X", "activo": false}),
            "activo",
        ),
        (
            "operadores",
            json!({"cliente_id": "2", "nombre": "X"}),
            "cliente_id",
        ),
        ("operadores", json!({"nombre": "X"}), "cliente_id"),
        (
            "operadores",
            json!({"cliente_id": BAJIO, "nombre": largo}),
            "nombre",
        ),
        (
            "operadores",
            json!({"cliente_id": BAJIO, "nombre": "X", "telefonos": largo}),
            "telefonos",
        ),
        ("unidades", json!({"cliente_id": BAJIO}), "economico"),
        (
            "unidades",
            json!({"cliente_id": BAJIO, "economico": "X", "operador_id": -1}),
            "operador_id",
        ),
        (
            "unidades",
            json!({"cliente_id": BAJIO, "economico": "X", "placas": "a\u{7}b"}),
            "placas",
        ),
        (
            "rutas-frecuentes/ocultar",
            json!({"cliente_id": BAJIO, "ruta": "X"}),
            "ruta",
        ),
    ] {
        let (codigo, mensaje) = rechazo(&api, Envio::alta(ruta, cuerpo), 400).await;
        assert_eq!(codigo, "datos_invalidos", "{ruta}");
        assert!(
            mensaje.starts_with(&format!("Revisa «{campo}»: ")),
            "{ruta}: {mensaje}"
        );
        assert!(!mensaje.contains("dato-privado"));
    }
    assert!(eventos(&pool).await.is_empty());
}

/// Una conexión fuera del cupo de `pool`, que comparten todas las pruebas del
/// archivo: quien frena y quien observa no se lo quitan a las peticiones.
async fn conexion_aparte(pool: &PgPool) -> PgConnection {
    PgConnection::connect_with(&pool.connect_options())
        .await
        .unwrap()
}

/// Espera a que `cuantas` sesiones de esta base estén detenidas por un bloqueo
/// y da el tipo de cada uno, en orden.
async fn esperando(pool: &PgPool, cuantas: usize) -> Vec<String> {
    let mut conexion = conexion_aparte(pool).await;
    let detenidas = async {
        loop {
            let tipos: Vec<String> = sqlx::query_scalar(
                "SELECT l.locktype FROM pg_locks l JOIN pg_stat_activity a ON a.pid = l.pid \
                 WHERE NOT l.granted AND a.datname = current_database() ORDER BY 1",
            )
            .fetch_all(&mut conexion)
            .await
            .unwrap();
            if tipos.len() == cuantas {
                return tipos;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(30), detenidas)
        .await
        .unwrap_or_else(|_| panic!("no llegaron a esperar {cuantas} sesiones"))
}

/// Dos escrituras a la vez que dejarían el mismo nombre escrito distinto. La
/// primera ya comprobó y escribió, y se queda detenida en su evento con el
/// bloqueo del nombre tomado: la segunda tiene que esperarla antes de
/// comprobar. Da las dos respuestas, en orden.
async fn intercalar<T>(
    pool: &PgPool,
    primera: impl Future<Output = T>,
    segunda: impl Future<Output = T>,
) -> [T; 2] {
    let mut freno = conexion_aparte(pool).await;
    let mut freno = freno.begin().await.unwrap();
    sqlx::query("LOCK TABLE bitacora_eventos IN SHARE MODE")
        .execute(&mut *freno)
        .await
        .unwrap();
    let despues = async {
        assert_eq!(esperando(pool, 1).await, ["relation"]);
        segunda.await
    };
    let control = async {
        let tipos = esperando(pool, 2).await;
        freno.commit().await.unwrap();
        tipos
    };
    let (primera, segunda, tipos) = tokio::join!(primera, despues, control);
    // Sin el bloqueo esperaría un índice o un evento, ya con su comprobación hecha.
    assert_eq!(
        tipos,
        ["advisory", "relation"],
        "la segunda escritura no esperó el bloqueo del nombre"
    );
    [primera, segunda]
}

/// Cuántos operadores activos de Bajío se llaman así, como compara R32.
async fn con_el_nombre(pool: &PgPool, nombre: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM operadores WHERE activo AND cliente_id = $1 \
           AND btrim(nombre) COLLATE ci_ai = btrim($2::text)",
    )
    .bind(BAJIO)
    .bind(nombre)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_r32_dos_altas_a_la_vez_no_repiten_el_nombre(pool: PgPool) {
    let api = preparar(&pool).await;
    let alta =
        |nombre: &str| Envio::alta("operadores", json!({"cliente_id": BAJIO, "nombre": nombre}));
    let [primera, segunda] = intercalar(
        &pool,
        mandar(&api, alta("Repetido")),
        mandar(&api, alta("  REPETÍDO ")),
    )
    .await;
    assert_eq!(primera.estado, 201, "{}", primera.texto);
    assert_eq!(segunda.estado, 409, "{}", segunda.texto);
    assert_eq!(segunda.error().0, "operador_repetido");
    assert_eq!(con_el_nombre(&pool, "repetido").await, 1);
    assert_eq!(eventos(&pool).await.len(), 1);
}

/// La ruta recorta los espacios y el índice único iguala mayúsculas y acentos;
/// con los espacios puestos, al caso de uso solo lo protege el bloqueo.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_r32_el_bloqueo_compara_el_nombre_sin_espacios(pool: PgPool) {
    preparar(&pool).await;
    let editor = Usuario {
        id: EDITOR_BAJIO,
        rol: Rol::ClienteEditor,
        clientes: vec![BAJIO],
    };
    let alta = |nombre: &str| {
        catalogos::operadores::crear(
            &pool,
            &editor,
            catalogos::Envio {
                clave: clave_nueva(),
                version: String::new(),
                cuerpo: json!({"nombre": nombre}),
                cliente: std::sync::Arc::default(),
            },
            catalogos::operadores::AltaDeOperador {
                cliente_id: BAJIO,
                nombre: nombre.to_owned(),
                telefonos: None,
            },
        )
    };
    let [primera, segunda] = intercalar(&pool, alta("Repetido"), alta("  REPETIDO ")).await;
    assert!(primera.is_ok());
    assert!(matches!(segunda, Err(AppError::OperadorRepetido)));
    assert_eq!(con_el_nombre(&pool, "repetido").await, 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_r33_cambiar_dos_nombres_a_la_vez_no_los_repite(pool: PgPool) {
    let api = preparar(&pool).await;
    let antes = operadores(&api).await;
    let (carlos, alberto) = (version(&con_id(&antes, 2)), version(&con_id(&antes, 3)));

    // Dos operadores de unidades distintas toman el mismo nombre.
    let cambio = |ruta, version, nombre: &str| {
        mandar(
            &api,
            Envio::cambio(ruta, version, json!({"nombre": nombre})),
        )
    };
    let [primero, segundo] = intercalar(
        &pool,
        cambio("operadores/2", &carlos, "Repetido"),
        cambio("operadores/3", &alberto, " REPETIDO "),
    )
    .await;
    assert_eq!(primero.estado, 200, "{}", primero.texto);
    assert_eq!(segundo.estado, 409, "{}", segundo.texto);
    assert_eq!(segundo.error().0, "operador_repetido");
    assert_eq!(con_el_nombre(&pool, "repetido").await, 1);

    // Un alta contra el cambio de otro.
    let [cambiado, alta] = intercalar(
        &pool,
        cambio("operadores/3", &alberto, "Ana Peña"),
        mandar(
            &api,
            Envio::alta(
                "operadores",
                json!({"cliente_id": BAJIO, "nombre": "ANA PENA"}),
            ),
        ),
    )
    .await;
    assert_eq!(cambiado.estado, 200, "{}", cambiado.texto);
    assert_eq!(alta.estado, 409, "{}", alta.texto);
    assert_eq!(con_el_nombre(&pool, "ana peña").await, 1);
}

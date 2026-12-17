//! Lecturas del portal del cliente: empalmes, rutas frecuentes, operadores,
//! unidades, contactos y números de emergencia (specs/migracion-portal-cliente,
//! R28, R29, R31, R36, R38 y R41).
#![allow(clippy::unwrap_used)]

mod comun;

use axum::http::{StatusCode, header};
use comun::lectura::{
    ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_DOS_CLIENTES, LECTOR_NORTE, MONITORISTA,
    escenario,
};
use comun::portal::{Envio, con_id, esperar, preparar, version};
use serde_json::{Value, json};
use sqlx::PgPool;

async fn api(pool: &PgPool) -> Api {
    escenario(pool).await;
    Api::nueva(pool.clone()).await
}

fn campo(lista: &Value, nombre: &str) -> Vec<Value> {
    lista
        .as_array()
        .unwrap()
        .iter()
        .map(|elemento| elemento[nombre].clone())
        .collect()
}

fn empalmes(resto: &str) -> String {
    format!("/api/v2/empalmes?{resto}").replace('+', "%2B")
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r28_los_viajes_que_ocupan_la_unidad_o_su_operador(pool: PgPool) {
    let api = api(&pool).await;
    // LB-201 sale hoy a las 08:00 y descarga a las 23:30 (viaje 5).
    let hoy = "inicio=2026-12-11T07:00:00-06:00&fin=2026-12-11T09:00:00-06:00";
    let lista = api
        .ok(&empalmes(&format!("unidad=3&{hoy}")), EDITOR_BAJIO)
        .await["empalmes"]
        .take();
    assert_eq!(
        lista,
        json!([{
            "viaje_id": 5, "folio": "LB-0202", "estado": "en_curso", "unidad_id": 3,
            "economico": "LB-201", "operador_id": 2, "operador": "Carlos Ramírez Vega",
            "ocupacion_inicio": "2026-12-11T08:00:00-06:00",
            "ocupacion_fin": "2026-12-11T23:30:00-06:00", "motivo": "unidad", "estimada": false,
        }])
    );
    // Los extremos que se tocan no se empalman, y el viaje excluido no cuenta.
    for resto in [
        "unidad=3&inicio=2026-12-11T07:00:00-06:00&fin=2026-12-11T08:00:00-06:00",
        "unidad=3&inicio=2026-12-12T05:30:00Z&fin=2026-12-12T06:00:00Z",
        &format!("unidad=3&{hoy}&excluir_viaje=5"),
    ] {
        assert_eq!(
            api.ok(&empalmes(resto), EDITOR_BAJIO).await,
            json!({"empalmes": []}),
            "{resto}"
        );
    }
    // Con el operador de la otra unidad salen los dos, por inicio.
    let noche = "inicio=2026-12-11T21:00:00-06:00&fin=2026-12-12T01:00:00-06:00";
    let lista = api
        .ok(
            &empalmes(&format!("unidad=3&operador=3&{noche}")),
            LECTOR_BAJIO,
        )
        .await["empalmes"]
        .take();
    assert_eq!(campo(&lista, "viaje_id"), [json!(5), json!(6)]);
    assert_eq!(
        campo(&lista, "motivo"),
        [json!("unidad"), json!("operador")]
    );
    // El regreso a origen del viaje 6 también ocupa.
    assert_eq!(lista[1]["ocupacion_fin"], "2026-12-12T06:00:00-06:00");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r28_r3_una_unidad_o_un_operador_que_no_puede_ver_es_404(pool: PgPool) {
    let api = api(&pool).await;
    let dia = "inicio=2026-12-11T00:00:00-06:00&fin=2026-12-12T00:00:00-06:00";
    let mut respuestas = vec![];
    for recurso in ["unidad=1", "unidad=999999"] {
        let respuesta = api
            .get(&empalmes(&format!("{recurso}&{dia}")), EDITOR_BAJIO)
            .await;
        assert_eq!(respuesta.estado, StatusCode::NOT_FOUND);
        respuestas.push(respuesta.texto);
    }
    for operador in [1, 999_999] {
        let respuesta = api
            .get(
                &empalmes(&format!("unidad=3&operador={operador}&{dia}")),
                EDITOR_BAJIO,
            )
            .await;
        assert_eq!(respuesta.estado, StatusCode::NOT_FOUND);
        respuestas.push(respuesta.texto);
    }
    assert_eq!(respuestas[0], respuestas[1]);
    assert_eq!(respuestas[2], respuestas[3]);
    assert!(
        api.get(&empalmes(&format!("unidad=1&{dia}")), ADMIN)
            .await
            .estado
            == 200
    );

    for (consulta, parametro) in [
        (dia.to_owned(), "unidad"),
        (
            "unidad=3&inicio=2026-12-11T00:00:00-06:00".to_owned(),
            "fin",
        ),
        (
            "unidad=3&inicio=2026-12-11T00:00:00&fin=2026-12-12T00:00:00Z".to_owned(),
            "inicio",
        ),
        (
            "unidad=3&inicio=2026-12-12T00:00:00Z&fin=2026-12-12T00:00:00Z".to_owned(),
            "inicio",
        ),
        (format!("unidad=3&{dia}&cliente=1"), "cliente"),
    ] {
        let respuesta = api.get(&empalmes(&consulta), EDITOR_BAJIO).await;
        assert_eq!(respuesta.estado, StatusCode::BAD_REQUEST, "{consulta}");
        let (codigo, mensaje) = respuesta.error();
        assert_eq!(codigo, "datos_invalidos");
        assert!(
            mensaje.starts_with(&format!("Revisa «{parametro}»: ")),
            "{mensaje}"
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r29_las_rutas_del_catalogo_y_de_los_tramos_una_por_firma(pool: PgPool) {
    let api = api(&pool).await;
    let rutas = async |consulta: &str| {
        api.ok(
            &format!("/api/v2/rutas-frecuentes?{consulta}"),
            EDITOR_BAJIO,
        )
        .await
    };
    let todas = rutas("cliente=2").await;
    // La favorita, la del catálogo y las de los tramos; la oculta no sale,
    // ni las que solo están en un tramo cancelado o en la papelera.
    assert_eq!(
        campo(&todas["rutas"], "ruta"),
        [json!("LEO-QRO"), json!("QRO-LEO"), json!("LEO-AGS")]
    );
    assert_eq!(todas["total"], 3);
    assert_eq!(
        todas["rutas"][0],
        json!({
            "id": 2, "ruta": "LEO-QRO", "origen": "Patio León", "lugar_carga": "Planta Silao",
            "destino": "Patio Querétaro", "instrucciones": null,
            "etiqueta": "LEO-QRO · Patio León -> Patio Querétaro", "veces_usada": 5,
            "ultima_vez_usada": "2026-12-10T09:00:00-06:00", "es_favorito": true,
            "es_ruta_frecuente": true,
        })
    );
    let de_tramos = &todas["rutas"][2];
    assert_eq!(de_tramos["id"], Value::Null);
    assert_eq!(de_tramos["es_favorito"], false);
    assert_eq!(de_tramos["es_ruta_frecuente"], false);

    // Primero la que coincide en el origen y luego la que coincide en el
    // destino, sin distinguir acentos, aunque la segunda sea favorita.
    let busqueda = rutas("cliente=2&q=queretaro").await;
    assert_eq!(
        campo(&busqueda["rutas"], "ruta"),
        [json!("QRO-LEO"), json!("LEO-QRO")]
    );
    assert_eq!(
        rutas("cliente=2&q=ags").await["rutas"][0]["ruta"],
        "LEO-AGS"
    );
    assert_eq!(rutas("cliente=2&q=%25").await["total"], 0);
    assert_eq!(rutas("cliente=2&limite=1").await["total"], 1);
    for consulta in [
        "",
        "cliente=2&limite=11",
        "cliente=2&limite=0",
        "cliente=2&q=",
    ] {
        let respuesta = api
            .get(
                &format!("/api/v2/rutas-frecuentes?{consulta}"),
                EDITOR_BAJIO,
            )
            .await;
        assert_eq!(respuesta.estado, StatusCode::BAD_REQUEST, "{consulta}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r31_r36_r38_los_catalogos_del_cliente_por_nombre(pool: PgPool) {
    let api = api(&pool).await;
    let operadores = api.ok("/api/v2/operadores?cliente=2", LECTOR_BAJIO).await;
    assert_eq!(campo(&operadores["operadores"], "id"), [json!(3), json!(2)]);
    assert_eq!(operadores["total"], 2);
    let alberto = &operadores["operadores"][0];
    assert_eq!(
        alberto,
        &json!({
            "id": 3, "nombre": "Alberto Nava Ruiz", "telefonos": null,
            "version": version(alberto), "created_at": "2026-12-11T12:00:00-06:00",
            "updated_at": alberto["updated_at"],
        })
    );

    let unidades = api.ok("/api/v2/unidades?cliente=2", LECTOR_BAJIO).await["unidades"].take();
    assert_eq!(
        campo(&unidades, "economico"),
        [json!("LB-201"), json!("LB-202")]
    );
    assert_eq!(campo(&unidades, "operador_id"), [json!(2), json!(3)]);
    assert_ne!(version(&unidades[0]), version(&unidades[1]));

    // El directorio de un cliente y el de todos los que puede ver.
    let contactos = api.ok("/api/v2/contactos?cliente=2", LECTOR_BAJIO).await["contactos"].take();
    assert_eq!(
        campo(&contactos, "nombre"),
        [json!("Mariana Torres"), json!("Roberto García")]
    );
    let mariana = &contactos[0];
    assert_eq!(
        mariana,
        &json!({
            "id": mariana["id"], "cliente_id": 2, "cliente": "Logística Bajío",
            "nombre": "Mariana Torres", "cargo": "Coordinadora de embarques",
            "area": "Logística", "prioridad": "Alta",
            "telefonos": ["4775000010", "4775000011", "4775000012", "4775000013"],
            "correos": ["embarques@example.com"], "acciones": "Avisar cambios de cita",
            "observaciones": null, "version": version(mariana),
        })
    );
    let todos = |usuario| api.ok("/api/v2/contactos", usuario);
    assert_eq!(todos(LECTOR_BAJIO).await["contactos"], contactos);
    for usuario in [LECTOR_DOS_CLIENTES, ADMIN, MONITORISTA] {
        assert_eq!(
            campo(&todos(usuario).await["contactos"], "nombre"),
            [
                json!("Ana López"),
                json!("Mariana Torres"),
                json!("Roberto García")
            ]
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_r29_r31_r38_con_un_cliente_ajeno_la_lista_va_vacia(pool: PgPool) {
    let api = api(&pool).await;
    for (ruta, campo) in [
        ("rutas-frecuentes", "rutas"),
        ("operadores", "operadores"),
        ("unidades", "unidades"),
        ("contactos", "contactos"),
    ] {
        let ajeno = api
            .get(&format!("/api/v2/{ruta}?cliente=1"), EDITOR_BAJIO)
            .await;
        let inexistente = api
            .get(&format!("/api/v2/{ruta}?cliente=999999"), EDITOR_BAJIO)
            .await;
        assert_eq!(ajeno.estado, StatusCode::OK, "{ruta}");
        assert_eq!(ajeno.json()[campo], json!([]), "{ruta}");
        assert_eq!(ajeno.texto, inexistente.texto, "{ruta}");
        assert_eq!(ajeno.cabecera(header::CACHE_CONTROL), "no-store");
        // Quien sí es de ese cliente recibe sus filas.
        let propio = api
            .ok(&format!("/api/v2/{ruta}?cliente=1"), LECTOR_NORTE)
            .await;
        assert_ne!(propio[campo], json!([]), "{ruta}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r36_un_operador_dado_de_baja_no_sale_como_asignado(pool: PgPool) {
    let api = preparar(&pool).await;
    let antes = api.ok("/api/v2/unidades?cliente=2", EDITOR_BAJIO).await["unidades"].take();
    // Solo un dato heredado puede quedar así: el portal no lo permite (R34).
    sqlx::query("UPDATE operadores SET activo = false WHERE id = 3")
        .execute(&pool)
        .await
        .unwrap();
    let despues = api.ok("/api/v2/unidades?cliente=2", EDITOR_BAJIO).await["unidades"].take();
    let (antes, despues) = (con_id(&antes, 4), con_id(&despues, 4));
    assert_eq!(despues["operador_id"], Value::Null);
    assert_eq!(despues["operador"], antes["operador"]);
    assert_ne!(despues["version"], antes["version"]);
    // Cambiar otro dato no le quita el operador guardado.
    esperar(
        &api,
        Envio::cambio("unidades/4", &version(&despues), json!({"placas": "X"})),
        200,
    )
    .await;
    let guardado: Option<i64> = sqlx::query_scalar("SELECT operador_id FROM unidades WHERE id = 4")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(guardado, Some(3));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r41_los_numeros_de_emergencia_son_solo_para_monitoreo(pool: PgPool) {
    let api = api(&pool).await;
    let esperado = json!({"numeros": [
        {"estado": "GUANAJUATO", "municipio": "CELAYA", "telefono": "911"},
        {"estado": "JALISCO", "municipio": "GUADALAJARA", "telefono": "3336681800"},
        {"estado": "NUEVO LEÓN", "municipio": "MONTERREY", "telefono": "911"},
        {"estado": "QUERÉTARO", "municipio": "QUERÉTARO", "telefono": "911"},
    ]});
    for usuario in [ADMIN, MONITORISTA] {
        assert_eq!(
            api.ok("/api/v2/numeros-emergencia", usuario).await,
            esperado
        );
    }
    for usuario in [EDITOR_BAJIO, LECTOR_BAJIO] {
        let respuesta = api.get("/api/v2/numeros-emergencia", usuario).await;
        assert_eq!(respuesta.estado, StatusCode::FORBIDDEN);
        assert_eq!(respuesta.error().0, "sin_permiso");
    }
}

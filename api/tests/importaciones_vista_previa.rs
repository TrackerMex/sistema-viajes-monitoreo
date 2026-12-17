//! La vista previa de un libro (migracion-importar-informes, R10–R14): qué
//! dice de cada fila, qué queda guardado y que no toque nada más.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::http::StatusCode;
use comun::importar::{C, Libro, Peticion, cuerpo_multipart, hoja_numerada, partes, serial};
use comun::lectura::{Api, Respuesta};
use comun::programar::{ejecutar, filas, foto, heredado, jornada, montar};
use serde_json::{Map, Value, json};
use sqlx::PgPool;
use tracker_api::domain::importaciones::Destino;

const RUTA: &str = "/api/v2/importaciones/vistas-previas";

/// Una fila de los 20 datos, en el orden de [`Destino::todos`]: la de un viaje
/// que se puede importar, con estos cambios.
fn fila(cambios: &[(&str, &str)]) -> Vec<C> {
    let cambios: Vec<(&str, C)> = cambios.iter().map(|(c, v)| (*c, C::from(*v))).collect();
    fila_con(&cambios)
}

fn fila_con(cambios: &[(&str, C)]) -> Vec<C> {
    let base = [
        ("folio", "IMP-1"),
        ("unidad", "B-201"),
        ("operador", "Juan Pérez"),
        ("fecha_inicio", "2026-12-17"),
        ("origen", "Patio León"),
        ("destino", "Querétaro"),
        ("salida_patio", "06:00"),
        ("cita_carga", "07:00"),
        ("salida_carga", "08:00"),
        ("descarga_programada", "12:00"),
    ];
    for (clave, _) in cambios {
        assert!(Destino::desde_clave(clave).is_some(), "{clave}");
    }
    Destino::todos()
        .map(|destino| {
            let clave = destino.clave();
            let cambio = cambios.iter().rev().find(|(c, _)| *c == clave);
            let propio = base.iter().find(|(c, _)| *c == clave);
            match (cambio, propio) {
                (Some((_, celda)), _) => celda.clone(),
                (None, Some((_, texto))) => C::from(*texto),
                (None, None) => C::Nada,
            }
        })
        .collect()
}

/// Otro viaje que no choca con los demás: su folio, B-202 y Ana Ruiz.
fn de_ana(folio: &str) -> [(&str, &str); 3] {
    [
        ("folio", folio),
        ("unidad", "B-202"),
        ("operador", "Ana Ruiz"),
    ]
}

fn encabezados() -> Vec<C> {
    Destino::todos().map(|d| C::from(d.nombre())).collect()
}

/// La hoja «Viajes» con los encabezados y estas filas desde la 2; una vacía no
/// se escribe, pero conserva su número.
fn libro(filas: &[Vec<C>]) -> Vec<u8> {
    let encabezados = encabezados();
    let mut numeradas = vec![(1, &encabezados)];
    numeradas.extend((2..).zip(filas).filter(|(_, fila)| !fila.is_empty()));
    Libro::nuevo(&[("Viajes", hoja_numerada(&numeradas, ""))]).bytes()
}

fn opciones(cambios: Value) -> Value {
    let mapeo: Map<String, Value> = Destino::todos()
        .map(|d| (d.clave().to_owned(), d.nombre().into()))
        .collect();
    comun::programar::con(
        json!({ "cliente_id": 2, "hoja": "Viajes", "mapeo": mapeo }),
        cambios,
    )
}

fn clave(numero: u32) -> String {
    format!("6f0dc550-2379-48db-8b8c-{numero:012}")
}

async fn pedir(api: &Api, clave: &str, libro: &[u8], opciones: &Value) -> Respuesta {
    api.multipart(Peticion {
        ruta: RUTA,
        token: Some(api.token_de(1, true)),
        clave: Some(clave),
        version: None,
        cuerpo: cuerpo_multipart(&partes(libro, opciones.to_string().as_bytes())),
    })
    .await
}

/// Todo lo que una vista previa no cambia.
async fn intacto(pool: &PgPool) -> Vec<Value> {
    let mut foto = foto(pool).await;
    foto.retain(|fila| fila["tabla"] != "recibos_escritura");
    foto
}

async fn cuantos_lotes(pool: &PgPool) -> i64 {
    let mut cuenta = 0;
    for tabla in [
        "import_lotes",
        "importacion_lotes",
        "importacion_diagnosticos",
    ] {
        let consulta = format!("SELECT count(*) FROM {tabla}");
        cuenta += sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(consulta))
            .fetch_one(pool)
            .await
            .unwrap();
    }
    cuenta
}

/// Pide la vista previa y comprueba lo que vale para todas: es un 200, lo
/// guardado es lo que se respondió, en el mismo orden, y nada más cambió.
async fn ver(api: &Api, pool: &PgPool, filas_del_libro: &[Vec<C>], cambios: Value) -> Value {
    let antes = intacto(pool).await;
    let numero = cuantos_lotes(pool).await as u32;
    let opciones = opciones(cambios);
    let respuesta = pedir(
        api,
        &clave(900 + numero),
        &libro(filas_del_libro),
        &opciones,
    )
    .await;
    assert_eq!(respuesta.estado, StatusCode::OK, "{}", respuesta.texto);
    let vista = respuesta.json();
    assert_eq!(
        intacto(pool).await,
        antes,
        "la vista previa solo guarda su lote"
    );
    comprobar_lo_guardado(pool, &vista).await;
    vista
}

async fn comprobar_lo_guardado(pool: &PgPool, vista: &Value) {
    let lote = vista["lote_id"].as_i64().unwrap();
    let totales = &vista["totales"];
    let guardado = filas(
        pool,
        &format!(
            "SELECT p.cliente_id, p.usuario_id, p.estado, p.hoja_nombre, p.total_filas, \
                    p.filas_validas - p.filas_duplicadas AS nuevas, p.filas_duplicadas, \
                    p.filas_error, l.avisos, l.version, l.actor_id, l.vista_id \
             FROM import_lotes p JOIN importacion_lotes l ON l.lote_id = p.id WHERE p.id = {lote}"
        ),
    )
    .await;
    assert_eq!(
        guardado,
        [json!({
            "cliente_id": 2, "usuario_id": 1, "estado": "preview", "hoja_nombre": vista["hoja"],
            "total_filas": totales["seleccionadas"], "nuevas": totales["nuevas"],
            "filas_duplicadas": totales["omitidas"], "filas_error": totales["con_errores"],
            "avisos": totales["avisos"], "version": vista["version"], "actor_id": 1,
            "vista_id": null,
        })]
    );
    let diagnosticos = filas(
        pool,
        &format!(
            "SELECT hoja, fila, columna, campo, gravedad, codigo, mensaje, correccion \
             FROM importacion_diagnosticos WHERE lote_id = {lote} ORDER BY orden"
        ),
    )
    .await;
    assert_eq!(Value::from(diagnosticos), vista["diagnosticos"]);
    let de_las_filas: Vec<Value> = vista["filas"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|fila| fila["diagnosticos"].as_array().unwrap().clone())
        .collect();
    assert_eq!(Value::from(de_las_filas), vista["diagnosticos"]);
}

/// Lo que se dijo de cada fila, como `fila campo gravedad codigo`. De paso, la
/// columna es la del campo.
fn dichos(vista: &Value) -> Vec<String> {
    vista["diagnosticos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            let campo = d["campo"].as_str().unwrap();
            let destino = Destino::desde_clave(campo).unwrap();
            let columna = (1_i64..).zip(Destino::todos()).find(|(_, d)| *d == destino);
            assert_eq!(d["columna"], json!(columna.unwrap().0), "{d}");
            assert_eq!(d["hoja"], "Viajes");
            format!(
                "{} {campo} {} {}",
                d["fila"],
                d["gravedad"].as_str().unwrap(),
                d["codigo"].as_str().unwrap()
            )
        })
        .collect()
}

/// El número y el estado de cada fila, en el orden de la respuesta.
fn estados(vista: &Value) -> Vec<(i64, String)> {
    vista["filas"]
        .as_array()
        .unwrap()
        .iter()
        .map(|fila| {
            (
                fila["numero"].as_i64().unwrap(),
                fila["estado"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// `seleccionadas/nuevas/omitidas/con errores/avisos/fuera de fecha/viajes`.
fn totales(vista: &Value) -> [i64; 7] {
    [
        "seleccionadas",
        "nuevas",
        "omitidas",
        "con_errores",
        "avisos",
        "fuera_de_fecha",
        "viajes",
    ]
    .map(|total| vista["totales"][total].as_i64().unwrap())
}

async fn rechazo(api: &Api, libro: &[u8], cambios: Value) -> (u16, String) {
    let respuesta = pedir(api, &clave(1), libro, &opciones(cambios)).await;
    let (codigo, mensaje) = respuesta.error();
    (respuesta.estado.as_u16(), format!("{codigo}: {mensaje}"))
}

// ── R10: columnas y filtro ──────────────────────────────────────────────

#[sqlx::test(migrations = "../db/migrations")]
async fn r10_correspondencias_que_no_sirven_no_crean_lote(pool: PgPool) {
    let api = montar(&pool).await;
    let mapeo = |cambios: &[(&str, Option<&str>)]| {
        let mut mapeo = opciones(json!({}))["mapeo"].clone();
        for (clave, encabezado) in cambios {
            match encabezado {
                Some(encabezado) => mapeo[*clave] = json!(encabezado),
                None => drop(mapeo.as_object_mut().unwrap().remove(*clave)),
            }
        }
        json!({ "mapeo": mapeo })
    };
    let bueno = libro(&[fila(&[])]);
    let falla = |campo: &str, regla: &str| {
        (
            400,
            format!("datos_invalidos: Revisa «mapeo.{campo}»: {regla}."),
        )
    };

    for obligatorio in Destino::todos().filter(|d| d.obligatorio()) {
        let clave = obligatorio.clave();
        assert_eq!(
            rechazo(&api, &bueno, mapeo(&[(clave, None)])).await,
            falla(clave, "falta asignarle una columna")
        );
    }
    assert_eq!(
        rechazo(&api, &bueno, mapeo(&[("folio", Some("Pedido"))])).await,
        falla("folio", "esa columna no está en la hoja; elige otra")
    );
    assert_eq!(
        rechazo(&api, &bueno, mapeo(&[("ruta", Some("Origen"))])).await,
        falla("origen", "esa columna ya está asignada a otro dato")
    );
    for reservado in [
        "salida_patio_real",
        "descarga_real",
        "vacio_real",
        "gps_inicio",
        "operador_monitoreo",
        "incidencia",
        "estado",
        "usuario_id",
        "cliente_id",
    ] {
        assert_eq!(
            rechazo(
                &api,
                &bueno,
                mapeo(&[("instrucciones", None), (reservado, Some("Instrucciones"))])
            )
            .await,
            falla(reservado, "lo registra monitoreo y no se puede importar")
        );
    }
    assert_eq!(
        rechazo(&api, &bueno, mapeo(&[("color", Some("Ruta"))])).await,
        falla("color", "no es un dato que se pueda importar")
    );

    // Dos columnas con el mismo encabezado: se pide cuál, y la elegida manda.
    let (mut cabeza, mut viaje) = (encabezados(), fila(&[]));
    cabeza.push(C::from("Operador"));
    viaje.push(C::from("Ana Ruiz"));
    let repetido =
        Libro::nuevo(&[("Viajes", hoja_numerada(&[(1, &cabeza), (2, &viaje)], ""))]).bytes();
    assert_eq!(
        rechazo(&api, &repetido, json!({})).await,
        falla(
            "operador",
            "ese encabezado se repite en la hoja; indica cuál columna es"
        )
    );
    assert_eq!(
        rechazo(&api, &repetido, json!({ "columnas": { "operador": 3 } })).await,
        falla(
            "operador",
            "esa columna ya tiene otro encabezado; vuelve a elegirla"
        )
    );
    assert_eq!(cuantos_lotes(&pool).await, 0);
    for (columna, operador, estado) in [(5, "Juan Pérez", "nueva"), (21, "Ana Ruiz", "con_errores")]
    {
        let elegida = opciones(json!({ "columnas": { "operador": columna } }));
        let respuesta = pedir(&api, &clave(columna), &repetido, &elegida).await;
        assert_eq!(respuesta.estado, StatusCode::OK, "{}", respuesta.texto);
        let leida = &respuesta.json()["filas"][0];
        assert_eq!(leida["valores"]["operador"], operador);
        assert_eq!(leida["estado"], estado, "{leida}");
    }
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r10_correspondencias_y_filtro_de_fecha(pool: PgPool) {
    let api = montar(&pool).await;
    let hoja = [
        fila(&[]),
        Vec::new(),
        fila_con(&[
            ("folio", "IMP-2".into()),
            ("fecha_inicio", C::F(serial("2026-12-18T00:00:00"))),
        ]),
        fila(&[("folio", "IMP-3"), ("fecha_inicio", "")]),
        fila(&[("folio", "IMP-4"), ("fecha_inicio", "mañana")]),
        // Con hora, sigue siendo ese día.
        fila_con(&[
            ("folio", "IMP-5".into()),
            ("unidad", "B-202".into()),
            ("operador", "Ana Ruiz".into()),
            ("fecha_inicio", C::F(serial("2026-12-17T05:30:00"))),
        ]),
    ];
    let errores = [
        "5 fecha_inicio error obligatorio",
        "6 fecha_inicio error fecha_invalida",
    ];

    // Sin filtro, toda la hoja; la fila vacía no cuenta, pero sí su número.
    let toda = ver(&api, &pool, &hoja, json!({})).await;
    assert_eq!(toda["fila_encabezado"], 1);
    assert_eq!(toda["hoja"], "Viajes");
    assert_eq!(dichos(&toda), errores);
    assert_eq!(
        estados(&toda),
        [
            (2, "nueva".to_owned()),
            (4, "nueva".to_owned()),
            (5, "con_errores".to_owned()),
            (6, "con_errores".to_owned()),
            (7, "nueva".to_owned()),
        ]
    );
    assert_eq!(totales(&toda), [5, 3, 0, 2, 0, 0, 3]);

    // «Solo esta fecha» deja fuera las de otro día; las que no tienen una
    // fecha legible se quedan, con su error.
    let un_dia = ver(&api, &pool, &hoja, json!({ "filtro_fecha": "2026-12-17" })).await;
    assert_eq!(dichos(&un_dia), errores);
    assert_eq!(
        estados(&un_dia),
        [
            (2, "nueva".to_owned()),
            (5, "con_errores".to_owned()),
            (6, "con_errores".to_owned()),
            (7, "nueva".to_owned()),
        ]
    );
    assert_eq!(totales(&un_dia), [4, 2, 0, 2, 0, 1, 2]);

    let lotes = cuantos_lotes(&pool).await;
    let solo_buenas = libro(&hoja[..1]);
    assert_eq!(
        rechazo(&api, &solo_buenas, json!({ "filtro_fecha": "2026-12-20" })).await,
        (
            400,
            "datos_invalidos: Revisa «archivo»: ninguna fila de la hoja es de esa fecha."
                .to_owned()
        )
    );
    assert_eq!(cuantos_lotes(&pool).await, lotes);
}

// ── R14: totales, orden, repetición y rechazos sin lote ─────────────────

#[sqlx::test(migrations = "../db/migrations")]
async fn r14_vista_previa_y_diagnósticos(pool: PgPool) {
    let api = montar(&pool).await;
    heredado(
        &pool,
        50,
        ("IMP-9", 202),
        ("2026-12-18", Some("2026-12-18")),
        &[jornada("2026-12-18")],
        None,
    )
    .await;
    let ya_esta = [
        de_ana("IMP-9").as_slice(),
        &[("fecha_inicio", "2026-12-18")],
    ]
    .concat();
    let hoja = [
        // Tres errores en la misma fila: cuenta una vez.
        fila(&[
            ("folio", "IMP-7"),
            ("destino", ""),
            ("cita_carga", "25:00"),
            ("operador", "Nadie Conocido"),
        ]),
        fila(&[("placas", "XYZ-123")]),
        fila(&ya_esta),
    ];
    let vista = ver(&api, &pool, &hoja, json!({})).await;
    assert_eq!(
        dichos(&vista),
        [
            "2 operador error operador_desconocido",
            "2 destino error obligatorio",
            "2 cita_carga error hora_invalida",
            "3 placas aviso dato_sin_guardar",
            "4 tramo_numero aviso ya_importado",
        ]
    );
    assert_eq!(totales(&vista), [3, 1, 1, 1, 2, 0, 1]);
    assert_eq!(
        estados(&vista),
        [
            (2, "con_errores".to_owned()),
            (3, "nueva".to_owned()),
            (4, "omitida".to_owned()),
        ]
    );
    // Normalizada como se va a guardar.
    let valores = &vista["filas"][1]["valores"];
    assert_eq!(valores["salida_patio"], "2026-12-17 06:00");
    assert_eq!(valores["tramo_numero"], "1");
    assert_eq!(valores["telefono"], Value::Null);

    // Ni lo guardado ni los diagnósticos repiten un valor de la hoja, ni el
    // nombre del archivo.
    let mut guardado = vista["diagnosticos"].to_string();
    for tabla in [
        "import_lotes",
        "importacion_lotes",
        "importacion_diagnosticos",
        "recibos_escritura",
        "bitacora_eventos",
    ] {
        let consulta = format!("SELECT * FROM {tabla}");
        guardado += &json!(filas(&pool, &consulta).await).to_string();
    }
    for valor in [
        "Nadie",
        "Juan",
        "XYZ-123",
        "IMP-7",
        "IMP-1",
        "Querétaro",
        "25:00",
        "viajes.xlsx",
    ] {
        assert!(!guardado.contains(valor), "{valor}: {guardado}");
    }
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r14_sin_filas_o_con_más_de_2000_no_hay_lote(pool: PgPool) {
    let api = montar(&pool).await;
    for vacio in [Vec::new(), vec![Vec::new(), vec![C::from("   ")]]] {
        assert_eq!(
            rechazo(&api, &libro(&vacio), json!({})).await,
            (
                400,
                "datos_invalidos: Revisa «archivo»: la hoja no tiene filas con datos.".to_owned()
            )
        );
    }
    let muchas = |cuantas: usize| -> Vec<u8> {
        let filas: Vec<Vec<C>> = (0..cuantas).map(|_| vec![C::from("IMP-1")]).collect();
        libro(&filas)
    };
    let (estado, error) = rechazo(&api, &muchas(2_001), json!({})).await;
    assert_eq!(estado, 413, "{error}");
    assert!(error.starts_with("limite_excedido: "), "{error}");
    assert_eq!(cuantos_lotes(&pool).await, 0);

    let justas = pedir(&api, &clave(2), &muchas(2_000), &opciones(json!({}))).await;
    assert_eq!(justas.estado, StatusCode::OK);
    let vista = justas.json();
    assert_eq!(totales(&vista), [2_000, 0, 0, 2_000, 0, 0, 0]);
    comprobar_lo_guardado(&pool, &vista).await;
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r14_repetir_el_envío_devuelve_la_misma_vista(pool: PgPool) {
    let api = montar(&pool).await;
    let hoja = libro(&[fila(&[("placas", "XYZ-123")]), fila(&de_ana("IMP-2"))]);
    let opciones_usadas = opciones(json!({}));
    let primera = pedir(&api, &clave(1), &hoja, &opciones_usadas).await;
    assert_eq!(primera.estado, StatusCode::OK, "{}", primera.texto);
    let lotes = cuantos_lotes(&pool).await;

    // Aunque entre tanto cambien la base y el cliente.
    ejecutar(
        &pool,
        "UPDATE unidades SET activo = false, placas = 'OTRA' WHERE cliente_id = 2; \
         UPDATE clientes SET activo = false WHERE id = 2;",
    )
    .await;
    let otra_vez = pedir(&api, &clave(1), &hoja, &opciones_usadas).await;
    assert_eq!(otra_vez.estado, StatusCode::OK, "{}", otra_vez.texto);
    assert_eq!(otra_vez.json(), primera.json());
    assert_eq!(cuantos_lotes(&pool).await, lotes);
    // Con otra clave sí se revisa lo de ahora.
    let nueva = pedir(&api, &clave(2), &hoja, &opciones_usadas).await;
    assert_eq!(nueva.estado, StatusCode::NOT_FOUND, "{}", nueva.texto);
    assert_eq!(nueva.error().1, "No encontramos ese cliente.");

    // La misma clave con otro archivo u otras opciones es otro envío.
    for (libro, cambios) in [
        (libro(&[fila(&[])]), json!({})),
        (hoja.clone(), json!({ "filtro_fecha": "2026-12-17" })),
    ] {
        let distinto = pedir(&api, &clave(1), &libro, &opciones(cambios)).await;
        assert_eq!(distinto.estado, StatusCode::CONFLICT, "{}", distinto.texto);
        assert!(!distinto.error().1.contains("viaje"), "{}", distinto.texto);
    }
    assert_eq!(cuantos_lotes(&pool).await, lotes);
}

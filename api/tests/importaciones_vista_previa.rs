//! La vista previa de un libro (migracion-importar-informes, R10–R14): qué
//! dice de cada fila, qué queda guardado y que no toque nada más.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::http::StatusCode;
use comun::importador::correr_bien;
use comun::importar::{
    C, Libro, clave, confirmar, de_ana, encabezados, fila, fila_con, hoja_numerada, libro,
    opciones, previsualizar, serial,
};
use comun::lectura::Api;
use comun::maria::{self, BaseMaria};
use comun::portal::{Envio, esperar};
use comun::programar::{
    ANA, OTRA_UNIDAD, ejecutar, filas, foto, heredado, jornada, montar, tramo, viaje,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tracker_api::domain::importaciones::Destino;
use tracker_api::importador::Modo;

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
    let respuesta = previsualizar(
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

fn mensaje(vista: &Value, posicion: usize) -> &str {
    vista["diagnosticos"][posicion]["mensaje"].as_str().unwrap()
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
    let respuesta = previsualizar(api, &clave(1), libro, &opciones(cambios)).await;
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
        let respuesta = previsualizar(&api, &clave(columna), &repetido, &elegida).await;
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

// ── R11: de la celda al dato ────────────────────────────────────────────

#[sqlx::test(migrations = "../db/migrations")]
async fn r11_normalización_y_obligatorios(pool: PgPool) {
    let api = montar(&pool).await;
    // Un solo dato, y opcional: la fila no está vacía.
    let sin_nada: Vec<C> = Destino::todos()
        .map(|d| match d {
            Destino::Instrucciones => C::from("Llamar al llegar"),
            _ => C::Nada,
        })
        .collect();
    let hoja = [
        sin_nada,
        fila_con(&[
            ("folio", C::N(7.0)),
            ("unidad", "  b-201 ".into()),
            ("operador", "JUAN PEREZ".into()),
            ("fecha_inicio", C::F(serial("2026-12-17T00:00:00"))),
            ("origen", " Patio   León ".into()),
            ("lugar_carga", "Planta  1".into()),
            ("salida_patio", C::N(0.25)),
            ("cita_carga", C::F(serial("2026-12-17T07:00:00"))),
            ("salida_carga", "17/12/2026 08:00".into()),
            ("descarga_programada", "2026-12-18 02:30:15".into()),
            ("requiere_regreso_origen", "X".into()),
            ("regreso_origen_programado", "2026-12-18 05:00".into()),
        ]),
        fila(&[de_ana("007").as_slice(), &[("fecha_inicio", "17/12/2026")]].concat()),
    ];
    let vista = ver(&api, &pool, &hoja, json!({})).await;
    assert_eq!(
        dichos(&vista),
        [
            "2 folio error obligatorio",
            "2 unidad error obligatorio",
            "2 operador error obligatorio",
            "2 fecha_inicio error obligatorio",
            "2 origen error obligatorio",
            "2 destino error obligatorio",
            "2 salida_patio error obligatorio",
            "2 cita_carga error obligatorio",
            "2 salida_carga error obligatorio",
            "2 descarga_programada error obligatorio",
        ]
    );
    assert_eq!(
        vista["diagnosticos"][0]["mensaje"],
        "Falta el dato «Folio»."
    );
    assert_eq!(
        vista["filas"][1]["valores"],
        json!({
            "folio": "7", "unidad": "b-201", "placas": null, "id_equipos": null,
            "operador": "JUAN PEREZ", "telefono": null, "fecha_inicio": "2026-12-17",
            "fecha_fin": "2026-12-17", "tramo_numero": "1", "ruta": null,
            "origen": "Patio León", "lugar_carga": "Planta 1", "destino": "Querétaro",
            "salida_patio": "2026-12-17 06:00", "cita_carga": "2026-12-17 07:00",
            "salida_carga": "2026-12-17 08:00", "descarga_programada": "2026-12-18 02:30:15",
            "requiere_regreso_origen": "sí", "regreso_origen_programado": "2026-12-18 05:00",
            "instrucciones": null,
        })
    );
    let ceros = &vista["filas"][2];
    assert_eq!(ceros["valores"]["folio"], "007");
    assert_eq!(ceros["valores"]["fecha_inicio"], "2026-12-17");
    // «7» y «007» son dos folios: las dos filas son viajes nuevos.
    assert_eq!(totales(&vista), [3, 2, 0, 1, 0, 0, 2]);
}

/// Cada fila falla en un solo dato y en nada más: `(campo, celda, codigo)`, con
/// otro económico u operador si hace falta.
async fn una_falla_por_fila(pool: &PgPool, api: &Api, casos: &[(&str, C, &str)]) {
    let hoja: Vec<Vec<C>> = (0..)
        .zip(casos)
        .map(|(i, (campo, celda, _))| {
            // Folio y día propios: ninguna fila choca con otra.
            let mut cambios = vec![
                ("folio", C::T(format!("CASO-{i}"))),
                (
                    "fecha_inicio",
                    C::F(serial("2027-01-01T00:00:00") + f64::from(i)),
                ),
            ];
            cambios.push((*campo, celda.clone()));
            fila_con(&cambios)
        })
        .collect();
    let vista = ver(api, pool, &hoja, json!({})).await;
    let esperados: Vec<String> = (2..)
        .zip(casos)
        .map(|(fila, (campo, _, codigo))| format!("{fila} {campo} error {codigo}"))
        .collect();
    assert_eq!(dichos(&vista), esperados);
    let cuantas = casos.len() as i64;
    assert_eq!(totales(&vista)[..4], [cuantas, 0, 0, cuantas]);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r11_una_celda_ilegible_es_un_error_y_no_un_hueco(pool: PgPool) {
    let api = montar(&pool).await;
    let logica = || C::Xml("<c r=\"{ref}\" t=\"b\"><v>1</v></c>".to_owned());
    let con_error = || C::Xml("<c r=\"{ref}\" t=\"e\"><v>#N/A</v></c>".to_owned());
    una_falla_por_fila(
        &pool,
        &api,
        &[
            (
                "folio",
                C::F(serial("2026-12-17T00:00:00")),
                "tipo_invalido",
            ),
            ("folio", con_error(), "tipo_invalido"),
            ("folio", C::T("F".repeat(101)), "texto_largo"),
            ("folio", C::T("IMP\n1".to_owned()), "caracter_invalido"),
            ("origen", C::T("P".repeat(256)), "texto_largo"),
            ("fecha_inicio", "2026-02-30".into(), "fecha_invalida"),
            ("fecha_inicio", "31/04/2027".into(), "fecha_invalida"),
            // El 29 de febrero de 1900 de Excel, que no existió.
            ("fecha_inicio", C::N(60.0), "fecha_invalida"),
            ("fecha_inicio", C::N(0.5), "fecha_invalida"),
            ("fecha_inicio", logica(), "fecha_invalida"),
            ("fecha_fin", "2026-12-16".into(), "fecha_fin_anterior"),
            ("fecha_fin", "pronto".into(), "fecha_invalida"),
            ("tramo_numero", "0".into(), "tramo_invalido"),
            ("tramo_numero", C::N(1.5), "tramo_invalido"),
            ("tramo_numero", "dos".into(), "tramo_invalido"),
            ("salida_patio", "24:00".into(), "hora_invalida"),
            ("cita_carga", "7:60".into(), "hora_invalida"),
            ("salida_carga", con_error(), "hora_invalida"),
            ("descarga_programada", "2026-12-17".into(), "falta_hora"),
            (
                "requiere_regreso_origen",
                "quizá".into(),
                "bandera_invalida",
            ),
        ],
    )
    .await;
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r11_operador_y_unidad_identificables(pool: PgPool) {
    let api = montar(&pool).await;
    una_falla_por_fila(
        &pool,
        &api,
        &[
            ("operador", "Nadie Conocido".into(), "operador_desconocido"),
            // Existe, pero es de otro cliente.
            ("operador", "Omar Norte".into(), "operador_desconocido"),
            ("operador", "Beto Baja".into(), "operador_inactivo"),
            ("operador", "Ana Ruiz".into(), "operador_distinto"),
            // La ficha de la unidad no se cambia desde un archivo.
            ("telefono", "55 0000 0000".into(), "ficha_distinta"),
        ],
    )
    .await;

    // Otro cliente tiene una unidad con el mismo económico: no cuenta.
    ejecutar(
        &pool,
        "INSERT INTO unidades (id, cliente_id, economico, operador_id, operador, placas) \
         VALUES (102, 1, 'B-300', 11, 'Omar Norte', 'ZZZ-9')",
    )
    .await;
    let con_unidad = |folio: &str, unidad, operador| {
        // Cada una en su día: Luis Mora no se empalma consigo.
        let dia = format!("2026-12-2{}", &folio[4..]);
        fila(&[
            ("folio", folio),
            ("unidad", unidad),
            ("operador", operador),
            ("fecha_inicio", &dia),
        ])
    };
    let mut nueva = con_unidad("IMP-3", "B-300", "Luis Mora");
    nueva[2] = "AAA-1".into();
    let mut contradice = con_unidad("IMP-4", "b-300", "Luis Mora");
    contradice[2] = "BBB-2".into();
    let vista = ver(
        &api,
        &pool,
        &[
            con_unidad("IMP-1", "B-204", "Luis Mora"),
            con_unidad("IMP-2", "B-203", "Luis Mora"),
            nueva,
            contradice,
            // El mismo teléfono, escrito de otra forma.
            fila(&[("folio", "IMP-5"), ("telefono", "(477) 111-2233")]),
        ],
        json!({}),
    )
    .await;
    assert_eq!(
        dichos(&vista),
        [
            "2 unidad error unidad_inactiva",
            "3 operador error unidad_sin_operador",
            "4 unidad aviso unidad_nueva",
            "4 placas error datos_distintos",
            "5 placas error datos_distintos",
        ]
    );
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r11_agrupa_por_folio_y_lo_exige_único_por_cliente(pool: PgPool) {
    let api = montar(&pool).await;
    heredado(
        &pool,
        60,
        ("IMP-5", 202),
        ("2026-12-28", Some("2026-12-28")),
        &[jornada("2026-12-28")],
        None,
    )
    .await;
    // El mismo folio en otro cliente no estorba.
    heredado(
        &pool,
        61,
        ("IMP-1", 101),
        ("2026-12-17", Some("2026-12-17")),
        &[jornada("2026-12-17")],
        None,
    )
    .await;
    let tarde = [
        ("salida_patio", "13:00"),
        ("cita_carga", "14:00"),
        ("salida_carga", "15:00"),
        ("descarga_programada", "2026-12-19 10:00"),
    ];
    let hoja = [
        fila(&[]),
        // Otra unidad con el mismo folio, escrito con acento.
        fila(&de_ana("CAFÉ-2")),
        fila(&[&[("folio", " imp-1 ")], tarde.as_slice()].concat()),
        fila(&[("folio", "cafe-2"), ("fecha_inicio", "2026-12-20")]),
        fila(&[("folio", "ímp-5"), ("fecha_inicio", "2026-12-22")]),
    ];
    let vista = ver(&api, &pool, &hoja, json!({})).await;
    assert_eq!(
        dichos(&vista),
        [
            "3 folio error folio_repetido",
            "5 folio error folio_repetido",
            "6 folio error folio_repetido",
        ]
    );
    assert_eq!(
        vista["diagnosticos"][0]["mensaje"],
        "El archivo usa este folio con otra unidad u otra fecha de inicio."
    );
    assert_eq!(
        vista["diagnosticos"][2]["mensaje"],
        "El cliente ya tiene un viaje con este folio, con otra unidad o fecha."
    );
    // Las dos primeras de IMP-1 son un viaje de varios días, numerado por orden.
    for (posicion, numero) in [(0, "1"), (2, "2")] {
        assert_eq!(vista["filas"][posicion]["valores"]["tramo_numero"], numero);
        assert_eq!(vista["filas"][posicion]["estado"], "nueva");
    }
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r11_un_lugar_con_dos_espacios_deja_una_sola_ruta(pool: PgPool) {
    let api = montar(&pool).await;
    let hoja = libro(&[fila(&[
        ("origen", " Patio  León"),
        ("lugar_carga", "Planta   1"),
        ("destino", "Querétaro\tNorte"),
    ])]);
    let opciones = opciones(json!({}));
    let vista = previsualizar(&api, &clave(1), &hoja, &opciones).await;
    assert_eq!(vista.estado, StatusCode::OK, "{}", vista.texto);
    let confirmada = confirmar(&api, &vista.json(), &clave(2), &hoja, &opciones).await;
    assert_eq!(
        confirmada.estado,
        StatusCode::CREATED,
        "{}",
        confirmada.texto
    );

    // Planificar otro viaje con los lugares que quedaron guardados.
    let guardado = filas(
        &pool,
        "SELECT t.origen, t.lugar_carga, t.destino FROM viaje_tramos t \
         JOIN viajes v ON v.id = t.viaje_id WHERE v.folio = 'IMP-1'",
    )
    .await;
    let otro = comun::programar::con(jornada("2026-12-18"), guardado[0].clone());
    let alta = viaje("OTRO-1", OTRA_UNIDAD, ANA, vec![otro]);
    esperar(&api, Envio::alta("viajes", alta).como(5), 201).await;

    let rutas = filas(
        &pool,
        "SELECT cliente_id, origen, lugar_carga, destino, firma_ruta FROM tramos_catalogo",
    )
    .await;
    assert_eq!(
        rutas,
        [json!({
            "cliente_id": 2, "origen": "Patio León", "lugar_carga": "Planta 1",
            "destino": "Querétaro Norte", "firma_ruta": "patio león|planta 1|querétaro norte",
        })]
    );
}

// ── R12: horarios y empalmes ────────────────────────────────────────────

const HORAS: [&str; 4] = [
    "salida_patio",
    "cita_carga",
    "salida_carga",
    "descarga_programada",
];

/// La fila buena de `folio` ese día, con sus cuatro horarios.
fn en<'a>(folio: &'a str, dia: &'a str, horas: [&'a str; 4]) -> Vec<(&'a str, &'a str)> {
    let mut cambios = vec![("folio", folio), ("fecha_inicio", dia)];
    cambios.extend(HORAS.into_iter().zip(horas));
    cambios
}

const MANANA: [&str; 4] = ["06:00", "07:00", "08:00", "12:00"];

#[sqlx::test(migrations = "../db/migrations")]
async fn r12_reglas_de_programación(pool: PgPool) {
    let api = montar(&pool).await;
    /// Campo, código y mensaje.
    type Falla = (&'static str, &'static str, &'static str);
    /// Día, cambios sobre la fila buena y lo que falla.
    type Caso = (
        &'static str,
        &'static [(&'static str, &'static str)],
        Option<Falla>,
    );
    let descarga: Falla = (
        "descarga_programada",
        "orden_horarios",
        "«Descarga programada» debe ser posterior a la salida de carga del tramo.",
    );
    let casos: [Caso; 10] = [
        (
            "2026-12-17",
            &[("cita_carga", "06:00")],
            Some((
                "cita_carga",
                "orden_horarios",
                "«Cita de carga» debe ser posterior a la salida de patio del tramo.",
            )),
        ),
        (
            "2026-12-18",
            &[("salida_carga", "07:00")],
            Some((
                "salida_carga",
                "orden_horarios",
                "«Salida de carga» debe ser posterior a la cita de carga del tramo.",
            )),
        ),
        (
            "2026-12-19",
            &[("descarga_programada", "08:00")],
            Some(descarga),
        ),
        // Una hora sola es del día de inicio: no se pasa a la madrugada.
        (
            "2026-12-20",
            &[("descarga_programada", "02:00")],
            Some(descarga),
        ),
        (
            "2026-12-21",
            &[("descarga_programada", "2026-12-22 02:00")],
            None,
        ),
        (
            "2026-12-23",
            &[("regreso_origen_programado", "13:00")],
            Some((
                "regreso_origen_programado",
                "regreso_sin_pedir",
                "«Regreso programado» solo se captura si el tramo requiere regreso a origen.",
            )),
        ),
        (
            "2026-12-24",
            &[
                ("requiere_regreso_origen", "sí"),
                ("regreso_origen_programado", "11:00"),
            ],
            Some((
                "regreso_origen_programado",
                "orden_horarios",
                "«Regreso programado» debe ser posterior a la descarga del tramo.",
            )),
        ),
        (
            "2026-12-25",
            &[
                ("requiere_regreso_origen", "sí"),
                ("regreso_origen_programado", "13:00"),
            ],
            None,
        ),
        (
            "2026-12-15",
            &[],
            Some((
                "salida_patio",
                "fecha_pasada",
                "«Salida de patio» no puede ser de un día anterior a hoy.",
            )),
        ),
        // Hoy a las 6:00, aunque ya sea mediodía.
        ("2026-12-16", &[], None),
    ];
    let folios: Vec<String> = (2..)
        .take(casos.len())
        .map(|n| format!("IMP-{n}"))
        .collect();
    let hoja: Vec<Vec<C>> = folios
        .iter()
        .zip(&casos)
        .map(|(folio, (dia, cambios, _))| {
            fila(&[en(folio, dia, MANANA).as_slice(), cambios].concat())
        })
        .collect();
    let vista = ver(&api, &pool, &hoja, json!({})).await;
    let fallas: Vec<(usize, Falla)> = (2..)
        .zip(&casos)
        .filter_map(|(fila, caso)| Some((fila, caso.2?)))
        .collect();
    let esperados: Vec<String> = fallas
        .iter()
        .map(|(fila, (campo, codigo, _))| format!("{fila} {campo} error {codigo}"))
        .collect();
    assert_eq!(dichos(&vista), esperados);
    for (posicion, (_, (_, _, texto))) in fallas.iter().enumerate() {
        assert_eq!(mensaje(&vista, posicion), *texto);
    }
    assert_eq!(totales(&vista)[..4], [10, 3, 0, 7]);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r12_empalmes_con_la_base_y_dentro_del_archivo(pool: PgPool) {
    let api = montar(&pool).await;
    // Una segunda unidad de Juan, y dos viajes guardados: uno de 8:00 a 18:00 y
    // otro sin salida ni descarga, que ocupa su día entero.
    ejecutar(
        &pool,
        "UPDATE unidades SET operador_id = 21, operador = 'Juan Pérez' WHERE id = 203",
    )
    .await;
    let mut incompleto = jornada("2026-12-24");
    incompleto["salida_patio"] = Value::Null;
    incompleto["descarga_programada"] = Value::Null;
    for (id, folio, unidad, dia, guardado) in [
        (70, "YA-1", 201, "2026-12-20", jornada("2026-12-20")),
        (71, "YA-2", 202, "2026-12-24", incompleto),
    ] {
        heredado(
            &pool,
            id,
            (folio, unidad),
            (dia, Some(dia)),
            &[guardado],
            None,
        )
        .await;
    }
    let de = |unidad, operador, cambios: Vec<(&'static str, &'static str)>| {
        fila(
            &[
                cambios.as_slice(),
                &[("unidad", unidad), ("operador", operador)],
            ]
            .concat(),
        )
    };
    let hoja = [
        de("B-201", "Juan Pérez", en("IMP-1", "2026-12-20", MANANA)),
        // Cruza la medianoche y choca con el que sale en la madrugada.
        de(
            "B-201",
            "Juan Pérez",
            en(
                "IMP-2",
                "2026-12-17",
                ["20:00", "21:00", "22:00", "2026-12-18 02:00"],
            ),
        ),
        de(
            "B-201",
            "Juan Pérez",
            en("IMP-3", "2026-12-18", ["01:00", "02:00", "03:00", "05:00"]),
        ),
        // Sale justo cuando el anterior descarga: no hay empalme.
        de(
            "B-201",
            "Juan Pérez",
            en("IMP-4", "2026-12-18", ["05:00", "06:00", "07:00", "12:00"]),
        ),
        // La misma persona en dos unidades.
        de("B-203", "Juan Pérez", en("IMP-5", "2026-12-22", MANANA)),
        de(
            "B-201",
            "Juan Pérez",
            en("IMP-6", "2026-12-22", ["10:00", "11:00", "12:00", "15:00"]),
        ),
        de(
            "B-203",
            "Juan Pérez",
            en("IMP-7", "2026-12-20", ["13:00", "14:00", "15:00", "17:00"]),
        ),
        de("B-202", "Ana Ruiz", en("IMP-8", "2026-12-24", MANANA)),
        de("B-202", "Ana Ruiz", en("IMP-9", "2026-12-25", MANANA)),
        // El regreso también ocupa.
        de(
            "B-202",
            "Ana Ruiz",
            [
                en("IMP-10", "2026-12-26", MANANA).as_slice(),
                &[
                    ("requiere_regreso_origen", "sí"),
                    ("regreso_origen_programado", "20:00"),
                ],
            ]
            .concat(),
        ),
        de(
            "B-202",
            "Ana Ruiz",
            en("IMP-11", "2026-12-26", ["15:00", "16:00", "17:00", "18:00"]),
        ),
    ];
    let vista = ver(&api, &pool, &hoja, json!({})).await;
    let con_la_base = "La unidad ya está en otro viaje en ese horario.";
    let esperados = [
        ("2 unidad error empalme_unidad", con_la_base),
        (
            "3 unidad error empalme_unidad",
            "La unidad ya está en el viaje de la fila 4 en ese horario.",
        ),
        (
            "4 unidad error empalme_unidad",
            "La unidad ya está en el viaje de la fila 3 en ese horario.",
        ),
        (
            "6 operador error empalme_operador",
            "El operador ya está en el viaje de la fila 7 en ese horario.",
        ),
        (
            "7 operador error empalme_operador",
            "El operador ya está en el viaje de la fila 6 en ese horario.",
        ),
        (
            "8 operador error empalme_operador",
            "El operador ya está en otro viaje en ese horario.",
        ),
        ("9 unidad error empalme_unidad", con_la_base),
        (
            "11 unidad error empalme_unidad",
            "La unidad ya está en el viaje de la fila 12 en ese horario.",
        ),
        (
            "12 unidad error empalme_unidad",
            "La unidad ya está en el viaje de la fila 11 en ese horario.",
        ),
    ];
    assert_eq!(dichos(&vista), esperados.map(|(dicho, _)| dicho));
    for (posicion, (_, texto)) in esperados.iter().enumerate() {
        assert_eq!(mensaje(&vista, posicion), *texto);
    }
    assert_eq!(totales(&vista)[..4], [11, 2, 0, 9]);

    // La unidad del viaje guardado no viene en el libro: solo el operador los
    // une. Uno se encima y el otro sale justo cuando aquel descarga.
    let hoja = [
        de(
            "B-203",
            "Juan Pérez",
            en("IMP-7", "2026-12-20", ["13:00", "14:00", "15:00", "17:00"]),
        ),
        de(
            "B-203",
            "Juan Pérez",
            en("IMP-12", "2026-12-20", ["18:00", "19:00", "20:00", "22:00"]),
        ),
    ];
    let vista = ver(&api, &pool, &hoja, json!({})).await;
    assert_eq!(dichos(&vista), ["2 operador error empalme_operador"]);
    assert_eq!(
        mensaje(&vista, 0),
        "El operador ya está en otro viaje en ese horario."
    );
    assert_eq!(vista["filas"][1]["estado"], "nueva");
}

/// Tramos de media hora de `folio`, uno cada hora desde `desde`.
fn por_hora(folio: &str, dia: &str, desde: usize, cuantos: usize, numerar: bool) -> Vec<Vec<C>> {
    (desde..desde + cuantos)
        .map(|hora| {
            let mut cambios: Vec<(&str, C)> =
                vec![("folio", folio.into()), ("fecha_inicio", dia.into())];
            if numerar {
                cambios.push(("tramo_numero", C::N(hora as f64 + 1.0)));
            }
            for (campo, minuto) in HORAS.into_iter().zip(["00", "10", "20", "30"]) {
                cambios.push((campo, C::T(format!("{hora:02}:{minuto}"))));
            }
            fila_con(&cambios)
        })
        .collect()
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r12_hasta_20_tramos_en_orden(pool: PgPool) {
    let api = montar(&pool).await;
    let dia = "2026-12-27";
    let demasiados = |cuantos: i64| -> Vec<String> {
        (2..2 + cuantos)
            .map(|fila| format!("{fila} tramo_numero error demasiados_tramos"))
            .collect()
    };
    let justos = ver(
        &api,
        &pool,
        &por_hora("IMP-1", dia, 0, 20, false),
        json!({}),
    )
    .await;
    assert_eq!(dichos(&justos), Vec::<String>::new());
    assert_eq!(totales(&justos), [20, 20, 0, 0, 0, 0, 1]);
    let uno_mas = ver(
        &api,
        &pool,
        &por_hora("IMP-1", dia, 0, 21, false),
        json!({}),
    )
    .await;
    assert_eq!(dichos(&uno_mas), demasiados(21));

    // Con un tramo ya guardado caben 19 más.
    let primero = tramo(dia, ["00:00", "00:10", "00:20", "00:30"]);
    heredado(
        &pool,
        72,
        ("IMP-1", 201),
        (dia, Some(dia)),
        &[primero],
        None,
    )
    .await;
    let diecinueve = ver(&api, &pool, &por_hora("IMP-1", dia, 1, 19, true), json!({})).await;
    assert_eq!(dichos(&diecinueve), Vec::<String>::new());
    let veinte = ver(&api, &pool, &por_hora("IMP-1", dia, 1, 20, true), json!({})).await;
    assert_eq!(dichos(&veinte), demasiados(20));

    // Cada tramo sale después de que descarga el anterior, también si ya
    // estaba guardado.
    let guardado = jornada("2026-12-29");
    heredado(
        &pool,
        73,
        ("IMP-3", 202),
        ("2026-12-29", Some("2026-12-29")),
        &[guardado],
        None,
    )
    .await;
    ejecutar(
        &pool,
        "UPDATE viaje_tramos SET tramo_numero = 2 WHERE viaje_id = 73",
    )
    .await;
    let antes_del_2 = [
        de_ana("IMP-3").as_slice(),
        &en("IMP-3", "2026-12-29", ["06:00", "07:00", "08:00", "09:00"]),
    ]
    .concat();
    let hoja = [
        fila(&en("IMP-2", "2026-12-28", MANANA)),
        fila(&en(
            "IMP-2",
            "2026-12-28",
            ["11:00", "13:00", "14:00", "15:00"],
        )),
        fila(&[antes_del_2.as_slice(), &[("tramo_numero", "1")]].concat()),
    ];
    let vista = ver(&api, &pool, &hoja, json!({})).await;
    assert_eq!(
        dichos(&vista),
        [
            "3 salida_patio error orden_tramos",
            "4 descarga_programada error orden_tramos",
        ]
    );
    assert_eq!(
        mensaje(&vista, 0),
        "«Salida de patio» debe ser posterior a la descarga del tramo anterior."
    );
}

// ── R13: lo repetido, lo que ya está y la papelera ──────────────────────

#[sqlx::test(migrations = "../db/migrations")]
async fn r13_duplicados_papelera_y_ampliación(pool: PgPool) {
    let api = montar(&pool).await;
    let viaje = |id, folio, unidad, dias: &'static [&'static str]| {
        let tramos: Vec<Value> = dias.iter().map(|dia| jornada(dia)).collect();
        let fechas = (dias[0], dias.last().copied());
        let pool = &pool;
        async move { heredado(pool, id, (folio, unidad), fechas, &tramos, None).await }
    };
    viaje(80, "IMP-1", 201, &["2026-12-17"]).await;
    viaje(81, "IMP-3", 202, &["2026-12-20"]).await;
    viaje(82, "IMP-4", 202, &["2026-12-22", "2026-12-23"]).await;
    viaje(83, "IMP-5", 201, &["2026-12-24"]).await;
    ejecutar(
        &pool,
        "UPDATE viajes SET eliminado_at = now() WHERE id = 81; \
         UPDATE viaje_tramos SET eliminado_at = now() \
          WHERE viaje_id = 81 OR (viaje_id = 82 AND tramo_numero = 2); \
         UPDATE viajes SET estado = 'en_curso' WHERE id = 83; \
         INSERT INTO despachos (cliente_id, unidad_id, folio, fecha_programada, tramo_numero, \
             eliminado_at) VALUES (2, 202, 'IMP-8', '2026-12-27', 1, now());",
    )
    .await;
    let con = |de_quien: &[(&'static str, &'static str)],
               dia: &'static str,
               tramo: &'static str,
               mas: &[(&'static str, &'static str)]| {
        let dia_y_tramo = [("fecha_inicio", dia), ("tramo_numero", tramo)];
        fila(&[de_quien, &dia_y_tramo, mas].concat())
    };
    let de_juan = |folio| [("folio", folio)];
    let al_dia_siguiente = [
        ("salida_patio", "2026-12-18 06:00"),
        ("cita_carga", "2026-12-18 07:00"),
        ("salida_carga", "2026-12-18 08:00"),
        ("descarga_programada", "2026-12-18 12:00"),
    ];
    let hoja = [
        // Otro destino no actualiza el tramo guardado.
        con(
            &de_juan("imp-1"),
            "2026-12-17",
            "1",
            &[("destino", "Otro lugar")],
        ),
        con(&de_juan("IMP-1"), "2026-12-17", "2", &al_dia_siguiente),
        con(&de_ana("IMP-3"), "2026-12-20", "1", &[]),
        con(&de_ana("IMP-3"), "2026-12-20", "2", &[]),
        con(&de_ana("IMP-4"), "2026-12-22", "2", &[]),
        con(&de_juan("IMP-5"), "2026-12-24", "1", &[]),
        con(&de_juan("IMP-5"), "2026-12-24", "2", &[]),
        con(&de_ana("IMP-6"), "2026-12-26", "1", &[("ruta", "Norte")]),
        con(
            &de_ana("IMP-6"),
            "2026-12-26",
            "1",
            &[("ruta", "Sur"), ("origen", "Silao")],
        ),
    ];
    let vista = ver(&api, &pool, &hoja, json!({})).await;
    assert_eq!(
        dichos(&vista),
        [
            "2 tramo_numero aviso ya_importado",
            "4 tramo_numero aviso en_papelera",
            "5 folio error viaje_en_papelera",
            "6 tramo_numero aviso en_papelera",
            "7 tramo_numero aviso ya_importado",
            "8 folio error viaje_no_planificado",
            "9 tramo_numero error tramo_repetido",
            "10 tramo_numero error tramo_repetido",
        ]
    );
    let estado = |nombre: &str| -> Vec<i64> {
        estados(&vista)
            .into_iter()
            .filter(|(_, estado)| estado == nombre)
            .map(|(fila, _)| fila)
            .collect()
    };
    assert_eq!(estado("omitida"), [2, 4, 6, 7]);
    assert_eq!(estado("nueva"), [3]);
    assert_eq!(estado("con_errores"), [5, 8, 9, 10]);
    assert_eq!(totales(&vista), [9, 1, 4, 4, 4, 0, 1]);

    // El folio de un viaje en la papelera sirve para otro distinto, salvo que
    // su despacho también exista. Y si todo está, no hay nada nuevo.
    let hoja = [
        con(&de_ana("IMP-3"), "2026-12-28", "1", &[]),
        con(&de_ana("IMP-8"), "2026-12-27", "1", &[]),
    ];
    let vista = ver(&api, &pool, &hoja, json!({})).await;
    assert_eq!(dichos(&vista), ["3 folio error despacho_existente"]);
    assert_eq!(totales(&vista), [2, 1, 0, 1, 0, 0, 2]);
    let hoja = [con(&de_juan("IMP-1"), "2026-12-17", "1", &[])];
    let vista = ver(&api, &pool, &hoja, json!({})).await;
    assert_eq!(dichos(&vista), ["2 tramo_numero aviso ya_importado"]);
    assert_eq!(totales(&vista), [1, 0, 1, 0, 1, 0, 0]);

    // Al confirmar, el tramo del día siguiente alarga el viaje planificado.
    let hoja = [
        con(&de_juan("IMP-1"), "2026-12-17", "1", &[]),
        con(&de_juan("IMP-1"), "2026-12-17", "2", &al_dia_siguiente),
    ];
    let vista = ver(&api, &pool, &hoja, json!({})).await;
    let respuesta = confirmar(
        &api,
        &vista,
        &clave(80),
        &libro(&hoja),
        &opciones(json!({})),
    )
    .await;
    assert_eq!(respuesta.estado, StatusCode::CREATED, "{}", respuesta.texto);
    let confirmada = respuesta.json();
    assert_eq!(confirmada["viajes_creados"], 0);
    assert_eq!(confirmada["viajes_afectados"], 1);
    assert_eq!(confirmada["tramos_creados"], 1);
    assert_eq!(
        filas(
            &pool,
            "SELECT v.fecha_inicio, v.fecha_fin, t.tramo_numero, t.destino \
             FROM viajes v JOIN viaje_tramos t ON t.viaje_id = v.id WHERE v.id = 80 \
             ORDER BY t.tramo_numero"
        )
        .await,
        [
            json!({"fecha_inicio": "2026-12-17", "fecha_fin": "2026-12-18", "tramo_numero": 1,
                   "destino": "Patio Querétaro"}),
            json!({"fecha_inicio": "2026-12-17", "fecha_fin": "2026-12-18", "tramo_numero": 2,
                   "destino": "Querétaro"}),
        ]
    );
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

    let justas = previsualizar(&api, &clave(2), &muchas(2_000), &opciones(json!({}))).await;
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
    let primera = previsualizar(&api, &clave(1), &hoja, &opciones_usadas).await;
    assert_eq!(primera.estado, StatusCode::OK, "{}", primera.texto);
    let lotes = cuantos_lotes(&pool).await;

    // Aunque entre tanto cambien la base y el cliente.
    ejecutar(
        &pool,
        "UPDATE unidades SET activo = false, placas = 'OTRA' WHERE cliente_id = 2; \
         UPDATE clientes SET activo = false WHERE id = 2;",
    )
    .await;
    let otra_vez = previsualizar(&api, &clave(1), &hoja, &opciones_usadas).await;
    assert_eq!(otra_vez.estado, StatusCode::OK, "{}", otra_vez.texto);
    assert_eq!(otra_vez.json(), primera.json());
    assert_eq!(cuantos_lotes(&pool).await, lotes);
    // Con otra clave sí se revisa lo de ahora.
    let nueva = previsualizar(&api, &clave(2), &hoja, &opciones_usadas).await;
    assert_eq!(nueva.estado, StatusCode::NOT_FOUND, "{}", nueva.texto);
    assert_eq!(nueva.error().1, "No encontramos ese cliente.");

    // La misma clave con otro archivo u otras opciones es otro envío.
    for (libro, cambios) in [
        (libro(&[fila(&[])]), json!({})),
        (hoja.clone(), json!({ "filtro_fecha": "2026-12-17" })),
    ] {
        let distinto = previsualizar(&api, &clave(1), &libro, &opciones(cambios)).await;
        assert_eq!(distinto.estado, StatusCode::CONFLICT, "{}", distinto.texto);
        assert!(!distinto.error().1.contains("viaje"), "{}", distinto.texto);
    }
    assert_eq!(cuantos_lotes(&pool).await, lotes);
}

#[sqlx::test(migrations = "../db/migrations")]
async fn r14_importar_de_nuevo_desde_mariadb_no_borra_la_vista(pool: PgPool) {
    let api = montar(&pool).await;
    let vista = ver(&api, &pool, &[fila(&[("placas", "XYZ-123")])], json!({})).await;
    let guardado = "SELECT l.lote_id, l.version, l.huella_archivo, l.huella_seleccion, \
                           l.huella_resultado, d.orden, d.fila, d.codigo \
                    FROM importacion_lotes l JOIN importacion_diagnosticos d USING (lote_id)";
    let antes = filas(&pool, guardado).await;
    assert_eq!(antes.len(), 1);
    assert_eq!(antes[0]["lote_id"], vista["lote_id"]);

    ejecutar(&pool, "SELECT tracker_cambiar_fase(false, 'Prueba')").await;
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    assert_eq!(filas(&pool, guardado).await, antes);
}

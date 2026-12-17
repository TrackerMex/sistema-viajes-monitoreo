//! Las reglas de una vista previa sin base ni archivo (R11–R13, R16).
#![allow(clippy::unwrap_used)]

use std::hash::{DefaultHasher, Hash, Hasher};

use serde_json::Value;

use super::*;
use crate::domain::horarios::segundos_de;
use crate::domain::importaciones::celdas::{Celda, Epoca, FilaLeida, convertir};

const HOY: &str = "2026-12-16";
const JUAN: i64 = 21;
const ANA: i64 = 22;

fn dia(texto: &str) -> Fecha {
    Fecha::desde_texto(texto).unwrap()
}

/// Suficiente para las pruebas: la base la calcula con su intercalación.
fn clave(texto: &str) -> Clave {
    let mut h = DefaultHasher::new();
    super::super::columnas::normalizar(texto).hash(&mut h);
    i64::from_ne_bytes(h.finish().to_ne_bytes())
}

/// Juan en B-201, Ana en B-202, B-203 sin operador y B-204 dada de baja.
fn contexto() -> Contexto {
    let unidad = |id: i64, economico: &str, operador_id, activo| UnidadConocida {
        id,
        economico: clave(economico),
        activo,
        placas: Some("ABC-12-34".to_owned()),
        equipos: Some("GPS1 / GPS2".to_owned()),
        telefonos: None,
        operador_id,
        version: "u".to_owned(),
    };
    let operador = |id: i64, nombre: &str, activo| OperadorConocido {
        id,
        nombre: clave(nombre),
        activo,
        telefonos: (id == JUAN).then(|| "477 111 2233".to_owned()),
        version: "o".to_owned(),
    };
    Contexto {
        hoy: dia(HOY),
        claves: HashMap::new(),
        unidades: vec![
            unidad(201, "B-201", Some(JUAN), true),
            unidad(202, "B-202", Some(ANA), true),
            unidad(203, "B-203", None, true),
            unidad(204, "B-204", Some(JUAN), false),
        ],
        operadores: vec![
            operador(JUAN, "Juan Pérez", true),
            operador(ANA, "Ana Ruiz", true),
            operador(23, "Beto Baja", false),
            operador(24, "Luis Mora", true),
            operador(25, "Luis Mora", true),
        ],
        viajes: Vec::new(),
        despachos: HashMap::new(),
        ocupados: Vec::new(),
    }
}

/// Una fila de B-201 con Juan, de 13:00 a 20:00 de hoy; `cambios` la ajusta.
fn fila(numero: u32, cambios: &[(Destino, &str)]) -> FilaLeida {
    let mut celdas = BTreeMap::new();
    for (destino, texto) in [
        (Destino::Folio, "F-1"),
        (Destino::Unidad, "B-201"),
        (Destino::Operador, "Juan Pérez"),
        (Destino::FechaInicio, HOY),
        (Destino::Origen, "Patio León"),
        (Destino::Destino, "Patio Querétaro"),
        (Destino::SalidaPatio, "13:00"),
        (Destino::CitaCarga, "14:00"),
        (Destino::SalidaCarga, "15:00"),
        (Destino::DescargaProgramada, "20:00"),
    ]
    .iter()
    .chain(cambios)
    {
        celdas.insert(*destino, Celda::Texto((*texto).to_owned()));
    }
    FilaLeida { numero, celdas }
}

fn horas<'a>(fecha: &'a str, horas: [&'a str; 4]) -> Vec<(Destino, &'a str)> {
    vec![
        (Destino::FechaInicio, fecha),
        (Destino::SalidaPatio, horas[0]),
        (Destino::CitaCarga, horas[1]),
        (Destino::SalidaCarga, horas[2]),
        (Destino::DescargaProgramada, horas[3]),
    ]
}

fn con<'a>(base: &[(Destino, &'a str)], otros: &[(Destino, &'a str)]) -> Vec<(Destino, &'a str)> {
    base.iter().chain(otros).copied().collect()
}

fn revisar_filas(leidas: &[FilaLeida], mut contexto: Contexto) -> Revision {
    let filas: Vec<Fila> = leidas
        .iter()
        .map(|f| convertir(f, Epoca::Desde1900))
        .collect();
    for fila in &filas {
        for texto in [&fila.folio, &fila.economico, &fila.operador]
            .into_iter()
            .flatten()
        {
            contexto.claves.insert(texto.clone(), clave(texto));
        }
    }
    revisar(filas, &contexto)
}

/// `(fila, campo, código)` de los errores.
fn errores(revision: &Revision) -> Vec<(i64, &'static str, &'static str)> {
    hallazgos(revision, true)
}

fn hallazgos(revision: &Revision, errores: bool) -> Vec<(i64, &'static str, &'static str)> {
    revision
        .filas
        .iter()
        .flat_map(|f| {
            f.fila
                .hallazgos
                .iter()
                .filter(move |h| h.es_error() == errores)
                .map(|h| (f.fila.numero, h.campo.map_or("", Destino::clave), h.codigo))
        })
        .collect()
}

fn estados(revision: &Revision) -> Vec<Estado> {
    revision.filas.iter().map(|f| f.estado).collect()
}

fn programado(numero: i64, fecha: &str, desde: &str, hasta: &str) -> TramoProgramado {
    let a_las = |hora: &str| segundos_de(&format!("{fecha}T{hora}:00-06:00"));
    let salida = a_las(desde).unwrap();
    TramoProgramado {
        numero,
        cancelado: false,
        salida_patio: Some(salida),
        cita_carga: Some(salida + 60),
        salida_carga: Some(salida + 120),
        descarga: a_las(hasta),
        regreso: None,
    }
}

/// F-1 de B-201, hoy, con los tramos dados.
fn guardado(tramos: Vec<TramoProgramado>) -> ViajeConocido {
    ViajeConocido {
        id: 900,
        folio: clave("F-1"),
        unidad_id: 201,
        fecha_inicio: dia(HOY),
        fecha_fin: Some(dia(HOY)),
        planificado: true,
        en_papelera: false,
        version: "v".to_owned(),
        tramos: tramos
            .into_iter()
            .map(|programado| TramoConocido {
                id: 0,
                en_papelera: false,
                programado,
            })
            .collect(),
    }
}

#[test]
fn r16_una_fila_completa_da_un_viaje_en_la_unidad_que_ya_existe() {
    let revision = revisar_filas(&[fila(2, &[])], contexto());
    assert_eq!(errores(&revision), []);
    assert_eq!(estados(&revision), [Estado::Nueva]);
    assert_eq!(revision.unidades, []);
    let viaje = &revision.viajes[0];
    assert_eq!(viaje.folio, "F-1");
    assert_eq!(viaje.unidad, UnidadDelViaje::Existente(201));
    assert_eq!(viaje.operador_id, JUAN);
    assert_eq!(viaje.fechas, (dia(HOY), dia(HOY)));
    assert_eq!(viaje.tramos[0].0, 1);
}

#[test]
fn r11_agrupa_por_folio_unidad_y_dia_y_numera_en_orden() {
    let revision = revisar_filas(
        &[
            fila(5, &horas(HOY, ["06:00", "07:00", "08:00", "09:00"])),
            fila(
                6,
                &con(
                    &horas("2026-12-17", ["06:00", "07:00", "08:00", "09:00"]),
                    &[(Destino::Folio, "F-2")],
                ),
            ),
            // El folio, la unidad y el operador se comparan sin mayúsculas ni acentos.
            fila(
                7,
                &con(
                    &horas(HOY, ["10:00", "11:00", "12:00", "2026-12-16 23:00"]),
                    &[
                        (Destino::Folio, "f-1"),
                        (Destino::Unidad, "b-201"),
                        (Destino::Operador, "JUAN PEREZ"),
                    ],
                ),
            ),
        ],
        contexto(),
    );
    assert_eq!(errores(&revision), []);
    let viajes: Vec<(&str, Vec<i64>)> = revision
        .viajes
        .iter()
        .map(|v| {
            (
                v.folio.as_str(),
                v.tramos.iter().map(|t| t.0).collect::<Vec<_>>(),
            )
        })
        .collect();
    assert_eq!(viajes, [("F-1", vec![1, 2]), ("F-2", vec![1])]);
    assert_eq!(
        revision.filas[2].fila.valores[&Destino::TramoNumero],
        "2",
        "la vista previa dice el número que le tocó"
    );
}

#[test]
fn r11_el_operador_tiene_que_ser_uno_activo_del_cliente() {
    for (nombre, codigo) in [
        ("Nadie", "operador_desconocido"),
        ("Beto Baja", "operador_inactivo"),
        ("Luis Mora", "operador_ambiguo"),
        ("Ana Ruiz", "operador_distinto"),
    ] {
        let revision = revisar_filas(&[fila(2, &[(Destino::Operador, nombre)])], contexto());
        assert_eq!(errores(&revision), [(2, "operador", codigo)], "{nombre}");
        assert_eq!(estados(&revision), [Estado::ConErrores]);
    }
}

#[test]
fn r16_la_ficha_de_una_unidad_no_se_contradice_ni_se_completa() {
    let revisar_con = |cambios: &[(Destino, &str)]| revisar_filas(&[fila(2, cambios)], contexto());
    // Otra forma de escribir lo mismo no es una contradicción.
    let igual = revisar_con(&[
        (Destino::Placas, "abc1234"),
        (Destino::IdEquipos, "gps2"),
        (Destino::Telefono, "4771112233"),
    ]);
    assert_eq!(errores(&igual), []);
    let distinta = revisar_con(&[
        (Destino::Placas, "XYZ-99-99"),
        (Destino::IdEquipos, "GPS9"),
        (Destino::Telefono, "4779999999"),
    ]);
    assert_eq!(
        errores(&distinta),
        ["placas", "id_equipos", "telefono"].map(|campo| (2, campo, "ficha_distinta"))
    );
    assert_eq!(
        errores(&revisar_con(&[(Destino::Unidad, "B-204")])),
        [(2, "unidad", "unidad_inactiva")]
    );
    assert_eq!(
        errores(&revisar_con(&[(Destino::Unidad, "B-203")])),
        [(2, "operador", "unidad_sin_operador")]
    );
    let mut vacia = contexto();
    vacia.unidades[0].placas = None;
    let revision = revisar_filas(&[fila(2, &[(Destino::Placas, "XYZ")])], vacia);
    assert_eq!(errores(&revision), []);
    assert_eq!(
        hallazgos(&revision, false),
        [(2, "placas", "dato_sin_guardar")]
    );
}

#[test]
fn r16_una_unidad_nueva_se_crea_una_vez_y_es_la_misma_en_todas_sus_filas() {
    let nueva = |numero, folio, placas, dia| {
        fila(
            numero,
            &con(
                &horas(dia, ["06:00", "07:00", "08:00", "09:00"]),
                &[
                    (Destino::Folio, folio),
                    (Destino::Unidad, "N-900"),
                    (Destino::Placas, placas),
                ],
            ),
        )
    };
    let revision = revisar_filas(
        &[
            nueva(2, "F-1", "", "2026-12-17"),
            nueva(3, "F-2", "QRO-1", "2026-12-18"),
        ],
        contexto(),
    );
    assert_eq!(errores(&revision), []);
    assert_eq!(hallazgos(&revision, false), [(2, "unidad", "unidad_nueva")]);
    assert_eq!(
        revision.unidades,
        [UnidadPorCrear {
            economico: "N-900".to_owned(),
            placas: Some("QRO-1".to_owned()),
            equipos: None,
            operador_id: JUAN,
        }]
    );
    assert!(
        revision
            .viajes
            .iter()
            .all(|v| v.unidad == UnidadDelViaje::PorCrear(0))
    );
    let distintas = revisar_filas(
        &[
            nueva(2, "F-1", "QRO-1", "2026-12-17"),
            nueva(3, "F-2", "QRO-2", "2026-12-18"),
        ],
        contexto(),
    );
    assert_eq!(
        errores(&distintas),
        [
            (2, "placas", "datos_distintos"),
            (3, "placas", "datos_distintos")
        ]
    );
}

#[test]
fn r11_un_folio_con_otra_unidad_u_otra_fecha_es_error_en_todas_sus_filas() {
    let revision = revisar_filas(
        &[
            fila(2, &[]),
            fila(
                3,
                &[(Destino::Unidad, "B-202"), (Destino::Operador, "Ana Ruiz")],
            ),
            fila(
                4,
                &[
                    (Destino::Folio, "F-9"),
                    (Destino::FechaInicio, "2026-12-20"),
                ],
            ),
        ],
        contexto(),
    );
    assert_eq!(
        errores(&revision),
        [
            (2, "folio", "folio_repetido"),
            (3, "folio", "folio_repetido")
        ]
    );
}

#[test]
fn r13_un_tramo_repetido_es_error_aunque_cambie_la_ruta() {
    let revision = revisar_filas(
        &[
            fila(2, &[(Destino::TramoNumero, "1"), (Destino::Ruta, "A")]),
            // Sin número le toca el 1.
            fila(3, &[(Destino::Ruta, "B")]),
        ],
        contexto(),
    );
    assert_eq!(
        errores(&revision),
        [
            (2, "tramo_numero", "tramo_repetido"),
            (3, "tramo_numero", "tramo_repetido")
        ]
    );
}

#[test]
fn r13_un_tramo_que_ya_esta_se_omite_y_uno_nuevo_amplia_el_viaje() {
    let mut contexto = contexto();
    contexto.viajes = vec![guardado(vec![programado(1, HOY, "06:00", "10:00")])];
    // La fila repetida choca con su propio viaje guardado y no es un error.
    contexto.ocupados = vec![Ocupado {
        viaje_id: 900,
        unidad_id: 201,
        operador_id: Some(JUAN),
        ocupacion: Ocupacion {
            desde: segundos_de("2026-12-16T06:00:00-06:00").unwrap(),
            hasta: segundos_de("2026-12-16T10:00:00-06:00").unwrap(),
            completa: true,
        },
    }];
    let filas = [
        // Ya importado: sus horas pasadas o cambiadas no se revisan.
        fila(
            2,
            &con(
                &horas(HOY, ["20:00", "07:00", "08:00", "09:00"]),
                &[(Destino::TramoNumero, "1")],
            ),
        ),
        fila(
            3,
            &con(
                &horas(HOY, ["11:00", "12:00", "13:00", "2026-12-17 08:00"]),
                &[(Destino::TramoNumero, "2")],
            ),
        ),
    ];
    let revision = revisar_filas(&filas, contexto.clone());
    assert_eq!(errores(&revision), []);
    assert_eq!(estados(&revision), [Estado::Omitida, Estado::Nueva]);
    assert_eq!(
        hallazgos(&revision, false),
        [(2, "tramo_numero", "ya_importado")]
    );
    let viaje = &revision.viajes[0];
    assert_eq!(viaje.existente, Some((900, dia(HOY), Some(dia(HOY)))));
    assert_eq!(viaje.tramos.len(), 1);
    assert_eq!(viaje.fechas, (dia(HOY), dia("2026-12-17")));

    // Con un error de captura, la fila omitida sigue siendo un error.
    let mala = [fila(
        2,
        &[(Destino::TramoNumero, "1"), (Destino::CitaCarga, "x")],
    )];
    let revision = revisar_filas(&mala, contexto.clone());
    assert_eq!(estados(&revision), [Estado::ConErrores]);

    // El viaje ya empezó: lo importado se omite y lo nuevo es error.
    contexto.viajes[0].planificado = false;
    let revision = revisar_filas(&filas, contexto.clone());
    assert_eq!(estados(&revision), [Estado::Omitida, Estado::ConErrores]);
    assert_eq!(errores(&revision), [(3, "folio", "viaje_no_planificado")]);
}

#[test]
fn r13_lo_que_esta_en_la_papelera_no_se_restaura_ni_se_amplia() {
    let mut eliminado = guardado(vec![programado(1, HOY, "06:00", "10:00")]);
    eliminado.en_papelera = true;
    eliminado.tramos[0].en_papelera = true;
    let mut contexto = contexto();
    contexto.viajes = vec![eliminado];
    let filas = [
        fila(2, &[(Destino::TramoNumero, "1")]),
        fila(3, &[(Destino::TramoNumero, "2")]),
    ];
    let revision = revisar_filas(&filas, contexto.clone());
    assert_eq!(estados(&revision), [Estado::Omitida, Estado::ConErrores]);
    assert_eq!(
        hallazgos(&revision, false),
        [(2, "tramo_numero", "en_papelera")]
    );
    assert_eq!(errores(&revision), [(3, "folio", "viaje_en_papelera")]);
    // El mismo folio en otra unidad sí es otro viaje.
    let otra = [fila(
        2,
        &[(Destino::Unidad, "B-202"), (Destino::Operador, "Ana Ruiz")],
    )];
    let revision = revisar_filas(&otra, contexto.clone());
    assert_eq!(estados(&revision), [Estado::Nueva]);
    assert_eq!(revision.viajes[0].existente, None);

    // Un tramo eliminado de un viaje vigente tampoco vuelve.
    contexto.viajes[0].en_papelera = false;
    let revision = revisar_filas(&filas[..1], contexto);
    assert_eq!(estados(&revision), [Estado::Omitida]);
}

#[test]
fn r13_el_folio_de_otro_viaje_vigente_es_error() {
    let mut contexto = contexto();
    contexto.viajes = vec![guardado(vec![programado(1, HOY, "06:00", "10:00")])];
    let otra_unidad = fila(
        2,
        &[(Destino::Unidad, "B-202"), (Destino::Operador, "Ana Ruiz")],
    );
    let otra_fecha = fila(
        2,
        &horas("2026-12-20", ["06:00", "07:00", "08:00", "09:00"]),
    );
    for fila in [otra_unidad, otra_fecha] {
        let revision = revisar_filas(&[fila], contexto.clone());
        assert_eq!(errores(&revision), [(2, "folio", "folio_repetido")]);
    }
}

#[test]
fn r13_un_despacho_suelto_o_eliminado_con_la_misma_clave_es_error() {
    let mut contexto = contexto();
    for en_papelera in [false, true] {
        contexto.despachos = HashMap::from([(
            ClaveDeDespacho {
                unidad_id: 201,
                folio: clave("F-1"),
                fecha: dia(HOY),
                tramo: 1,
            },
            en_papelera,
        )]);
        let revision = revisar_filas(&[fila(2, &[])], contexto.clone());
        assert_eq!(errores(&revision), [(2, "folio", "despacho_existente")]);
    }
}

/// Los mismos casos de la 13 y la 15, ahora como filas de un libro.
#[test]
fn r12_casos_de_programacion_compartidos_con_el_portal_y_la_web() {
    let archivo: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/programacion/casos.json"
    ))
    .unwrap();
    let mut revisados = 0;
    for caso in archivo["casos"].as_array().unwrap() {
        if !caso["guardados"].is_null() {
            continue;
        }
        revisados += 1;
        let mut contexto = contexto();
        contexto.hoy = dia(caso["hoy"].as_str().unwrap());
        let leidas: Vec<FilaLeida> = (1..)
            .zip(caso["tramos"].as_array().unwrap())
            .map(|(numero, tramo)| {
                let texto = |campo: &str| tramo[campo].as_str().unwrap_or_default().to_owned();
                // El libro no trae zonas: el horario va en hora de México.
                let hora = |campo: &str| {
                    segundos_de(texto(campo).trim()).map_or_else(String::new, |instante| {
                        crate::domain::horarios::texto_cdmx(instante)[..19].replace('T', " ")
                    })
                };
                let regreso = if tramo["requiere_regreso_origen"] == true {
                    "sí"
                } else {
                    "no"
                };
                let campos = [
                    (Destino::Origen, texto("origen")),
                    (Destino::Destino, texto("destino")),
                    (Destino::SalidaPatio, hora("salida_patio")),
                    (Destino::CitaCarga, hora("cita_carga")),
                    (Destino::SalidaCarga, hora("salida_carga")),
                    (Destino::DescargaProgramada, hora("descarga_programada")),
                    (Destino::RequiereRegresoOrigen, regreso.to_owned()),
                    (
                        Destino::RegresoOrigenProgramado,
                        hora("regreso_origen_programado"),
                    ),
                ];
                let cambios: Vec<(Destino, &str)> =
                    campos.iter().map(|(d, t)| (*d, t.as_str())).collect();
                fila(numero, &cambios)
            })
            .collect();
        let revision = revisar_filas(&leidas, contexto);
        let nombre = caso["nombre"].as_str().unwrap();
        let primero = errores(&revision)
            .first()
            .map(|(fila, campo, _)| format!("tramos[{fila}].{campo}"));
        assert_eq!(
            primero.as_deref(),
            caso["error"]["campo"].as_str(),
            "{nombre}: {:?}",
            errores(&revision)
        );
    }
    assert!(revisados >= 25, "{revisados}");
}

#[test]
fn r12_un_tramo_intercalado_no_pisa_al_que_ya_estaba() {
    let mut contexto = contexto();
    contexto.viajes = vec![guardado(vec![
        programado(1, HOY, "06:00", "10:00"),
        programado(3, HOY, "18:00", "20:00"),
    ])];
    let intercalar = |horario: [&str; 4]| {
        let filas = [fila(
            2,
            &con(&horas(HOY, horario), &[(Destino::TramoNumero, "2")]),
        )];
        let revision = revisar_filas(&filas, contexto.clone());
        errores(&revision)
    };
    assert_eq!(intercalar(["11:00", "12:00", "13:00", "17:59"]), []);
    assert_eq!(
        intercalar(["11:00", "12:00", "13:00", "18:00"]),
        [(2, "descarga_programada", "orden_tramos")]
    );
    assert_eq!(
        intercalar(["10:00", "12:00", "13:00", "14:00"]),
        [(2, "salida_patio", "orden_tramos")]
    );
}

#[test]
fn r12_caben_20_tramos_y_el_21_es_error_en_cada_fila_nueva() {
    let tramos = |cuantos: u32| -> Vec<FilaLeida> {
        (1..=cuantos)
            .map(|n| {
                let hora = |minuto: u32| format!("2026-12-17 {:02}:{minuto:02}", n - 1);
                let h = [hora(0), hora(10), hora(20), hora(30)];
                fila(n, &horas("2026-12-17", h.each_ref().map(String::as_str)))
            })
            .collect()
    };
    assert_eq!(errores(&revisar_filas(&tramos(20), contexto())), []);
    let pasado = errores(&revisar_filas(&tramos(21), contexto()));
    assert_eq!(pasado.len(), 21);
    assert!(pasado.iter().all(|e| e.2 == "demasiados_tramos"));
}

#[test]
fn r12_empalmes_con_lo_guardado_por_unidad_y_por_operador() {
    let ocupado = |unidad_id, operador_id, completa| {
        let mut contexto = contexto();
        contexto.ocupados = vec![Ocupado {
            viaje_id: 77,
            unidad_id,
            operador_id,
            ocupacion: Ocupacion {
                desde: segundos_de("2026-12-16T20:00:00-06:00").unwrap(),
                hasta: segundos_de("2026-12-17T02:00:00-06:00").unwrap(),
                completa,
            },
        }];
        contexto
    };
    // Termina a las 20:00, justo cuando empieza el otro: no se empalman.
    let justo = fila(2, &[]);
    let revision = revisar_filas(std::slice::from_ref(&justo), ocupado(201, None, true));
    assert_eq!(errores(&revision), []);
    let tarde = fila(2, &[(Destino::DescargaProgramada, "20:01")]);
    for (contexto, esperado) in [
        (ocupado(201, None, true), Some(("unidad", "empalme_unidad"))),
        // De un vecino heredado incompleto se conoce solo el día.
        (
            ocupado(201, None, false),
            Some(("unidad", "empalme_unidad")),
        ),
        (
            ocupado(999, Some(JUAN), true),
            Some(("operador", "empalme_operador")),
        ),
        (ocupado(999, Some(ANA), true), None),
        // Un vecino sin operador solo se compara por unidad.
        (ocupado(999, None, true), None),
    ] {
        let revision = revisar_filas(std::slice::from_ref(&tarde), contexto);
        let esperado: Vec<_> = esperado
            .map(|(campo, codigo)| (2, campo, codigo))
            .into_iter()
            .collect();
        assert_eq!(errores(&revision), esperado);
    }
}

#[test]
fn r12_empalmes_entre_viajes_del_mismo_archivo_en_ambas_filas() {
    let otro = |folio, unidad, operador| {
        fila(
            9,
            &con(
                &horas(HOY, ["19:00", "19:10", "19:20", "2026-12-17 01:00"]),
                &[
                    (Destino::Folio, folio),
                    (Destino::Unidad, unidad),
                    (Destino::Operador, operador),
                ],
            ),
        )
    };
    let revision = revisar_filas(
        &[fila(2, &[]), otro("F-2", "B-201", "Juan Pérez")],
        contexto(),
    );
    assert_eq!(
        errores(&revision),
        [
            (2, "unidad", "empalme_unidad"),
            (9, "unidad", "empalme_unidad")
        ]
    );
    assert!(
        revision.filas[0].fila.hallazgos[0]
            .mensaje
            .contains("el viaje de la fila 9")
    );
    // Una unidad nueva con el operador de la otra.
    let revision = revisar_filas(
        &[fila(2, &[]), otro("F-2", "N-900", "Juan Pérez")],
        contexto(),
    );
    assert_eq!(
        errores(&revision),
        [
            (2, "operador", "empalme_operador"),
            (9, "operador", "empalme_operador")
        ]
    );
    let revision = revisar_filas(
        &[fila(2, &[]), otro("F-2", "B-202", "Ana Ruiz")],
        contexto(),
    );
    assert_eq!(errores(&revision), []);
}

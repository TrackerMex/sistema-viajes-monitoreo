//! Qué columna es cada dato (R7, R8 y R10).
//!
//! Los alias del PHP solo sugieren. Al importar, cada dato queda unido a una
//! columna concreta: si un encabezado no está o se repite, se pide corregirlo
//! en vez de tomar la primera coincidencia.

use std::collections::{BTreeMap, BTreeSet};

use super::{Destino, FICHAS};
use crate::domain::roles::campo_reservado_a_monitoreo;

/// Mínimo de datos reconocidos para tomar una fila como encabezados.
const MINIMO_DE_COINCIDENCIAS: usize = 3;

/// El orden fijo de una hoja sin encabezados. En esos libros siguen el cliente
/// y el lector responsable, que no se leen: el cliente lo elige el admin.
pub const ORDEN_FIJO: [(Destino, &str); 13] = [
    (Destino::FechaInicio, "Fecha"),
    (Destino::Unidad, "Unidad"),
    (Destino::Placas, "Placas"),
    (Destino::IdEquipos, "Id equipos"),
    (Destino::Operador, "Operador"),
    (Destino::Telefono, "Teléfono"),
    (Destino::Ruta, "Ruta"),
    (Destino::Origen, "Origen"),
    (Destino::Destino, "Destino"),
    (Destino::SalidaPatio, "Salida programada"),
    (Destino::CitaCarga, "Carga programada"),
    (Destino::SalidaCarga, "Salida carga programada"),
    (Destino::DescargaProgramada, "Descarga programada"),
];

/// Minúsculas sin acentos, con todo lo demás como un solo espacio
/// (`normalizeImportHeader` del PHP).
pub fn normalizar(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    for c in texto.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            // Acentos escritos como carácter combinado.
            '\u{300}'..='\u{36f}' => continue,
            otro => otro,
        };
        if c.is_ascii_alphanumeric() {
            salida.push(c);
        } else if !salida.is_empty() && !salida.ends_with(' ') {
            salida.push(' ');
        }
    }
    salida.truncate(salida.trim_end().len());
    salida
}

/// `frase` aparece en `texto` como palabras completas: «carga programada» no
/// está en «descarga programada».
fn contiene_palabras(texto: &str, frase: &str) -> bool {
    !frase.is_empty() && format!(" {texto} ").contains(&format!(" {frase} "))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Coincidencia {
    /// El encabezado contiene un alias de estos caracteres.
    Parcial(usize),
    Exacta,
}

fn coincidencia(encabezado: &str, ficha: &super::Ficha) -> Option<Coincidencia> {
    let (_, clave, nombre, alias) = ficha;
    let nombres = [normalizar(clave), normalizar(nombre)];
    nombres
        .iter()
        .map(String::as_str)
        .chain(alias.iter().copied())
        .filter_map(|alias| {
            if encabezado == alias {
                Some(Coincidencia::Exacta)
            } else if contiene_palabras(encabezado, alias) {
                Some(Coincidencia::Parcial(alias.len()))
            } else {
                None
            }
        })
        .max()
}

/// El dato que nombra un encabezado ya normalizado. `None` si no nombra
/// ninguno, si puede ser más de uno («Salida») o si es algo que registra
/// monitoreo («Salida de patio real»).
fn reconocer(encabezado: &str) -> Option<(Destino, Coincidencia)> {
    if ["real", "reales", "monitoreo"]
        .iter()
        .any(|palabra| contiene_palabras(encabezado, palabra))
    {
        return None;
    }
    let mut posibles: Vec<(Destino, Coincidencia)> = FICHAS
        .iter()
        .filter_map(|ficha| Some((ficha.0, coincidencia(encabezado, ficha)?)))
        .collect();
    posibles.sort_by_key(|(_, c)| std::cmp::Reverse(*c));
    match posibles[..] {
        [primero, segundo, ..] if primero.1 == segundo.1 => None,
        [primero, ..] => Some(primero),
        [] => None,
    }
}

/// Cuántos datos distintos parece nombrar una fila. Aquí «Salida» sí cuenta:
/// no se sabe cuál es, pero es un encabezado.
fn datos_reconocidos<'a>(celdas: impl Iterator<Item = &'a str>) -> usize {
    let mut vistos = BTreeSet::new();
    for celda in celdas {
        let celda = normalizar(celda);
        // Un texto largo es una nota, no un encabezado.
        if celda.is_empty() || celda.len() > 60 {
            continue;
        }
        let mejor = FICHAS
            .iter()
            .filter_map(|ficha| Some((coincidencia(&celda, ficha)?, ficha.0)))
            .filter(|(_, destino)| !vistos.contains(destino))
            .max_by_key(|(coincidencia, _)| *coincidencia);
        if let Some((_, destino)) = mejor {
            vistos.insert(destino);
        }
    }
    vistos.len()
}

/// Elige la fila de encabezados: la que más datos distintos nombra, con un
/// mínimo de tres y, en empate, la primera (R8).
#[derive(Debug, Default)]
pub struct Detector {
    mejor: Option<(usize, u32)>,
}

impl Detector {
    /// Las filas van en orden.
    pub fn ver<'a>(&mut self, fila: u32, celdas: impl Iterator<Item = &'a str>) {
        let datos = datos_reconocidos(celdas);
        if datos >= MINIMO_DE_COINCIDENCIAS && self.mejor.is_none_or(|(mejor, _)| datos > mejor) {
            self.mejor = Some((datos, fila));
        }
    }

    pub fn fila(&self) -> Option<u32> {
        self.mejor.map(|(_, fila)| fila)
    }
}

/// Una columna con su encabezado tal como está en el archivo.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Columna {
    /// Desde 1.
    pub numero: u32,
    pub encabezado: String,
}

/// El dato sugerido para cada columna. Si dos columnas nombran igual de bien el
/// mismo dato, no se sugiere ninguna.
pub fn sugerir(columnas: &[Columna]) -> Vec<Option<Destino>> {
    let reconocidas: Vec<Option<(Destino, Coincidencia)>> = columnas
        .iter()
        .map(|columna| reconocer(&normalizar(&columna.encabezado)))
        .collect();
    reconocidas
        .iter()
        .enumerate()
        .map(|(i, reconocida)| {
            let (destino, coincidencia) = (*reconocida)?;
            let disputada = reconocidas.iter().enumerate().any(|(j, otra)| {
                i != j && otra.is_some_and(|(otro, suya)| otro == destino && suya >= coincidencia)
            });
            (!disputada).then_some(destino)
        })
        .collect()
}

/// Por qué no se puede usar un mapeo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FallaDeMapeo {
    Desconocido,
    Reservado,
    Vacio,
    Largo,
    Ausente,
    Repetido,
    ColumnaDistinta,
    DosVeces,
    SinColumna,
    SinMapeo,
}

impl FallaDeMapeo {
    pub fn regla(self) -> &'static str {
        match self {
            Self::Desconocido => "no es un dato que se pueda importar",
            Self::Reservado => "lo registra monitoreo y no se puede importar",
            Self::Vacio => "necesita el nombre de una columna",
            Self::Largo => "el encabezado debe tener como máximo 255 caracteres",
            Self::Ausente => "esa columna no está en la hoja; elige otra",
            Self::Repetido => "ese encabezado se repite en la hoja; indica cuál columna es",
            Self::ColumnaDistinta => "esa columna ya tiene otro encabezado; vuelve a elegirla",
            Self::DosVeces => "esa columna ya está asignada a otro dato",
            Self::SinColumna => "falta asignarle una columna",
            Self::SinMapeo => "indica también su encabezado en el mapeo",
        }
    }
}

/// Un dato que no se puede mapear, con la clave que se recibió.
pub type ErrorDeMapeo = (String, FallaDeMapeo);

/// El destino de una clave del mapeo, o por qué no se admite.
pub fn leer_destino(clave: &str) -> Result<Destino, ErrorDeMapeo> {
    Destino::desde_clave(clave).ok_or_else(|| {
        let falla = if campo_reservado_a_monitoreo(clave) || es_de_monitoreo(clave) {
            FallaDeMapeo::Reservado
        } else {
            FallaDeMapeo::Desconocido
        };
        (clave.to_owned(), falla)
    })
}

/// Lo que además de los campos reservados del portal registra Tracker.
fn es_de_monitoreo(clave: &str) -> bool {
    clave.ends_with("_real")
        || clave.starts_with("gps_")
        || clave.starts_with("incidencia")
        || matches!(
            clave,
            "estado" | "usuario" | "usuario_id" | "rol" | "autor" | "cliente" | "cliente_id"
        )
}

/// Cada correspondencia suelta, sin la hoja: clave conocida y permitida,
/// encabezado escrito de hasta 255 caracteres y ningún destino dos veces.
/// Es lo que se exige al **guardar** una plantilla, que puede quedar
/// incompleta (enmienda del 2026-12-17, design §4).
pub fn revisar_correspondencias(
    mapeo: &BTreeMap<String, String>,
) -> Result<BTreeMap<Destino, String>, ErrorDeMapeo> {
    let mut revisado = BTreeMap::new();
    for (clave, encabezado) in mapeo {
        let destino = leer_destino(clave)?;
        let encabezado = encabezado.trim();
        let falla = if encabezado.is_empty() {
            FallaDeMapeo::Vacio
        } else if encabezado.chars().count() > 255 {
            FallaDeMapeo::Largo
        } else if revisado.insert(destino, encabezado.to_owned()).is_some() {
            FallaDeMapeo::DosVeces
        } else {
            continue;
        };
        return Err((clave.clone(), falla));
    }
    Ok(revisado)
}

/// Las correspondencias de una petición de vista previa o confirmación: las
/// de `revisar_correspondencias` y, además, todos los destinos obligatorios
/// asignados. Sin alguno, «falta asignarle una columna» con su clave.
pub fn revisar_mapeo(
    mapeo: &BTreeMap<String, String>,
) -> Result<BTreeMap<Destino, String>, ErrorDeMapeo> {
    let revisado = revisar_correspondencias(mapeo)?;
    if let Some(falta) = Destino::todos().find(|d| d.obligatorio() && !revisado.contains_key(d)) {
        return Err((falta.clave().to_owned(), FallaDeMapeo::SinColumna));
    }
    Ok(revisado)
}

/// Cada dato con su número de columna en esta hoja. `elegidas` decide entre dos
/// columnas con el mismo encabezado, y solo vale si ese encabezado sigue ahí.
pub fn resolver(
    columnas: &[Columna],
    mapeo: &BTreeMap<Destino, String>,
    elegidas: &BTreeMap<Destino, u32>,
) -> Result<BTreeMap<Destino, u32>, ErrorDeMapeo> {
    let error = |destino: Destino, falla| Err((destino.clave().to_owned(), falla));
    if let Some(sin) = elegidas.keys().find(|d| !mapeo.contains_key(d)) {
        return error(*sin, FallaDeMapeo::SinMapeo);
    }
    let mut resueltas: BTreeMap<Destino, u32> = BTreeMap::new();
    for (destino, encabezado) in mapeo {
        let igual = |columna: &&Columna| columna.encabezado.trim() == encabezado;
        let numero = if let Some(numero) = elegidas.get(destino) {
            match columnas.iter().find(|c| c.numero == *numero) {
                None => return error(*destino, FallaDeMapeo::Ausente),
                Some(columna) if !igual(&columna) => {
                    return error(*destino, FallaDeMapeo::ColumnaDistinta);
                }
                Some(columna) => columna.numero,
            }
        } else {
            let mut iguales: Vec<&Columna> = columnas.iter().filter(igual).collect();
            if iguales.is_empty() {
                // Una plantilla sigue sirviendo si solo cambió un acento o una
                // mayúscula del encabezado.
                let buscado = normalizar(encabezado);
                iguales = columnas
                    .iter()
                    .filter(|c| !buscado.is_empty() && normalizar(&c.encabezado) == buscado)
                    .collect();
            }
            match iguales[..] {
                [] => return error(*destino, FallaDeMapeo::Ausente),
                [unica] => unica.numero,
                _ => return error(*destino, FallaDeMapeo::Repetido),
            }
        };
        if resueltas.values().any(|otra| *otra == numero) {
            return error(*destino, FallaDeMapeo::DosVeces);
        }
        resueltas.insert(*destino, numero);
    }
    Ok(resueltas)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod pruebas {
    use super::*;

    fn columnas(encabezados: &[&str]) -> Vec<Columna> {
        (1..)
            .zip(encabezados)
            .map(|(numero, encabezado)| Columna {
                numero,
                encabezado: (*encabezado).to_owned(),
            })
            .collect()
    }

    fn completo() -> BTreeMap<String, String> {
        Destino::todos()
            .filter(|d| d.obligatorio())
            .map(|d| (d.clave().to_owned(), d.nombre().to_owned()))
            .collect()
    }

    #[test]
    fn r10_se_compara_sin_acentos_mayusculas_ni_signos() {
        assert_eq!(normalizar("  Teléfono(s) "), "telefono s");
        assert_eq!(normalizar("SALIDA_PATIO"), "salida patio");
        assert_eq!(normalizar("Tele\u{301}fono"), "telefono");
        assert_eq!(normalizar("¿…?"), "");
    }

    #[test]
    fn r10_sugiere_por_alias_y_no_adivina_lo_ambiguo() {
        let sugeridas = |encabezados: &[&str]| -> Vec<Option<&'static str>> {
            sugerir(&columnas(encabezados))
                .into_iter()
                .map(|d| d.map(Destino::clave))
                .collect()
        };
        assert_eq!(
            sugeridas(&["Pedido", "ECO", "Chofer", "Descarga programada", "GPS"]),
            [
                Some("folio"),
                Some("unidad"),
                Some("operador"),
                Some("descarga_programada"),
                Some("id_equipos")
            ]
        );
        // «Salida» es alias del origen y de la salida de patio.
        assert_eq!(sugeridas(&["Salida"]), [None]);
        assert_eq!(sugeridas(&["Folio", "Folio"]), [None, None]);
        // Una coincidencia exacta le gana a una parcial.
        assert_eq!(
            sugeridas(&["Fecha", "Fecha de captura"]),
            [Some("fecha_inicio"), None]
        );
        assert_eq!(
            sugeridas(&["Salida patio real", "Operador de monitoreo"]),
            [None, None]
        );
        // Las claves y los nombres de los 20 datos se reconocen a sí mismos.
        for destino in Destino::todos() {
            let propia = sugeridas(&[destino.clave()]);
            if propia != [Some(destino.clave())] {
                panic!("{}: {propia:?}", destino.clave());
            }
        }
        assert_eq!(
            sugeridas(&ORDEN_FIJO.map(|(_, nombre)| nombre)),
            ORDEN_FIJO.map(|(destino, _)| Some(destino.clave()))
        );
    }

    #[test]
    fn r8_la_fila_de_encabezados_es_la_de_mas_datos_distintos() {
        let detectar = |filas: &[&[&str]]| {
            let mut detector = Detector::default();
            for (numero, fila) in (1..).zip(filas) {
                detector.ver(numero, fila.iter().copied());
            }
            detector.fila()
        };
        assert_eq!(
            detectar(&[
                &["Programación de viajes"],
                &["Folio", "Unidad", "Operador", "Origen"],
                &["A-1", "B-201", "Juan Pérez", "León"],
            ]),
            Some(2)
        );
        // Repetir el mismo dato no suma.
        assert_eq!(detectar(&[&["Folio", "Folio", "Folio", "Unidad"]]), None);
        // En empate, la primera.
        let iguales: &[&str] = &["Folio", "Unidad", "Operador"];
        assert_eq!(detectar(&[iguales, iguales]), Some(1));
    }

    #[test]
    fn r10_un_mapeo_no_admite_campos_reservados_repetidos_ni_faltantes() {
        assert_eq!(revisar_mapeo(&completo()).unwrap().len(), 10);
        let con = |clave: &str, encabezado: &str| {
            let mut mapeo = completo();
            mapeo.insert(clave.to_owned(), encabezado.to_owned());
            revisar_mapeo(&mapeo).unwrap_err()
        };
        for reservada in [
            "salida_patio_real",
            "cita_carga_real",
            "vacio_real",
            "gps_estado",
            "gps_timestamp",
            "operador_monitoreo",
            "estado",
            "cliente_id",
            "usuario",
            "incidencias",
        ] {
            assert_eq!(
                con(reservada, "X"),
                (reservada.to_owned(), FallaDeMapeo::Reservado)
            );
        }
        assert_eq!(con("color", "X").1, FallaDeMapeo::Desconocido);
        assert_eq!(con("ruta", "  ").1, FallaDeMapeo::Vacio);
        assert_eq!(con("ruta", &"x".repeat(256)).1, FallaDeMapeo::Largo);
        // `fecha` es la clave vieja de `fecha_inicio`.
        assert_eq!(con("fecha", "X").1, FallaDeMapeo::DosVeces);
        let mut falta = completo();
        falta.remove("cita_carga");
        assert_eq!(
            revisar_mapeo(&falta).unwrap_err(),
            ("cita_carga".to_owned(), FallaDeMapeo::SinColumna)
        );
    }

    #[test]
    fn r10_una_correspondencia_suelta_se_puede_guardar_pero_no_usar_sin_corregir() {
        // Guardar una plantilla incompleta (enmienda del 2026-12-17): la
        // correspondencia suelta es válida, sin exigir obligatorios...
        let parcial: BTreeMap<String, String> = [("unidad".to_owned(), "Unidad".to_owned())]
            .into_iter()
            .collect();
        let guardada = revisar_correspondencias(&parcial).unwrap();
        assert_eq!(guardada.len(), 1);
        assert_eq!(guardada[&Destino::Unidad], "Unidad");
        // ...pero usar ese mapeo en una vista previa sigue exigiendo los
        // obligatorios y nombra el primero que falta.
        assert_eq!(
            revisar_mapeo(&parcial).unwrap_err(),
            ("folio".to_owned(), FallaDeMapeo::SinColumna)
        );
    }

    #[test]
    fn r10_cada_dato_queda_unido_a_una_sola_columna() {
        let hoja = columnas(&["Folio", "Salida", "Salida", "Operador"]);
        let mapeo = |pares: &[(Destino, &str)]| -> BTreeMap<Destino, String> {
            pares.iter().map(|(d, e)| (*d, (*e).to_owned())).collect()
        };
        let sin = BTreeMap::new();
        let folio = mapeo(&[(Destino::Folio, "folio")]);
        assert_eq!(
            resolver(&hoja, &folio, &sin).unwrap(),
            BTreeMap::from([(Destino::Folio, 1)])
        );
        let salida = mapeo(&[(Destino::SalidaPatio, "Salida")]);
        assert_eq!(
            resolver(&hoja, &salida, &sin).unwrap_err().1,
            FallaDeMapeo::Repetido
        );
        let elegida = BTreeMap::from([(Destino::SalidaPatio, 3)]);
        assert_eq!(resolver(&hoja, &salida, &elegida).unwrap(), elegida);
        for (numero, falla) in [
            (1, FallaDeMapeo::ColumnaDistinta),
            (9, FallaDeMapeo::Ausente),
        ] {
            let elegida = BTreeMap::from([(Destino::SalidaPatio, numero)]);
            assert_eq!(resolver(&hoja, &salida, &elegida).unwrap_err().1, falla);
        }
        assert_eq!(
            resolver(&hoja, &mapeo(&[(Destino::Ruta, "Carril")]), &sin)
                .unwrap_err()
                .1,
            FallaDeMapeo::Ausente
        );
        let doble = mapeo(&[(Destino::Folio, "Folio"), (Destino::Ruta, "Folio")]);
        assert_eq!(
            resolver(&hoja, &doble, &sin).unwrap_err().1,
            FallaDeMapeo::DosVeces
        );
        assert_eq!(
            resolver(&hoja, &folio, &elegida).unwrap_err().1,
            FallaDeMapeo::SinMapeo
        );
    }
}

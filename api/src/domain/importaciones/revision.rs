//! Qué se importa de un libro y por qué no (R11–R13, R16; design §5).
//!
//! [`revisar`] no consulta nada: recibe las filas ya convertidas y lo que la
//! base sabe de sus folios, unidades y operadores. La vista previa y la
//! confirmación la llaman con los mismos datos y por eso deciden lo mismo.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::celdas::Fila;
use super::{Destino, Hallazgo};
use crate::domain::fechas::Fecha;
use crate::domain::horarios::{
    Ocupacion, TramoProgramado, fecha_local_cdmx, fechas_del_viaje, ocupacion_estimada, se_empalman,
};
use crate::domain::programacion::{
    DatosDeTramo, Falla, MAXIMO_DE_TRAMOS, OBLIGATORIO, limite_anterior, revisar_enlace,
    revisar_tramo,
};

/// Los avisos de una fila que se omite (R13).
pub const YA_IMPORTADO: &str = "ya_importado";
pub const EN_PAPELERA: &str = "en_papelera";

/// Un texto comparado sin mayúsculas, acentos ni espacios a los lados. La
/// calcula la base, con la misma regla de sus únicas.
pub type Clave = i64;

#[derive(Debug, Clone)]
pub struct UnidadConocida {
    pub id: i64,
    pub economico: Clave,
    pub activo: bool,
    pub placas: Option<String>,
    pub equipos: Option<String>,
    pub telefonos: Option<String>,
    pub operador_id: Option<i64>,
    pub version: String,
}

#[derive(Debug, Clone)]
pub struct OperadorConocido {
    pub id: i64,
    pub nombre: Clave,
    pub activo: bool,
    pub telefonos: Option<String>,
    pub version: String,
}

#[derive(Debug, Clone)]
pub struct TramoConocido {
    pub id: i64,
    pub en_papelera: bool,
    pub programado: TramoProgramado,
}

/// Un viaje del cliente con uno de los folios del libro, también en papelera.
#[derive(Debug, Clone)]
pub struct ViajeConocido {
    pub id: i64,
    pub folio: Clave,
    pub unidad_id: i64,
    pub fecha_inicio: Fecha,
    pub fecha_fin: Option<Fecha>,
    pub planificado: bool,
    pub en_papelera: bool,
    pub version: String,
    /// Por número, también los que están en la papelera.
    pub tramos: Vec<TramoConocido>,
}

impl ViajeConocido {
    fn vigentes(&self) -> impl Iterator<Item = &TramoProgramado> {
        self.tramos
            .iter()
            .filter(|t| !t.en_papelera)
            .map(|t| &t.programado)
    }

    fn ultimo_dia(&self) -> Fecha {
        self.fecha_fin.unwrap_or(self.fecha_inicio)
    }
}

/// La clave única de un despacho del cliente.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ClaveDeDespacho {
    pub unidad_id: i64,
    pub folio: Clave,
    pub fecha: Fecha,
    pub tramo: i64,
}

/// Un viaje activo de una de las unidades u operadores del libro.
#[derive(Debug, Clone)]
pub struct Ocupado {
    pub viaje_id: i64,
    pub unidad_id: i64,
    pub operador_id: Option<i64>,
    pub ocupacion: Ocupacion,
}

#[derive(Debug, Clone)]
pub struct Contexto {
    pub hoy: Fecha,
    /// La clave de cada folio, económico y operador del libro.
    pub claves: HashMap<String, Clave>,
    /// Las activas antes que las dadas de baja.
    pub unidades: Vec<UnidadConocida>,
    pub operadores: Vec<OperadorConocido>,
    pub viajes: Vec<ViajeConocido>,
    /// `true` si el despacho está en la papelera.
    pub despachos: HashMap<ClaveDeDespacho, bool>,
    pub ocupados: Vec<Ocupado>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    Nueva,
    Omitida,
    ConErrores,
}

#[derive(Debug, Clone)]
pub struct FilaRevisada {
    pub fila: Fila,
    pub estado: Estado,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnidadPorCrear {
    pub economico: String,
    pub placas: Option<String>,
    pub equipos: Option<String>,
    pub operador_id: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnidadDelViaje {
    Existente(i64),
    /// Posición en [`Revision::unidades`].
    PorCrear(usize),
}

/// Un viaje del libro que sí se importa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViajePorImportar {
    pub folio: String,
    pub unidad: UnidadDelViaje,
    pub operador_id: i64,
    /// El viaje planificado que recibe los tramos, con sus fechas de hoy.
    pub existente: Option<(i64, Fecha, Option<Fecha>)>,
    /// Las que dan todos sus tramos vigentes.
    pub fechas: (Fecha, Fecha),
    /// Solo los nuevos, por número.
    pub tramos: Vec<(i64, DatosDeTramo)>,
}

#[derive(Debug, Clone)]
pub struct Revision {
    /// En el orden del archivo.
    pub filas: Vec<FilaRevisada>,
    /// Lo que se daría de alta. Con algún error en las filas no se aplica.
    pub unidades: Vec<UnidadPorCrear>,
    pub viajes: Vec<ViajePorImportar>,
}

impl Revision {
    pub fn contar(&self, estado: Estado) -> usize {
        self.filas.iter().filter(|f| f.estado == estado).count()
    }
}

/// Lo que se sabe de una fila mientras se revisa.
#[derive(Default, Clone)]
struct Identidad {
    folio: Option<Clave>,
    economico: Option<Clave>,
    operador_id: Option<i64>,
}

/// Las filas de un mismo viaje: cliente, folio, económico y día de inicio.
struct Grupo {
    folio: Clave,
    economico: Clave,
    dia: Fecha,
    /// Posiciones, en el orden del archivo.
    filas: Vec<usize>,
    /// Las que son tramos nuevos.
    nuevas: Vec<usize>,
    existente: Option<usize>,
    ocupacion: Option<Ocupacion>,
    fechas: Option<(Fecha, Fecha)>,
}

fn palabras(texto: &str) -> BTreeSet<String> {
    texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|parte| !parte.is_empty())
        .map(str::to_uppercase)
        .collect()
}

/// `true` si lo del archivo ya está en la ficha, que puede tener más de uno.
fn misma_ficha(campo: Destino, archivo: &str, ficha: &str) -> bool {
    let junto = |texto: &str| -> String {
        texto
            .chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_uppercase)
            .collect()
    };
    match campo {
        // «477 111 2233» y «4771112233» son el mismo teléfono.
        Destino::Telefono => {
            let numero = junto(archivo);
            !numero.is_empty() && junto(ficha).contains(&numero)
        }
        Destino::IdEquipos => palabras(archivo).is_subset(&palabras(ficha)),
        _ => junto(archivo) == junto(ficha),
    }
}

struct Revisor<'a> {
    contexto: &'a Contexto,
    filas: Vec<Fila>,
    identidades: Vec<Identidad>,
    omitidas: BTreeSet<usize>,
}

impl Revisor<'_> {
    /// Un mismo hallazgo se dice una vez por fila.
    fn anotar(&mut self, fila: usize, hallazgo: Hallazgo) {
        let hallazgos = &mut self.filas[fila].hallazgos;
        if !hallazgos
            .iter()
            .any(|h| (h.campo, h.codigo) == (hallazgo.campo, hallazgo.codigo))
        {
            hallazgos.push(hallazgo);
        }
    }

    fn con_error(&self, fila: usize) -> bool {
        self.filas[fila].hallazgos.iter().any(Hallazgo::es_error)
    }

    fn clave(&self, texto: Option<&String>) -> Option<Clave> {
        self.contexto.claves.get(texto?).copied()
    }

    fn identificar(&mut self) {
        for i in 0..self.filas.len() {
            let identidad = Identidad {
                folio: self.clave(self.filas[i].folio.as_ref()),
                economico: self.clave(self.filas[i].economico.as_ref()),
                operador_id: self.operador(i),
            };
            self.identidades.push(identidad);
        }
    }

    /// El operador activo con ese nombre; si no es uno solo, un error.
    fn operador(&mut self, fila: usize) -> Option<i64> {
        let clave = self.clave(self.filas[fila].operador.as_ref())?;
        let suyos: Vec<&OperadorConocido> = self
            .contexto
            .operadores
            .iter()
            .filter(|o| o.nombre == clave)
            .collect();
        let activos: Vec<i64> = suyos.iter().filter(|o| o.activo).map(|o| o.id).collect();
        let (codigo, mensaje, correccion) = match (activos.as_slice(), suyos.is_empty()) {
            ([unico], _) => return Some(*unico),
            ([], true) => (
                "operador_desconocido",
                "El cliente no tiene un operador con ese nombre.",
                "Corrige el nombre o da de alta al operador antes de importar.",
            ),
            ([], false) => (
                "operador_inactivo",
                "Ese operador está dado de baja.",
                "Vuelve a darlo de alta o usa otro operador.",
            ),
            _ => (
                "operador_ambiguo",
                "Hay más de un operador con ese nombre.",
                "Cambia el nombre de uno de los dos en Operadores.",
            ),
        };
        self.anotar(
            fila,
            Hallazgo::error(Some(Destino::Operador), codigo, mensaje, correccion),
        );
        None
    }

    fn unidad(&self, economico: Clave) -> Option<&UnidadConocida> {
        self.contexto
            .unidades
            .iter()
            .find(|u| u.economico == economico)
    }

    fn por_economico(&self) -> BTreeMap<Clave, Vec<usize>> {
        let mut grupos: BTreeMap<Clave, Vec<usize>> = BTreeMap::new();
        for (i, identidad) in self.identidades.iter().enumerate() {
            if let Some(economico) = identidad.economico {
                grupos.entry(economico).or_default().push(i);
            }
        }
        grupos
    }

    /// La ficha de cada unidad: la que existe no se cambia y la nueva tiene que
    /// ser la misma en todas sus filas.
    fn revisar_unidades(&mut self) {
        for (economico, filas) in self.por_economico() {
            match self.unidad(economico).cloned() {
                Some(unidad) => self.comparar_con_la_ficha(&unidad, &filas),
                None => self.comparar_entre_filas(&filas),
            }
        }
    }

    fn telefonos_del_operador(&self, id: Option<i64>) -> String {
        self.contexto
            .operadores
            .iter()
            .find(|o| Some(o.id) == id)
            .and_then(|o| o.telefonos.clone())
            .unwrap_or_default()
    }

    /// `ficha` vacía: lo del archivo se pierde, y se avisa una sola vez.
    fn comparar_dato(&mut self, campo: Destino, ficha: &str, filas: &[usize]) {
        let mut avisado = false;
        for &i in filas {
            let dato = match campo {
                Destino::Placas => &self.filas[i].placas,
                Destino::IdEquipos => &self.filas[i].equipos,
                _ => &self.filas[i].telefono,
            };
            let Some(dato) = dato.as_deref() else {
                continue;
            };
            let nombre = campo.nombre();
            if ficha.trim().is_empty() {
                if !avisado {
                    avisado = true;
                    self.anotar(
                        i,
                        Hallazgo::aviso(
                            Some(campo),
                            "dato_sin_guardar",
                            format!(
                                "«{nombre}» no está en la ficha y la importación no lo agrega."
                            ),
                            "Captúralo en la ficha si lo necesitas.",
                        ),
                    );
                }
            } else if !misma_ficha(campo, dato, ficha) {
                self.anotar(
                    i,
                    Hallazgo::error(
                        Some(campo),
                        "ficha_distinta",
                        format!("«{nombre}» no coincide con la ficha."),
                        "Corrige el archivo, o cambia la ficha antes de importar.",
                    ),
                );
            }
        }
    }

    fn comparar_con_la_ficha(&mut self, unidad: &UnidadConocida, filas: &[usize]) {
        for &i in filas {
            if !unidad.activo {
                self.anotar(
                    i,
                    Hallazgo::error(
                        Some(Destino::Unidad),
                        "unidad_inactiva",
                        "La unidad está dada de baja.",
                        "Vuelve a darla de alta o usa otra unidad.",
                    ),
                );
                continue;
            }
            let Some(operador) = self.identidades[i].operador_id else {
                continue;
            };
            let hallazgo = match unidad.operador_id {
                Some(asignado) if asignado == operador => continue,
                Some(_) => Hallazgo::error(
                    Some(Destino::Operador),
                    "operador_distinto",
                    "La unidad tiene asignado otro operador.",
                    "Corrige el archivo, o cambia el operador de la unidad antes de importar.",
                ),
                None => Hallazgo::error(
                    Some(Destino::Operador),
                    "unidad_sin_operador",
                    "La unidad no tiene operador asignado.",
                    "Asígnale su operador antes de importar.",
                ),
            };
            self.anotar(i, hallazgo);
        }
        if unidad.activo {
            let vacio = String::new;
            self.comparar_dato(
                Destino::Placas,
                &unidad.placas.clone().unwrap_or_else(vacio),
                filas,
            );
            self.comparar_dato(
                Destino::IdEquipos,
                &unidad.equipos.clone().unwrap_or_else(vacio),
                filas,
            );
            // Un teléfono puede estar en la unidad o en su operador.
            let telefonos = format!(
                "{} {}",
                unidad.telefonos.clone().unwrap_or_else(vacio),
                self.telefonos_del_operador(unidad.operador_id)
            );
            self.comparar_dato(Destino::Telefono, &telefonos, filas);
        }
    }

    fn comparar_entre_filas(&mut self, filas: &[usize]) {
        type Dato = fn(&Fila) -> Option<&String>;
        let datos: [(Destino, Dato); 3] = [
            (Destino::Placas, |f| f.placas.as_ref()),
            (Destino::IdEquipos, |f| f.equipos.as_ref()),
            (Destino::Operador, |f| f.operador.as_ref()),
        ];
        for (campo, dato) in datos {
            let valor = |i: usize| -> Option<String> {
                if campo == Destino::Operador {
                    return self.identidades[i].operador_id.map(|id| id.to_string());
                }
                dato(&self.filas[i]).map(|texto| palabras(texto).into_iter().collect())
            };
            let valores: Vec<(usize, String)> =
                filas.iter().filter_map(|&i| Some((i, valor(i)?))).collect();
            let distintos: BTreeSet<&String> = valores.iter().map(|(_, valor)| valor).collect();
            if distintos.len() < 2 {
                continue;
            }
            for (i, _) in valores {
                self.anotar(
                    i,
                    Hallazgo::error(
                        Some(campo),
                        "datos_distintos",
                        format!(
                            "«{}» cambia entre las filas de esta unidad nueva.",
                            campo.nombre()
                        ),
                        "Deja el mismo dato en todas sus filas.",
                    ),
                );
            }
        }
        let operador = filas.iter().find_map(|&i| self.identidades[i].operador_id);
        if operador.is_some() {
            let telefonos = self.telefonos_del_operador(operador);
            self.comparar_dato(Destino::Telefono, &telefonos, filas);
        }
        self.anotar(
            filas[0],
            Hallazgo::aviso(
                Some(Destino::Unidad),
                "unidad_nueva",
                "El cliente no tiene esta unidad: se va a dar de alta.",
                "Revisa que el económico esté bien escrito.",
            ),
        );
    }

    /// Agrupa, numera los tramos que no lo traen y marca lo que se repite.
    fn agrupar(&mut self) -> Vec<Grupo> {
        let mut posiciones: HashMap<(Clave, Clave, Fecha), usize> = HashMap::new();
        let mut grupos: Vec<Grupo> = Vec::new();
        for (i, identidad) in self.identidades.iter().enumerate() {
            let (Some(folio), Some(economico), Some(dia)) = (
                identidad.folio,
                identidad.economico,
                self.filas[i].fecha_inicio,
            ) else {
                continue;
            };
            let posicion = *posiciones
                .entry((folio, economico, dia))
                .or_insert_with(|| {
                    grupos.push(Grupo {
                        folio,
                        economico,
                        dia,
                        filas: Vec::new(),
                        nuevas: Vec::new(),
                        existente: None,
                        ocupacion: None,
                        fechas: None,
                    });
                    grupos.len() - 1
                });
            grupos[posicion].filas.push(i);
        }
        for grupo in &grupos {
            let mut siguiente = 0;
            let mut numeros: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
            for &i in &grupo.filas {
                let fila = &mut self.filas[i];
                // Un número ilegible ya es un error y no se sustituye.
                if fila.tramo_numero.is_none() && !fila.valores.contains_key(&Destino::TramoNumero)
                {
                    siguiente += 1;
                    fila.tramo_numero = Some(siguiente);
                    fila.valores
                        .insert(Destino::TramoNumero, siguiente.to_string());
                }
                if let Some(numero) = fila.tramo_numero {
                    numeros.entry(numero).or_default().push(i);
                }
            }
            for i in numeros.into_values().filter(|f| f.len() > 1).flatten() {
                self.anotar(
                    i,
                    Hallazgo::error(
                        Some(Destino::TramoNumero),
                        "tramo_repetido",
                        "El viaje trae dos veces este número de tramo en el archivo.",
                        "Deja un número distinto en cada tramo del viaje.",
                    ),
                );
            }
        }
        let mut por_folio: HashMap<Clave, Vec<usize>> = HashMap::new();
        for (g, grupo) in grupos.iter().enumerate() {
            por_folio.entry(grupo.folio).or_default().push(g);
        }
        for repetidos in por_folio.into_values().filter(|g| g.len() > 1) {
            for &i in repetidos.iter().flat_map(|&g| &grupos[g].filas) {
                self.anotar(
                    i,
                    Hallazgo::error(
                        Some(Destino::Folio),
                        "folio_repetido",
                        "El archivo usa este folio con otra unidad u otra fecha de inicio.",
                        "Usa un folio distinto para cada viaje.",
                    ),
                );
            }
        }
        grupos
    }

    /// Compara cada grupo con los viajes guardados con su folio (R13).
    fn comparar_con_la_base(&mut self, grupo: &mut Grupo) {
        let contexto = self.contexto;
        let unidad = self.unidad(grupo.economico).map(|u| u.id);
        let primera_salida = grupo
            .filas
            .iter()
            .filter_map(|&i| self.filas[i].tramo.salida_patio)
            .min()
            .and_then(fecha_local_cdmx);
        // Las fechas guardadas salen de los horarios: si el primer tramo sale
        // otro día, no son la fecha de inicio que trae el archivo.
        let mismo = |viaje: &ViajeConocido| {
            Some(viaje.unidad_id) == unidad
                && (viaje.fecha_inicio == grupo.dia || Some(viaje.fecha_inicio) == primera_salida)
        };
        let suyos: Vec<(usize, &ViajeConocido)> = contexto
            .viajes
            .iter()
            .enumerate()
            .filter(|(_, v)| v.folio == grupo.folio)
            .collect();
        let vigentes: Vec<&(usize, &ViajeConocido)> =
            suyos.iter().filter(|(_, v)| !v.en_papelera).collect();
        let numeros = |viaje: &ViajeConocido, papelera: bool| -> BTreeSet<i64> {
            viaje
                .tramos
                .iter()
                .filter(|t| t.en_papelera == papelera)
                .map(|t| t.programado.numero)
                .collect()
        };
        let (existente, importados, eliminados) = match vigentes[..] {
            [] => {
                let eliminados: BTreeSet<i64> = suyos
                    .iter()
                    .filter(|(_, v)| mismo(v))
                    .flat_map(|(_, v)| v.tramos.iter().map(|t| t.programado.numero))
                    .collect();
                if eliminados.is_empty() {
                    grupo.nuevas = grupo.filas.clone();
                    return;
                }
                (None, BTreeSet::new(), eliminados)
            }
            [(posicion, viaje)] if mismo(viaje) => (
                Some((*posicion, *viaje)),
                numeros(viaje, false),
                numeros(viaje, true),
            ),
            _ => {
                for &i in &grupo.filas {
                    self.anotar(
                        i,
                        Hallazgo::error(
                            Some(Destino::Folio),
                            "folio_repetido",
                            "El cliente ya tiene un viaje con este folio, con otra unidad o fecha.",
                            "Usa otro folio.",
                        ),
                    );
                }
                return;
            }
        };
        grupo.existente = existente.map(|(posicion, _)| posicion);
        for &i in &grupo.filas {
            let Some(numero) = self.filas[i].tramo_numero else {
                continue;
            };
            if importados.contains(&numero) {
                self.omitidas.insert(i);
                self.anotar(
                    i,
                    Hallazgo::aviso(
                        Some(Destino::TramoNumero),
                        YA_IMPORTADO,
                        "Ya importado: este tramo está en Tracker y no se cambia.",
                        "Si algo cambió, corrígelo en el viaje.",
                    ),
                );
            } else if eliminados.contains(&numero) {
                self.omitidas.insert(i);
                self.anotar(
                    i,
                    Hallazgo::aviso(
                        Some(Destino::TramoNumero),
                        EN_PAPELERA,
                        "En papelera: este tramo se eliminó y no se vuelve a crear.",
                        "Restáuralo desde la Papelera si lo necesitas.",
                    ),
                );
            } else if existente.is_none() {
                self.anotar(
                    i,
                    Hallazgo::error(
                        Some(Destino::Folio),
                        "viaje_en_papelera",
                        "El viaje de esta fila está en la papelera y no se puede ampliar.",
                        "Restáuralo desde la Papelera o usa otro folio.",
                    ),
                );
            } else if existente.is_some_and(|(_, v)| !v.planificado) {
                self.anotar(
                    i,
                    Hallazgo::error(
                        Some(Destino::Folio),
                        "viaje_no_planificado",
                        "El viaje ya empezó, terminó o se canceló y no admite más tramos.",
                        "Quita esta fila o usa otro folio.",
                    ),
                );
            } else {
                grupo.nuevas.push(i);
            }
        }
    }

    /// El mismo despacho no puede existir dos veces, ni en la papelera.
    fn comparar_despachos(&mut self, grupo: &Grupo) {
        let Some(unidad_id) = self.unidad(grupo.economico).map(|u| u.id) else {
            return;
        };
        for &i in &grupo.nuevas {
            let fila = &self.filas[i];
            let (Some(tramo), Some(fecha)) = (
                fila.tramo_numero,
                fila.tramo.salida_patio.and_then(fecha_local_cdmx),
            ) else {
                continue;
            };
            let clave = ClaveDeDespacho {
                unidad_id,
                folio: grupo.folio,
                fecha,
                tramo,
            };
            let mensaje = match self.contexto.despachos.get(&clave) {
                None => continue,
                Some(true) => {
                    "En la papelera hay un despacho con este folio, unidad, fecha y tramo."
                }
                Some(false) => "Ya hay un despacho con este folio, unidad, fecha y tramo.",
            };
            self.anotar(
                i,
                Hallazgo::error(
                    Some(Destino::Folio),
                    "despacho_existente",
                    mensaje,
                    "Usa otro folio o revisa ese despacho.",
                ),
            );
        }
    }

    /// El orden de los horarios, dentro de cada tramo y entre los del viaje,
    /// junto con los que ya estaban guardados (R12).
    fn revisar_horarios(&mut self, grupo: &mut Grupo) {
        enum Paso<'a> {
            Guardado(&'a TramoProgramado),
            Nuevo(usize),
        }
        let contexto = self.contexto;
        let viaje = grupo.existente.map(|posicion| &contexto.viajes[posicion]);
        let guardados: Vec<&TramoProgramado> =
            viaje.map_or_else(Vec::new, |v| v.vigentes().collect());
        if guardados.len() + grupo.nuevas.len() > MAXIMO_DE_TRAMOS {
            for &i in &grupo.nuevas {
                self.anotar(
                    i,
                    Hallazgo::error(
                        Some(Destino::TramoNumero),
                        "demasiados_tramos",
                        "El viaje pasaría de 20 tramos.",
                        "Divídelo en dos viajes con folios distintos.",
                    ),
                );
            }
        }
        let mut pasos: Vec<(i64, Paso<'_>)> = guardados
            .iter()
            .filter(|t| !t.cancelado)
            .map(|t| (t.numero, Paso::Guardado(t)))
            .chain(
                grupo
                    .nuevas
                    .iter()
                    .filter_map(|&i| Some((self.filas[i].tramo_numero?, Paso::Nuevo(i)))),
            )
            .collect();
        pasos.sort_by_key(|(numero, _)| *numero);
        let repetidos = pasos.windows(2).any(|par| par[0].0 == par[1].0);
        let mut anterior = None;
        let mut nuevo_anterior = None;
        for (_, paso) in pasos {
            match paso {
                Paso::Guardado(tramo) => {
                    if let Some(i) = nuevo_anterior.take()
                        && revisar_enlace(tramo.salida_patio, anterior).is_err()
                    {
                        self.anotar(
                            i,
                            Hallazgo::error(
                                Some(Destino::DescargaProgramada),
                                "orden_tramos",
                                "La descarga debe ser anterior a la salida del tramo que sigue.",
                                "Corrige el horario o el número de tramo.",
                            ),
                        );
                    }
                    let ultimo_dia = viaje.map_or(grupo.dia, ViajeConocido::ultimo_dia);
                    anterior = Some(limite_anterior(tramo.descarga, ultimo_dia));
                }
                Paso::Nuevo(i) => {
                    // Con un número repetido no se sabe cuál tramo va antes.
                    let limite = anterior.filter(|_| !repetidos);
                    if let Err(falla) = self.revisar_fila(i, limite) {
                        self.anotar(i, falla);
                    }
                    anterior = self.filas[i].tramo.descarga.or(anterior);
                    nuevo_anterior = Some(i);
                }
            }
        }
        // Con un error en una fila no se sabe qué ocupa el viaje, y el archivo
        // ya no se puede importar.
        if grupo.nuevas.is_empty()
            || repetidos
            || grupo.nuevas.iter().any(|&i| self.sin_horarios(i))
        {
            return;
        }
        let programados: Vec<TramoProgramado> = guardados
            .into_iter()
            .cloned()
            .chain(grupo.nuevas.iter().map(|&i| {
                let fila = &self.filas[i];
                fila.tramo
                    .programado(fila.tramo_numero.unwrap_or_default(), false)
            }))
            .collect();
        let (desde, hasta) = viaje.map_or((grupo.dia, None), |v| (v.fecha_inicio, v.fecha_fin));
        grupo.ocupacion = ocupacion_estimada(&programados, desde, hasta);
        grupo.fechas = fechas_del_viaje(&programados);
    }

    fn sin_horarios(&self, fila: usize) -> bool {
        let t = &self.filas[fila].tramo;
        t.salida_patio.is_none()
            || t.cita_carga.is_none()
            || t.salida_carga.is_none()
            || t.descarga.is_none()
    }

    fn revisar_fila(&self, fila: usize, anterior: Option<i64>) -> Result<(), Hallazgo> {
        let mut tramo = self.filas[fila].tramo.clone();
        // Los lugares vacíos ya tienen su error; aquí solo cuentan los horarios.
        for lugar in [&mut tramo.origen, &mut tramo.destino] {
            lugar.get_or_insert_with(String::new);
        }
        let Err(Falla { campo, regla }) = revisar_tramo(&tramo, None, anterior, self.contexto.hoy)
        else {
            return Ok(());
        };
        if regla == OBLIGATORIO {
            return Ok(());
        }
        use crate::domain::programacion as p;
        let (codigo, correccion) = match regla {
            p::TRAMO_ANTERIOR => ("orden_tramos", "Corrige el horario o el número de tramo."),
            p::REGRESO_SIN_PEDIR => (
                "regreso_sin_pedir",
                "Escribe «sí» en «Regreso requerido» o borra el regreso programado.",
            ),
            p::FECHA_PASADA => (
                "fecha_pasada",
                "Quita la fila o corrige la fecha: solo se programa de hoy en adelante.",
            ),
            p::FUERA_DEL_CALENDARIO => ("fecha_invalida", "Corrige la fecha."),
            _ => (
                "orden_horarios",
                "Corrige el horario. Si es de otro día, escribe también la fecha.",
            ),
        };
        let destino = Destino::desde_clave(campo);
        let nombre = destino.map_or(campo, Destino::nombre);
        Err(Hallazgo::error(
            destino,
            codigo,
            format!("«{nombre}» {regla}."),
            correccion,
        ))
    }

    /// Ninguna unidad ni operador en dos viajes a la vez, ni guardados ni del
    /// mismo archivo (R12).
    fn revisar_empalmes(&mut self, grupos: &[Grupo]) {
        struct Programado {
            viaje_id: Option<i64>,
            economico: Clave,
            unidad_id: Option<i64>,
            operador_id: Option<i64>,
            ocupacion: Ocupacion,
            filas: Vec<usize>,
        }
        let programados: Vec<Programado> = grupos
            .iter()
            .filter_map(|grupo| {
                Some(Programado {
                    viaje_id: grupo.existente.map(|v| self.contexto.viajes[v].id),
                    economico: grupo.economico,
                    unidad_id: self.unidad(grupo.economico).map(|u| u.id),
                    operador_id: grupo
                        .nuevas
                        .iter()
                        .find_map(|&i| self.identidades[i].operador_id),
                    ocupacion: grupo.ocupacion?,
                    filas: grupo.nuevas.clone(),
                })
            })
            .collect();
        let mut choques: Vec<(Vec<usize>, Destino, String)> = Vec::new();
        let frase = |campo: Destino, con: &str| {
            let sujeto = if campo == Destino::Unidad {
                "La unidad"
            } else {
                "El operador"
            };
            format!("{sujeto} ya está en {con} en ese horario.")
        };
        for (i, uno) in programados.iter().enumerate() {
            for otro in &self.contexto.ocupados {
                if Some(otro.viaje_id) == uno.viaje_id
                    || !se_empalman(&uno.ocupacion, &otro.ocupacion)
                {
                    continue;
                }
                let campo = if Some(otro.unidad_id) == uno.unidad_id {
                    Destino::Unidad
                } else if uno.operador_id.is_some() && otro.operador_id == uno.operador_id {
                    Destino::Operador
                } else {
                    continue;
                };
                choques.push((uno.filas.clone(), campo, frase(campo, "otro viaje")));
            }
            for otro in &programados[i + 1..] {
                if !se_empalman(&uno.ocupacion, &otro.ocupacion) {
                    continue;
                }
                let campo = if otro.economico == uno.economico {
                    Destino::Unidad
                } else if uno.operador_id.is_some() && otro.operador_id == uno.operador_id {
                    Destino::Operador
                } else {
                    continue;
                };
                for (suyas, ajenas) in [(uno, otro), (otro, uno)] {
                    let fila = self.filas[ajenas.filas[0]].numero;
                    let con = format!("el viaje de la fila {fila}");
                    choques.push((suyas.filas.clone(), campo, frase(campo, &con)));
                }
            }
        }
        for (filas, campo, mensaje) in choques {
            let codigo = if campo == Destino::Unidad {
                "empalme_unidad"
            } else {
                "empalme_operador"
            };
            for i in filas {
                self.anotar(
                    i,
                    Hallazgo::error(
                        Some(campo),
                        codigo,
                        mensaje.clone(),
                        "Cambia el horario, la unidad o el operador.",
                    ),
                );
            }
        }
    }

    fn planear(&self, grupos: &[Grupo]) -> (Vec<UnidadPorCrear>, Vec<ViajePorImportar>) {
        let mut unidades: Vec<UnidadPorCrear> = Vec::new();
        let mut creadas: HashMap<Clave, usize> = HashMap::new();
        let mut viajes = Vec::new();
        for grupo in grupos {
            let (Some(&primera), Some(fechas)) = (grupo.nuevas.first(), grupo.fechas) else {
                continue;
            };
            let (Some(folio), Some(operador_id)) = (
                self.filas[primera].folio.clone(),
                self.identidades[primera].operador_id,
            ) else {
                continue;
            };
            let unidad = match self.unidad(grupo.economico) {
                Some(unidad) => UnidadDelViaje::Existente(unidad.id),
                None => {
                    let posicion = *creadas.entry(grupo.economico).or_insert_with(|| {
                        let suyas: Vec<&Fila> = self
                            .identidades
                            .iter()
                            .zip(&self.filas)
                            .filter(|(id, _)| id.economico == Some(grupo.economico))
                            .map(|(_, fila)| fila)
                            .collect();
                        unidades.push(UnidadPorCrear {
                            economico: self.filas[primera].economico.clone().unwrap_or_default(),
                            placas: suyas.iter().find_map(|f| f.placas.clone()),
                            equipos: suyas.iter().find_map(|f| f.equipos.clone()),
                            operador_id,
                        });
                        unidades.len() - 1
                    });
                    UnidadDelViaje::PorCrear(posicion)
                }
            };
            let mut tramos: Vec<(i64, DatosDeTramo)> = grupo
                .nuevas
                .iter()
                .filter_map(|&i| Some((self.filas[i].tramo_numero?, self.filas[i].tramo.clone())))
                .collect();
            tramos.sort_by_key(|(numero, _)| *numero);
            viajes.push(ViajePorImportar {
                folio,
                unidad,
                operador_id,
                existente: grupo
                    .existente
                    .map(|v| &self.contexto.viajes[v])
                    .map(|v| (v.id, v.fecha_inicio, v.fecha_fin)),
                fechas,
                tramos,
            });
        }
        (unidades, viajes)
    }
}

/// Revisa las filas seleccionadas, que van en el orden del archivo.
pub fn revisar(filas: Vec<Fila>, contexto: &Contexto) -> Revision {
    let mut revisor = Revisor {
        contexto,
        identidades: Vec::with_capacity(filas.len()),
        filas,
        omitidas: BTreeSet::new(),
    };
    revisor.identificar();
    revisor.revisar_unidades();
    let mut grupos = revisor.agrupar();
    for grupo in &mut grupos {
        revisor.comparar_con_la_base(grupo);
        revisor.comparar_despachos(grupo);
        revisor.revisar_horarios(grupo);
    }
    revisor.revisar_empalmes(&grupos);
    let estados: Vec<Estado> = (0..revisor.filas.len())
        .map(|i| {
            if revisor.con_error(i) {
                Estado::ConErrores
            } else if revisor.omitidas.contains(&i) {
                Estado::Omitida
            } else {
                Estado::Nueva
            }
        })
        .collect();
    let (unidades, viajes) = revisor.planear(&grupos);
    Revision {
        filas: revisor
            .filas
            .into_iter()
            .zip(estados)
            .map(|(fila, estado)| FilaRevisada { fila, estado })
            .collect(),
        unidades,
        viajes,
    }
}

#[cfg(test)]
mod pruebas;

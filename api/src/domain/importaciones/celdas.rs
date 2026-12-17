//! De las celdas de una fila a los datos del viaje (R11; design §5, paso 1).
//!
//! Nada se transforma en un hueco: lo que no se entiende queda con su error y
//! el valor original solo viaja en la vista previa, nunca en el diagnóstico.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Destino, Hallazgo};
use crate::domain::fechas::Fecha;
use crate::domain::horarios::{Instante, fecha_local_cdmx, inicio_del_dia_cdmx, texto_cdmx};
use crate::domain::programacion::DatosDeTramo;

const SEGUNDOS_DEL_DIA: i64 = 86_400;

/// Una celda con contenido. `Fecha` es un número al que el libro le da formato
/// de fecha u hora.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Celda {
    Texto(String),
    Numero(f64),
    Fecha(f64),
    Booleano(bool),
    Error,
}

impl Celda {
    pub fn vacia(&self) -> bool {
        matches!(self, Self::Texto(texto) if texto.trim().is_empty())
    }

    /// Como se lee en la hoja, para los encabezados y el ejemplo. Una fecha va
    /// en el formato de la vista previa.
    pub fn texto(&self, epoca: Epoca) -> String {
        match self {
            Self::Texto(texto) => texto.trim().to_owned(),
            Self::Numero(numero) => texto_de_numero(*numero),
            Self::Fecha(serial) if *serial < 1.0 => hora_del_serial(*serial)
                .map(|s| format!("{:02}:{:02}", s / 3_600, s / 60 % 60))
                .unwrap_or_default(),
            Self::Fecha(serial) => match momento_del_serial(*serial, epoca) {
                Ok((dia, 0)) => dia.to_string(),
                Ok((dia, segundos)) => texto_de_horario(inicio_del_dia_cdmx(dia) + segundos),
                Err(_) => texto_de_numero(*serial),
            },
            Self::Booleano(valor) => if *valor { "sí" } else { "no" }.to_owned(),
            Self::Error => "#ERROR".to_owned(),
        }
    }
}

/// Desde qué día cuenta el libro sus fechas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Epoca {
    Desde1900,
    Desde1904,
}

/// Las celdas con dato de una fila, ya unidas a su destino.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilaLeida {
    /// Número de fila de Excel.
    pub numero: u32,
    pub celdas: BTreeMap<Destino, Celda>,
}

impl FilaLeida {
    /// Bytes que ocupan sus textos, para el tope de la selección.
    pub fn peso(&self) -> usize {
        self.celdas
            .values()
            .map(|celda| match celda {
                Celda::Texto(texto) => texto.len(),
                _ => 8,
            })
            .sum()
    }
}

/// Una fila convertida, con lo que no se pudo leer.
#[derive(Debug, Clone, PartialEq)]
pub struct Fila {
    pub numero: i64,
    pub folio: Option<String>,
    pub economico: Option<String>,
    pub placas: Option<String>,
    pub equipos: Option<String>,
    pub operador: Option<String>,
    pub telefono: Option<String>,
    pub fecha_inicio: Option<Fecha>,
    pub tramo_numero: Option<i64>,
    pub tramo: DatosDeTramo,
    /// Para la vista previa.
    pub valores: BTreeMap<Destino, String>,
    pub hallazgos: Vec<Hallazgo>,
}

fn texto_de_numero(numero: f64) -> String {
    if numero.fract() == 0.0 && numero.abs() < 1e15 {
        format!("{numero:.0}")
    } else {
        numero.to_string()
    }
}

/// `AAAA-MM-DD HH:MM`, con segundos solo si los tiene.
fn texto_de_horario(instante: Instante) -> String {
    let completo = texto_cdmx(instante);
    let hasta = if completo.get(17..19) == Some("00") {
        16
    } else {
        19
    };
    completo.get(..hasta).unwrap_or_default().replace('T', " ")
}

/// El día de un serial entero. El 60 de 1900 es el 29 de febrero que no
/// existió: Excel lo cuenta y aquí se rechaza.
fn dia_del_serial(dias: i64, epoca: Epoca) -> Option<Fecha> {
    let base = match epoca {
        Epoca::Desde1904 => Fecha::desde_texto("1904-01-01")?,
        Epoca::Desde1900 if dias > 60 => Fecha::desde_texto("1899-12-30")?,
        Epoca::Desde1900 if (1..60).contains(&dias) => Fecha::desde_texto("1899-12-31")?,
        Epoca::Desde1900 => return None,
    };
    let instante = dias
        .checked_mul(SEGUNDOS_DEL_DIA)?
        .checked_add(inicio_del_dia_cdmx(base))?;
    // Más allá del año 9999 no hay fecha.
    (0..4_000_000)
        .contains(&dias)
        .then(|| fecha_local_cdmx(instante))
        .flatten()
}

/// Día y segundos de un serial con fecha, redondeado a segundos.
fn momento_del_serial(serial: f64, epoca: Epoca) -> Result<(Fecha, i64), ()> {
    if !serial.is_finite() || !(0.0..4_000_000.0).contains(&serial) {
        return Err(());
    }
    let total = (serial * SEGUNDOS_DEL_DIA as f64).round() as i64;
    let dia = dia_del_serial(total.div_euclid(SEGUNDOS_DEL_DIA), epoca).ok_or(())?;
    Ok((dia, total.rem_euclid(SEGUNDOS_DEL_DIA)))
}

/// Segundos de una hora sola. `None` si al redondear pasa al día siguiente.
fn hora_del_serial(serial: f64) -> Option<i64> {
    let segundos = (serial * SEGUNDOS_DEL_DIA as f64).round() as i64;
    ((0.0..1.0).contains(&serial) && segundos < SEGUNDOS_DEL_DIA).then_some(segundos)
}

fn solo_digitos(texto: &str, cifras: std::ops::RangeInclusive<usize>) -> Option<u32> {
    (cifras.contains(&texto.len()) && texto.bytes().all(|b| b.is_ascii_digit()))
        .then(|| texto.parse().ok())
        .flatten()
}

/// `AAAA-MM-DD` o `DD/MM/AAAA`.
fn fecha_de_texto(texto: &str) -> Option<Fecha> {
    if let Some(fecha) = Fecha::desde_texto(texto) {
        return Some(fecha);
    }
    let mut partes = texto.split('/');
    let (dia, mes, anio) = (partes.next()?, partes.next()?, partes.next()?);
    if partes.next().is_some() {
        return None;
    }
    let (dia, mes) = (solo_digitos(dia, 1..=2)?, solo_digitos(mes, 1..=2)?);
    let anio = solo_digitos(anio, 4..=4)?;
    Fecha::desde_texto(&format!("{anio:04}-{mes:02}-{dia:02}"))
}

/// Segundos de `HH:MM` o `HH:MM:SS`.
fn hora_de_texto(texto: &str) -> Option<i64> {
    let mut partes = texto.split(':');
    let hora = solo_digitos(partes.next()?, 1..=2).filter(|h| *h < 24)?;
    let minuto = solo_digitos(partes.next()?, 2..=2).filter(|m| *m < 60)?;
    let segundo = match partes.next() {
        Some(segundo) => solo_digitos(segundo, 2..=2).filter(|s| *s < 60)?,
        None => 0,
    };
    partes
        .next()
        .is_none()
        .then(|| i64::from(hora * 3_600 + minuto * 60 + segundo))
}

/// Fecha y hora separadas por espacios, o por la `T` de las celdas ISO.
fn partir(texto: &str) -> Option<(&str, &str)> {
    let (fecha, hora) = texto.split_once([' ', 'T'])?;
    Some((fecha, hora.trim_start()))
}

/// El día de una celda de fecha. Si trae hora, cuenta solo el día.
fn leer_fecha(celda: &Celda, epoca: Epoca) -> Option<Fecha> {
    match celda {
        Celda::Texto(texto) => {
            let texto = texto.trim();
            fecha_de_texto(texto).or_else(|| {
                let (fecha, hora) = partir(texto)?;
                hora_de_texto(hora)?;
                fecha_de_texto(fecha)
            })
        }
        Celda::Numero(serial) | Celda::Fecha(serial) => {
            // Una hora sola no es una fecha, tampoco el 1904-01-01 de ese sistema.
            if *serial < 1.0 {
                return None;
            }
            momento_del_serial(*serial, epoca).ok().map(|(dia, _)| dia)
        }
        Celda::Booleano(_) | Celda::Error => None,
    }
}

enum FallaDeHorario {
    Ilegible,
    SoloFecha,
    /// Una hora sola sin la fecha de inicio a la que pertenece.
    SinDia,
}

/// Una hora sola va en el día de inicio; con fecha, en la suya.
fn leer_horario(
    celda: &Celda,
    inicio: Option<Fecha>,
    epoca: Epoca,
) -> Result<Instante, FallaDeHorario> {
    let en = |dia: Fecha, segundos: i64| inicio_del_dia_cdmx(dia) + segundos;
    match celda {
        Celda::Texto(texto) => {
            let texto = texto.trim();
            if let Some(segundos) = hora_de_texto(texto) {
                return inicio
                    .map(|dia| en(dia, segundos))
                    .ok_or(FallaDeHorario::SinDia);
            }
            if fecha_de_texto(texto).is_some() {
                return Err(FallaDeHorario::SoloFecha);
            }
            partir(texto)
                .and_then(|(fecha, hora)| Some(en(fecha_de_texto(fecha)?, hora_de_texto(hora)?)))
                .ok_or(FallaDeHorario::Ilegible)
        }
        Celda::Numero(serial) | Celda::Fecha(serial) if *serial < 1.0 => {
            let segundos = hora_del_serial(*serial).ok_or(FallaDeHorario::Ilegible)?;
            inicio
                .map(|dia| en(dia, segundos))
                .ok_or(FallaDeHorario::SinDia)
        }
        Celda::Numero(serial) | Celda::Fecha(serial) => momento_del_serial(*serial, epoca)
            .map(|(dia, segundos)| en(dia, segundos))
            .map_err(|()| FallaDeHorario::Ilegible),
        Celda::Booleano(_) | Celda::Error => Err(FallaDeHorario::Ilegible),
    }
}

fn leer_bandera(celda: &Celda) -> Option<bool> {
    match celda {
        Celda::Booleano(valor) => Some(*valor),
        Celda::Numero(n) if *n == 1.0 => Some(true),
        Celda::Numero(n) if *n == 0.0 => Some(false),
        Celda::Texto(texto) => match texto.trim().to_lowercase().as_str() {
            "1" | "si" | "sí" | "true" | "yes" | "x" => Some(true),
            "0" | "no" | "false" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// Los topes del portal (`routes/programacion.rs` y `routes/unidades.rs`), que
/// caben en todas las tablas a donde llega cada texto.
fn maximo(destino: Destino) -> usize {
    match destino {
        Destino::Folio | Destino::Unidad | Destino::Placas | Destino::Ruta => 100,
        Destino::Operador => 150,
        Destino::Instrucciones => 2_000,
        _ => 255,
    }
}

struct Lector<'a> {
    celdas: &'a BTreeMap<Destino, Celda>,
    epoca: Epoca,
    valores: BTreeMap<Destino, String>,
    hallazgos: Vec<Hallazgo>,
}

impl Lector<'_> {
    fn celda(&self, destino: Destino) -> Option<&Celda> {
        self.celdas.get(&destino).filter(|celda| !celda.vacia())
    }

    fn falla(
        &mut self,
        destino: Destino,
        codigo: &'static str,
        mensaje: String,
        correccion: &'static str,
    ) {
        self.hallazgos
            .push(Hallazgo::error(Some(destino), codigo, mensaje, correccion));
    }

    /// `true` si el dato no está y era obligatorio; deja su error.
    fn exigir(&mut self, destino: Destino) {
        if destino.obligatorio() && self.celda(destino).is_none() {
            self.falla(
                destino,
                "obligatorio",
                format!("Falta el dato «{}».", destino.nombre()),
                "Captúralo en esa celda del archivo.",
            );
        }
    }

    fn texto(&mut self, destino: Destino) -> Option<String> {
        self.exigir(destino);
        let celda = self.celda(destino)?.clone();
        let original = celda.texto(self.epoca);
        self.valores.insert(destino, original.clone());
        if matches!(celda, Celda::Error | Celda::Fecha(_) | Celda::Booleano(_)) {
            self.falla(
                destino,
                "tipo_invalido",
                format!("«{}» no es un texto ni un número.", destino.nombre()),
                "Dale formato de texto a la celda y vuelve a escribir el dato.",
            );
            return None;
        }
        // Tres escrituras calculan la firma de una ruta y no todas juntan los
        // espacios de adentro. Con un solo espacio desde aquí, las tres dan la
        // misma (design §5, diferencia con el PHP).
        let texto = match destino {
            Destino::Origen | Destino::LugarCarga | Destino::Destino | Destino::Ruta => {
                original.split_whitespace().collect::<Vec<_>>().join(" ")
            }
            _ => original,
        };
        self.valores.insert(destino, texto.clone());
        let con_lineas = destino == Destino::Instrucciones;
        if texto
            .chars()
            .any(|c| c.is_control() && !(con_lineas && matches!(c, '\n' | '\r')))
        {
            self.falla(
                destino,
                "caracter_invalido",
                format!(
                    "«{}» tiene saltos de línea u otros caracteres que no se ven.",
                    destino.nombre()
                ),
                "Vuelve a escribir el dato en una sola línea.",
            );
            return None;
        }
        let maximo = maximo(destino);
        if texto.chars().count() > maximo {
            self.falla(
                destino,
                "texto_largo",
                format!("«{}» pasa de {maximo} caracteres.", destino.nombre()),
                "Acórtalo en el archivo.",
            );
            return None;
        }
        Some(texto)
    }

    fn fecha(&mut self, destino: Destino) -> Option<Fecha> {
        self.exigir(destino);
        let celda = self.celda(destino)?.clone();
        if let Some(fecha) = leer_fecha(&celda, self.epoca) {
            self.valores.insert(destino, fecha.to_string());
            return Some(fecha);
        }
        self.valores.insert(destino, celda.texto(self.epoca));
        self.falla(
            destino,
            "fecha_invalida",
            format!("«{}» no es una fecha que exista.", destino.nombre()),
            "Escríbela como AAAA-MM-DD o DD/MM/AAAA.",
        );
        None
    }

    fn horario(&mut self, destino: Destino, inicio: Option<Fecha>) -> Option<Instante> {
        self.exigir(destino);
        let celda = self.celda(destino)?.clone();
        let falla = match leer_horario(&celda, inicio, self.epoca) {
            Ok(instante) => {
                self.valores.insert(destino, texto_de_horario(instante));
                return Some(instante);
            }
            Err(falla) => falla,
        };
        self.valores.insert(destino, celda.texto(self.epoca));
        let nombre = destino.nombre();
        match falla {
            FallaDeHorario::Ilegible => self.falla(
                destino,
                "hora_invalida",
                format!("«{nombre}» no es una hora que exista."),
                "Escribe HH:MM, o la fecha y la hora juntas si es de otro día.",
            ),
            FallaDeHorario::SoloFecha => self.falla(
                destino,
                "falta_hora",
                format!("«{nombre}» trae la fecha sin la hora."),
                "Agrega la hora, por ejemplo 2026-12-16 08:00.",
            ),
            // Con la fecha de inicio ilegible o vacía ya hay un error.
            FallaDeHorario::SinDia => {}
        }
        None
    }

    fn numero_de_tramo(&mut self) -> Option<i64> {
        let destino = Destino::TramoNumero;
        let celda = self.celda(destino)?.clone();
        let texto = celda.texto(self.epoca);
        self.valores.insert(destino, texto.clone());
        let numero = match celda {
            Celda::Texto(_) | Celda::Numero(_)
                if !texto.is_empty() && texto.bytes().all(|b| b.is_ascii_digit()) =>
            {
                texto.parse::<i32>().ok().filter(|n| *n > 0)
            }
            _ => None,
        };
        if numero.is_none() {
            self.falla(
                destino,
                "tramo_invalido",
                "«Tramo» debe ser un número entero desde 1.".to_owned(),
                "Corrige el número, o deja vacía la celda para numerar por orden.",
            );
        }
        numero.map(i64::from)
    }

    /// Vacía es «no».
    fn regreso_requerido(&mut self) -> bool {
        let destino = Destino::RequiereRegresoOrigen;
        let Some(celda) = self.celda(destino).cloned() else {
            return false;
        };
        let bandera = leer_bandera(&celda);
        self.valores.insert(
            destino,
            match bandera {
                Some(true) => "sí".to_owned(),
                Some(false) => "no".to_owned(),
                None => celda.texto(self.epoca),
            },
        );
        if bandera.is_none() {
            self.falla(
                destino,
                "bandera_invalida",
                "«Regreso requerido» no dice si hay regreso.".to_owned(),
                "Escribe sí o no.",
            );
        }
        bandera.unwrap_or(false)
    }
}

/// El día de una fila para el filtro «Solo esta fecha» (R10). `None` si no
/// tiene una fecha legible: esa fila se queda en la selección con su error.
pub fn dia_de_la_fila(fila: &FilaLeida, epoca: Epoca) -> Option<Fecha> {
    leer_fecha(fila.celdas.get(&Destino::FechaInicio)?, epoca)
}

pub fn convertir(fila: &FilaLeida, epoca: Epoca) -> Fila {
    let mut lector = Lector {
        celdas: &fila.celdas,
        epoca,
        valores: BTreeMap::new(),
        hallazgos: Vec::new(),
    };
    let l = &mut lector;
    let folio = l.texto(Destino::Folio);
    let economico = l.texto(Destino::Unidad);
    let placas = l.texto(Destino::Placas);
    let equipos = l.texto(Destino::IdEquipos);
    let operador = l.texto(Destino::Operador);
    let telefono = l.texto(Destino::Telefono);
    let fecha_inicio = l.fecha(Destino::FechaInicio);
    let fecha_fin = l.fecha(Destino::FechaFin);
    if let (Some(inicio), Some(fin)) = (fecha_inicio, fecha_fin)
        && fin < inicio
    {
        l.falla(
            Destino::FechaFin,
            "fecha_fin_anterior",
            "«Fecha fin» es anterior a «Fecha inicio».".to_owned(),
            "Corrige una de las dos fechas.",
        );
    }
    // Sin fecha de fin, el viaje termina el día que empieza; sus fechas
    // guardadas salen de los horarios.
    if let (Some(inicio), None) = (fecha_inicio, l.celda(Destino::FechaFin)) {
        l.valores.insert(Destino::FechaFin, inicio.to_string());
    }
    let tramo_numero = l.numero_de_tramo();
    let tramo = DatosDeTramo {
        ruta: l.texto(Destino::Ruta),
        origen: l.texto(Destino::Origen),
        lugar_carga: l.texto(Destino::LugarCarga),
        destino: l.texto(Destino::Destino),
        instrucciones: l.texto(Destino::Instrucciones),
        salida_patio: l.horario(Destino::SalidaPatio, fecha_inicio),
        cita_carga: l.horario(Destino::CitaCarga, fecha_inicio),
        salida_carga: l.horario(Destino::SalidaCarga, fecha_inicio),
        descarga: l.horario(Destino::DescargaProgramada, fecha_inicio),
        requiere_regreso: l.regreso_requerido(),
        regreso: l.horario(Destino::RegresoOrigenProgramado, fecha_inicio),
    };
    Fila {
        numero: i64::from(fila.numero),
        folio,
        economico,
        placas,
        equipos,
        operador,
        telefono,
        fecha_inicio,
        tramo_numero,
        tramo,
        valores: lector.valores,
        hallazgos: lector.hallazgos,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod pruebas {
    use super::*;
    use crate::domain::horarios::segundos_de;

    const EPOCA: Epoca = Epoca::Desde1900;

    fn texto(valor: &str) -> Celda {
        Celda::Texto(valor.to_owned())
    }

    fn completa() -> BTreeMap<Destino, Celda> {
        BTreeMap::from([
            (Destino::Folio, texto("0012")),
            (Destino::Unidad, texto("B-201")),
            (Destino::Operador, texto("Juan Pérez")),
            (Destino::FechaInicio, texto("2026-12-16")),
            (Destino::Origen, texto("Patio León")),
            (Destino::Destino, texto("Patio Querétaro")),
            (Destino::SalidaPatio, texto("13:00")),
            (Destino::CitaCarga, texto("14:00")),
            (Destino::SalidaCarga, texto("15:00")),
            (Destino::DescargaProgramada, texto("20:30")),
        ])
    }

    fn con(cambios: &[(Destino, Celda)]) -> Fila {
        let mut celdas = completa();
        celdas.extend(cambios.iter().cloned());
        convertir(&FilaLeida { numero: 7, celdas }, EPOCA)
    }

    fn codigos(fila: &Fila) -> Vec<(&'static str, &'static str)> {
        fila.hallazgos
            .iter()
            .map(|h| (h.campo.map_or("", Destino::clave), h.codigo))
            .collect()
    }

    fn instante(texto: &str) -> Option<Instante> {
        Some(segundos_de(texto).unwrap())
    }

    #[test]
    fn r11_una_fila_completa_conserva_ceros_y_lleva_las_horas_a_su_dia() {
        let fila = con(&[]);
        assert_eq!(codigos(&fila), []);
        assert_eq!(fila.numero, 7);
        assert_eq!(fila.folio.as_deref(), Some("0012"));
        assert_eq!(
            fila.tramo.salida_patio,
            instante("2026-12-16T13:00:00-06:00")
        );
        assert_eq!(fila.valores[&Destino::SalidaPatio], "2026-12-16 13:00");
        assert_eq!(fila.valores[&Destino::FechaFin], "2026-12-16");
        // Un número entero no gana decimales.
        let fila = con(&[(Destino::Folio, Celda::Numero(12.0))]);
        assert_eq!(fila.folio.as_deref(), Some("12"));
    }

    #[test]
    fn r11_cada_obligatorio_vacio_es_un_error_y_el_lugar_de_carga_no() {
        let vacias: Vec<(Destino, Celda)> = Destino::todos()
            .filter(|d| d.obligatorio())
            .map(|d| (d, texto("   ")))
            .collect();
        let fila = con(&vacias);
        assert_eq!(
            codigos(&fila),
            [
                "folio",
                "unidad",
                "operador",
                "fecha_inicio",
                "origen",
                "destino",
                "salida_patio",
                "cita_carga",
                "salida_carga",
                "descarga_programada",
            ]
            .map(|campo| (campo, "obligatorio"))
        );
        // El lugar de carga no sustituye al origen.
        let fila = con(&[
            (Destino::Origen, texto("")),
            (Destino::LugarCarga, texto("Planta Silao")),
        ]);
        assert_eq!(codigos(&fila), [("origen", "obligatorio")]);
    }

    #[test]
    fn r11_fechas_en_texto_y_en_serial() {
        let dia = |celda: Celda, epoca| leer_fecha(&celda, epoca).map(|f| f.to_string());
        for (celda, esperado) in [
            (texto("2026-12-16"), Some("2026-12-16")),
            (texto(" 16/12/2026 "), Some("2026-12-16")),
            (texto("5/1/2027"), Some("2027-01-05")),
            (texto("2026-12-16 08:00"), Some("2026-12-16")),
            (texto("2026-02-30"), None),
            (texto("31/04/2026"), None),
            (texto("16/12/26"), None),
            (texto("12-16-2026"), None),
            (texto("16/12/2026 25:00"), None),
            (texto("mañana"), None),
            (Celda::Fecha(46_372.0), Some("2026-12-16")),
            (Celda::Numero(46_372.75), Some("2026-12-16")),
            (Celda::Numero(1.0), Some("1900-01-01")),
            (Celda::Numero(59.0), Some("1900-02-28")),
            // El 29 de febrero de 1900 no existió.
            (Celda::Numero(60.0), None),
            (Celda::Numero(61.0), Some("1900-03-01")),
            (Celda::Numero(0.5), None),
            (Celda::Numero(-3.0), None),
            (Celda::Numero(2_958_465.0), Some("9999-12-31")),
            (Celda::Numero(2_958_466.0), None),
            (Celda::Numero(f64::MAX), None),
            (Celda::Booleano(true), None),
            (Celda::Error, None),
        ] {
            assert_eq!(dia(celda.clone(), EPOCA).as_deref(), esperado, "{celda:?}");
        }
        // El mismo día está 1462 antes en los libros de 1904.
        assert_eq!(
            dia(Celda::Fecha(44_910.0), Epoca::Desde1904).as_deref(),
            Some("2026-12-16")
        );
    }

    #[test]
    fn r11_horas_solas_con_fecha_y_en_fraccion_de_dia() {
        let inicio = Fecha::desde_texto("2026-12-16");
        let hora = |celda: Celda| leer_horario(&celda, inicio, EPOCA).ok();
        for (celda, esperado) in [
            (texto("8:05"), "2026-12-16T08:05:00-06:00"),
            (texto("23:59:59"), "2026-12-16T23:59:59-06:00"),
            (texto("2026-12-17 02:00"), "2026-12-17T02:00:00-06:00"),
            (texto("17/12/2026  02:00:30"), "2026-12-17T02:00:30-06:00"),
            (texto("2026-12-17T02:00:00"), "2026-12-17T02:00:00-06:00"),
            (Celda::Fecha(0.75), "2026-12-16T18:00:00-06:00"),
            (Celda::Fecha(0.0), "2026-12-16T00:00:00-06:00"),
            (Celda::Numero(46_373.25), "2026-12-17T06:00:00-06:00"),
            // 13:20 no tiene una fracción exacta: se redondea a segundos.
            (
                Celda::Fecha(46_372.0 + 48_000.0 / 86_400.0),
                "2026-12-16T13:20:00-06:00",
            ),
        ] {
            assert_eq!(hora(celda.clone()), instante(esperado), "{celda:?}");
        }
        for mala in [
            texto("24:00"),
            texto("8"),
            texto("08:60"),
            texto("8:00 pm"),
            texto("2026-12-17"),
            texto("2026-13-01 08:00"),
            texto("08:00:00:00"),
            // Al redondear pasaría al día siguiente sin decirlo.
            Celda::Fecha(0.999_999),
            Celda::Booleano(true),
            Celda::Error,
        ] {
            assert_eq!(hora(mala.clone()), None, "{mala:?}");
        }
    }

    #[test]
    fn r11_lo_ilegible_queda_senalado_sin_repetir_el_valor() {
        let fila = con(&[
            (Destino::FechaInicio, texto("31/02/2026")),
            (Destino::CitaCarga, texto("a las 9")),
            (Destino::SalidaCarga, texto("2026-12-16")),
            (Destino::Folio, Celda::Error),
            (Destino::TramoNumero, texto("1.5")),
            (Destino::RequiereRegresoOrigen, texto("quizá")),
            (Destino::Ruta, texto(&"x".repeat(101))),
            (Destino::Operador, texto("Juan\nPérez")),
        ]);
        assert_eq!(
            codigos(&fila),
            [
                ("folio", "tipo_invalido"),
                ("operador", "caracter_invalido"),
                ("fecha_inicio", "fecha_invalida"),
                ("tramo_numero", "tramo_invalido"),
                ("ruta", "texto_largo"),
                // La salida y la descarga son horas solas: el error es de la fecha.
                ("cita_carga", "hora_invalida"),
                ("salida_carga", "falta_hora"),
                ("requiere_regreso_origen", "bandera_invalida"),
            ]
        );
        assert_eq!(fila.valores[&Destino::FechaInicio], "31/02/2026");
        for hallazgo in &fila.hallazgos {
            for valor in ["31/02", "a las 9", "quizá", "Juan", "1.5", "xxx"] {
                assert!(!hallazgo.mensaje.contains(valor), "{hallazgo:?}");
            }
        }
    }

    #[test]
    fn r11_regreso_y_numero_de_tramo() {
        for (celda, esperado) in [
            (texto("Sí"), true),
            (texto("X"), true),
            (Celda::Numero(1.0), true),
            (Celda::Booleano(true), true),
            (texto("no"), false),
            (texto(""), false),
        ] {
            let fila = con(&[(Destino::RequiereRegresoOrigen, celda)]);
            assert_eq!(codigos(&fila), []);
            assert_eq!(fila.tramo.requiere_regreso, esperado);
        }
        let numero = |celda| con(&[(Destino::TramoNumero, celda)]).tramo_numero;
        assert_eq!(numero(texto("03")), Some(3));
        assert_eq!(numero(Celda::Numero(2.0)), Some(2));
        assert_eq!(numero(Celda::Numero(0.0)), None);
        assert_eq!(numero(Celda::Numero(-1.0)), None);
        assert_eq!(numero(texto("99999999999")), None);
    }

    #[test]
    fn r16_los_lugares_quedan_con_un_solo_espacio_entre_palabras() {
        let fila = con(&[
            (Destino::Origen, texto(" Patio  Norte ")),
            (Destino::LugarCarga, texto("Planta\u{a0}\tSilao")),
            (Destino::Destino, texto("Patio\nSur")),
            (Destino::Ruta, texto("NTE -  SUR")),
            (Destino::Unidad, texto("B  201")),
        ]);
        assert_eq!(codigos(&fila), []);
        assert_eq!(fila.tramo.origen.as_deref(), Some("Patio Norte"));
        assert_eq!(fila.tramo.lugar_carga.as_deref(), Some("Planta Silao"));
        assert_eq!(fila.tramo.destino.as_deref(), Some("Patio Sur"));
        assert_eq!(fila.tramo.ruta.as_deref(), Some("NTE - SUR"));
        assert_eq!(fila.valores[&Destino::Origen], "Patio Norte");
        // El económico es un identificador: no se toca.
        assert_eq!(fila.economico.as_deref(), Some("B  201"));
    }
}

//! INFRASTRUCTURE: leer un libro `.xlsx` que llega de fuera (R8–R10; design §4).
//!
//! El análisis corre en un proceso hijo del mismo programa ([`hijo`]), sin
//! entorno y con tope de tiempo y memoria: [`proceso`] lo inicia, lo vigila y
//! recibe un resultado acotado. El hijo revisa el paquete completo
//! ([`paquete`]) antes de entregarlo a `calamine` ([`lectura`]).

pub mod hijo;
mod lectura;
mod paquete;
pub mod proceso;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::domain::fechas::Fecha;
use crate::domain::importaciones::Destino;
use crate::domain::importaciones::celdas::{Epoca, FilaLeida};
use crate::domain::importaciones::columnas::{Columna, FallaDeMapeo};
use crate::error::AppError;

/// Lo que se le pide al hijo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Orden {
    /// Encabezados y columnas de una hoja, o de todas.
    Hojas {
        hoja: Option<String>,
        fila_encabezado: Option<u32>,
    },
    /// Las filas que se van a revisar.
    Filas(Seleccion),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Seleccion {
    pub hoja: String,
    /// `None`: la detectada. `0`: sin encabezados, en el orden fijo.
    pub fila_encabezado: Option<u32>,
    /// Dato → encabezado.
    pub mapeo: BTreeMap<Destino, String>,
    /// Dato → columna, donde el encabezado se repite.
    pub columnas: BTreeMap<Destino, u32>,
    /// `AAAA-MM-DD`: solo las filas que empiezan ese día.
    pub dia: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HojaLeida {
    pub nombre: String,
    pub oculta: bool,
    pub fila_encabezado: u32,
    pub columnas: Vec<ColumnaLeida>,
    pub filas: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColumnaLeida {
    pub columna: Columna,
    pub destino: Option<Destino>,
    /// Su valor en la primera fila de datos.
    pub ejemplo: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilasLeidas {
    pub fila_encabezado: u32,
    /// Dato → columna, ya comprobada en la hoja.
    pub columnas: BTreeMap<Destino, u32>,
    pub epoca: Epoca,
    /// En el orden del archivo.
    pub filas: Vec<FilaLeida>,
    /// Con datos, pero de otro día.
    pub fuera_de_fecha: u32,
}

/// Un tope que el libro supera.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tope {
    Bytes,
    Entradas,
    Descomprimido,
    Hojas,
    Filas,
    Columnas,
    Celdas,
    Caracteres,
    Seleccion,
    Valores,
    Memoria,
}

impl Tope {
    pub fn mensaje(self) -> &'static str {
        match self {
            Self::Bytes => "El archivo pesa más de 25 MB. Divídelo en libros más pequeños.",
            Self::Entradas => {
                "El libro tiene demasiadas partes internas. Copia los datos a un libro nuevo."
            }
            Self::Descomprimido => {
                "El libro ocupa más de 100 MB al abrirse. Copia los datos a un libro nuevo."
            }
            Self::Hojas => "El libro tiene más de 20 hojas. Deja solo las que vas a importar.",
            Self::Filas => {
                "Una hoja pasa de la fila 10 000. Borra las filas sobrantes, también las vacías \
                 con formato."
            }
            Self::Columnas => {
                "Una hoja pasa de la columna 100. Borra las columnas sobrantes, también las \
                 vacías con formato."
            }
            Self::Celdas => {
                "Las hojas del libro suman más de un millón de celdas. Deja solo las que vas a \
                 importar."
            }
            Self::Caracteres => "Una celda tiene más de 4 000 caracteres. Acórtala.",
            Self::Seleccion => {
                "La selección tiene más de 2 000 filas. Elige una sola fecha o divide la hoja."
            }
            Self::Valores => "La selección tiene demasiado texto. Divide la hoja.",
            Self::Memoria => {
                "El libro necesita demasiada memoria para abrirse. Copia los datos a un libro \
                 nuevo."
            }
        }
    }
}

/// Una opción del envío que no sirve con este libro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FallaDeOpcion {
    SinHoja,
    SinEncabezados,
    Mapeo(FallaDeMapeo),
}

impl FallaDeOpcion {
    pub fn regla(self) -> &'static str {
        match self {
            Self::SinHoja => "el libro no tiene una hoja con ese nombre",
            Self::SinEncabezados => "esa fila de la hoja está vacía; elige otra",
            Self::Mapeo(falla) => falla.regla(),
        }
    }
}

/// Por qué no se leyó el libro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rechazo {
    Limite(Tope),
    /// Con el mensaje completo, sin valores de las celdas.
    Invalido(String),
    Opcion {
        campo: String,
        falla: FallaDeOpcion,
    },
}

impl Rechazo {
    fn invalido(mensaje: impl Into<String>) -> Self {
        Self::Invalido(mensaje.into())
    }

    fn danado() -> Self {
        Self::invalido("El archivo está dañado o no es un libro de Excel. Guárdalo otra vez.")
    }
}

impl From<Rechazo> for AppError {
    fn from(rechazo: Rechazo) -> Self {
        match rechazo {
            Rechazo::Limite(tope) => Self::LimiteExcedido(tope.mensaje()),
            Rechazo::Invalido(mensaje) => Self::ArchivoInvalido(mensaje),
            Rechazo::Opcion { campo, falla } => Self::datos(&campo, falla.regla()),
        }
    }
}

/// Lo que contesta el hijo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Salida {
    Hojas(Vec<HojaLeida>),
    Filas(FilasLeidas),
}

/// `A1`, `AB12`… para decir dónde está una celda.
fn celda(fila: u32, columna: u32) -> String {
    let mut letras = Vec::new();
    let mut resto = columna;
    while resto > 0 {
        resto -= 1;
        letras.push(char::from(b'A' + u8::try_from(resto % 26).unwrap_or(0)));
        resto /= 26;
    }
    letras.iter().rev().collect::<String>() + &fila.to_string()
}

fn dia(texto: Option<&String>) -> Option<Fecha> {
    Fecha::desde_texto(texto?)
}

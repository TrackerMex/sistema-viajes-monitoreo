//! DOMAIN: importar programación desde Excel (specs/migracion-importar-informes,
//! R8–R16; design §§4 y 5). Sin SQL, HTTP ni lectura de archivos.
//!
//! [`columnas`] reconoce los encabezados, [`celdas`] convierte cada fila y
//! [`revision`] decide qué se importa y por qué no.

pub mod celdas;
pub mod columnas;
pub mod revision;

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

/// Topes del libro (design §4). Los bytes y las hojas se miden al abrirlo.
pub const MAXIMO_DE_BYTES: usize = 25 * 1024 * 1024;
pub const MAXIMO_DE_HOJAS: usize = 20;
pub const MAXIMO_DE_FILAS_POR_HOJA: u32 = 10_000;
pub const MAXIMO_DE_COLUMNAS: u32 = 100;
pub const MAXIMO_DE_CELDAS: u64 = 1_000_000;
pub const MAXIMO_DE_CARACTERES: usize = 4_000;
/// Filas que caben en una vista previa, y los bytes de sus valores.
pub const MAXIMO_DE_FILAS: usize = 2_000;
pub const MAXIMO_DE_VALORES: usize = 16 * 1024 * 1024;

/// Los 20 datos que puede llenar una columna. Ningún dato real, GPS, estado ni
/// autor: los registra monitoreo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Destino {
    Folio,
    Unidad,
    Placas,
    IdEquipos,
    Operador,
    Telefono,
    FechaInicio,
    FechaFin,
    TramoNumero,
    Ruta,
    Origen,
    LugarCarga,
    Destino,
    SalidaPatio,
    CitaCarga,
    SalidaCarga,
    DescargaProgramada,
    RequiereRegresoOrigen,
    RegresoOrigenProgramado,
    Instrucciones,
}

/// Clave, nombre en pantalla y otros encabezados que lo nombran en los libros
/// del equipo (`index.html` L9430–9554 de `legacy/bitacora`).
type Ficha = (Destino, &'static str, &'static str, &'static [&'static str]);

const FICHAS: [Ficha; 20] = [
    (
        Destino::Folio,
        "folio",
        "Folio",
        &["pedido", "referencia", "embarque"],
    ),
    (
        Destino::Unidad,
        "unidad",
        "Unidad",
        &["economico", "eco", "tracto"],
    ),
    (Destino::Placas, "placas", "Placas", &["placa"]),
    (
        Destino::IdEquipos,
        "id_equipos",
        "ID equipos",
        &["id equipo", "equipos", "gps", "imei"],
    ),
    (
        Destino::Operador,
        "operador",
        "Operador",
        &["chofer", "conductor"],
    ),
    (
        Destino::Telefono,
        "telefono",
        "Teléfono",
        &["telefonos", "celular", "contacto"],
    ),
    (
        Destino::FechaInicio,
        "fecha_inicio",
        "Fecha inicio",
        &["fecha", "fecha despacho", "programacion"],
    ),
    (
        Destino::FechaFin,
        "fecha_fin",
        "Fecha fin",
        &["fecha final", "fin"],
    ),
    (
        Destino::TramoNumero,
        "tramo_numero",
        "Tramo",
        &["numero tramo", "secuencia"],
    ),
    (Destino::Ruta, "ruta", "Ruta", &["carril", "recorrido"]),
    (Destino::Origen, "origen", "Origen", &["salida", "base"]),
    (
        Destino::LugarCarga,
        "lugar_carga",
        "Lugar de carga",
        &["carga", "planta"],
    ),
    (
        Destino::Destino,
        "destino",
        "Destino",
        &["entrega", "descarga"],
    ),
    (
        Destino::SalidaPatio,
        "salida_patio",
        "Salida de patio",
        &["salida programada", "inicio de ruta", "salida"],
    ),
    (
        Destino::CitaCarga,
        "cita_carga",
        "Cita de carga",
        &["carga programada", "entrada carga"],
    ),
    (
        Destino::SalidaCarga,
        "salida_carga",
        "Salida de carga",
        &["salida carga programada"],
    ),
    (
        Destino::DescargaProgramada,
        "descarga_programada",
        "Descarga programada",
        &["descarga", "cita descarga"],
    ),
    (
        Destino::RequiereRegresoOrigen,
        "requiere_regreso_origen",
        "Regreso requerido",
        &["requiere regreso", "regreso origen", "retorno"],
    ),
    (
        Destino::RegresoOrigenProgramado,
        "regreso_origen_programado",
        "Regreso programado",
        &["retorno programado", "fecha de regreso"],
    ),
    (
        Destino::Instrucciones,
        "instrucciones",
        "Instrucciones",
        &["observaciones", "notas"],
    ),
];

impl Destino {
    pub fn todos() -> impl Iterator<Item = Self> {
        FICHAS.iter().map(|ficha| ficha.0)
    }

    fn ficha(self) -> &'static Ficha {
        // FICHAS va en el orden del enum; lo comprueba una prueba.
        &FICHAS[self as usize]
    }

    /// El nombre del campo en el contrato.
    pub fn clave(self) -> &'static str {
        self.ficha().1
    }

    /// El nombre en los mensajes.
    pub fn nombre(self) -> &'static str {
        self.ficha().2
    }

    /// El destino de una clave. `fecha` y `equipos` son las del PHP.
    pub fn desde_clave(clave: &str) -> Option<Self> {
        match clave {
            "fecha" => Some(Self::FechaInicio),
            "equipos" => Some(Self::IdEquipos),
            _ => FICHAS.iter().find(|f| f.1 == clave).map(|f| f.0),
        }
    }

    /// Sin una columna para estos datos no se puede importar (R11). El tramo,
    /// la carga, la ruta y lo demás pueden faltar.
    pub fn obligatorio(self) -> bool {
        matches!(
            self,
            Self::Folio
                | Self::Unidad
                | Self::Operador
                | Self::FechaInicio
                | Self::Origen
                | Self::Destino
                | Self::SalidaPatio
                | Self::CitaCarga
                | Self::SalidaCarga
                | Self::DescargaProgramada
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gravedad {
    /// Impide importar el archivo.
    Error,
    /// Informa; la fila se importa o se omite.
    Aviso,
}

/// Algo que decir de una fila. Nunca repite el valor de la celda (R14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hallazgo {
    pub campo: Option<Destino>,
    pub gravedad: Gravedad,
    pub codigo: &'static str,
    pub mensaje: Cow<'static, str>,
    pub correccion: &'static str,
}

impl Hallazgo {
    pub fn error(
        campo: Option<Destino>,
        codigo: &'static str,
        mensaje: impl Into<Cow<'static, str>>,
        correccion: &'static str,
    ) -> Self {
        Self {
            campo,
            gravedad: Gravedad::Error,
            codigo,
            mensaje: mensaje.into(),
            correccion,
        }
    }

    pub fn aviso(
        campo: Option<Destino>,
        codigo: &'static str,
        mensaje: impl Into<Cow<'static, str>>,
        correccion: &'static str,
    ) -> Self {
        Self {
            gravedad: Gravedad::Aviso,
            ..Self::error(campo, codigo, mensaje, correccion)
        }
    }

    pub fn es_error(&self) -> bool {
        self.gravedad == Gravedad::Error
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r10_los_20_destinos_van_en_orden_y_ninguno_es_de_monitoreo() {
        for (i, destino) in Destino::todos().enumerate() {
            assert_eq!(destino as usize, i);
            let clave = destino.clave();
            assert_eq!(Destino::desde_clave(clave), Some(destino));
            assert_eq!(serde_json::json!(destino), clave);
            assert!(
                !crate::domain::roles::campo_reservado_a_monitoreo(clave),
                "{clave}"
            );
        }
        assert_eq!(Destino::todos().count(), 20);
        assert_eq!(Destino::desde_clave("fecha"), Some(Destino::FechaInicio));
        assert_eq!(Destino::desde_clave("salida_patio_real"), None);
    }
}

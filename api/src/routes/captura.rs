//! Lectura del cuerpo de las escrituras del portal del cliente
//! (specs/migracion-portal-cliente, R4 y R5). A diferencia de serde, cada
//! error nombra el campo como el contrato (`tramos[2].cita_carga`) y su
//! regla, y nunca repite el valor recibido.

use std::fmt;

use serde::Deserializer;
use serde::de::{Deserialize, DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};

use crate::domain::estados::instante_valido;
use crate::domain::roles::campo_reservado_a_monitoreo;
use crate::error::AppError;

const OBLIGATORIO: &str = "es obligatorio";
const DESCONOCIDO: &str = "no es un campo de esta ruta";
const OBJETO: &str = "debe ser un objeto";
const TEXTO: &str = "debe ser un texto";
const CONTROL: &str = "no puede tener caracteres de control";
const ID: &str = "debe ser un número entero positivo";
const BANDERA: &str = "debe ser verdadero o falso";
const INSTANTE: &str = "debe ser fecha y hora RFC 3339 con segundos y zona";

/// `None`: el campo no vino. `Some(None)`: vino nulo o vacío.
pub type Campo<T> = Option<Option<T>>;

/// Límite de un texto y si admite saltos de línea.
#[derive(Debug, Clone, Copy)]
pub struct Texto {
    maximo: usize,
    regla: &'static str,
    lineas: bool,
}

impl Texto {
    /// `regla` es el texto del 400 si pasa de `maximo` caracteres.
    pub const fn hasta(maximo: usize, regla: &'static str) -> Self {
        Self {
            maximo,
            regla,
            lineas: false,
        }
    }

    /// Para `instrucciones`, `acciones` y `observaciones`.
    pub const fn con_lineas(self) -> Self {
        Self {
            lineas: true,
            ..self
        }
    }
}

pub const HASTA_100: Texto = Texto::hasta(100, "debe tener como máximo 100 caracteres");
pub const HASTA_150: Texto = Texto::hasta(150, "debe tener como máximo 150 caracteres");
pub const HASTA_190: Texto = Texto::hasta(190, "debe tener como máximo 190 caracteres");
pub const HASTA_255: Texto = Texto::hasta(255, "debe tener como máximo 255 caracteres");
pub const HASTA_500: Texto = Texto::hasta(500, "debe tener como máximo 500 caracteres");
pub const HASTA_2000: Texto = Texto::hasta(2_000, "debe tener como máximo 2000 caracteres");

/// `true` si la raíz o algún tramo trae un campo reservado a monitoreo (R4).
///
/// Mira el texto y no el valor ya leído: un decimal o una clave repetida no
/// dejan leerlo, y aun así el 403 va antes que ese 400. Si no es JSON, es
/// `false` y lo dice quien lo lee.
pub fn trae_campos_reservados(datos: &[u8]) -> bool {
    let mut json = serde_json::Deserializer::from_slice(datos);
    Nivel::Cuerpo
        .deserialize(&mut json)
        .and_then(|reservado| json.end().map(|()| reservado))
        .unwrap_or(false)
}

/// En qué parte del cuerpo se buscan los campos reservados.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Nivel {
    Cuerpo,
    /// El valor de `tramos`.
    Tramos,
    Tramo,
    /// Cualquier otro valor: ahí dentro no se buscan.
    Otro,
}

impl<'de> DeserializeSeed<'de> for Nivel {
    type Value = bool;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<bool, D::Error> {
        if self == Self::Otro {
            return IgnoredAny::deserialize(d).map(|_| false);
        }
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Nivel {
    type Value = bool;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JSON")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut campos: A) -> Result<bool, A::Error> {
        let mut reservado = false;
        while let Some(campo) = campos.next_key::<String>()? {
            reservado |= self != Self::Tramos && campo_reservado_a_monitoreo(&campo);
            let dentro = if self == Self::Cuerpo && campo == "tramos" {
                Self::Tramos
            } else {
                Self::Otro
            };
            reservado |= campos.next_value_seed(dentro)?;
        }
        Ok(reservado)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut lista: A) -> Result<bool, A::Error> {
        let dentro = if self == Self::Tramos {
            Self::Tramo
        } else {
            Self::Otro
        };
        let mut reservado = false;
        while let Some(elemento) = lista.next_element_seed(dentro)? {
            reservado |= elemento;
        }
        Ok(reservado)
    }
    fn visit_str<E>(self, _: &str) -> Result<bool, E> {
        Ok(false)
    }
    fn visit_unit<E>(self) -> Result<bool, E> {
        Ok(false)
    }
    fn visit_bool<E>(self, _: bool) -> Result<bool, E> {
        Ok(false)
    }
    fn visit_i64<E>(self, _: i64) -> Result<bool, E> {
        Ok(false)
    }
    fn visit_u64<E>(self, _: u64) -> Result<bool, E> {
        Ok(false)
    }
    fn visit_f64<E>(self, _: f64) -> Result<bool, E> {
        Ok(false)
    }
}

/// Un objeto del cuerpo con sus campos ya comprobados contra los que conoce
/// la ruta.
pub struct Objeto<'a> {
    prefijo: String,
    campos: &'a Map<String, Value>,
}

impl<'a> Objeto<'a> {
    /// El cuerpo entero.
    pub fn raiz(cuerpo: &'a Value, conocidos: &[&str]) -> Result<Self, AppError> {
        Self::leer(String::new(), "cuerpo", cuerpo, conocidos)
    }

    /// Un elemento de una lista; `numero` cuenta desde 1.
    pub fn elemento(
        lista: &str,
        numero: usize,
        valor: &'a Value,
        conocidos: &[&str],
    ) -> Result<Self, AppError> {
        let nombre = format!("{lista}[{numero}]");
        Self::leer(format!("{nombre}."), &nombre, valor, conocidos)
    }

    fn leer(
        prefijo: String,
        nombre: &str,
        valor: &'a Value,
        conocidos: &[&str],
    ) -> Result<Self, AppError> {
        let campos = valor
            .as_object()
            .ok_or_else(|| AppError::datos(nombre, OBJETO))?;
        if let Some(campo) = campos.keys().find(|c| !conocidos.contains(&c.as_str())) {
            return Err(AppError::datos(&format!("{prefijo}{campo}"), DESCONOCIDO));
        }
        Ok(Self { prefijo, campos })
    }

    /// 400 que nombra `campo` como el contrato.
    pub fn error(&self, campo: &str, regla: &'static str) -> AppError {
        AppError::datos(&format!("{}{campo}", self.prefijo), regla)
    }

    pub fn valor(&self, campo: &str) -> Option<&'a Value> {
        self.campos.get(campo)
    }

    /// Recortado a los lados; vacío cuenta como nulo.
    pub fn texto(&self, campo: &str, limite: Texto) -> Result<Campo<String>, AppError> {
        let Some(valor) = self.valor(campo) else {
            return Ok(None);
        };
        texto(valor, limite)
            .map(Some)
            .map_err(|regla| self.error(campo, regla))
    }

    pub fn id(&self, campo: &str) -> Result<Campo<i64>, AppError> {
        match self.valor(campo) {
            None => Ok(None),
            Some(Value::Null) => Ok(Some(None)),
            Some(valor) => valor
                .as_i64()
                .filter(|id| *id > 0)
                .map(|id| Some(Some(id)))
                .ok_or_else(|| self.error(campo, ID)),
        }
    }

    /// El valor de un campo ya leído; 400 si no vino o vino nulo o vacío.
    pub fn requerido<T>(&self, campo: &str, valor: Campo<T>) -> Result<T, AppError> {
        valor
            .flatten()
            .ok_or_else(|| self.error(campo, OBLIGATORIO))
    }

    pub fn bandera(&self, campo: &str) -> Result<Option<bool>, AppError> {
        self.valor(campo)
            .map(|valor| valor.as_bool().ok_or_else(|| self.error(campo, BANDERA)))
            .transpose()
    }

    /// Un instante RFC 3339 con zona explícita, como texto.
    pub fn instante(&self, campo: &str) -> Result<Campo<String>, AppError> {
        match self.valor(campo) {
            None => Ok(None),
            Some(Value::Null) => Ok(Some(None)),
            Some(Value::String(texto)) if texto.is_empty() => Ok(Some(None)),
            Some(Value::String(texto)) if instante_valido(texto) => Ok(Some(Some(texto.clone()))),
            Some(_) => Err(self.error(campo, INSTANTE)),
        }
    }
}

/// Un texto suelto (también el elemento de una lista): `None` si viene nulo o
/// vacío, o la regla que no cumple.
pub fn texto(valor: &Value, limite: Texto) -> Result<Option<String>, &'static str> {
    let texto = match valor {
        Value::Null => return Ok(None),
        Value::String(texto) => texto.trim(),
        _ => return Err(TEXTO),
    };
    if texto
        .chars()
        .any(|c| c.is_control() && !(limite.lineas && matches!(c, '\n' | '\r')))
    {
        return Err(CONTROL);
    }
    if texto.chars().count() > limite.maximo {
        return Err(limite.regla);
    }
    Ok((!texto.is_empty()).then(|| texto.to_owned()))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn r5_cada_error_nombra_el_campo_y_la_regla_sin_repetir_el_valor() {
        let cuerpo = json!({"folio": "a\u{7}b", "unidad_id": 1.5, "extra": "dato privado"});
        let error = Objeto::raiz(&cuerpo, &["folio", "unidad_id"])
            .err()
            .unwrap();
        assert_eq!(
            error.mensaje(),
            "Revisa «extra»: no es un campo de esta ruta."
        );
        let objeto = Objeto::raiz(&cuerpo, &["folio", "unidad_id", "extra"]).unwrap();
        assert_eq!(
            objeto.texto("folio", HASTA_100).err().unwrap().mensaje(),
            "Revisa «folio»: no puede tener caracteres de control."
        );
        assert_eq!(
            objeto.id("unidad_id").err().unwrap().mensaje(),
            "Revisa «unidad_id»: debe ser un número entero positivo."
        );
        let tramo = json!({"cita_carga": "2026-12-17T08:40:00"});
        let tramo = Objeto::elemento("tramos", 2, &tramo, &["cita_carga"]).unwrap();
        assert_eq!(
            tramo.instante("cita_carga").err().unwrap().mensaje(),
            "Revisa «tramos[2].cita_carga»: debe ser fecha y hora RFC 3339 con segundos y zona."
        );
    }

    #[test]
    fn r5_distingue_ausente_de_nulo_y_respeta_los_limites() {
        let cuerpo = json!({"a": null, "b": "  ", "c": " x\ny ", "d": "é".repeat(100),
                            "e": "é".repeat(101)});
        let objeto = Objeto::raiz(&cuerpo, &["a", "b", "c", "d", "e"]).unwrap();
        assert_eq!(objeto.texto("z", HASTA_100), Ok(None));
        assert_eq!(objeto.texto("a", HASTA_100), Ok(Some(None)));
        for campo in ["a", "b", "z"] {
            let valor = objeto.texto(campo, HASTA_100).unwrap();
            assert_eq!(
                objeto.requerido(campo, valor).err().unwrap().mensaje(),
                format!("Revisa «{campo}»: es obligatorio.")
            );
        }
        assert_eq!(objeto.texto("b", HASTA_100), Ok(Some(None)));
        assert!(objeto.texto("c", HASTA_100).is_err());
        assert_eq!(
            objeto.texto("c", HASTA_100.con_lineas()),
            Ok(Some(Some("x\ny".to_owned())))
        );
        assert!(objeto.texto("d", HASTA_100).is_ok());
        assert!(objeto.texto("e", HASTA_100).is_err());
        assert!(objeto.bandera("a").is_err());
        assert_eq!(objeto.id("a"), Ok(Some(None)));
    }

    #[test]
    fn r4_busca_campos_de_monitoreo_en_la_raiz_y_en_cada_tramo() {
        for reservado in [
            r#"{"estado":"completado"}"#,
            r#" {"tramos":[{"origen":"A"},{"descarga_real":null}]} "#,
            r#"{"gps_latitud":19.43}"#,
            r#"{"folio":"A","folio":"B","notas":null}"#,
            r#"{"tramos":[{"estado":1}],"tramos":[]}"#,
        ] {
            assert!(trae_campos_reservados(reservado.as_bytes()), "{reservado}");
        }
        for permitido in [
            r#"{"folio":"F","tramos":[{"origen":"A"}],"observaciones":"x"}"#,
            r#"{"tramos":{"estado":1},"origen":[{"estado":1}]}"#,
            r#"[{"estado":1}]"#,
            r#""estado""#,
            // Lo que no es JSON no se juzga: será un 400.
            r#"{"estado":1"#,
            r#"{"estado":1}{}"#,
            "",
        ] {
            assert!(!trae_campos_reservados(permitido.as_bytes()), "{permitido}");
        }
    }
}

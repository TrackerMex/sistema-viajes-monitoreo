//! Parámetros de URL de las rutas de lectura (specs/migracion-lectura-viajes,
//! R2), validados a mano en vez de con `Query<T>` y el crate `validator`
//! (design, «Parámetros de URL»): así se detectan los desconocidos y los
//! repetidos, y todo error es un `AppError`.
//!
//! Cada ruta declara sus parámetros con su [`Formato`]. [`leer`] recorre la
//! consulta en orden y responde 400 `datos_invalidos` con el primero que no
//! cumple, sin repetir su valor y antes de consultar la base.

use std::collections::HashMap;

use axum::extract::Path;
use axum::extract::rejection::PathRejection;

use crate::domain::fechas::Fecha;
use crate::domain::horarios::{Instante, segundos_de};
use crate::domain::paginacion::{LIMITE_MAXIMO, PAGINA_MAXIMA, Paginacion};
use crate::error::AppError;

const REGLA_DESCONOCIDO: &str = "no es un parámetro de esta ruta";
const REGLA_REPETIDO: &str = "viene más de una vez";
const REGLA_VACIO: &str = "no puede venir vacío";
const REGLA_OBLIGATORIO: &str = "es obligatorio";
const REGLA_ID: &str = "debe ser un número entero del 1 al 9223372036854775807";
const REGLA_IDS: &str = "debe ser una lista de 1 a 100 números enteros separados por comas";
const REGLA_FECHA: &str = "debe ser una fecha que existe, en formato AAAA-MM-DD";
const REGLA_RANGO: &str = "no puede ser posterior a «hasta»";
const REGLA_BANDERA: &str = "debe ser true o false";
const REGLA_TEXTO: &str = "debe tener de 1 a 100 caracteres sin contar los espacios de los lados";
const REGLA_CORREO: &str = "debe ser un correo de 3 a 255 caracteres con una @";
const REGLA_CONTROL: &str = "no puede tener caracteres de control";
const REGLA_INSTANTE: &str = "debe ser fecha y hora RFC 3339 con segundos y zona";

/// Máximo de ids en una lista.
const MAXIMO_DE_IDS: usize = 100;
/// Máximo de caracteres de un texto, sin los espacios de los lados.
const MAXIMO_DE_TEXTO: usize = 100;

/// Formato de un parámetro (R2).
#[derive(Debug, Clone, Copy)]
pub enum Formato {
    /// Entero de 1 a `i64::MAX`, solo dígitos.
    Id,
    /// De 1 a 100 ids separados por comas; los repetidos se toman una vez.
    Ids,
    /// `AAAA-MM-DD` de un día que existe.
    Fecha,
    /// `true` o `false`.
    Bandera,
    /// De 1 a `maximo` caracteres sin contar los espacios de los lados.
    Texto { maximo: usize, regla: &'static str },
    /// Un correo de 3 a 255 caracteres con una `@`.
    Correo,
    /// RFC 3339 con segundos y zona explícita (migracion-portal-cliente, R28).
    Instante,
    /// Entero de `minimo` a `maximo`, solo dígitos.
    Entero {
        minimo: i64,
        maximo: i64,
        regla: &'static str,
    },
    /// Uno de estos textos.
    UnoDe {
        opciones: &'static [&'static str],
        regla: &'static str,
    },
}

/// Un parámetro que acepta una ruta.
pub type Parametro = (&'static str, Formato);

pub const LIMITE: Parametro = (
    "limite",
    Formato::Entero {
        minimo: 1,
        maximo: LIMITE_MAXIMO,
        regla: "debe ser un número del 1 al 500",
    },
);

pub const PAGINA: Parametro = (
    "pagina",
    Formato::Entero {
        minimo: 1,
        maximo: PAGINA_MAXIMA,
        regla: "debe ser un número del 1 al 10000",
    },
);

pub const CLIENTES: Parametro = ("clientes", Formato::Ids);
pub const DESDE: Parametro = ("desde", Formato::Fecha);
pub const HASTA: Parametro = ("hasta", Formato::Fecha);
/// Texto de 1 a 100 caracteres sin contar los espacios de los lados.
pub const TEXTO: Formato = Formato::Texto {
    maximo: MAXIMO_DE_TEXTO,
    regla: REGLA_TEXTO,
};

/// Un valor ya validado.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Valor {
    Numero(i64),
    Ids(Vec<i64>),
    Fecha(Fecha),
    Bandera(bool),
    Texto(String),
}

/// Los parámetros de una petición, ya validados.
#[derive(Debug, Default)]
pub struct Parametros {
    valores: HashMap<&'static str, Valor>,
}

/// Lee la consulta cruda (`RawQuery`) con los parámetros que acepta la ruta.
/// Responde con el primer parámetro inválido en el orden de la consulta; un
/// `desde` posterior a `hasta` es inválido al leer la segunda de las dos
/// fechas, y el error nombra a `desde`.
pub fn leer(cruda: Option<&str>, aceptados: &[Parametro]) -> Result<Parametros, AppError> {
    let mut parametros = Parametros::default();
    let pares = url::form_urlencoded::parse(cruda.unwrap_or_default().as_bytes());
    for (nombre, valor) in pares {
        let Some((nombre, formato)) = aceptados.iter().find(|(aceptado, _)| *aceptado == nombre)
        else {
            return Err(AppError::invalido(&nombre, REGLA_DESCONOCIDO));
        };
        if parametros.valores.contains_key(nombre) {
            return Err(AppError::invalido(nombre, REGLA_REPETIDO));
        }
        if valor.is_empty() {
            return Err(AppError::invalido(nombre, REGLA_VACIO));
        }
        let valor = validar(*formato, &valor).map_err(|regla| AppError::invalido(nombre, regla))?;
        parametros.valores.insert(nombre, valor);
        if let (Some(desde), Some(hasta)) = (parametros.fecha("desde"), parametros.fecha("hasta"))
            && desde > hasta
        {
            return Err(AppError::invalido("desde", REGLA_RANGO));
        }
    }
    Ok(parametros)
}

fn validar(formato: Formato, valor: &str) -> Result<Valor, &'static str> {
    match formato {
        Formato::Id => entero(valor, 1, i64::MAX)
            .map(Valor::Numero)
            .ok_or(REGLA_ID),
        Formato::Ids => ids(valor).map(Valor::Ids).ok_or(REGLA_IDS),
        Formato::Fecha => Fecha::desde_texto(valor)
            .map(Valor::Fecha)
            .ok_or(REGLA_FECHA),
        Formato::Bandera => match valor {
            "true" => Ok(Valor::Bandera(true)),
            "false" => Ok(Valor::Bandera(false)),
            _ => Err(REGLA_BANDERA),
        },
        Formato::Texto { maximo, regla } => {
            let texto = valor.trim();
            let largo = texto.chars().count();
            if texto.chars().any(char::is_control) {
                Err(REGLA_CONTROL)
            } else if (1..=maximo).contains(&largo) {
                Ok(Valor::Texto(texto.to_owned()))
            } else {
                Err(regla)
            }
        }
        Formato::Correo => {
            let correo = valor.trim();
            let largo = correo.chars().count();
            if correo.chars().any(char::is_control) {
                Err(REGLA_CONTROL)
            } else if (3..=255).contains(&largo) && correo.matches('@').count() == 1 {
                Ok(Valor::Texto(correo.to_owned()))
            } else {
                Err(REGLA_CORREO)
            }
        }
        Formato::Instante => segundos_de(valor).map(Valor::Numero).ok_or(REGLA_INSTANTE),
        Formato::Entero {
            minimo,
            maximo,
            regla,
        } => entero(valor, minimo, maximo)
            .map(Valor::Numero)
            .ok_or(regla),
        Formato::UnoDe { opciones, regla } => opciones
            .iter()
            .find(|opcion| **opcion == valor)
            .map(|opcion| Valor::Texto((*opcion).to_owned()))
            .ok_or(regla),
    }
}

/// El `{id}` de una ruta. Uno mal formado no nombra ningún recurso: la ruta
/// responde el mismo 404 que con uno que no existe.
pub fn id_de_la_ruta(ruta: Result<Path<String>, PathRejection>) -> Option<i64> {
    let Path(id) = ruta.ok()?;
    entero(&id, 1, i64::MAX)
}

/// Solo dígitos, dentro del rango.
fn entero(texto: &str, minimo: i64, maximo: i64) -> Option<i64> {
    if texto.is_empty() || !texto.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let numero: i64 = texto.parse().ok()?;
    (minimo..=maximo).contains(&numero).then_some(numero)
}

fn ids(texto: &str) -> Option<Vec<i64>> {
    let mut lista: Vec<i64> = Vec::new();
    for (posicion, parte) in texto.split(',').enumerate() {
        if posicion >= MAXIMO_DE_IDS {
            return None;
        }
        let id = entero(parte, 1, i64::MAX)?;
        if !lista.contains(&id) {
            lista.push(id);
        }
    }
    Some(lista)
}

impl Parametros {
    pub fn id(&self, nombre: &str) -> Option<i64> {
        match self.valores.get(nombre) {
            Some(Valor::Numero(numero)) => Some(*numero),
            _ => None,
        }
    }

    /// Un id que la ruta pide siempre: sin él, 400 `datos_invalidos`.
    pub fn id_obligatorio(&self, nombre: &'static str) -> Result<i64, AppError> {
        self.id(nombre)
            .ok_or_else(|| AppError::invalido(nombre, REGLA_OBLIGATORIO))
    }

    /// Como `id_obligatorio`, para un instante: sus segundos Unix.
    pub fn instante_obligatorio(&self, nombre: &'static str) -> Result<Instante, AppError> {
        self.id(nombre)
            .ok_or_else(|| AppError::invalido(nombre, REGLA_OBLIGATORIO))
    }

    pub fn ids(&self, nombre: &str) -> Option<&[i64]> {
        match self.valores.get(nombre) {
            Some(Valor::Ids(ids)) => Some(ids),
            _ => None,
        }
    }

    pub fn fecha(&self, nombre: &str) -> Option<Fecha> {
        match self.valores.get(nombre) {
            Some(Valor::Fecha(fecha)) => Some(*fecha),
            _ => None,
        }
    }

    pub fn bandera(&self, nombre: &str) -> Option<bool> {
        match self.valores.get(nombre) {
            Some(Valor::Bandera(bandera)) => Some(*bandera),
            _ => None,
        }
    }

    /// Texto, correo u opción (ya sin espacios a los lados).
    pub fn texto(&self, nombre: &str) -> Option<&str> {
        match self.valores.get(nombre) {
            Some(Valor::Texto(texto)) => Some(texto),
            _ => None,
        }
    }

    /// `limite` y `pagina`, con 50 y 1 por omisión.
    pub fn paginacion(&self) -> Paginacion {
        let omision = Paginacion::default();
        Paginacion {
            limite: self.id("limite").unwrap_or(omision.limite),
            pagina: self.id("pagina").unwrap_or(omision.pagina),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const ACEPTADOS: &[Parametro] = &[
        ("unidad", Formato::Id),
        CLIENTES,
        DESDE,
        HASTA,
        ("con_tramos", Formato::Bandera),
        ("q", TEXTO),
        ("lector", Formato::Correo),
        ("inicio", Formato::Instante),
        LIMITE,
        PAGINA,
    ];

    fn error(consulta: &str) -> (String, String) {
        match leer(Some(consulta), ACEPTADOS) {
            Err(error) => (error.codigo().to_owned(), error.mensaje().into_owned()),
            Ok(_) => panic!("«{consulta}» debía ser inválida"),
        }
    }

    #[test]
    fn r2_lee_cada_formato() -> Result<(), AppError> {
        let p = leer(
            Some(
                "unidad=9223372036854775807&clientes=3,1,3&desde=2026-12-01&hasta=2026-12-01\
                 &con_tramos=false&q=%20Baj%C3%ADo%20&lector=A@b.mx&limite=500&pagina=10000",
            ),
            ACEPTADOS,
        )?;
        assert_eq!(p.id("unidad"), Some(i64::MAX));
        assert_eq!(p.ids("clientes"), Some(&[3, 1][..]));
        assert_eq!(p.fecha("desde"), p.fecha("hasta"));
        assert_eq!(p.bandera("con_tramos"), Some(false));
        assert_eq!(p.texto("q"), Some("Bajío"));
        assert_eq!(p.texto("lector"), Some("A@b.mx"));
        assert_eq!(
            p.paginacion(),
            Paginacion {
                limite: 500,
                pagina: 10_000
            }
        );
        assert_eq!(leer(None, ACEPTADOS)?.paginacion(), Paginacion::default());
        let p = leer(Some("inicio=2026-12-11T08:00:00-06:00"), ACEPTADOS)?;
        assert_eq!(p.instante_obligatorio("inicio"), Ok(1_796_997_600));
        assert!(p.instante_obligatorio("fin").is_err());
        Ok(())
    }

    #[test]
    fn r2_el_rango_invertido_se_nombra_al_leer_la_segunda_fecha() {
        for consulta in [
            "desde=2026-12-02&hasta=2026-12-01&limite=0",
            "hasta=2026-12-01&desde=2026-12-02&limite=0",
        ] {
            assert_eq!(
                error(consulta).1,
                "Revisa «desde»: no puede ser posterior a «hasta».",
                "{consulta}"
            );
        }
    }

    #[test]
    fn r2_un_texto_o_un_correo_con_caracteres_de_control_es_invalido() {
        for (consulta, parametro) in [
            ("q=a%00b", "q"),
            ("q=a%09b", "q"),
            ("lector=a%00@b.mx", "lector"),
        ] {
            let (codigo, mensaje) = error(consulta);
            assert_eq!(codigo, "datos_invalidos");
            assert!(
                mensaje.starts_with(&format!("Revisa «{parametro}»: ")),
                "{consulta}: {mensaje}"
            );
        }
    }

    #[test]
    fn r2_nombra_el_primer_invalido_sin_su_valor() {
        assert_eq!(
            error("limite=0&pagina=0"),
            (
                "datos_invalidos".to_owned(),
                "Revisa «limite»: debe ser un número del 1 al 500.".to_owned()
            )
        );
        assert_eq!(
            error("pagina=0&otro=1").1,
            "Revisa «pagina»: debe ser un número del 1 al 10000."
        );
        assert_eq!(
            error("ahora=2026-12-11").1,
            "Revisa «ahora»: no es un parámetro de esta ruta."
        );
        assert_eq!(
            error("unidad=2&q=x&unidad=2").1,
            "Revisa «unidad»: viene más de una vez."
        );
        assert_eq!(error("q=").1, "Revisa «q»: no puede venir vacío.");
        assert_eq!(error("q").1, "Revisa «q»: no puede venir vacío.");
        assert_eq!(
            error("desde=2026-12-12&hasta=2026-12-11").1,
            "Revisa «desde»: no puede ser posterior a «hasta»."
        );
        let largo = "n".repeat(300);
        let (_, mensaje) = error(&format!("{largo}=1"));
        assert_eq!(mensaje.chars().filter(|c| *c == 'n').count(), 40 + 2);
    }

    #[test]
    fn r2_rechaza_lo_que_sale_de_cada_formato() {
        for consulta in [
            "unidad=0",
            "unidad=%2B1",
            "unidad=1a",
            "unidad=9223372036854775808",
            "clientes=1,,2",
            "clientes=1,",
            "clientes=0",
            "desde=2026-02-30",
            "con_tramos=1",
            "q=%20%20",
            "lector=sinarroba",
            "lector=a@",
            "lector=a@b@c",
            "inicio=2026-12-11T08:00:00",
            "inicio=2026-12-11T08:00-06:00",
            "inicio=2026-12-11T08:00:00+06:00",
            "inicio=2026-02-30T08:00:00Z",
            "limite=501",
            "pagina=10001",
        ] {
            assert_eq!(error(consulta).0, "datos_invalidos", "{consulta}");
        }
        let cien = (1..=100)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        assert!(leer(Some(&format!("clientes={cien}")), ACEPTADOS).is_ok());
        assert_eq!(error(&format!("clientes={cien},101")).0, "datos_invalidos");
        let texto = "x".repeat(100);
        assert!(leer(Some(&format!("q={texto}")), ACEPTADOS).is_ok());
        assert_eq!(error(&format!("q={texto}x")).0, "datos_invalidos");
    }
}

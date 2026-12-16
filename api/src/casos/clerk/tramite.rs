//! Lo común a los trámites de operador con Clerk (migracion-administracion,
//! R8, R9 y R12): la cuenta de control que prueba la instancia, la ficha que
//! se tramita y por qué se rechaza. Los textos no llevan correos ni nada de
//! lo que responde Clerk salvo el `code` de un error (R15).

use std::fmt;

use sqlx::PgConnection;

use crate::casos::clerk::Detencion;
use crate::clerk::backend::{ClienteClerk, ErrorClerk, UsuarioClerk};
use crate::db::operador::{self, Ficha};

/// Largo máximo de un correo, el de `usuarios.email`.
const MAXIMO_CORREO: usize = 190;

/// Lo que todo trámite necesita saber.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tramite {
    /// La ficha que se tramita.
    pub usuario_id: i64,
    /// Otra cuenta ya vinculada, que entró con una sesión de la instancia de
    /// Clerk de este entorno: si la Backend API no la encuentra, la clave es
    /// de otra instancia.
    pub control_id: i64,
    /// Quién hace el trámite: queda en la bitácora de eventos.
    pub por: String,
}

/// Por qué no se hizo un trámite (código 2, sin cambiar nada en la base).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rechazo {
    NoExiste,
    Inactiva,
    NoEsNativa,
    YaVinculada,
    SinVinculo,
    ControlSinVinculo,
    ControlNoCoincide,
    CorreoConCuenta,
    IdentidadNoExiste,
    IdentidadBloqueada,
    IdentidadDeOtraCuenta,
    CorreoSinVerificar,
    CorreoDistinto,
    CorreoDeOtraFicha,
    FichaCambio,
    EstadoInestable,
    /// Clerk respondió con un error: su estado y el `code` del primero.
    Clerk {
        estado: u16,
        code: String,
    },
}

impl fmt::Display for Rechazo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoExiste => "la ficha no existe",
            Self::Inactiva => "la ficha está inactiva",
            Self::NoEsNativa => "la ficha se importó del PHP: este trámite es para altas nuevas",
            Self::YaVinculada => {
                "la ficha ya está vinculada a otra identidad de Clerk: revisa el caso, no se \
                 reasigna"
            }
            Self::SinVinculo => "la ficha no está vinculada a una identidad de Clerk",
            Self::ControlSinVinculo => {
                "la cuenta de --control no existe, está inactiva o no tiene un vínculo habilitado"
            }
            Self::ControlNoCoincide => {
                "Clerk no reconoce la cuenta de --control: la clave puede ser de otra instancia"
            }
            Self::CorreoConCuenta => {
                "el correo de la ficha ya tiene cuenta en Clerk: usa tracker-api clerk vincular"
            }
            Self::IdentidadNoExiste => "esa identidad no existe en la instancia de Clerk",
            Self::IdentidadBloqueada => "esa identidad está bloqueada en Clerk",
            Self::IdentidadDeOtraCuenta => {
                "esa identidad de Clerk es de otra cuenta de Tracker: revisa el caso, no se \
                 reasigna"
            }
            Self::CorreoSinVerificar => "la identidad no tiene un correo principal verificado",
            Self::CorreoDistinto => {
                "el correo principal de la identidad no es exactamente el que se espera"
            }
            Self::CorreoDeOtraFicha => "ese correo ya es de otra ficha",
            Self::FichaCambio => "la ficha cambió durante el trámite: vuelve a revisarla",
            Self::EstadoInestable => {
                "el estado de la ficha siguió cambiando durante el trámite: repite el comando"
            }
            Self::Clerk { estado, code } => {
                return write!(f, "Clerk respondió {estado} {code}");
            }
        })
    }
}

/// Un trámite que no terminó.
#[derive(Debug)]
pub enum Falla {
    Rechazo(Rechazo),
    /// Clerk o PostgreSQL no respondieron (código 1): se puede repetir.
    Detencion(Detencion),
}

impl From<Rechazo> for Falla {
    fn from(rechazo: Rechazo) -> Self {
        Self::Rechazo(rechazo)
    }
}

impl From<sqlx::Error> for Falla {
    fn from(error: sqlx::Error) -> Self {
        Self::Detencion(Detencion::Base(error))
    }
}

impl From<ErrorClerk> for Falla {
    fn from(error: ErrorClerk) -> Self {
        match error {
            ErrorClerk::NoResponde(detalle) => Self::Detencion(Detencion::ClerkNoResponde(detalle)),
            ErrorClerk::Respuesta { estado, code } => {
                Self::Rechazo(Rechazo::Clerk { estado, code })
            }
        }
    }
}

/// El correo como se guarda: recortado y en minúsculas. `None` si no tiene la
/// forma que acepta un alta de la web.
pub fn normalizar_correo(texto: &str) -> Option<String> {
    let correo = texto.trim().to_lowercase();
    let (local, dominio) = correo.split_once('@')?;
    let valido = !local.is_empty()
        && !dominio.is_empty()
        && !dominio.contains('@')
        && !correo.contains(char::is_whitespace)
        && !correo.contains(char::is_control)
        && correo.chars().count() <= MAXIMO_CORREO;
    valido.then_some(correo)
}

/// Coincidencia exacta tras recortar y pasar a minúsculas. No equipara alias
/// ni ignora acentos, aunque la columna de la base sí los ignore.
pub(super) fn mismo_correo(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// La identidad `clerk_id` de esta instancia; un 404 es `IdentidadNoExiste`.
pub(super) async fn identidad(clerk: &ClienteClerk, clerk_id: &str) -> Result<UsuarioClerk, Falla> {
    let identidad = clerk.obtener(clerk_id).await.map_err(|error| {
        if error.es_404() {
            Rechazo::IdentidadNoExiste.into()
        } else {
            Falla::from(error)
        }
    })?;
    if identidad.id == clerk_id {
        Ok(identidad)
    } else {
        Err(Rechazo::IdentidadNoExiste.into())
    }
}

/// La identidad tiene `correo` como dirección principal verificada.
pub(super) fn exigir_correo(identidad: &UsuarioClerk, correo: &str) -> Result<(), Rechazo> {
    match identidad.correo_principal.as_deref() {
        Some(principal) if identidad.principal_verificado => {
            if mismo_correo(principal, correo) {
                Ok(())
            } else {
                Err(Rechazo::CorreoDistinto)
            }
        }
        _ => Err(Rechazo::CorreoSinVerificar),
    }
}

/// Comprueba que la clave es de la instancia de este entorno antes de tramitar:
/// la Backend API encuentra la identidad de la cuenta de control, con el
/// correo de su ficha. Sin referencia o con una discrepancia, se detiene.
pub(super) async fn comprobar_instancia(
    clerk: &ClienteClerk,
    conn: &mut PgConnection,
    tramite: &Tramite,
) -> Result<(), Falla> {
    let control = operador::ficha(conn, tramite.control_id).await?;
    let (correo, clerk_id) = match control {
        Some(Ficha {
            correo,
            activo: true,
            baneado: false,
            clerk_user_id: Some(clerk_id),
            ..
        }) if tramite.control_id != tramite.usuario_id => (correo, clerk_id),
        _ => return Err(Rechazo::ControlSinVinculo.into()),
    };
    let identidad = identidad(clerk, &clerk_id)
        .await
        .map_err(|falla| match falla {
            Falla::Rechazo(Rechazo::IdentidadNoExiste) => Rechazo::ControlNoCoincide.into(),
            otra => otra,
        })?;
    exigir_correo(&identidad, &correo).map_err(|_| Rechazo::ControlNoCoincide.into())
}

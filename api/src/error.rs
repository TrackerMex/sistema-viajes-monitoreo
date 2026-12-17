//! INFRASTRUCTURE: `AppError`, el único tipo de error que llega al cliente.
//!
//! Se serializa como `{ "error": { "code": "<codigo_estable>", "message":
//! "<texto para el usuario>" } }` (docs/conventions.md, «Manejo de errores»).
//! El mensaje nunca lleva detalles internos: esos van a `tracing` donde se
//! produce el error.

use std::borrow::Cow;

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

/// Ya no es `Copy` (migracion-lectura-viajes): `Invalido` nombra un
/// parámetro de la URL, que puede ser uno que la ruta no conoce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    /// PostgreSQL no respondió a tiempo o rechazó la conexión.
    BaseNoDisponible,
    /// Sin token de Clerk válido (migracion-auth-roles, R2).
    SinSesion,
    /// Sin llaves de Clerk de menos de 24 h para verificar el token (R4).
    AutenticacionNoDisponible,
    /// Token válido, pero sin vínculo, usuario activo o rol efectivo (R6).
    SinAcceso,
    /// Rol de monitoreo sin el segundo factor verificado en la sesión (R11).
    DobleFactorRequerido,
    /// El rol no está en la lista de la guarda de la ruta (R12).
    SinPermiso,
    /// Convivencia (R12): capacidad apagada o fase desconocida.
    SoloLectura,
    /// Excepción de texto para las marcas de lectura (notificaciones, R9).
    SoloLecturaNotificaciones,
    /// El recurso no existe o el usuario no puede verlo (migracion-lectura-viajes,
    /// R13): la misma respuesta en los dos casos, para no confirmar que existe.
    NoEncontrado,
    /// La ruta existe, pero no con ese método: las de lectura solo aceptan
    /// GET (migracion-lectura-viajes, R1). La respuesta lleva `Allow`.
    MetodoNoPermitido,
    Conflicto,
    CuerpoGrande,
    TipoNoAdmitido,
    /// Administración: el id es válido, pero no hay cliente ni usuario.
    FichaNoEncontrada,
    /// Administración: falta `If-Match` al editar una ficha.
    VersionRequerida,
    /// Administración: la versión de `If-Match` ya no es la de la ficha.
    FichaActualizada,
    /// Administración (R5, R6): otro cliente ya tiene ese nombre.
    ClienteYaExiste,
    /// Administración (R7): el correo ya está en una ficha, activa o no.
    CorreoYaRegistrado,
    /// Administración (R10, R11): se añade un cliente inactivo.
    ClienteInactivo,
    /// Administración (R11, R12): un rol cliente activo se quedaría sin
    /// ningún cliente activo.
    SinClienteActivo,
    /// Administración (R9): acceso de un `admin` o de la cuenta propia.
    ReservadoAlOperador,
    /// Administración (R14): quitaría al último `admin` con acceso.
    UltimoAdmin,
    /// Administración (R9): el rol solo se edita en una cuenta activa.
    CuentaInactiva,
    /// Administración: la misma `Idempotency-Key` llegó con otros datos.
    EnvioConOtrosDatos,
    /// Enlace público (enlace-publico-seguimiento, R8): el token no tiene
    /// formato válido, no existe, está revocado o venció. Mismo cuerpo en
    /// los cuatro casos, sin decir cuál pasó.
    EnlaceNoDisponible,
    /// Enlace público (R1, R3): se repite un envío cuyo enlace ya se
    /// desactivó, se reemplazó o venció.
    EnlaceInactivo,
    /// Límite de peticiones de la ruta pública (R9): lleva los segundos de
    /// `Retry-After`.
    Limite {
        reintentar_en_segundos: u32,
    },
    /// Receptor de GPS (mapa-en-vivo, R2): sin el secreto del proveedor, o
    /// con el receptor apagado. El mismo error, sin decir cuál de los dos.
    GpsNoAutorizado,
    /// Receptor de GPS: demasiados reportes o demasiados intentos sin secreto.
    LimiteDeGps {
        reintentar_en_segundos: u32,
    },
    /// Un parámetro de la URL no cumple su regla (migracion-lectura-viajes,
    /// R2). El mensaje nombra el parámetro y la regla, nunca el valor.
    Invalido {
        parametro: String,
        regla: &'static str,
    },
    /// Un error que no es culpa del usuario; el detalle va a la traza.
    Interno,

    // ── Portal del cliente (migracion-portal-cliente) ──
    /// Como `NoEncontrado`, para lo demás que nombra el portal (R3).
    NoEncontradoDe(Recurso),
    /// `conflicto` de las rutas del portal (R8 y R9).
    ConflictoDelPortal,
    /// `empalme` (R17, R18 y R37).
    Empalme(Box<Empalmado>),
    /// `folio_repetido` (R19 y R20), con el folio que escribió el cliente.
    FolioRepetido(String),
    /// `estado_no_permite`: agregar un tramo a un viaje cerrado (R24).
    ViajeCerrado,
    /// `estado_no_permite`: corregir un tramo cerrado (R26).
    TramoCerrado,
    /// `sin_despacho` (R26 y R27).
    SinDespacho,
    /// `fuera_de_ventana` (R26).
    FueraDeVentana,
    /// `operador_repetido` (R32 y R33).
    OperadorRepetido,
    /// `operador_asignado` (R34), con el económico de la unidad.
    OperadorAsignado(String),
    /// `operador_requerido` (R37).
    OperadorRequerido,
    /// `unidad_repetida` (R35 y R37).
    UnidadRepetida,

    // ── Importar e informes (migracion-importar-informes) ──
    /// `limite_excedido`: un archivo, una selección o una copia de informe pasa
    /// de su tope. Lleva el mensaje completo, que dice cuál y qué hacer.
    LimiteExcedido(&'static str),
    /// `archivo_invalido`: el archivo se recibió, pero no se puede procesar o
    /// generar. Lleva el mensaje completo, sin valores de las celdas.
    ArchivoInvalido(String),
    /// `tipo_no_admitido` de las rutas que reciben un libro de Excel.
    ArchivoNoAdmitido,
    /// `conflicto` al guardar un informe cuya identidad ya tiene copia
    /// vigente del mismo autor (R22, cruce 10): el cuerpo lleva además
    /// `informe_id` y `version` de esa copia para poder reemplazarla.
    InformeDuplicado {
        id: i64,
        version: String,
    },
}

/// Lo que nombra un 404 del portal (migracion-portal-cliente, R3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recurso {
    Unidad,
    Operador,
    Contacto,
    Cliente,
    Tramo,
    /// Importar e informes (migracion-importar-informes).
    Plantilla,
    VistaPrevia,
    Informe,
}

/// Qué ya está ocupado en ese horario y por cuál viaje (R17).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Empalmado {
    /// `true` si se empalma la unidad; `false`, el operador.
    pub por_unidad: bool,
    /// El económico de la unidad o el nombre del operador.
    pub nombre: String,
    pub folio: String,
}

impl AppError {
    /// Aplica el mismo mensaje de R9 en la guarda y al volver a comprobar
    /// la fase dentro de la transacción. No transforma otros errores.
    pub fn para_notificaciones(self) -> Self {
        match self {
            Self::SoloLectura => Self::SoloLecturaNotificaciones,
            otro => otro,
        }
    }

    /// En las rutas del portal, una versión vencida o una clave usada en otro
    /// envío llevan el mensaje de R9 de migracion-portal-cliente. No
    /// transforma otros errores.
    pub fn para_portal(self) -> Self {
        match self {
            Self::Conflicto => Self::ConflictoDelPortal,
            otro => otro,
        }
    }

    pub fn estado(&self) -> StatusCode {
        match self {
            Self::BaseNoDisponible
            | Self::AutenticacionNoDisponible
            | Self::SoloLectura
            | Self::SoloLecturaNotificaciones => StatusCode::SERVICE_UNAVAILABLE,
            Self::SinSesion | Self::GpsNoAutorizado => StatusCode::UNAUTHORIZED,
            Self::SinAcceso | Self::DobleFactorRequerido | Self::SinPermiso => {
                StatusCode::FORBIDDEN
            }
            Self::NoEncontrado | Self::FichaNoEncontrada | Self::EnlaceNoDisponible => {
                StatusCode::NOT_FOUND
            }
            Self::Limite { .. } | Self::LimiteDeGps { .. } => StatusCode::TOO_MANY_REQUESTS,
            Self::Conflicto
            | Self::ClienteYaExiste
            | Self::CorreoYaRegistrado
            | Self::ClienteInactivo
            | Self::SinClienteActivo
            | Self::ReservadoAlOperador
            | Self::UltimoAdmin
            | Self::CuentaInactiva
            | Self::EnvioConOtrosDatos
            | Self::EnlaceInactivo => StatusCode::CONFLICT,
            Self::VersionRequerida => StatusCode::PRECONDITION_REQUIRED,
            Self::FichaActualizada => StatusCode::PRECONDITION_FAILED,
            Self::CuerpoGrande => StatusCode::PAYLOAD_TOO_LARGE,
            Self::TipoNoAdmitido => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::MetodoNoPermitido => StatusCode::METHOD_NOT_ALLOWED,
            Self::Invalido { .. } => StatusCode::BAD_REQUEST,
            Self::Interno => StatusCode::INTERNAL_SERVER_ERROR,
            // Portal del cliente.
            Self::NoEncontradoDe(_) => StatusCode::NOT_FOUND,
            Self::ConflictoDelPortal
            | Self::InformeDuplicado { .. }
            | Self::Empalme(_)
            | Self::FolioRepetido(_)
            | Self::ViajeCerrado
            | Self::TramoCerrado
            | Self::SinDespacho
            | Self::FueraDeVentana
            | Self::OperadorRepetido
            | Self::OperadorAsignado(_)
            | Self::OperadorRequerido
            | Self::UnidadRepetida => StatusCode::CONFLICT,
            // Importar e informes.
            Self::LimiteExcedido(_) => StatusCode::PAYLOAD_TOO_LARGE,
            Self::ArchivoInvalido(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::ArchivoNoAdmitido => StatusCode::UNSUPPORTED_MEDIA_TYPE,
        }
    }

    pub fn codigo(&self) -> &'static str {
        match self {
            Self::BaseNoDisponible => "base_no_disponible",
            Self::SinSesion => "sin_sesion",
            Self::AutenticacionNoDisponible => "autenticacion_no_disponible",
            Self::SinAcceso => "sin_acceso",
            Self::DobleFactorRequerido => "doble_factor_requerido",
            Self::SinPermiso => "sin_permiso",
            Self::SoloLectura | Self::SoloLecturaNotificaciones => "solo_lectura",
            Self::NoEncontrado | Self::FichaNoEncontrada | Self::EnlaceNoDisponible => {
                "no_encontrado"
            }
            Self::Limite { .. } => "limite",
            Self::LimiteDeGps { .. } => "limite_excedido",
            Self::GpsNoAutorizado => "gps_no_autorizado",
            Self::Conflicto
            | Self::CuentaInactiva
            | Self::EnvioConOtrosDatos
            | Self::EnlaceInactivo => "conflicto",
            Self::VersionRequerida => "version_requerida",
            Self::FichaActualizada => "ficha_actualizada",
            Self::ClienteYaExiste => "cliente_ya_existe",
            Self::CorreoYaRegistrado => "correo_ya_registrado",
            Self::ClienteInactivo => "cliente_inactivo",
            Self::SinClienteActivo => "sin_cliente_activo",
            Self::ReservadoAlOperador => "reservado_al_operador",
            Self::UltimoAdmin => "ultimo_admin",
            Self::CuerpoGrande => "cuerpo_demasiado_grande",
            Self::TipoNoAdmitido => "tipo_no_admitido",
            Self::MetodoNoPermitido => "metodo_no_permitido",
            Self::Invalido { .. } => "datos_invalidos",
            Self::Interno => "error_interno",
            // Portal del cliente.
            Self::NoEncontradoDe(_) => "no_encontrado",
            Self::ConflictoDelPortal | Self::InformeDuplicado { .. } => "conflicto",
            Self::Empalme(_) => "empalme",
            Self::FolioRepetido(_) => "folio_repetido",
            Self::ViajeCerrado | Self::TramoCerrado => "estado_no_permite",
            Self::SinDespacho => "sin_despacho",
            Self::FueraDeVentana => "fuera_de_ventana",
            Self::OperadorRepetido => "operador_repetido",
            Self::OperadorAsignado(_) => "operador_asignado",
            Self::OperadorRequerido => "operador_requerido",
            Self::UnidadRepetida => "unidad_repetida",
            // Importar e informes.
            Self::LimiteExcedido(_) => "limite_excedido",
            Self::ArchivoInvalido(_) => "archivo_invalido",
            Self::ArchivoNoAdmitido => "tipo_no_admitido",
        }
    }

    pub fn mensaje(&self) -> Cow<'static, str> {
        let texto = match self {
            Self::BaseNoDisponible => "La base de datos no responde.",
            Self::SinSesion => "Tu sesión no es válida o ya venció. Vuelve a iniciar sesión.",
            Self::AutenticacionNoDisponible => {
                "No se pudo comprobar tu sesión. Vuelve a intentarlo en unos minutos."
            }
            Self::SinAcceso => {
                "Tu cuenta no tiene acceso a Tracker. Pide a un administrador de monitoreo que \
                 la revise."
            }
            Self::DobleFactorRequerido => {
                "Para entrar como monitoreo activa el doble factor en tu cuenta."
            }
            Self::SinPermiso => "Tu rol no tiene permiso para esta sección.",
            Self::SoloLectura => "La aplicación está en modo de solo lectura.",
            Self::SoloLecturaNotificaciones => {
                "La aplicación está en modo solo lectura durante la convivencia. \
                 Las marcas de lectura se habilitarán tras el corte."
            }
            Self::NoEncontrado => "No encontramos ese viaje.",
            Self::EnlaceInactivo => "Ese enlace ya no está activo. Crea uno nuevo.",
            Self::EnlaceNoDisponible => "Este enlace venció o no está disponible.",
            Self::Limite { .. } | Self::LimiteDeGps { .. } => {
                "Espera un minuto y vuelve a intentarlo."
            }
            Self::GpsNoAutorizado => "El secreto del receptor de GPS falta o no es correcto.",
            Self::Conflicto => "El viaje cambió. Revisa los datos antes de guardar.",
            Self::FichaNoEncontrada => "No encontramos esa ficha.",
            Self::VersionRequerida => "Falta la versión de la ficha. Vuelve a cargarla.",
            Self::FichaActualizada => "Esta ficha cambió. Vuelve a cargarla antes de guardar.",
            Self::ClienteYaExiste => "Ya hay un cliente con ese nombre.",
            Self::CorreoYaRegistrado => "Ese correo ya está registrado en otra cuenta.",
            Self::ClienteInactivo => "Ese cliente está inactivo. Reactívalo antes de asignarlo.",
            Self::SinClienteActivo => "Asigna al menos un cliente activo a esta cuenta.",
            Self::ReservadoAlOperador => {
                "El acceso de un administrador y el de tu propia cuenta los cambia el operador."
            }
            Self::UltimoAdmin => "Es el último administrador con acceso. No se puede quitar.",
            Self::CuentaInactiva => "La cuenta está inactiva. Reactívala antes de cambiar su rol.",
            Self::EnvioConOtrosDatos => "Ese envío ya se usó con otros datos. Vuelve a capturarlo.",
            Self::CuerpoGrande => "La petición supera el tamaño permitido.",
            Self::TipoNoAdmitido => "Envía el contenido como JSON.",
            Self::MetodoNoPermitido => "El método solicitado no está permitido.",
            Self::Invalido { parametro, regla } => {
                return Cow::Owned(format!("Revisa «{parametro}»: {regla}."));
            }
            Self::Interno => "Ocurrió un error inesperado. Vuelve a intentarlo.",
            // Portal del cliente.
            Self::NoEncontradoDe(Recurso::Unidad) => "No encontramos esa unidad.",
            Self::NoEncontradoDe(Recurso::Operador) => "No encontramos ese operador.",
            Self::NoEncontradoDe(Recurso::Contacto) => "No encontramos ese contacto.",
            Self::NoEncontradoDe(Recurso::Cliente) => "No encontramos ese cliente.",
            Self::NoEncontradoDe(Recurso::Tramo) => "No encontramos ese tramo.",
            Self::ConflictoDelPortal => {
                "Alguien cambió estos datos mientras los editabas. Vuelve a cargarlos y revisa \
                 tus cambios."
            }
            Self::InformeDuplicado { .. } => {
                "Ya guardaste una copia de este informe. Reemplázala para actualizarla."
            }
            Self::Empalme(con) => {
                let recurso = if con.por_unidad {
                    "La unidad"
                } else {
                    "El operador"
                };
                return Cow::Owned(format!(
                    "{recurso} {} ya tiene el viaje {} en ese horario.",
                    con.nombre, con.folio
                ));
            }
            Self::FolioRepetido(folio) => {
                return Cow::Owned(format!(
                    "Ya hay un viaje con el folio {folio}. Usa otro folio."
                ));
            }
            Self::ViajeCerrado => {
                "Este viaje ya terminó o se canceló: no se le pueden agregar tramos."
            }
            Self::TramoCerrado => "Este tramo ya terminó o se canceló: no se puede corregir.",
            Self::SinDespacho => {
                "Este tramo no tiene un despacho que se pueda corregir. Avísale a monitoreo."
            }
            Self::FueraDeVentana => {
                "Este tramo se capturó otro día. Pide una solicitud de edición del tramo."
            }
            Self::OperadorRepetido => "Ya hay un operador con ese nombre.",
            Self::OperadorAsignado(economico) => {
                return Cow::Owned(format!(
                    "El operador está asignado a la unidad {economico}. Asígnale otro operador \
                     a la unidad antes de darlo de baja."
                ));
            }
            Self::OperadorRequerido => {
                "La unidad tiene viajes activos: asígnale otro operador en vez de quitarlo."
            }
            Self::UnidadRepetida => "Ya hay una unidad con ese económico.",
            // Importar e informes.
            Self::NoEncontradoDe(Recurso::Plantilla) => "No encontramos esa plantilla.",
            Self::NoEncontradoDe(Recurso::VistaPrevia) => "No encontramos esa vista previa.",
            Self::NoEncontradoDe(Recurso::Informe) => "No encontramos ese informe.",
            Self::LimiteExcedido(mensaje) => mensaje,
            Self::ArchivoInvalido(mensaje) => return Cow::Owned(mensaje.clone()),
            Self::ArchivoNoAdmitido => "Sube un libro de Excel con extensión .xlsx.",
        };
        Cow::Borrowed(texto)
    }

    /// Un parámetro de URL inválido. El nombre llega de la petición: se
    /// recorta a 40 caracteres.
    pub fn datos(campo: &str, regla: &'static str) -> Self {
        Self::invalido(campo, regla)
    }

    pub fn invalido(parametro: &str, regla: &'static str) -> Self {
        Self::Invalido {
            parametro: parametro.chars().take(40).collect(),
            regla,
        }
    }
}

#[derive(Serialize)]
struct Cuerpo {
    error: Detalle,
}

#[derive(Serialize)]
struct Detalle {
    code: &'static str,
    message: Cow<'static, str>,
    /// Solo en el 409 de copia duplicada (cruce 10): la copia vigente.
    #[serde(skip_serializing_if = "Option::is_none")]
    informe_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<String>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let reintentar = match self {
            Self::Limite {
                reintentar_en_segundos,
            }
            | Self::LimiteDeGps {
                reintentar_en_segundos,
            } => Some(reintentar_en_segundos),
            _ => None,
        };
        let (informe_id, version) = match &self {
            Self::InformeDuplicado { id, version } => (Some(*id), Some(version.clone())),
            _ => (None, None),
        };
        let cuerpo = Cuerpo {
            error: Detalle {
                code: self.codigo(),
                message: self.mensaje(),
                informe_id,
                version,
            },
        };
        let mut respuesta = (self.estado(), Json(cuerpo)).into_response();
        if let Some(segundos) = reintentar
            && let Ok(valor) = axum::http::HeaderValue::from_str(&segundos.to_string())
        {
            respuesta
                .headers_mut()
                .insert(axum::http::header::RETRY_AFTER, valor);
        }
        respuesta
    }
}

impl AppError {
    /// Un error de SQLx: `BaseNoDisponible` si PostgreSQL no responde (o el
    /// pool ya se cerró, al apagar), `Interno` en otro caso. El detalle va a
    /// la traza, no al cliente.
    pub fn de_la_base(error: &sqlx::Error) -> Self {
        match error {
            sqlx::Error::PoolTimedOut
            | sqlx::Error::PoolClosed
            | sqlx::Error::Io(_)
            | sqlx::Error::Tls(_) => {
                tracing::warn!(%error, "PostgreSQL no responde");
                Self::BaseNoDisponible
            }
            _ => {
                tracing::error!(%error, "error de PostgreSQL");
                Self::Interno
            }
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        Self::de_la_base(&error)
    }
}

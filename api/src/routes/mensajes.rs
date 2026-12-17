//! Conversación de un viaje, aviso al operador y campana de mensajes
//! (mensajes-viaje, R1–R8). Los cuatro roles conversan; solo monitoreo avisa al
//! operador. El orden es rol, fase, viaje y, al final, cabeceras y cuerpo.

use axum::{
    Json, Router,
    extract::{FromRequest, Path, RawQuery, Request, State, rejection::PathRejection},
    http::StatusCode,
    middleware,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{
    AppState,
    auth::UsuarioMonitoreo,
    envio::EnvioDeAlta,
    escritura::{EscrituraDeNotificaciones, EscrituraNativa},
    notificaciones,
    parametros::{self, Formato, Parametro},
    respuestas::{ErrorDeLaApi, ErroresConSesion, ErroresDeLectura, sin_cache, solo},
};
use crate::casos::mensajes::{
    avisar_operador::avisar_operador,
    comprobar_viaje,
    enviar_mensaje::enviar_mensaje,
    listar_mensajes::{Pagina, listar_mensajes},
    notificaciones_mensajes::{Marca, SinLeer, listar_sin_leer, marcar_leidos},
};
use crate::db::mensajes::{Aviso, Conversacion, Mensaje};
use crate::domain::mensajes::{LIMITE_MAXIMO, LIMITE_POR_OMISION, enlace_de_whatsapp};
use crate::domain::roles::Usuario;
use crate::error::AppError;

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/viajes/{id}/mensajes",
            solo("GET, POST", get(listar).post(enviar)),
        )
        .route(
            "/api/v2/viajes/{id}/avisos-operador",
            solo("POST", post(avisar)),
        )
        .route(
            "/api/v2/notificaciones/mensajes",
            solo("GET", get(sin_leer)),
        )
        .route(
            "/api/v2/notificaciones/mensajes/marcar-leida",
            solo("POST", post(marcar_leida)),
        )
        .route(
            "/api/v2/notificaciones/mensajes/marcar-todas",
            solo("POST", post(marcar_todas)),
        )
        .layer(middleware::map_response(sin_cache))
}

// ── Contrato ────────────────────────────────────────────────────────────

/// Quién escribió un mensaje.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum OrigenDeMensaje {
    Monitoreo,
    Cliente,
    /// Lo propuso una regla y lo aprobó monitoreo.
    Regla,
}

#[derive(Serialize, ToSchema)]
pub struct MensajeDeViaje {
    pub id: i64,
    pub viaje_id: i64,
    pub autor_nombre: String,
    #[schema(value_type = OrigenDeMensaje)]
    pub origen: String,
    /// Texto literal: la web no lo interpreta como HTML.
    pub cuerpo: String,
    /// Clave de la regla, solo con `origen` = `regla`.
    #[schema(required)]
    pub regla_proponente: Option<String>,
    #[schema(format = DateTime)]
    pub created_at: String,
}

/// Los mensajes más recientes, en orden cronológico.
#[derive(Serialize, ToSchema)]
pub struct ConversacionDeViaje {
    pub mensajes: Vec<MensajeDeViaje>,
    /// Todos los mensajes del viaje.
    pub total: i64,
    /// Hay mensajes antes del primero de esta respuesta: pídelos con
    /// `antes_de` igual al `id` de ese primero.
    pub hay_anteriores: bool,
    pub limite: i64,
}

#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MensajeNuevo {
    /// De 1 a 2 000 caracteres, sin contar los espacios de los lados.
    #[schema(min_length = 1, max_length = 2000)]
    pub cuerpo: String,
}

#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AvisoNuevo {
    /// De 1 a 1 000 caracteres, sin contar los espacios de los lados.
    #[schema(min_length = 1, max_length = 1000)]
    pub mensaje: String,
    /// El tramo del que habla el aviso, si es de uno solo.
    #[schema(minimum = 1, nullable = false)]
    pub tramo_id: Option<i64>,
}

/// Un aviso ya registrado. No repite el teléfono: solo va en `wa_me_url`.
#[derive(Serialize, ToSchema)]
pub struct AvisoAlOperador {
    pub id: i64,
    pub viaje_id: i64,
    #[schema(required)]
    pub tramo_id: Option<i64>,
    /// Nombre del operador, si el viaje lo tiene.
    #[schema(required)]
    pub operador: Option<String>,
    pub mensaje: String,
    #[schema(format = DateTime)]
    pub created_at: String,
}

#[derive(Serialize, ToSchema)]
pub struct RespuestaDeAviso {
    pub aviso: AvisoAlOperador,
    /// Abre WhatsApp con el texto escrito. Tracker no envía nada.
    #[schema(example = "https://wa.me/<digitos>?text=<mensaje>")]
    pub wa_me_url: String,
}

/// El último mensaje de la otra parte.
#[derive(Serialize, ToSchema)]
pub struct UltimoMensaje {
    pub id: i64,
    pub autor_nombre: String,
    #[schema(value_type = OrigenDeMensaje)]
    pub origen: String,
    pub cuerpo: String,
    #[schema(format = DateTime)]
    pub created_at: String,
}

#[derive(Serialize, ToSchema)]
pub struct ConversacionSinLeer {
    pub viaje_id: i64,
    pub folio: String,
    /// Nombre del cliente.
    pub cliente: String,
    pub ultimo_mensaje: UltimoMensaje,
    /// Sin leer de este viaje.
    pub no_leidos: i64,
}

#[derive(Serialize, ToSchema)]
pub struct MensajesSinLeer {
    /// Hasta 50, de la que tiene el mensaje más reciente a la más antigua.
    pub conversaciones: Vec<ConversacionSinLeer>,
    /// Mensajes sin leer en total, también los de conversaciones que no caben.
    pub no_leidos: i64,
    /// `true` durante la convivencia: todavía no se puede marcar como leído.
    pub solo_lectura: bool,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MarcaDeMensajes {
    #[schema(minimum = 1)]
    pub viaje_id: i64,
    /// Id del mensaje más nuevo que la persona tenía en pantalla; la marca
    /// llega hasta ahí y nunca lo pasa (R8).
    #[schema(minimum = 1)]
    pub hasta: i64,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MarcaDeTodasMensajes {
    /// Id del mensaje más nuevo que la persona tenía en pantalla; la marca
    /// llega hasta ahí y nunca lo pasa (R8).
    #[schema(minimum = 1)]
    pub hasta: i64,
}

/// `hasta` es obligatorio y mayor que cero en las dos marcas (R8).
fn hasta_valido(hasta: i64) -> Result<i64, AppError> {
    if hasta < 1 {
        return Err(AppError::datos("hasta", "debe ser mayor que cero"));
    }
    Ok(hasta)
}

impl From<Mensaje> for MensajeDeViaje {
    fn from(m: Mensaje) -> Self {
        Self {
            id: m.id,
            viaje_id: m.viaje_id,
            autor_nombre: m.autor_nombre,
            origen: m.origen,
            cuerpo: m.cuerpo,
            regla_proponente: m.regla_proponente,
            created_at: m.created_at,
        }
    }
}

impl From<Pagina> for ConversacionDeViaje {
    fn from(pagina: Pagina) -> Self {
        Self {
            mensajes: pagina.mensajes.into_iter().map(Into::into).collect(),
            total: pagina.total,
            hay_anteriores: pagina.hay_anteriores,
            limite: pagina.limite,
        }
    }
}

impl From<Aviso> for RespuestaDeAviso {
    fn from(aviso: Aviso) -> Self {
        Self {
            wa_me_url: enlace_de_whatsapp(&aviso.telefono, &aviso.mensaje),
            aviso: AvisoAlOperador {
                id: aviso.id,
                viaje_id: aviso.viaje_id,
                tramo_id: aviso.tramo_id,
                operador: aviso.operador,
                mensaje: aviso.mensaje,
                created_at: aviso.created_at,
            },
        }
    }
}

impl From<Conversacion> for ConversacionSinLeer {
    fn from(c: Conversacion) -> Self {
        Self {
            viaje_id: c.viaje_id,
            folio: c.folio,
            cliente: c.cliente,
            ultimo_mensaje: UltimoMensaje {
                id: c.mensaje_id,
                autor_nombre: c.autor_nombre,
                origen: c.origen,
                cuerpo: c.cuerpo,
                created_at: c.created_at,
            },
            no_leidos: c.no_leidos,
        }
    }
}

impl From<SinLeer> for MensajesSinLeer {
    fn from(lista: SinLeer) -> Self {
        Self {
            no_leidos: lista
                .conversaciones
                .first()
                .map_or(0, |conversacion| conversacion.total_no_leidos),
            conversaciones: lista.conversaciones.into_iter().map(Into::into).collect(),
            solo_lectura: lista.solo_lectura,
        }
    }
}

// ── Entrada ─────────────────────────────────────────────────────────────

const ACEPTADOS: &[Parametro] = &[
    (
        "limite",
        Formato::Entero {
            minimo: 1,
            maximo: LIMITE_MAXIMO,
            regla: "debe ser un número del 1 al 100",
        },
    ),
    ("antes_de", Formato::Id),
];

/// Uno mal formado no nombra ningún viaje: el mismo 404 que uno inexistente.
fn viaje_de(ruta: Result<Path<String>, PathRejection>) -> Result<i64, AppError> {
    parametros::id_de_la_ruta(ruta).ok_or(AppError::NoEncontrado)
}

/// Lee el envío solo si el viaje está a la vista (R3, R6).
async fn envio_al_viaje(
    estado: &AppState,
    usuario: &Usuario,
    ruta: Result<Path<String>, PathRejection>,
    peticion: Request,
) -> Result<(i64, EnvioDeAlta), AppError> {
    let viaje = viaje_de(ruta)?;
    comprobar_viaje(&estado.pool, usuario, viaje).await?;
    let envio = EnvioDeAlta::from_request(peticion, estado).await?;
    Ok((viaje, envio))
}

// ── Rutas ───────────────────────────────────────────────────────────────

/// La conversación del viaje. Sin `antes_de`, sus mensajes más recientes; con
/// él, los más recientes anteriores a ese mensaje. Siempre en orden cronológico.
#[utoipa::path(get, path = "/api/v2/viajes/{id}/mensajes", operation_id = "listar_mensajes",
    tag = "mensajes",
    params(("id" = i64, Path, minimum = 1),
        ("limite" = Option<i64>, Query, minimum = 1, maximum = 100,
            description = "Cuántos mensajes. Por defecto, 50"),
        ("antes_de" = Option<i64>, Query, minimum = 1,
            description = "`id` de un mensaje de este viaje. Otro responde 400")),
    responses((status = 200, description = "Mensajes del viaje", body = ConversacionDeViaje),
        ErroresDeLectura,
        (status = 404, description = "El viaje no existe, está en la papelera o es de otro cliente",
            body = ErrorDeLaApi)))]
pub async fn listar(
    State(estado): State<AppState>,
    usuario: Usuario,
    ruta: Result<Path<String>, PathRejection>,
    RawQuery(consulta): RawQuery,
) -> Result<Json<ConversacionDeViaje>, AppError> {
    let viaje = viaje_de(ruta)?;
    let p = parametros::leer(consulta.as_deref(), ACEPTADOS)?;
    let limite = p.id("limite").unwrap_or(LIMITE_POR_OMISION);
    let pagina = listar_mensajes(&estado.pool, &usuario, viaje, limite, p.id("antes_de")).await?;
    Ok(Json(pagina.into()))
}

/// Envía un mensaje. Pueden los cuatro roles, también `cliente_lector`. Repetir
/// la misma clave devuelve el mismo mensaje. Un mensaje no se edita ni se borra.
#[utoipa::path(post, path = "/api/v2/viajes/{id}/mensajes", operation_id = "enviar_mensaje",
    tag = "mensajes",
    params(("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = MensajeNuevo,
    responses((status = 201, description = "Mensaje enviado", body = MensajeDeViaje),
        ErroresDeLectura,
        (status = 404, description = "El viaje no existe, está en la papelera o es de otro cliente",
            body = ErrorDeLaApi),
        (status = 409, description = "`conflicto`: la clave ya se usó con otros datos",
            body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi)))]
pub async fn enviar(
    State(estado): State<AppState>,
    usuario: Usuario,
    _fase: EscrituraNativa,
    ruta: Result<Path<String>, PathRejection>,
    peticion: Request,
) -> Result<(StatusCode, Json<MensajeDeViaje>), AppError> {
    let (viaje, envio) = envio_al_viaje(&estado, &usuario, ruta, peticion).await?;
    let mensaje = enviar_mensaje(&estado.pool, &usuario, viaje, envio.clave, &envio.cuerpo).await?;
    Ok((StatusCode::CREATED, Json(mensaje.into())))
}

/// Registra un aviso al operador y devuelve el enlace que abre WhatsApp con el
/// texto. Solo monitoreo: un rol cliente recibe 403 `sin_permiso`.
#[utoipa::path(post, path = "/api/v2/viajes/{id}/avisos-operador",
    operation_id = "avisar_operador", tag = "mensajes",
    params(("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = AvisoNuevo,
    responses((status = 201, description = "Aviso registrado", body = RespuestaDeAviso),
        ErroresDeLectura,
        (status = 404, description = "El viaje no existe o está en la papelera, o el tramo no es \
            de ese viaje", body = ErrorDeLaApi),
        (status = 409, description = "`conflicto`: la clave ya se usó con otros datos",
            body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi)))]
pub async fn avisar(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Result<Path<String>, PathRejection>,
    peticion: Request,
) -> Result<(StatusCode, Json<RespuestaDeAviso>), AppError> {
    let (viaje, envio) = envio_al_viaje(&estado, &usuario, ruta, peticion).await?;
    let aviso = avisar_operador(&estado.pool, &usuario, viaje, envio.clave, &envio.cuerpo).await?;
    Ok((StatusCode::CREATED, Json(aviso.into())))
}

/// Las conversaciones con mensajes sin leer de la otra parte: para monitoreo,
/// los del cliente; para un cliente, los de monitoreo y los de una regla.
#[utoipa::path(get, path = "/api/v2/notificaciones/mensajes",
    operation_id = "listar_mensajes_sin_leer", tag = "mensajes",
    responses((status = 200, description = "Mensajes sin leer", body = MensajesSinLeer),
        ErroresDeLectura))]
pub async fn sin_leer(
    State(estado): State<AppState>,
    usuario: Usuario,
    RawQuery(consulta): RawQuery,
) -> Result<Json<MensajesSinLeer>, AppError> {
    parametros::leer(consulta.as_deref(), &[])?;
    let lista = listar_sin_leer(&estado.pool, &usuario).await?;
    Ok(Json(lista.into()))
}

/// Marca como leída la conversación de un viaje y devuelve lo que queda sin
/// leer. Sin `Idempotency-Key`: repetirla no cambia nada.
#[utoipa::path(post, path = "/api/v2/notificaciones/mensajes/marcar-leida",
    operation_id = "marcar_mensajes_del_viaje", tag = "mensajes",
    request_body = MarcaDeMensajes,
    responses((status = 200, description = "Lo que queda sin leer", body = MensajesSinLeer),
        ErroresDeLectura,
        (status = 404, description = "El viaje no existe, está en la papelera o es de otro cliente",
            body = ErrorDeLaApi),
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi)))]
pub async fn marcar_leida(
    State(estado): State<AppState>,
    usuario: Usuario,
    _fase: EscrituraDeNotificaciones,
    peticion: Request,
) -> Result<Json<MensajesSinLeer>, AppError> {
    let marca: MarcaDeMensajes = notificaciones::json(&notificaciones::cuerpo(peticion).await?)?;
    let lista = marcar_leidos(
        &estado.pool,
        &usuario,
        Marca::Una(marca.viaje_id, hasta_valido(marca.hasta)?),
    )
    .await?;
    Ok(Json(lista.into()))
}

/// Marca como leídas todas las conversaciones hasta el mensaje visto.
#[utoipa::path(post, path = "/api/v2/notificaciones/mensajes/marcar-todas",
    operation_id = "marcar_todos_los_mensajes", tag = "mensajes",
    request_body = MarcaDeTodasMensajes,
    responses((status = 200, description = "Lo que queda sin leer", body = MensajesSinLeer),
        (status = 400, description = "`datos_invalidos`: el cuerpo trae un campo de más, o `hasta` ausente o menor que 1",
            body = ErrorDeLaApi),
        ErroresConSesion,
        (status = 413, description = "Más de 64 KiB", body = ErrorDeLaApi),
        (status = 415, description = "Se requiere JSON", body = ErrorDeLaApi)))]
pub async fn marcar_todas(
    State(estado): State<AppState>,
    usuario: Usuario,
    _fase: EscrituraDeNotificaciones,
    peticion: Request,
) -> Result<Json<MensajesSinLeer>, AppError> {
    let datos = notificaciones::cuerpo(peticion).await?;
    let marca: MarcaDeTodasMensajes = notificaciones::json(&datos)?;
    let lista = marcar_leidos(
        &estado.pool,
        &usuario,
        Marca::Todas(hasta_valido(marca.hasta)?),
    )
    .await?;
    Ok(Json(lista.into()))
}

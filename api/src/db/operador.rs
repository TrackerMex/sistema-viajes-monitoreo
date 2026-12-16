//! Lo que el canal de operador comparte con la web (migracion-administracion,
//! R14 y R16): el bloqueo administrativo, la comprobación del último admin y
//! el evento con la identidad declarada. Corren con el rol de la conexión, sin
//! usuario fijado y dentro de una transacción `READ COMMITTED`, en ese orden:
//! bloquear, leer, comprobar, escribir, registrar.

//!
//! Además, lo que solo usa el operador: la fase de sus trámites con Clerk
//! (R17) y las consultas de vínculo, correo, baneo y estado (R8, R9, R12).

use std::fmt;

use serde_json::Value;
use sqlx::postgres::PgConnectOptions;
use sqlx::{FromRow, PgConnection};

use crate::db::comando::{GuardaComando, SalidaFase};

/// Por qué no corre un trámite nativo del operador.
#[derive(Debug)]
pub enum SinTramite {
    /// No se pudo conectar, la fase es desconocida o está cambiando.
    Fase(SalidaFase),
    /// La escritura nativa está apagada: todavía manda la convivencia.
    Apagada,
}

impl SinTramite {
    pub fn codigo(&self) -> u8 {
        match self {
            Self::Fase(salida) => salida.codigo(),
            Self::Apagada => 5,
        }
    }
}

impl fmt::Display for SinTramite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fase(salida) => salida.fmt(f),
            Self::Apagada => f.write_str(
                "La aplicación está en modo de solo lectura: este comando solo corre con la \
                 escritura nativa encendida.",
            ),
        }
    }
}

/// La conexión propia de un trámite, con el lado compartido del bloqueo de
/// fase hasta que se cierra (también mientras responde Clerk). Es el reverso
/// de `db::comando::tomar_para_comando`: exige la escritura **encendida**.
pub async fn tomar_para_tramite(opciones: &PgConnectOptions) -> Result<GuardaComando, SinTramite> {
    let conexion = |_: sqlx::Error| SinTramite::Fase(SalidaFase::Conexion);
    let desconocida = |_: sqlx::Error| SinTramite::Fase(SalidaFase::Desconocida);
    let mut pg = <PgConnection as sqlx::Connection>::connect_with(opciones)
        .await
        .map_err(conexion)?;
    // Como en los comandos heredados: un SIGTERM suelta la sesión aunque esté
    // esperando un bloqueo.
    sqlx::query("SET client_connection_check_interval = '250ms'")
        .execute(&mut pg)
        .await
        .map_err(conexion)?;
    let tomado: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock_shared($1)")
        .bind(crate::db::fase::CLAVE_FASE)
        .fetch_one(&mut pg)
        .await
        .map_err(desconocida)?;
    if !tomado {
        return Err(SinTramite::Fase(SalidaFase::Cambio));
    }
    let encendida: bool =
        sqlx::query_scalar("SELECT encendida FROM capacidad_escritura WHERE unica")
            .fetch_one(&mut pg)
            .await
            .map_err(desconocida)?;
    if !encendida {
        return Err(SinTramite::Apagada);
    }
    Ok(GuardaComando { conexion: pg })
}

/// El mismo bloqueo que toma cada cambio de la web. Dura hasta el final de la
/// transacción; fuera de una, se suelta al instante.
pub async fn bloquear_administracion(conn: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT tracker_bloquear_administracion()")
        .execute(conn)
        .await
        .map(|_| ())
}

/// Si `usuario_id` es el único admin efectivo, activo, vinculado y sin baneo
/// registrado. Se consulta bajo el bloqueo, antes de reducirle el acceso.
pub async fn es_ultimo_admin(
    conn: &mut PgConnection,
    usuario_id: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_es_ultimo_admin($1)")
        .bind(usuario_id)
        .fetch_one(conn)
        .await
}

/// Un evento de operador sobre una cuenta. `antes` y `despues` llevan solo
/// valores de negocio: la base rechaza correos, hashes, tokens y enlaces.
pub struct EventoDeOperador<'a> {
    /// UUID común a los eventos de un mismo comando.
    pub operacion: &'a str,
    /// Quién dice ser el operador (`--por`). No puede ir vacío.
    pub operador: &'a str,
    pub accion: &'a str,
    pub usuario_id: i64,
    pub antes: Option<Value>,
    pub despues: Option<Value>,
    pub motivo: Option<&'a str>,
}

/// Guarda el evento en la transacción del cambio y devuelve su id.
pub async fn registrar_evento(
    conn: &mut PgConnection,
    evento: &EventoDeOperador<'_>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT tracker_evento_operador($1::text::uuid, $2, $3, 'usuario', $4, \
                                        $5::text::jsonb, $6::text::jsonb, $7)",
    )
    .bind(evento.operacion)
    .bind(evento.operador)
    .bind(evento.accion)
    .bind(evento.usuario_id)
    .bind(evento.antes.as_ref().map(Value::to_string))
    .bind(evento.despues.as_ref().map(Value::to_string))
    .bind(evento.motivo)
    .fetch_one(conn)
    .await
}

/// UUID para los eventos de un comando.
pub async fn nueva_operacion(conn: &mut PgConnection) -> Result<String, sqlx::Error> {
    sqlx::query_scalar("SELECT gen_random_uuid()::text")
        .fetch_one(conn)
        .await
}

/// Una ficha y su identidad, tal como las ve el operador.
#[derive(Clone, FromRow)]
pub struct Ficha {
    pub correo: String,
    pub activo: bool,
    /// Alta de la app nueva (`usuarios.origen`), no importada del PHP.
    pub nativa: bool,
    /// Si su decisión de rol vigente es `admin`, aunque esté inactiva.
    pub es_admin: bool,
    /// El usuario de Clerk vinculado.
    pub clerk_user_id: Option<String>,
    /// El último baneo registrado en el vínculo.
    pub baneado: bool,
}

// A mano: el correo no llega a un log.
impl fmt::Debug for Ficha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ficha")
            .field("activo", &self.activo)
            .field("nativa", &self.nativa)
            .field("es_admin", &self.es_admin)
            .field("clerk_user_id", &self.clerk_user_id)
            .field("baneado", &self.baneado)
            .finish_non_exhaustive()
    }
}

/// La ficha `usuario_id`, o `None` si no existe. Para cambiarla, se lee
/// después de `bloquear_administracion`.
pub async fn ficha(conn: &mut PgConnection, usuario_id: i64) -> Result<Option<Ficha>, sqlx::Error> {
    sqlx::query_as(
        "SELECT u.email::text AS correo, u.activo, u.origen = 'nativo' AS nativa, \
                coalesce(d.rol = 'admin' AND d.rol_legacy_al_decidir = u.role, false) AS es_admin, \
                v.clerk_user_id, coalesce(v.baneado, false) AS baneado \
           FROM usuarios u \
           LEFT JOIN decisiones_rol d ON d.usuario_id = u.id \
           LEFT JOIN vinculos_clerk v ON v.usuario_id = u.id \
          WHERE u.id = $1",
    )
    .bind(usuario_id)
    .fetch_optional(conn)
    .await
}

/// El usuario de Tracker al que está vinculado `clerk_user_id`, si lo hay.
pub async fn usuario_de_identidad(
    conn: &mut PgConnection,
    clerk_user_id: &str,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar("SELECT usuario_id FROM vinculos_clerk WHERE clerk_user_id = $1")
        .bind(clerk_user_id)
        .fetch_optional(conn)
        .await
}

/// Guarda el vínculo de una ficha que no tenía. Sin huella de contraseña: la
/// de una ficha nativa solo vive en Clerk. No reemplaza un vínculo: si ya hay
/// uno de la ficha o de la identidad, falla por una restricción única.
pub async fn vincular(
    conn: &mut PgConnection,
    usuario_id: i64,
    clerk_user_id: &str,
    correo: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO vinculos_clerk (usuario_id, clerk_user_id, correo_enviado, sincronizado_at) \
         VALUES ($1, $2, $3, now())",
    )
    .bind(usuario_id)
    .bind(clerk_user_id)
    .bind(correo)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Cambia el correo de la ficha y el del vínculo, que se conserva. Falla por
/// la restricción única si el correo es de otra ficha.
pub async fn guardar_correo(
    conn: &mut PgConnection,
    usuario_id: i64,
    correo: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE usuarios SET email = $2 WHERE id = $1")
        .bind(usuario_id)
        .bind(correo)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "UPDATE vinculos_clerk SET correo_enviado = $2, sincronizado_at = now() \
          WHERE usuario_id = $1",
    )
    .bind(usuario_id)
    .bind(correo)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Anota en el vínculo si su identidad quedó baneada en Clerk.
pub async fn guardar_baneo(
    conn: &mut PgConnection,
    usuario_id: i64,
    baneado: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE vinculos_clerk SET baneado = $2, sincronizado_at = now() WHERE usuario_id = $1",
    )
    .bind(usuario_id)
    .bind(baneado)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Activa o da de baja la ficha. Conserva decisión, asignaciones y vínculo.
pub async fn guardar_estado(
    conn: &mut PgConnection,
    usuario_id: i64,
    activo: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE usuarios SET activo = $2 WHERE id = $1")
        .bind(usuario_id)
        .bind(activo)
        .execute(conn)
        .await
        .map(|_| ())
}

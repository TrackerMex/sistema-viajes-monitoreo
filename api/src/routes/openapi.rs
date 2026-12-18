//! El contrato OpenAPI 3.1 de `/api/v2` (specs/migracion-lectura-viajes, R26),
//! generado con utoipa desde los DTO y las anotaciones de cada ruta. Sale
//! igual por `tracker-api openapi` (sin entorno ni red) y por
//! `GET /api/v2/openapi.json` (con sesión).

use axum::extract::{RawQuery, State};
use axum::http::header;
use axum::response::IntoResponse;
use utoipa::openapi::security::{
    ApiKey, ApiKeyValue, HttpAuthScheme, HttpBuilder, SecurityRequirement, SecurityScheme,
};
use utoipa::{Modify, OpenApi};

use crate::clerk::verificador::SesionClerk;
use crate::error::AppError;
use crate::routes::administracion;
use crate::routes::auth::usuario_de_la_sesion;
use crate::routes::bitacora;
use crate::routes::incidencias;
use crate::routes::mensajes;
use crate::routes::notificaciones;
use crate::routes::papelera;
use crate::routes::parametros;
use crate::routes::respuestas::ErroresDeLectura;
use crate::routes::{AppState, solicitudes};
use crate::routes::{
    acciones, alertas, auth, contactos, despachos, empalmes, enlaces, eventos, fase, gps,
    importaciones, informes, kpis, mapa, monitoreo, numeros_emergencia, operadores, origen_destino,
    programacion, reglas, rutas_frecuentes, salud, seguimiento, seguimiento_publico, ubicaciones,
    unidades, viajes,
};

/// Nombre del esquema de seguridad: el token de sesión de Clerk.
const SEGURIDAD: &str = "clerk";
/// El secreto del proveedor de GPS, en su cabecera (mapa-en-vivo, R2).
const SEGURIDAD_GPS: &str = "gps";

#[derive(OpenApi)]
#[openapi(
    info(
        title = "API de Tracker",
        version = "2",
        description = "Bitácora y planificador de flotas unificados. Toda ruta salvo \
            `/api/v2/salud` y `/api/v2/s/{token}` pide el token de sesión de Clerk en `Authorization: Bearer`. \
            Los instantes van en RFC 3339 con el desfase de America/Mexico_City."
    ),
    paths(
        salud::salud,
        auth::yo,
        bitacora::listar,
        fase::fase,
        notificaciones::planificaciones,
        notificaciones::marcar_leida,
        notificaciones::marcar_leidas,
        notificaciones::marcar_todas,
        viajes::listar,
        viajes::obtener,
        programacion::programar,
        programacion::agregar,
        programacion::corregir,
        empalmes::listar,
        rutas_frecuentes::listar,
        rutas_frecuentes::ocultar,
        unidades::listar,
        unidades::crear,
        unidades::cambiar,
        operadores::listar,
        operadores::crear,
        operadores::cambiar,
        operadores::dar_de_baja,
        contactos::listar,
        contactos::crear,
        contactos::cambiar,
        contactos::dar_de_baja,
        numeros_emergencia::listar,
        kpis::de_hoy,
        despachos::listar,
        seguimiento::listar,
        origen_destino::listar,
        monitoreo::seguimiento,
        monitoreo::gps,
        monitoreo::estado_tramo,
        monitoreo::estado_viaje,
        monitoreo::notas,
        monitoreo::reaperturas,
        papelera::listar,
        papelera::eliminar_viaje,
        papelera::eliminar_tramo,
        papelera::restaurar,
        incidencias::listar,
        incidencias::registrar,
        incidencias::avanzar,
        incidencias::anular,
        solicitudes::listar,
        solicitudes::propias,
        solicitudes::crear,
        solicitudes::revisar,
        solicitudes::aplicar,
        administracion::resumen,
        administracion::clientes,
        administracion::crear_cliente,
        administracion::editar_cliente,
        administracion::usuarios,
        administracion::crear_usuario,
        administracion::editar_usuario,
        administracion::asignar_clientes,
        administracion::crear_cliente_usuario,
        enlaces::crear,
        enlaces::ver,
        enlaces::actualizar,
        enlaces::revocar,
        mensajes::listar,
        mensajes::enviar,
        mensajes::avisar,
        mensajes::sin_leer,
        mensajes::marcar_leida,
        mensajes::marcar_todas,
        seguimiento_publico::ver,
        importaciones::plantillas,
        importaciones::guardar_plantilla,
        importaciones::inspeccionar,
        importaciones::validar,
        importaciones::confirmar,
        importaciones::errores_csv,
        informes::listar,
        informes::guardar,
        informes::obtener,
        informes::reemplazar,
        informes::retirar,
        informes::pdf,
        informes::csv,
        ubicaciones::listar,
        ubicaciones::actualizar,
        mapa::en_vivo,
        mapa::del_viaje,
        gps::recibir,
        reglas::listar,
        reglas::actualizar,
        alertas::listar,
        alertas::resumen,
        acciones::listar,
        acciones::editar,
        acciones::aprobar,
        acciones::descartar,
        eventos::eventos,
        documento,
    ),
    components(schemas(
        notificaciones::ListaPlanificaciones,
        incidencias::FiltroIncidencias,
        incidencias::OrigenIncidencia,
        incidencias::EstadoIncidencia,
        importaciones::DestinoDeImportacion,
        informes::InformeDePeriodo,
        reglas::Regla,
        reglas::ListaReglas,
        reglas::EditarRegla,
        alertas::Alerta,
        alertas::ListaAlertas,
        alertas::ResumenAlertas,
        alertas::ResumenPorViaje,
        acciones::Accion,
        acciones::ListaAcciones,
        acciones::EditarAccion,
        acciones::DescartarAccion,
        eventos::EventoMotor,
    )),
    modifiers(&SesionDeClerk)
)]
pub struct ApiDoc;

/// Rutas sin sesión: la salud y el enlace público de un viaje.
const SIN_SESION: [&str; 2] = ["/api/v2/salud", "/api/v2/s/{token}"];

/// Agrega el esquema `clerk` (Bearer) y lo pide en toda ruta menos `SIN_SESION`.
struct SesionDeClerk;

impl Modify for SesionDeClerk {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let componentes = openapi.components.get_or_insert_with(Default::default);
        componentes.add_security_scheme(
            SEGURIDAD,
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .description(Some("Token de sesión de Clerk"))
                    .build(),
            ),
        );
        componentes.add_security_scheme(
            SEGURIDAD_GPS,
            SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::with_description(
                gps::CABECERA_DEL_SECRETO,
                "Secreto compartido con el proveedor de GPS",
            ))),
        );
        // La seguridad global cubre también las futuras operaciones de escritura.
        openapi.security = Some(vec![SecurityRequirement::new(
            SEGURIDAD,
            Vec::<String>::new(),
        )]);
        for ruta in SIN_SESION {
            if let Some(publica) = openapi
                .paths
                .paths
                .get_mut(ruta)
                .and_then(|ruta| ruta.get.as_mut())
            {
                publica.security = Some(Vec::new());
            }
        }
    }
}

/// El documento en JSON con sangría y un salto de línea al final: la misma
/// cadena que `web/src/lib/api/openapi.json` (R27).
pub fn documento_en_json() -> Result<String, AppError> {
    serializar(&ApiDoc::openapi())
}

fn serializar(documento: &impl serde::Serialize) -> Result<String, AppError> {
    let mut texto = serde_json::to_string_pretty(documento).map_err(|error| {
        tracing::error!(%error, "no se pudo serializar el contrato OpenAPI");
        AppError::Interno
    })?;
    texto.push('\n');
    Ok(texto)
}

/// `GET /api/v2/openapi.json`: el contrato, con sesión (R26).
#[utoipa::path(
    get,
    path = "/api/v2/openapi.json",
    tag = "openapi",
    responses(
        (status = 200, description = "El documento OpenAPI 3.1", body = Object,
            content_type = "application/json"),
        ErroresDeLectura,
    ),
)]
pub async fn documento(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<impl IntoResponse, AppError> {
    parametros::leer(cruda.as_deref(), &[])?;
    usuario_de_la_sesion(&estado, sesion).await?;
    Ok((
        [(header::CONTENT_TYPE, "application/json")],
        documento_en_json()?,
    ))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn r26_si_falla_la_serializacion_no_sale_un_documento_de_error_como_exito() {
        // Las claves compuestas no son claves de objeto JSON.
        let invalido = BTreeMap::from([((1, 2), "detalle interno")]);
        assert_eq!(serializar(&invalido), Err(AppError::Interno));
    }
}

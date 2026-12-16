//! El contrato OpenAPI 3.1 de `/api/v2` (specs/migracion-lectura-viajes, R26),
//! generado con utoipa desde los DTO y las anotaciones de cada ruta. Sale
//! igual por `tracker-api openapi` (sin entorno ni red) y por
//! `GET /api/v2/openapi.json` (con sesión).

use axum::extract::RawQuery;
use axum::http::header;
use axum::response::IntoResponse;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityRequirement, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::domain::roles::Usuario;
use crate::error::AppError;
use crate::routes::parametros;
use crate::routes::respuestas::ErroresDeLectura;
use crate::routes::{auth, despachos, kpis, origen_destino, salud, seguimiento, unidades, viajes};

/// Nombre del esquema de seguridad: el token de sesión de Clerk.
const SEGURIDAD: &str = "clerk";

#[derive(OpenApi)]
#[openapi(
    info(
        title = "API de Tracker",
        version = "2",
        description = "Bitácora y planificador de flotas unificados. Toda ruta salvo \
            `/api/v2/salud` pide el token de sesión de Clerk en `Authorization: Bearer`. \
            Los instantes van en RFC 3339 con el desfase de America/Mexico_City."
    ),
    paths(
        salud::salud,
        auth::yo,
        viajes::listar,
        viajes::obtener,
        unidades::listar,
        kpis::de_hoy,
        despachos::listar,
        seguimiento::listar,
        origen_destino::listar,
        documento,
    ),
    modifiers(&SesionDeClerk)
)]
pub struct ApiDoc;

/// Agrega el esquema `clerk` (Bearer) y lo pide en toda ruta menos la salud.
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
        for (ruta, item) in &mut openapi.paths.paths {
            if ruta == "/api/v2/salud" {
                continue;
            }
            if let Some(operacion) = item.get.as_mut() {
                operacion.security = Some(vec![SecurityRequirement::new(
                    SEGURIDAD,
                    Vec::<String>::new(),
                )]);
            }
        }
    }
}

/// El documento en JSON con sangría y un salto de línea al final: la misma
/// cadena que `web/src/lib/api/openapi.json` (R27).
pub fn documento_en_json() -> String {
    let mut texto = ApiDoc::openapi()
        .to_pretty_json()
        .unwrap_or_else(|error| format!("{{\"error\": \"{error}\"}}"));
    texto.push('\n');
    texto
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
    _usuario: Usuario,
    RawQuery(cruda): RawQuery,
) -> Result<impl IntoResponse, AppError> {
    parametros::leer(cruda.as_deref(), &[])?;
    Ok((
        [(header::CONTENT_TYPE, "application/json")],
        documento_en_json(),
    ))
}

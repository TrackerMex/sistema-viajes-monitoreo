//! Políticas comunes al servidor completo (convivencia R6–R9).
//! La web comparte origen con la API. No se instala una capa CORS.

use axum::Router;
use axum::http::{Extensions, HeaderMap, HeaderName, HeaderValue, StatusCode, Version, header};
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{Predicate, SizeAbove};
use tower_http::set_header::SetResponseHeaderLayer;

pub fn csp_de_la_web(nonce: &str, emisor: &str) -> String {
    format!(
        "default-src 'self'; script-src 'nonce-{nonce}' 'strict-dynamic' https: 'unsafe-inline'; \
         style-src 'self' 'nonce-{nonce}'; \
         img-src 'self' data: blob: https://img.clerk.com https://tiles.openfreemap.org; \
         font-src 'self'; connect-src 'self' {emisor} https://tiles.openfreemap.org; \
         frame-src https://challenges.cloudflare.com; worker-src 'self' blob:; \
         object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'"
    )
}

/// Los Web Workers (.mjs) heredan su propia CSP de la respuesta del script, no
/// del documento. Sin esto reciben `default-src 'none'` y no pueden cargar
/// teselas vectoriales (.pbf) desde OpenFreeMap.
pub const CSP_DEL_WORKER: &str = "default-src 'none'; script-src 'self'; \
    connect-src 'self' https://tiles.openfreemap.org; \
    worker-src 'self' blob:; base-uri 'none'; frame-ancestors 'none'";

fn comprimible(_: StatusCode, _: Version, cabeceras: &HeaderMap, _: &Extensions) -> bool {
    let tipo = cabeceras
        .get(header::CONTENT_TYPE)
        .and_then(|valor| valor.to_str().ok())
        .and_then(|valor| valor.split(';').next());
    matches!(
        tipo,
        Some(
            "text/html"
                | "application/json"
                | "application/javascript"
                | "text/javascript"
                | "text/css"
                | "image/svg+xml"
        )
    )
}

/// Aplicar después del fallback y de la recuperación de pánicos para incluir
/// también sus respuestas. Solo el HTML de la aplicación lleva su propia CSP.
pub fn aplicar(app: Router) -> Router {
    // SizeAbove incluye el límite inferior. El primer tamaño que supera 1 KiB es 1025.
    let mut app =
        app.layer(CompressionLayer::new().compress_when(SizeAbove::new(1025).and(comprimible)));
    for (nombre, valor) in [
        (header::STRICT_TRANSPORT_SECURITY, "max-age=31536000"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::X_FRAME_OPTIONS, "DENY"),
        (
            HeaderName::from_static("permissions-policy"),
            "camera=(), microphone=(), geolocation=(), payment=(), usb=()",
        ),
        (
            HeaderName::from_static("cross-origin-opener-policy"),
            "same-origin",
        ),
    ] {
        app = app.layer(SetResponseHeaderLayer::overriding(
            nombre,
            HeaderValue::from_static(valor),
        ));
    }
    // H2/R9: el referente por defecto no pisa el de una ruta. La pública
    // (`/api/v2/s/*` y el HTML de `/s/*`) fija `no-referrer` adentro para
    // que el token no viaje en el `Referer` de los recursos ni quede en
    // registros del proxy; el resto conserva `strict-origin-when-cross-origin`.
    let app = app.layer(SetResponseHeaderLayer::if_not_present(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    ));
    app.layer(SetResponseHeaderLayer::if_not_present(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; frame-ancestors 'none'; base-uri 'none'"),
    ))
}

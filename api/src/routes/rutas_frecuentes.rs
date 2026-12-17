//! `GET /api/v2/rutas-frecuentes` y `POST /api/v2/rutas-frecuentes/ocultar`
//! (specs/migracion-portal-cliente, R29 y R30).

use axum::Json;
use axum::extract::{RawQuery, State};
use axum::http::StatusCode;
use serde::Serialize;
use utoipa::{IntoParams, ToSchema};

use crate::casos::catalogos::{self, del_editor, rutas};
use crate::clerk::verificador::SesionClerk;
use crate::db::rutas::FilaRuta;
use crate::domain::viajes::RUTA_FRECUENTE_MIN_USOS;
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::{UsuarioEditor, usuario_de_la_sesion};
use crate::routes::captura::{HASTA_255, Objeto};
use crate::routes::envio::EnvioDeAlta;
use crate::routes::escritura::EscrituraNativa;
use crate::routes::parametros::{self, Formato, Parametro};
use crate::routes::respuestas::{ErrorDeLaApi, ErroresDeLectura, ErroresDelPortal};

/// Una ruta del catálogo del cliente o de sus tramos.
#[derive(Debug, Serialize, ToSchema)]
pub struct RutaFrecuente {
    /// Nulo si todavía no está en el catálogo.
    pub id: Option<i64>,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
    pub instrucciones: Option<String>,
    pub etiqueta: String,
    pub veces_usada: i64,
    #[schema(format = DateTime)]
    pub ultima_vez_usada: Option<String>,
    pub es_favorito: bool,
    /// 5 usos o más.
    pub es_ruta_frecuente: bool,
}

impl From<FilaRuta> for RutaFrecuente {
    fn from(fila: FilaRuta) -> Self {
        Self {
            id: fila.id,
            ruta: fila.ruta,
            origen: fila.origen,
            lugar_carga: fila.lugar_carga,
            destino: fila.destino,
            instrucciones: fila.instrucciones,
            etiqueta: fila.etiqueta,
            es_ruta_frecuente: fila.veces_usada >= RUTA_FRECUENTE_MIN_USOS,
            veces_usada: fila.veces_usada,
            ultima_vez_usada: fila.ultima_vez_usada,
            es_favorito: fila.es_favorito,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListadoDeRutas {
    pub rutas: Vec<RutaFrecuente>,
    /// Cuántas trae `rutas`.
    pub total: i64,
}

/// Máximo y valor por omisión de `limite`.
const LIMITE: i64 = 10;

const PARAMETROS: &[Parametro] = &[
    ("cliente", Formato::Id),
    ("q", parametros::TEXTO),
    (
        "limite",
        Formato::Entero {
            minimo: 1,
            maximo: LIMITE,
            regla: "debe ser un número del 1 al 10",
        },
    ),
];

/// Parámetros de `GET /api/v2/rutas-frecuentes`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeRutas {
    #[param(minimum = 1)]
    cliente: i64,
    /// Las que coinciden van primero.
    #[param(max_length = 100)]
    q: Option<String>,
    /// Por omisión, 10.
    #[param(minimum = 1, maximum = 10)]
    limite: Option<i64>,
}

/// Cuerpo de `POST /api/v2/rutas-frecuentes/ocultar`. Al menos uno de los
/// tres lugares.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct RutaPorOcultar {
    #[schema(minimum = 1)]
    cliente_id: i64,
    #[schema(max_length = 255)]
    origen: Option<String>,
    #[schema(max_length = 255)]
    lugar_carga: Option<String>,
    #[schema(max_length = 255)]
    destino: Option<String>,
}

/// `GET /api/v2/rutas-frecuentes`: las rutas de un cliente para llenar un
/// tramo (R29).
#[utoipa::path(
    get,
    path = "/api/v2/rutas-frecuentes",
    operation_id = "listar_rutas_frecuentes",
    tag = "catalogos",
    params(ParametrosDeRutas),
    responses(
        (status = 200, description = "Las rutas; vacío si el cliente no es visible",
            body = ListadoDeRutas),
        ErroresDeLectura,
    ),
)]
pub async fn listar(
    State(estado): State<AppState>,
    sesion: SesionClerk,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListadoDeRutas>, AppError> {
    let p = parametros::leer(cruda.as_deref(), PARAMETROS)?;
    let cliente = p.id_obligatorio("cliente")?;
    let usuario = usuario_de_la_sesion(&estado, sesion).await?;
    let limite = p.id("limite").unwrap_or(LIMITE);
    let rutas: Vec<RutaFrecuente> =
        rutas::frecuentes(&estado.pool, &usuario, cliente, p.texto("q"), limite)
            .await?
            .into_iter()
            .map(RutaFrecuente::from)
            .collect();
    Ok(Json(ListadoDeRutas {
        total: i64::try_from(rutas.len()).unwrap_or(i64::MAX),
        rutas,
    }))
}

/// `POST /api/v2/rutas-frecuentes/ocultar` (R30). Solo `cliente_editor`.
#[utoipa::path(
    post,
    path = "/api/v2/rutas-frecuentes/ocultar",
    operation_id = "ocultar_ruta_frecuente",
    tag = "catalogos",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = RutaPorOcultar,
    responses(
        (status = 204, description = "La ruta quedó oculta, también si ya lo estaba"),
        (status = 409, description = "`conflicto`: la clave ya se usó con otro envío",
            body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn ocultar(
    State(estado): State<AppState>,
    UsuarioEditor(usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    envio: EnvioDeAlta,
) -> Result<StatusCode, AppError> {
    let cuerpo = Objeto::raiz(
        &envio.cuerpo,
        &["cliente_id", "origen", "lugar_carga", "destino"],
    )?;
    let ruta = rutas::RutaPorOcultar {
        cliente_id: cuerpo.requerido("cliente_id", cuerpo.id("cliente_id")?)?,
        origen: cuerpo.texto("origen", HASTA_255)?.flatten(),
        lugar_carga: cuerpo.texto("lugar_carga", HASTA_255)?.flatten(),
        destino: cuerpo.texto("destino", HASTA_255)?.flatten(),
    };
    let envio = catalogos::Envio::from(envio);
    del_editor(
        &estado.pool,
        &usuario,
        &envio,
        rutas::ocultar(&estado.pool, &usuario, envio.clone(), ruta),
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

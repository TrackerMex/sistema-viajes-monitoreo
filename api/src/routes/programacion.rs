//! Escrituras de programación del portal del cliente
//! (specs/migracion-portal-cliente, R11–R27): DTO y lectura del cuerpo.

use std::collections::{HashMap, HashSet};

use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use serde_json::Value;
use utoipa::ToSchema;

use crate::casos::catalogos::del_editor;
use crate::casos::viajes::agregar_tramo::{DEMASIADOS_TRAMOS, agregar_tramo};
use crate::casos::viajes::corregir_programacion::{
    CambioDeTramo, Correccion, corregir_programacion, numeros_de_tramos,
};
use crate::casos::viajes::programar_viaje::{ViajePorProgramar, programar_viaje};
use crate::domain::horarios::{Instante, segundos_de};
use crate::domain::paginacion::Paginacion;
use crate::domain::programacion::{DatosDeTramo, MAXIMO_DE_TRAMOS, OBLIGATORIO};
use crate::error::AppError;
use crate::routes::AppState;
use crate::routes::auth::UsuarioEditor;
use crate::routes::captura::{Campo, HASTA_100, HASTA_255, HASTA_2000, Objeto};
use crate::routes::envio::{Envio, EnvioDeAlta};
use crate::routes::escritura::EscrituraNativa;
use crate::routes::respuestas::{ErrorDeLaApi, ErroresDelPortal};
use crate::routes::viajes::{DetalleDeViaje, id_de_la_ruta};

/// Un tramo que programa el cliente (R11). Los textos se recortan a los
/// lados; un opcional vacío equivale a nulo. Los horarios van en RFC 3339
/// con segundos y zona, y en orden estricto.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct TramoNuevo {
    #[schema(max_length = 100)]
    ruta: Option<String>,
    #[schema(min_length = 1, max_length = 255)]
    origen: String,
    #[schema(max_length = 255)]
    lugar_carga: Option<String>,
    #[schema(min_length = 1, max_length = 255)]
    destino: String,
    #[schema(max_length = 2000)]
    instrucciones: Option<String>,
    #[schema(format = DateTime)]
    salida_patio: String,
    #[schema(format = DateTime)]
    cita_carga: String,
    #[schema(format = DateTime)]
    salida_carga: String,
    #[schema(format = DateTime)]
    descarga_programada: String,
    /// Por omisión, falso.
    #[schema(nullable = false)]
    requiere_regreso_origen: Option<bool>,
    /// Solo si el tramo requiere regreso; posterior a su descarga.
    #[schema(format = DateTime)]
    regreso_origen_programado: Option<String>,
}

/// Cuerpo de `POST /api/v2/viajes` (R11).
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct ViajeNuevo {
    #[schema(minimum = 1)]
    cliente_id: i64,
    #[schema(min_length = 1, max_length = 100)]
    folio: String,
    #[schema(minimum = 1)]
    unidad_id: i64,
    /// Si no es el asignado a la unidad, se le asigna (R18).
    #[schema(minimum = 1)]
    operador_id: i64,
    #[schema(min_items = 1, max_items = 20)]
    tramos: Vec<TramoNuevo>,
}

/// Un tramo por corregir: su `id` y solo lo que cambia (R25). Nulo o vacío
/// quita un dato opcional.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct TramoCorregido {
    #[schema(minimum = 1)]
    id: i64,
    #[schema(max_length = 100)]
    ruta: Option<String>,
    #[schema(nullable = false, min_length = 1, max_length = 255)]
    origen: Option<String>,
    #[schema(max_length = 255)]
    lugar_carga: Option<String>,
    #[schema(nullable = false, min_length = 1, max_length = 255)]
    destino: Option<String>,
    #[schema(max_length = 2000)]
    instrucciones: Option<String>,
    #[schema(nullable = false, format = DateTime)]
    salida_patio: Option<String>,
    #[schema(nullable = false, format = DateTime)]
    cita_carga: Option<String>,
    #[schema(nullable = false, format = DateTime)]
    salida_carga: Option<String>,
    #[schema(nullable = false, format = DateTime)]
    descarga_programada: Option<String>,
    #[schema(nullable = false)]
    requiere_regreso_origen: Option<bool>,
    #[schema(format = DateTime)]
    regreso_origen_programado: Option<String>,
}

/// Cuerpo de `PATCH /api/v2/viajes/{id}` (R25): el folio, los tramos o los
/// dos. Un 400 nombra cada tramo por su número en el viaje (`tramos[2]` es el
/// tramo 2), no por su lugar en la lista.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct CorreccionDeViaje {
    #[schema(nullable = false, min_length = 1, max_length = 100)]
    folio: Option<String>,
    #[schema(nullable = false, min_items = 1, max_items = 20)]
    tramos: Option<Vec<TramoCorregido>>,
}

// ── Lectura del cuerpo (R4, R5 y R12) ───────────────────────────────────

const CAMPOS_DEL_VIAJE: &[&str] = &["cliente_id", "folio", "unidad_id", "operador_id", "tramos"];

const CAMPOS_DEL_TRAMO: &[&str] = &[
    "ruta",
    "origen",
    "lugar_carga",
    "destino",
    "instrucciones",
    "salida_patio",
    "cita_carga",
    "salida_carga",
    "descarga_programada",
    "requiere_regreso_origen",
    "regreso_origen_programado",
];

/// Con el `id` del tramo que se corrige.
const CAMPOS_POR_CORREGIR: &[&str] = &[
    "id",
    "ruta",
    "origen",
    "lugar_carga",
    "destino",
    "instrucciones",
    "salida_patio",
    "cita_carga",
    "salida_carga",
    "descarga_programada",
    "requiere_regreso_origen",
    "regreso_origen_programado",
];

/// El id de la URL, o el mismo 404 que un viaje que no existe (R3).
fn id_del_viaje(ruta: Result<Path<String>, PathRejection>) -> Result<i64, AppError> {
    ruta.ok()
        .and_then(|Path(id)| id_de_la_ruta(&id))
        .ok_or(AppError::NoEncontrado)
}

fn instante(objeto: &Objeto, campo: &str) -> Result<Campo<Instante>, AppError> {
    Ok(objeto
        .instante(campo)?
        .map(|valor| valor.as_deref().and_then(segundos_de)))
}

/// Los datos que falten de un tramo los informa el caso de uso, en el orden
/// de R12.
fn tramo_nuevo(objeto: &Objeto) -> Result<DatosDeTramo, AppError> {
    Ok(DatosDeTramo {
        ruta: objeto.texto("ruta", HASTA_100)?.flatten(),
        origen: objeto.texto("origen", HASTA_255)?.flatten(),
        lugar_carga: objeto.texto("lugar_carga", HASTA_255)?.flatten(),
        destino: objeto.texto("destino", HASTA_255)?.flatten(),
        instrucciones: objeto
            .texto("instrucciones", HASTA_2000.con_lineas())?
            .flatten(),
        salida_patio: instante(objeto, "salida_patio")?.flatten(),
        cita_carga: instante(objeto, "cita_carga")?.flatten(),
        salida_carga: instante(objeto, "salida_carga")?.flatten(),
        descarga: instante(objeto, "descarga_programada")?.flatten(),
        requiere_regreso: objeto.bandera("requiere_regreso_origen")?.unwrap_or(false),
        regreso: instante(objeto, "regreso_origen_programado")?.flatten(),
    })
}

/// La lista de tramos, de 1 a 20.
fn lista<'a>(objeto: &Objeto<'a>) -> Result<&'a [Value], AppError> {
    let tramos = match objeto.valor("tramos") {
        None | Some(Value::Null) => return Err(objeto.error("tramos", OBLIGATORIO)),
        Some(Value::Array(tramos)) => tramos,
        Some(_) => return Err(objeto.error("tramos", "debe ser una lista")),
    };
    if tramos.is_empty() {
        Err(objeto.error("tramos", "debe traer al menos un tramo"))
    } else if tramos.len() > MAXIMO_DE_TRAMOS {
        Err(objeto.error("tramos", DEMASIADOS_TRAMOS))
    } else {
        Ok(tramos)
    }
}

fn viaje_nuevo(cuerpo: &Value) -> Result<ViajePorProgramar, AppError> {
    let raiz = Objeto::raiz(cuerpo, CAMPOS_DEL_VIAJE)?;
    let cliente_id = raiz.requerido("cliente_id", raiz.id("cliente_id")?)?;
    let folio = raiz.requerido("folio", raiz.texto("folio", HASTA_100)?)?;
    let unidad_id = raiz.requerido("unidad_id", raiz.id("unidad_id")?)?;
    let operador_id = raiz.requerido("operador_id", raiz.id("operador_id")?)?;
    let tramos = (1..)
        .zip(lista(&raiz)?)
        .map(|(numero, tramo)| {
            tramo_nuevo(&Objeto::elemento(
                "tramos",
                numero,
                tramo,
                CAMPOS_DEL_TRAMO,
            )?)
        })
        .collect::<Result<_, _>>()?;
    Ok(ViajePorProgramar {
        cliente_id,
        folio,
        unidad_id,
        operador_id,
        tramos,
    })
}

/// `numeros` da el número en el viaje de cada tramo por su id; sin él, un
/// error lo nombra por su lugar en la lista.
fn correccion(cuerpo: &Value, numeros: &HashMap<i64, usize>) -> Result<Correccion, AppError> {
    let raiz = Objeto::raiz(cuerpo, &["folio", "tramos"])?;
    let folio = raiz
        .texto("folio", HASTA_100)?
        .map(|folio| folio.ok_or_else(|| raiz.error("folio", OBLIGATORIO)))
        .transpose()?;
    let mut tramos = Vec::new();
    if raiz.valor("tramos").is_some() {
        let mut ids = HashSet::new();
        for (lugar, tramo) in (1..).zip(lista(&raiz)?) {
            let numero = tramo["id"]
                .as_i64()
                .and_then(|id| numeros.get(&id).copied())
                .unwrap_or(lugar);
            let objeto = Objeto::elemento("tramos", numero, tramo, CAMPOS_POR_CORREGIR)?;
            let id = objeto.requerido("id", objeto.id("id")?)?;
            if !ids.insert(id) {
                return Err(objeto.error("id", "está repetido"));
            }
            tramos.push(CambioDeTramo {
                id,
                ruta: objeto.texto("ruta", HASTA_100)?,
                origen: objeto.texto("origen", HASTA_255)?,
                lugar_carga: objeto.texto("lugar_carga", HASTA_255)?,
                destino: objeto.texto("destino", HASTA_255)?,
                instrucciones: objeto.texto("instrucciones", HASTA_2000.con_lineas())?,
                salida_patio: instante(&objeto, "salida_patio")?,
                cita_carga: instante(&objeto, "cita_carga")?,
                salida_carga: instante(&objeto, "salida_carga")?,
                descarga: instante(&objeto, "descarga_programada")?,
                requiere_regreso: objeto.bandera("requiere_regreso_origen")?,
                regreso: instante(&objeto, "regreso_origen_programado")?,
            });
        }
    }
    Ok(Correccion { folio, tramos })
}

// ── Rutas ───────────────────────────────────────────────────────────────

/// `POST /api/v2/viajes`: programar un viaje (R11–R22). Solo `cliente_editor`.
#[utoipa::path(
    post,
    path = "/api/v2/viajes",
    operation_id = "programar_viaje",
    tag = "viajes",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = ViajeNuevo,
    responses(
        (status = 201, description = "El viaje programado", body = DetalleDeViaje,
            headers(("Location" = String, description = "`/api/v2/viajes/<id>`"))),
        (status = 409, description = "`empalme`, `folio_repetido` o `conflicto` (la clave ya se \
            usó con otro envío)", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn programar(
    State(estado): State<AppState>,
    UsuarioEditor(usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    envio: EnvioDeAlta,
) -> Result<Response, AppError> {
    let datos = viaje_nuevo(&envio.cuerpo)?;
    let envio = envio.into();
    let escritura = programar_viaje(&estado.pool, &usuario, &*estado.reloj, &envio, &datos);
    let detalle = del_editor(&estado.pool, &usuario, &envio, escritura).await?;
    let detalle = DetalleDeViaje::para(detalle, usuario.rol, Paginacion::default());
    let ruta = format!("/api/v2/viajes/{}", detalle.viaje.viaje.id);
    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, ruta)],
        Json(detalle),
    )
        .into_response())
}

/// `POST /api/v2/viajes/{id}/tramos`: agregar un tramo al final (R23 y R24).
/// Solo `cliente_editor`.
#[utoipa::path(
    post,
    path = "/api/v2/viajes/{id}/tramos",
    operation_id = "agregar_tramo",
    tag = "viajes",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión del viaje entre comillas dobles"),
    ),
    request_body = TramoNuevo,
    responses(
        (status = 201, description = "El viaje con el tramo nuevo", body = DetalleDeViaje),
        (status = 409, description = "`conflicto`, `estado_no_permite`, `empalme` o \
            `folio_repetido`", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn agregar(
    State(estado): State<AppState>,
    UsuarioEditor(usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    ruta: Result<Path<String>, PathRejection>,
    envio: Envio,
) -> Result<(StatusCode, Json<DetalleDeViaje>), AppError> {
    let id = id_del_viaje(ruta)?;
    let tramo = tramo_nuevo(&Objeto::raiz(&envio.cuerpo, CAMPOS_DEL_TRAMO)?)?;
    let envio = envio.into();
    let escritura = agregar_tramo(&estado.pool, &usuario, &*estado.reloj, id, &envio, &tramo);
    let detalle = del_editor(&estado.pool, &usuario, &envio, escritura).await?;
    let detalle = DetalleDeViaje::para(detalle, usuario.rol, Paginacion::default());
    Ok((StatusCode::CREATED, Json(detalle)))
}

/// `PATCH /api/v2/viajes/{id}`: corregir la programación el día de captura
/// (R25–R27). Solo `cliente_editor`.
#[utoipa::path(
    patch,
    path = "/api/v2/viajes/{id}",
    operation_id = "corregir_programacion",
    tag = "viajes",
    params(
        ("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión del viaje entre comillas dobles"),
    ),
    request_body = CorreccionDeViaje,
    responses(
        (status = 200, description = "El viaje corregido; sin cambios, como estaba",
            body = DetalleDeViaje),
        (status = 409, description = "`conflicto`, `estado_no_permite`, `sin_despacho`, \
            `fuera_de_ventana`, `empalme` o `folio_repetido`", body = ErrorDeLaApi),
        ErroresDelPortal,
    ),
)]
pub async fn corregir(
    State(estado): State<AppState>,
    UsuarioEditor(usuario): UsuarioEditor,
    _fase: EscrituraNativa,
    ruta: Result<Path<String>, PathRejection>,
    envio: Envio,
) -> Result<Json<DetalleDeViaje>, AppError> {
    let id = id_del_viaje(ruta)?;
    let correccion = match correccion(&envio.cuerpo, &HashMap::new()) {
        // El usuario conoce el tramo por su número, no por su lugar en la
        // lista: con los números del viaje se vuelve a leer el cuerpo.
        Err(AppError::Invalido { .. }) => {
            let numeros = numeros_de_tramos(&estado.pool, &usuario, id).await?;
            correccion(&envio.cuerpo, &numeros)?
        }
        leida => leida?,
    };
    let envio = envio.into();
    let escritura = corregir_programacion(
        &estado.pool,
        &usuario,
        &*estado.reloj,
        id,
        &envio,
        &correccion,
    );
    let detalle = del_editor(&estado.pool, &usuario, &envio, escritura).await?;
    Ok(Json(DetalleDeViaje::para(
        detalle,
        usuario.rol,
        Paginacion::default(),
    )))
}

//! `/api/v2/importaciones` (specs/migracion-importar-informes, R1–R16 y R27):
//! el admin revisa un libro de Excel y programa sus viajes. Orden de los
//! extractores: sesión y rol, fase, ruta, cabeceras y contenido.

use std::collections::BTreeMap;

use axum::{
    Extension, Json, Router,
    extract::{DefaultBodyLimit, Path, RawQuery, State, rejection::PathRejection},
    http::{HeaderMap, StatusCode, header},
    middleware,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::{IntoParams, IntoResponses, ToSchema};

use super::{
    AppState,
    archivo::{Archivo, EnvioArchivo, EnvioArchivoConVersion, MAXIMO_DEL_ENVIO},
    auth::UsuarioAdmin,
    captura::{Objeto, Texto},
    envio::EnvioDeAlta,
    escritura::EscrituraNativa,
    parametros,
    respuestas::{ErrorDeLaApi, ErroresDeLectura, sin_cache, solo},
};
use crate::casos::importaciones::analisis::{Importacion, PlantillaUsada};
use crate::casos::importaciones::confirmar as caso_confirmar;
use crate::casos::importaciones::diagnosticos as caso_diagnosticos;
use crate::casos::importaciones::inspeccion::{self, Inspeccion};
use crate::casos::importaciones::plantillas::{self as caso_plantillas, EntradaPlantilla};
use crate::casos::importaciones::resultado::{ImportacionConfirmada, VistaPreviaDeImportacion};
use crate::casos::importaciones::vista_previa;
use crate::db::importaciones_plantillas::Plantilla as DbPlantilla;
use crate::domain::fechas::Fecha;
use crate::domain::importaciones::columnas::{leer_destino, revisar_mapeo};
use crate::domain::importaciones::{Destino, MAXIMO_DE_COLUMNAS, MAXIMO_DE_FILAS_POR_HOJA};
use crate::error::{AppError, Recurso};
use crate::excel::HojaLeida;
use crate::pdf::generar_csv_campos;
use crate::plaza::Plaza;

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/importaciones/plantillas",
            solo("GET, PUT", get(plantillas).put(guardar_plantilla)),
        )
        .route(
            "/api/v2/importaciones/hojas",
            solo("POST", post(inspeccionar)).layer(DefaultBodyLimit::max(MAXIMO_DEL_ENVIO)),
        )
        .route(
            "/api/v2/importaciones/vistas-previas",
            solo("POST", post(validar)).layer(DefaultBodyLimit::max(MAXIMO_DEL_ENVIO)),
        )
        .route(
            "/api/v2/importaciones/vistas-previas/{id}/confirmaciones",
            solo("POST", post(confirmar)).layer(DefaultBodyLimit::max(MAXIMO_DEL_ENVIO)),
        )
        .route(
            "/api/v2/importaciones/lotes/{id}/errores.csv",
            solo("GET", get(errores_csv)),
        )
        .layer(middleware::map_response(sin_cache))
}

// ── Formas ──────────────────────────────────────────────────────────────

/// Los 20 datos que puede llenar una columna del archivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DestinoDeImportacion {
    Folio,
    Unidad,
    Placas,
    IdEquipos,
    Operador,
    Telefono,
    FechaInicio,
    FechaFin,
    TramoNumero,
    Ruta,
    Origen,
    LugarCarga,
    Destino,
    SalidaPatio,
    CitaCarga,
    SalidaCarga,
    DescargaProgramada,
    RequiereRegresoOrigen,
    RegresoOrigenProgramado,
    Instrucciones,
}

/// Las correspondencias guardadas de un cliente.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PlantillaDeImportacion {
    pub id: i64,
    pub cliente_id: i64,
    pub nombre: String,
    /// Encabezados del archivo con el que se guardó, en orden.
    pub encabezados: Vec<String>,
    /// `DestinoDeImportacion` → encabezado del archivo.
    pub mapeo: BTreeMap<String, String>,
    /// Versión opaca para `If-Match` y para `opciones.version_plantilla`.
    pub version: String,
    #[schema(format = DateTime)]
    pub actualizado_en: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListaDePlantillas {
    /// Activas, de la más reciente a la más antigua.
    pub plantillas: Vec<PlantillaDeImportacion>,
    pub solo_lectura: bool,
}

/// Con el nombre de una plantilla dada de baja, la vuelve a activar.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PlantillaNueva {
    #[schema(minimum = 1)]
    cliente_id: i64,
    #[serde(default)]
    #[schema(min_length = 1, max_length = 120)]
    nombre: String,
    /// De 1 a 100 textos de hasta 255 caracteres.
    #[schema(min_items = 1, max_items = 100)]
    encabezados: Vec<String>,
    /// `DestinoDeImportacion` → encabezado. No puede repetir un encabezado ni
    /// dejar sin asignar un dato obligatorio.
    mapeo: BTreeMap<String, String>,
}

/// La parte `opciones` de `POST /importaciones/hojas`.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct OpcionesDeInspeccion {
    #[schema(minimum = 1)]
    cliente_id: i64,
    /// Solo esta hoja. Sin ella, todas.
    #[schema(nullable = false)]
    hoja: Option<String>,
    /// Corrige la fila de encabezados detectada; pide `hoja`. `0` es una hoja
    /// sin encabezados.
    #[schema(nullable = false, minimum = 0, maximum = 10000)]
    fila_encabezado: Option<i64>,
}

/// La parte `opciones` de la vista previa y de su confirmación. Para confirmar
/// se mandan otra vez las mismas opciones y el mismo archivo.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct OpcionesDeImportacion {
    #[schema(minimum = 1)]
    cliente_id: i64,
    #[schema(min_length = 1, max_length = 120)]
    hoja: String,
    /// La que devolvió la inspección. Sin ella, la detectada. `0` es una hoja
    /// sin encabezados, con las columnas en el orden fijo.
    #[schema(nullable = false, minimum = 0, maximum = 10000)]
    fila_encabezado: Option<i64>,
    /// `DestinoDeImportacion` → encabezado de la hoja.
    mapeo: BTreeMap<String, String>,
    /// `DestinoDeImportacion` → número de columna desde 1. Solo hace falta para
    /// un encabezado que se repite en la hoja.
    #[schema(nullable = false)]
    columnas: Option<BTreeMap<String, i64>>,
    /// Solo las filas con esta fecha de inicio. Nulo u omitido: todas.
    #[schema(format = Date)]
    filtro_fecha: Option<String>,
    /// Con `version_plantilla`, si las correspondencias salieron de una.
    #[schema(minimum = 1)]
    plantilla_id: Option<i64>,
    version_plantilla: Option<String>,
}

/// `multipart/form-data` de `POST /importaciones/hojas`.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct ArchivoPorInspeccionar {
    /// Libro `.xlsx` de hasta 25 MB.
    #[schema(value_type = String, format = Binary)]
    archivo: Vec<u8>,
    /// JSON de hasta 64 KiB.
    opciones: OpcionesDeInspeccion,
}

/// `multipart/form-data` de la vista previa y de su confirmación.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct ArchivoPorImportar {
    /// Libro `.xlsx` de hasta 25 MB.
    #[schema(value_type = String, format = Binary)]
    archivo: Vec<u8>,
    /// JSON de hasta 64 KiB.
    opciones: OpcionesDeImportacion,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ColumnaDetectada {
    /// Desde 1, como en Excel.
    pub columna: i64,
    pub encabezado: String,
    /// Dato que le corresponde por su encabezado, si está claro.
    #[schema(value_type = Option<DestinoDeImportacion>)]
    pub destino: Option<Destino>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct HojaDetectada {
    pub nombre: String,
    pub oculta: bool,
    /// Fila de Excel con los encabezados. `0`: no se encontraron y las
    /// columnas van en el orden fijo.
    pub fila_encabezado: i64,
    pub encabezados: Vec<String>,
    pub columnas: Vec<ColumnaDetectada>,
    /// Los valores de la primera fila de datos, en el orden de `encabezados`.
    pub ejemplo: Vec<String>,
    /// Filas con datos debajo de los encabezados.
    pub filas: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HojasDelArchivo {
    /// En el orden del libro, también las ocultas.
    pub hojas: Vec<HojaDetectada>,
    pub solo_lectura: bool,
}

/// Los errores de las rutas de importación.
#[derive(IntoResponses)]
#[allow(dead_code)]
pub enum ErroresDeImportacion {
    /// `datos_invalidos`: cabecera, parte, opción o campo que no cumple su
    /// regla, o un archivo sin filas por importar.
    #[response(status = 400)]
    DatosInvalidos(ErrorDeLaApi),
    /// `sin_sesion`.
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// `sin_permiso` (no es admin), `sin_acceso` o `doble_factor_requerido`.
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// `no_encontrado`: el cliente no está activo, o la plantilla o la vista
    /// previa no existe o es de otra persona.
    #[response(status = 404)]
    NoEncontrado(ErrorDeLaApi),
    /// `limite_excedido`: más de 25 MB, 2 000 filas, 20 hojas, 10 000 filas o
    /// 100 columnas por hoja. `cuerpo_demasiado_grande`: más de 64 KiB de JSON.
    #[response(status = 413)]
    LimiteExcedido(ErrorDeLaApi),
    /// `tipo_no_admitido`: no es un `.xlsx`, o el cuerpo no es del tipo de la
    /// ruta.
    #[response(status = 415)]
    TipoNoAdmitido(ErrorDeLaApi),
    /// `archivo_invalido`: está dañado, protegido, trae macros, vínculos
    /// externos o fórmulas, o tardó demasiado en leerse. El mensaje dice qué
    /// corregir y, si es una fórmula, en qué celda.
    #[response(status = 422)]
    ArchivoInvalido(ErrorDeLaApi),
    /// `limite`: hay otro archivo en proceso. Lleva `Retry-After`.
    #[response(status = 429)]
    Limite(ErrorDeLaApi),
    /// `error_interno`.
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// `solo_lectura`, `base_no_disponible` o `autenticacion_no_disponible`.
    #[response(status = 503)]
    NoDisponible(ErrorDeLaApi),
}

/// Parámetros de `GET /api/v2/importaciones/plantillas`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDePlantillas {
    /// Obligatorio.
    #[param(minimum = 1)]
    cliente: i64,
}

// ── Rutas ───────────────────────────────────────────────────────────────

type Id = Result<Path<i64>, PathRejection>;

impl From<DbPlantilla> for PlantillaDeImportacion {
    fn from(p: DbPlantilla) -> Self {
        Self {
            id: p.id,
            cliente_id: p.cliente_id,
            nombre: p.nombre,
            encabezados: p.encabezados,
            mapeo: p.mapeo,
            version: p.version,
            actualizado_en: p.actualizado_en,
        }
    }
}

/// Las plantillas activas de un cliente (R7). Solo `admin`.
#[utoipa::path(get, path = "/api/v2/importaciones/plantillas",
    operation_id = "listar_plantillas_de_importacion", tag = "importaciones",
    params(ParametrosDePlantillas),
    responses((status = 200, description = "Las plantillas", body = ListaDePlantillas),
        (status = 404, description = "El cliente no existe o está inactivo", body = ErrorDeLaApi),
        ErroresDeLectura))]
pub async fn plantillas(
    State(estado): State<AppState>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    RawQuery(consulta): RawQuery,
) -> Result<Json<ListaDePlantillas>, AppError> {
    let params = parametros::leer(consulta.as_deref(), &[("cliente", parametros::Formato::Id)])?;
    let cliente_id = params.id_obligatorio("cliente")?;
    let (lista, solo_lectura) = caso_plantillas::listar(&estado.pool, &usuario, cliente_id).await?;
    Ok(Json(ListaDePlantillas {
        plantillas: lista
            .into_iter()
            .map(PlantillaDeImportacion::from)
            .collect(),
        solo_lectura,
    }))
}

/// Guarda las correspondencias de un cliente con un nombre (R7). Sin
/// `If-Match` crea o reactiva; para cambiar una activa, `If-Match` con su
/// versión. Solo `admin`.
#[utoipa::path(put, path = "/api/v2/importaciones/plantillas",
    operation_id = "guardar_plantilla_de_importacion", tag = "importaciones",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = Option<String>, Header,
            description = "Versión entrecomillada de la plantilla activa con ese nombre")),
    request_body = PlantillaNueva,
    responses((status = 200, description = "La plantilla cambió", body = PlantillaDeImportacion),
        (status = 201, description = "La plantilla se creó o se reactivó",
            body = PlantillaDeImportacion),
        (status = 409, description = "`conflicto`: ya hay una activa con ese nombre, cambió desde \
            que se leyó o la clave ya se usó con otros datos", body = ErrorDeLaApi),
        ErroresDeImportacion))]
pub async fn guardar_plantilla(
    State(estado): State<AppState>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    cabeceras: HeaderMap,
    envio: EnvioDeAlta,
) -> Result<(StatusCode, Json<PlantillaDeImportacion>), AppError> {
    let if_match = cabeceras
        .get(header::IF_MATCH)
        .map(|v| {
            v.to_str()
                .ok()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(|s| {
                    s.strip_prefix('"')
                        .and_then(|r| r.strip_suffix('"'))
                        .unwrap_or(s)
                        .to_owned()
                })
                .ok_or_else(|| AppError::datos("If-Match", "indica la versión vigente"))
        })
        .transpose()?;

    let peticion: PlantillaNueva = serde_json::from_value(envio.cuerpo).map_err(|_| {
        AppError::datos(
            "cuerpo",
            "revisa cliente_id, nombre, encabezados y mapeo de la plantilla",
        )
    })?;

    let (status, plantilla) = caso_plantillas::guardar(
        &estado.pool,
        &usuario,
        envio.clave,
        if_match,
        EntradaPlantilla {
            cliente_id: peticion.cliente_id,
            nombre: peticion.nombre,
            encabezados: peticion.encabezados,
            mapeo: peticion.mapeo,
        },
    )
    .await?;

    Ok((status, Json(plantilla.into())))
}

/// Las hojas, encabezados y columnas de un libro, sin guardar nada (R8–R10).
/// Solo `admin`.
#[utoipa::path(post, path = "/api/v2/importaciones/hojas",
    operation_id = "inspeccionar_archivo", tag = "importaciones",
    request_body(content = ArchivoPorInspeccionar, content_type = "multipart/form-data"),
    responses((status = 200, description = "Las hojas del libro", body = HojasDelArchivo),
        ErroresDeImportacion))]
pub async fn inspeccionar(
    State(estado): State<AppState>,
    Extension(plaza): Extension<Plaza>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    archivo: Archivo,
) -> Result<Json<HojasDelArchivo>, AppError> {
    let pedida = leer_inspeccion(&archivo.opciones)?;
    let _reserva = plaza.reservar(usuario.id)?;
    let hojas = inspeccion::inspeccionar(&estado.pool, &usuario, pedida, archivo.libro).await?;
    Ok(Json(HojasDelArchivo {
        hojas: hojas.into_iter().map(HojaDetectada::from).collect(),
        // La guarda de la fase ya respondió 503 si lo estuviera.
        solo_lectura: false,
    }))
}

const NOMBRE_DE_HOJA: Texto = Texto::hasta(120, "debe tener como máximo 120 caracteres");

fn leer_inspeccion(opciones: &Value) -> Result<Inspeccion, AppError> {
    let campos = Objeto::raiz(opciones, &["cliente_id", "hoja", "fila_encabezado"])?;
    let cliente_id = campos.requerido("cliente_id", campos.id("cliente_id")?)?;
    let hoja = campos.texto("hoja", NOMBRE_DE_HOJA)?.flatten();
    let fila_encabezado = leer_fila_encabezado(&campos)?;
    if fila_encabezado.is_some() && hoja.is_none() {
        return Err(campos.error("hoja", "es obligatoria con «fila_encabezado»"));
    }
    Ok(Inspeccion {
        cliente_id,
        hoja,
        fila_encabezado,
    })
}

fn leer_fila_encabezado(campos: &Objeto<'_>) -> Result<Option<u32>, AppError> {
    match campos.valor("fila_encabezado") {
        None | Some(Value::Null) => Ok(None),
        Some(valor) => valor
            .as_u64()
            .and_then(|fila| u32::try_from(fila).ok())
            .filter(|fila| *fila <= MAXIMO_DE_FILAS_POR_HOJA)
            .map(Some)
            .ok_or_else(|| campos.error("fila_encabezado", "debe ser un entero de 0 a 10000")),
    }
}

impl From<HojaLeida> for HojaDetectada {
    fn from(hoja: HojaLeida) -> Self {
        let (mut encabezados, mut columnas, mut ejemplo) = (Vec::new(), Vec::new(), Vec::new());
        for leida in hoja.columnas {
            encabezados.push(leida.columna.encabezado.clone());
            columnas.push(ColumnaDetectada {
                columna: leida.columna.numero.into(),
                encabezado: leida.columna.encabezado,
                destino: leida.destino,
            });
            ejemplo.push(leida.ejemplo);
        }
        Self {
            nombre: hoja.nombre,
            oculta: hoja.oculta,
            fila_encabezado: hoja.fila_encabezado.into(),
            encabezados,
            columnas,
            ejemplo,
            filas: hoja.filas.into(),
        }
    }
}

/// Revisa las filas elegidas sin crear viajes (R10–R14). Con errores también
/// responde 200, pero esa vista previa no se puede confirmar. Solo `admin`.
#[utoipa::path(post, path = "/api/v2/importaciones/vistas-previas",
    operation_id = "crear_vista_previa", tag = "importaciones",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body(content = ArchivoPorImportar, content_type = "multipart/form-data"),
    responses((status = 200, description = "El resultado por fila",
            body = VistaPreviaDeImportacion),
        (status = 409, description = "`conflicto`: la plantilla cambió o la clave ya se usó con \
            otros datos", body = ErrorDeLaApi),
        ErroresDeImportacion))]
pub async fn validar(
    State(estado): State<AppState>,
    Extension(plaza): Extension<Plaza>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    envio: EnvioArchivo,
) -> Result<Json<VistaPreviaDeImportacion>, AppError> {
    let importacion = leer_importacion(&envio.archivo.opciones)?;
    let _reserva = plaza.reservar(usuario.id)?;
    let vista = vista_previa::validar(
        &estado.pool,
        &usuario,
        &*estado.reloj,
        envio.clave,
        importacion,
        envio.archivo.libro,
    )
    .await?;
    Ok(Json(vista))
}

const VERSION_DE_PLANTILLA: Texto = Texto::hasta(128, "no es una versión de esta API");

/// Las opciones de la vista previa y de su confirmación.
fn leer_importacion(opciones: &Value) -> Result<Importacion, AppError> {
    // Antes que los demás campos: un dato de monitoreo en las correspondencias
    // se nombra en el error.
    let mapeo = leer_mapeo(opciones)?;
    let columnas = leer_columnas(opciones)?;
    let campos = Objeto::raiz(
        opciones,
        &[
            "cliente_id",
            "hoja",
            "fila_encabezado",
            "mapeo",
            "columnas",
            "filtro_fecha",
            "plantilla_id",
            "version_plantilla",
        ],
    )?;
    let cliente_id = campos.requerido("cliente_id", campos.id("cliente_id")?)?;
    let hoja = campos.requerido("hoja", campos.texto("hoja", NOMBRE_DE_HOJA)?)?;
    let dia = match campos.valor("filtro_fecha") {
        None | Some(Value::Null) => None,
        Some(valor) => Some(
            valor
                .as_str()
                .and_then(Fecha::desde_texto)
                .ok_or_else(|| campos.error("filtro_fecha", "debe ser una fecha AAAA-MM-DD"))?,
        ),
    };
    let version = campos
        .texto("version_plantilla", VERSION_DE_PLANTILLA)?
        .flatten();
    let plantilla = match (campos.id("plantilla_id")?.flatten(), version) {
        (Some(id), Some(version)) => Some(PlantillaUsada { id, version }),
        (None, None) => None,
        _ => {
            return Err(campos.error("version_plantilla", "va junto con «plantilla_id»"));
        }
    };
    Ok(Importacion {
        cliente_id,
        hoja,
        fila_encabezado: leer_fila_encabezado(&campos)?,
        mapeo,
        columnas,
        dia,
        plantilla,
    })
}

fn leer_mapeo(opciones: &Value) -> Result<BTreeMap<Destino, String>, AppError> {
    let Some(pares) = opciones.get("mapeo").and_then(Value::as_object) else {
        return Err(AppError::datos(
            "mapeo",
            "es obligatorio: el encabezado de cada dato",
        ));
    };
    let mapeo = pares
        .iter()
        .map(|(clave, valor)| match valor.as_str() {
            Some(encabezado) => Ok((clave.clone(), encabezado.to_owned())),
            None => Err(AppError::datos(
                &format!("mapeo.{clave}"),
                "debe ser un texto",
            )),
        })
        .collect::<Result<BTreeMap<String, String>, _>>()?;
    revisar_mapeo(&mapeo)
        .map_err(|(clave, falla)| AppError::datos(&format!("mapeo.{clave}"), falla.regla()))
}

fn leer_columnas(opciones: &Value) -> Result<BTreeMap<Destino, u32>, AppError> {
    let pares = match opciones.get("columnas") {
        None | Some(Value::Null) => return Ok(BTreeMap::new()),
        Some(valor) => valor
            .as_object()
            .ok_or_else(|| AppError::datos("columnas", "debe ser un objeto"))?,
    };
    pares
        .iter()
        .map(|(clave, valor)| {
            let campo = format!("columnas.{clave}");
            let destino =
                leer_destino(clave).map_err(|(_, falla)| AppError::datos(&campo, falla.regla()))?;
            let numero = valor
                .as_u64()
                .and_then(|numero| u32::try_from(numero).ok())
                .filter(|numero| (1..=MAXIMO_DE_COLUMNAS).contains(numero))
                .ok_or_else(|| AppError::datos(&campo, "debe ser un entero de 1 a 100"))?;
            Ok((destino, numero))
        })
        .collect()
}

/// Programa los viajes de una vista previa sin errores, todos o ninguno (R15,
/// R16). Lleva otra vez el mismo archivo y las mismas opciones. Solo `admin`.
#[utoipa::path(post, path = "/api/v2/importaciones/vistas-previas/{id}/confirmaciones",
    operation_id = "confirmar_vista_previa", tag = "importaciones",
    params(("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión entrecomillada de la vista previa")),
    request_body(content = ArchivoPorImportar, content_type = "multipart/form-data"),
    responses((status = 201, description = "Los viajes quedaron programados",
            body = ImportacionConfirmada),
        (status = 409, description = "`conflicto`: la vista previa ya se confirmó, el archivo o \
            las opciones son otros, o los datos cambiaron y hay que validar de nuevo",
            body = ErrorDeLaApi),
        ErroresDeImportacion))]
pub async fn confirmar(
    State(estado): State<AppState>,
    Extension(plaza): Extension<Plaza>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    _fase: EscrituraNativa,
    ruta: Id,
    envio: EnvioArchivoConVersion,
) -> Result<(StatusCode, Json<ImportacionConfirmada>), AppError> {
    let lote_id = lote_de(ruta)?;
    let importacion = leer_importacion(&envio.archivo.opciones)?;
    let _reserva = plaza.reservar(usuario.id)?;
    let resultado = caso_confirmar::confirmar(
        &estado.pool,
        &usuario,
        &*estado.reloj,
        caso_confirmar::Confirmacion {
            lote_id,
            clave: envio.clave,
            version: envio.version,
        },
        importacion,
        envio.archivo.libro,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(resultado)))
}

/// Los errores y avisos de una vista previa propia, o los avisos de su lote
/// importado (R27). Columnas: hoja, fila, campo, gravedad, mensaje y
/// corrección. Solo `admin`.
#[utoipa::path(get, path = "/api/v2/importaciones/lotes/{id}/errores.csv",
    operation_id = "descargar_errores_de_importacion", tag = "importaciones",
    params(("id" = i64, Path, minimum = 1)),
    responses((status = 200, description = "CSV UTF-8", content_type = "text/csv", body = String),
        (status = 404, description = "El lote no existe o es de otra persona", body = ErrorDeLaApi),
        ErroresDeLectura))]
pub async fn errores_csv(
    State(estado): State<AppState>,
    UsuarioAdmin(usuario): UsuarioAdmin,
    ruta: Id,
    RawQuery(consulta): RawQuery,
) -> Result<Response, AppError> {
    parametros::leer(consulta.as_deref(), &[])?;
    let id = lote_de(ruta)?;
    let diagnosticos = caso_diagnosticos::descargar(&estado.pool, &usuario, id).await?;
    let encabezados =
        ["hoja", "fila", "campo", "gravedad", "mensaje", "corrección"].map(str::to_owned);
    let filas: Vec<Vec<String>> = diagnosticos
        .into_iter()
        .map(|d| {
            vec![
                d.hoja,
                d.fila.to_string(),
                d.campo.unwrap_or_default(),
                d.gravedad,
                d.mensaje,
                d.correccion.unwrap_or_default(),
            ]
        })
        .collect();
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                "attachment; filename=\"errores-de-importacion.csv\"",
            ),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        generar_csv_campos(&encabezados, &filas),
    )
        .into_response())
}

fn lote_de(ruta: Id) -> Result<i64, AppError> {
    match ruta {
        Ok(Path(id)) if id > 0 => Ok(id),
        _ => Err(AppError::NoEncontradoDe(Recurso::VistaPrevia)),
    }
}

//! `/api/v2/informes` (specs/migracion-importar-informes, R17–R28): las copias
//! guardadas de informes y sus archivos. Monitoreo guarda, reemplaza y retira;
//! los roles de cliente solo leen su proyección.

use axum::{
    Extension, Json, Router,
    extract::{Path, RawQuery, State, rejection::PathRejection},
    http::StatusCode,
    middleware,
    response::Response,
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};
use utoipa::{IntoParams, IntoResponses, ToSchema};

use super::{
    AppState,
    auth::UsuarioMonitoreo,
    envio::{Envio, EnvioDeAlta, EnvioDeBaja},
    escritura::EscrituraNativa,
    parametros::{self, CLIENTES, DESDE, Formato, HASTA, LIMITE, PAGINA, Parametro, TEXTO},
    respuestas::{ErrorDeLaApi, ErroresDeLectura, sin_cache, solo},
};
use crate::casos::informes::guardados::{
    DetalleGuardado, FiltrosLista, InformeNuevoEntrada, ListaGuardada, ResumenGuardado,
    guardar as guardar_guardado, listar as listar_guardados, obtener as obtener_guardado,
    reemplazar as reemplazar_guardado, retirar as retirar_guardado,
};
use crate::domain::roles::Usuario;
use crate::error::{AppError, Recurso};
use crate::plaza::Plaza;

pub fn rutas() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v2/informes",
            solo("GET, POST", get(listar).post(guardar)),
        )
        .route(
            "/api/v2/informes/{id}",
            solo(
                "GET, PUT, DELETE",
                get(obtener).put(reemplazar).delete(retirar),
            ),
        )
        .route("/api/v2/informes/{id}/pdf", solo("GET", get(pdf)))
        .route("/api/v2/informes/{id}/csv", solo("GET", get(csv)))
        .layer(middleware::map_response(sin_cache))
}

// ── Formas ──────────────────────────────────────────────────────────────

/// `total_tramos` es la suma de los cinco conteos que le siguen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct IndicadoresDeInforme {
    pub total_tramos: i64,
    pub a_tiempo: i64,
    pub con_retraso: i64,
    pub en_ruta: i64,
    pub programados: i64,
    pub cancelados: i64,
    pub total_incidencias: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct IncidenciasPorTipo {
    pub tipo: String,
    pub cantidad: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ValidacionGpsDeInforme {
    /// «Validado», «Validación parcial», «No aplica» o «Pendiente de
    /// validación».
    pub estado: String,
    #[schema(format = DateTime)]
    pub fecha: Option<String>,
    pub antiguedad_minutos: Option<i64>,
}

/// Un tramo del informe. Nunca trae contactos, monitorista, notas,
/// instrucciones ni descripción de incidencias.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct FilaDeInforme {
    /// Nulo para los roles de cliente: su proyección no lleva el
    /// identificador interno del viaje (cruce 5, 2k).
    pub viaje_id: Option<i64>,
    pub folio: String,
    pub economico: String,
    pub cliente: Option<String>,
    pub tramo_numero: Option<i64>,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub destino: Option<String>,
    pub estado: Option<String>,
    /// `a_tiempo`, `con_retraso`, `en_ruta`, `programados` o `cancelados`.
    pub categoria: Option<String>,
    #[schema(format = DateTime)]
    pub salida_patio: Option<String>,
    #[schema(format = DateTime)]
    pub salida_patio_real: Option<String>,
    #[schema(format = DateTime)]
    pub cita_carga: Option<String>,
    #[schema(format = DateTime)]
    pub cita_carga_real: Option<String>,
    #[schema(format = DateTime)]
    pub salida_carga: Option<String>,
    #[schema(format = DateTime)]
    pub salida_carga_real: Option<String>,
    #[schema(format = DateTime)]
    pub descarga_programada: Option<String>,
    #[schema(format = DateTime)]
    pub descarga_real: Option<String>,
    pub requiere_regreso_origen: Option<bool>,
    #[schema(format = DateTime)]
    pub regreso_origen_programado: Option<String>,
    #[schema(format = DateTime)]
    pub regreso_origen_real: Option<String>,
    pub validacion_gps: Option<ValidacionGpsDeInforme>,
    pub incidencias: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct DetalleDeInforme {
    pub pagina: i64,
    pub limite: i64,
    pub total: i64,
    pub filas: Vec<FilaDeInforme>,
}

/// `informe` de `GET /api/v2/viajes?vista_informe=kpis|ejecutivo` (R17–R20).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct InformeDePeriodo {
    #[schema(format = DateTime)]
    pub hora_calculo: String,
    /// Versión opaca del resultado completo, para guardar o descargar.
    pub version_consulta: String,
    pub indicadores: IndicadoresDeInforme,
    pub tipos_incidencia: Vec<IncidenciasPorTipo>,
    pub detalle: DetalleDeInforme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrigenDeInforme {
    /// Guardado en esta aplicación.
    Nativo,
    /// Importado del sistema anterior; solo lo ve `admin`.
    Heredado,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ResumenDeInforme {
    pub id: i64,
    /// Para los roles de cliente, siempre «Informe ejecutivo».
    pub titulo: String,
    pub cliente_id: Option<i64>,
    pub cliente: Option<String>,
    #[schema(format = Date)]
    pub desde: String,
    #[schema(format = Date)]
    pub hasta: String,
    #[schema(format = DateTime)]
    pub creado_en: String,
    /// Solo para monitoreo.
    pub autor_nombre: Option<String>,
    /// Solo para monitoreo.
    pub origen: Option<OrigenDeInforme>,
    pub detalle_disponible: bool,
    /// Versión opaca para `If-Match`.
    pub version: String,
    pub totales: IndicadoresDeInforme,
    pub puede_reemplazar: bool,
    pub puede_retirar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct InformeGuardado {
    #[serde(flatten)]
    pub resumen: ResumenDeInforme,
    /// Nula en un informe heredado.
    #[schema(format = DateTime)]
    pub calculado_en: Option<String>,
    pub unidad: Option<String>,
    pub estado: Option<String>,
    pub tipos_incidencia: Vec<IncidenciasPorTipo>,
    /// Nulo si `detalle_disponible` es falso.
    pub detalle: Option<DetalleDeInforme>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListaDeInformes {
    /// Del más reciente al más antiguo.
    pub informes: Vec<ResumenDeInforme>,
    pub total: i64,
    pub pagina: i64,
    pub limite: i64,
    pub solo_lectura: bool,
}

/// La copia la calcula el servidor: el cuerpo solo dice qué consulta se vio.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
pub struct InformeNuevo {
    #[schema(min_length = 1, max_length = 255)]
    titulo: String,
    #[schema(minimum = 1)]
    cliente_id: i64,
    #[schema(format = Date)]
    desde: String,
    #[schema(format = Date)]
    hasta: String,
    #[schema(minimum = 1)]
    unidad: Option<i64>,
    /// Estado del viaje.
    estado: Option<String>,
    /// `version_consulta` del informe ejecutivo en pantalla.
    version_consulta: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct InformeRetirado {
    pub id: i64,
    #[schema(format = DateTime)]
    pub retirado_en: String,
}

/// Los bytes de un PDF.
#[derive(ToSchema)]
#[schema(value_type = String, format = Binary)]
#[allow(dead_code)]
pub struct ArchivoPdf(Vec<u8>);

/// Los errores de las escrituras de informes.
#[derive(IntoResponses)]
#[allow(dead_code)]
pub enum ErroresDeInforme {
    /// `datos_invalidos`: cabecera o campo que no cumple su regla, o una
    /// consulta sin tramos.
    #[response(status = 400)]
    DatosInvalidos(ErrorDeLaApi),
    /// `sin_sesion`.
    #[response(status = 401)]
    SinSesion(ErrorDeLaApi),
    /// `sin_permiso`, `sin_acceso` o `doble_factor_requerido`.
    #[response(status = 403)]
    SinPermiso(ErrorDeLaApi),
    /// `no_encontrado`: el informe o el cliente no existe, está retirado o no
    /// lo puede ver quien lo pide.
    #[response(status = 404)]
    NoEncontrado(ErrorDeLaApi),
    /// `conflicto`: el resultado o la copia cambió, ya hay una copia con ese
    /// cliente, periodo y filtros, o la clave ya se usó con otros datos.
    #[response(status = 409)]
    Conflicto(ErrorDeLaApi),
    /// `limite_excedido`: más de 10 000 tramos o 16 MiB.
    /// `cuerpo_demasiado_grande`: más de 64 KiB de JSON.
    #[response(status = 413)]
    LimiteExcedido(ErrorDeLaApi),
    /// `tipo_no_admitido`: el cuerpo no es `application/json`.
    #[response(status = 415)]
    TipoNoAdmitido(ErrorDeLaApi),
    /// `error_interno`.
    #[response(status = 500)]
    Interno(ErrorDeLaApi),
    /// `solo_lectura`, `base_no_disponible` o `autenticacion_no_disponible`.
    #[response(status = 503)]
    NoDisponible(ErrorDeLaApi),
}

/// Los errores propios de una descarga, además de los de lectura.
#[derive(IntoResponses)]
#[allow(dead_code)]
pub enum ErroresDeDescarga {
    /// `no_encontrado`.
    #[response(status = 404)]
    NoEncontrado(ErrorDeLaApi),
    /// `limite_excedido`: más de 10 000 filas, 500 páginas o 25 MB.
    #[response(status = 413)]
    LimiteExcedido(ErrorDeLaApi),
    /// `archivo_invalido`: no hay detalle o un texto no se puede representar.
    #[response(status = 422)]
    ArchivoInvalido(ErrorDeLaApi),
    /// `limite`: hay otro archivo en proceso. Lleva `Retry-After`.
    #[response(status = 429)]
    Limite(ErrorDeLaApi),
}

/// Parámetros de `GET /api/v2/informes`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDeInformes {
    /// Ids separados por comas.
    clientes: Option<String>,
    /// Primer día del periodo; incluye las copias que lo cruzan.
    #[param(format = Date)]
    desde: Option<String>,
    #[param(format = Date)]
    hasta: Option<String>,
    #[param(minimum = 1)]
    unidad: Option<i64>,
    /// Título, fecha o económico; para monitoreo, también el autor.
    #[param(max_length = 100)]
    q: Option<String>,
    con_incidencias: Option<bool>,
    #[param(minimum = 1, maximum = 10000, default = 1)]
    pagina: Option<i64>,
    #[param(minimum = 1, maximum = 500, default = 50)]
    limite: Option<i64>,
}

/// Parámetros de `GET /api/v2/informes/{id}`.
#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
#[allow(dead_code)]
pub struct ParametrosDelInforme {
    #[param(minimum = 1, maximum = 10000, default = 1)]
    pagina_detalle: Option<i64>,
    #[param(minimum = 1, maximum = 500, default = 50)]
    limite_detalle: Option<i64>,
}

// ── Del cálculo del periodo a estas formas (parte 2, pieza común) ───────

/// Una fila calculada a su forma pública, con la antigüedad de la validación
/// GPS medida desde la hora de cálculo (nunca viaja en la huella).
pub(super) fn fila_de_informe(
    fila: &crate::casos::informes::periodo::FilaCalculada,
    hora_calculo: crate::domain::horarios::Instante,
) -> FilaDeInforme {
    let texto = crate::casos::informes::periodo::texto_de_instante;
    FilaDeInforme {
        viaje_id: Some(fila.viaje_id),
        folio: fila.folio.clone(),
        economico: fila.economico.clone(),
        cliente: fila.cliente.clone(),
        tramo_numero: fila.tramo_numero,
        ruta: fila.ruta.clone(),
        origen: fila.origen.clone(),
        destino: fila.destino.clone(),
        estado: fila.estado.clone(),
        categoria: Some(fila.categoria.codigo().to_string()),
        salida_patio: fila.salida_patio.map(texto),
        salida_patio_real: fila.salida_patio_real.map(texto),
        cita_carga: fila.cita_carga.map(texto),
        cita_carga_real: fila.cita_carga_real.map(texto),
        salida_carga: fila.salida_carga.map(texto),
        salida_carga_real: fila.salida_carga_real.map(texto),
        descarga_programada: fila.descarga_programada.map(texto),
        descarga_real: fila.descarga_real.map(texto),
        requiere_regreso_origen: fila.requiere_regreso_origen,
        regreso_origen_programado: fila.regreso_origen_programado.map(texto),
        regreso_origen_real: fila.regreso_origen_real.map(texto),
        validacion_gps: fila
            .validacion_gps
            .as_ref()
            .map(|estado| ValidacionGpsDeInforme {
                estado: estado.clone(),
                fecha: fila.validacion_gps_fecha.map(texto),
                antiguedad_minutos: fila
                    .validacion_gps_fecha
                    .map(|f| ((hora_calculo - f).max(0)) / 60),
            }),
        incidencias: Some(fila.incidencias),
    }
}

/// El `informe` de `GET /viajes?vista_informe=`: indicadores y tipos sobre
/// la selección completa; el detalle paginado ya filtrado por categoría si
/// se pidió.
pub(super) fn informe_de_periodo(
    calculado: &crate::casos::informes::periodo::InformeCalculado,
    filas: &[crate::casos::informes::periodo::FilaCalculada],
    pagina: i64,
    limite: i64,
    total: i64,
) -> InformeDePeriodo {
    InformeDePeriodo {
        hora_calculo: crate::casos::informes::periodo::texto_de_instante(calculado.hora_calculo),
        version_consulta: calculado.version_consulta.clone(),
        indicadores: IndicadoresDeInforme {
            total_tramos: calculado.indicadores.total(),
            a_tiempo: calculado.indicadores.a_tiempo,
            con_retraso: calculado.indicadores.con_retraso,
            en_ruta: calculado.indicadores.en_curso,
            programados: calculado.indicadores.pendientes,
            cancelados: calculado.indicadores.cancelados,
            total_incidencias: calculado.total_incidencias,
        },
        tipos_incidencia: calculado
            .tipos_incidencia
            .iter()
            .map(|(tipo, cantidad)| IncidenciasPorTipo {
                tipo: tipo.clone(),
                cantidad: *cantidad,
            })
            .collect(),
        detalle: DetalleDeInforme {
            pagina,
            limite,
            total,
            filas: filas
                .iter()
                .map(|fila| fila_de_informe(fila, calculado.hora_calculo))
                .collect(),
        },
    }
}

// ── Rutas ───────────────────────────────────────────────────────────────

type Id = Result<Path<i64>, PathRejection>;

/// Los informes guardados que puede ver el usuario (R21, R23).
#[utoipa::path(get, path = "/api/v2/informes", operation_id = "listar_informes", tag = "informes",
    params(ParametrosDeInformes),
    responses((status = 200, description = "Una página de informes", body = ListaDeInformes),
        ErroresDeLectura))]
pub async fn listar(
    State(estado): State<AppState>,
    usuario: Usuario,
    RawQuery(cruda): RawQuery,
) -> Result<Json<ListaDeInformes>, AppError> {
    const PARAMETROS: &[Parametro] = &[
        CLIENTES,
        DESDE,
        HASTA,
        ("unidad", Formato::Id),
        ("q", TEXTO),
        ("con_incidencias", Formato::Bandera),
        PAGINA,
        LIMITE,
    ];
    let p = parametros::leer(cruda.as_deref(), PARAMETROS)?;
    let paginacion = p.paginacion();
    let filtros = FiltrosLista {
        clientes: p.ids("clientes").unwrap_or(&[]).to_vec(),
        desde: p.fecha("desde").map(|f| f.to_string()),
        hasta: p.fecha("hasta").map(|f| f.to_string()),
        unidad: p.id("unidad"),
        q: p.texto("q").map(str::to_string),
        con_incidencias: p.bandera("con_incidencias").unwrap_or(false),
        pagina: paginacion.pagina,
        limite: paginacion.limite,
    };
    let lista = listar_guardados(&estado.pool, &usuario, &filtros).await?;
    Ok(Json(lista_de(lista)))
}

/// Guarda el informe ejecutivo de una consulta (R22). Solo monitoreo.
#[utoipa::path(post, path = "/api/v2/informes", operation_id = "guardar_informe", tag = "informes",
    params(("Idempotency-Key" = String, Header, description = "UUID de este envío")),
    request_body = InformeNuevo,
    responses((status = 201, description = "La copia guardada", body = ResumenDeInforme),
        ErroresDeInforme))]
pub async fn guardar(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    envio: EnvioDeAlta,
) -> Result<(StatusCode, Json<ResumenDeInforme>), AppError> {
    let entrada = informe_nuevo_de(&envio.cuerpo)?;
    let (estado_codigo, resumen) = guardar_guardado(
        &estado.pool,
        &usuario,
        envio.clave,
        &entrada,
        &envio.cuerpo,
        ahora_unix(),
    )
    .await?;
    Ok((status_desde(estado_codigo), Json(resumen_de(resumen))))
}

/// Un informe guardado con una página de su detalle (R23, R24).
#[utoipa::path(get, path = "/api/v2/informes/{id}", operation_id = "obtener_informe",
    tag = "informes",
    params(("id" = i64, Path, minimum = 1), ParametrosDelInforme),
    responses((status = 200, description = "El informe", body = InformeGuardado),
        (status = 404, description = "No existe, está retirado o no lo puede ver",
            body = ErrorDeLaApi),
        ErroresDeLectura))]
pub async fn obtener(
    State(estado): State<AppState>,
    usuario: Usuario,
    ruta: Id,
    RawQuery(cruda): RawQuery,
) -> Result<Json<InformeGuardado>, AppError> {
    const PARAMETROS: &[Parametro] = &[
        (
            "pagina_detalle",
            Formato::Entero {
                minimo: 1,
                maximo: 10_000,
                regla: "debe ser un número del 1 al 10000",
            },
        ),
        (
            "limite_detalle",
            Formato::Entero {
                minimo: 1,
                maximo: 500,
                regla: "debe ser un número del 1 al 500",
            },
        ),
    ];
    let p = parametros::leer(cruda.as_deref(), PARAMETROS)?;
    let id = informe_de(ruta)?;
    let detalle = obtener_guardado(
        &estado.pool,
        &usuario,
        id,
        p.id("pagina_detalle").unwrap_or(1),
        p.id("limite_detalle").unwrap_or(50),
    )
    .await?;
    Ok(Json(detalle_de(detalle)))
}

/// Vuelve a calcular una copia propia (R22). Cliente, periodo y filtros tienen
/// que ser los suyos. Solo su autor.
#[utoipa::path(put, path = "/api/v2/informes/{id}", operation_id = "reemplazar_informe",
    tag = "informes",
    params(("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión entrecomillada de la copia")),
    request_body = InformeNuevo,
    responses((status = 200, description = "La copia reemplazada", body = ResumenDeInforme),
        ErroresDeInforme))]
pub async fn reemplazar(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Id,
    envio: Envio,
) -> Result<Json<ResumenDeInforme>, AppError> {
    let id = informe_de(ruta)?;
    let entrada = informe_nuevo_de(&envio.cuerpo)?;
    let (_estado, resumen) = reemplazar_guardado(
        &estado.pool,
        &usuario,
        envio.clave,
        envio.version,
        id,
        &entrada,
        &envio.cuerpo,
        ahora_unix(),
    )
    .await?;
    Ok(Json(resumen_de(resumen)))
}

/// Retira un informe de la lista, sin borrarlo (R25). Su autor o `admin`. No
/// lleva cuerpo.
#[utoipa::path(delete, path = "/api/v2/informes/{id}", operation_id = "retirar_informe",
    tag = "informes",
    params(("id" = i64, Path, minimum = 1),
        ("Idempotency-Key" = String, Header, description = "UUID de este envío"),
        ("If-Match" = String, Header, description = "Versión entrecomillada de la copia")),
    responses((status = 200, description = "Quedó retirado", body = InformeRetirado),
        ErroresDeInforme))]
pub async fn retirar(
    State(estado): State<AppState>,
    UsuarioMonitoreo(usuario): UsuarioMonitoreo,
    _fase: EscrituraNativa,
    ruta: Id,
    envio: EnvioDeBaja,
) -> Result<Json<InformeRetirado>, AppError> {
    let id = informe_de(ruta)?;
    let (_estado, retirado) =
        retirar_guardado(&estado.pool, &usuario, envio.clave, envio.version, id).await?;
    Ok(Json(InformeRetirado {
        id: retirado.id,
        retirado_en: retirado.retirado_en,
    }))
}

/// El informe guardado en PDF (R26).
#[utoipa::path(get, path = "/api/v2/informes/{id}/pdf", operation_id = "descargar_informe_pdf",
    tag = "informes", params(("id" = i64, Path, minimum = 1)),
    responses((status = 200, description = "PDF", content_type = "application/pdf",
            body = ArchivoPdf),
        ErroresDeDescarga, ErroresDeLectura))]
pub async fn pdf(
    State(estado): State<AppState>,
    Extension(plaza): Extension<Plaza>,
    usuario: Usuario,
    ruta: Id,
    RawQuery(_): RawQuery,
) -> Result<Response, AppError> {
    let id = informe_de(ruta)?;
    let _reserva = plaza.reservar(usuario.id)?;
    let (informe, generado, nombre_base) = cargar_archivo(&estado, &usuario, id).await?;
    // Fuera del ejecutor async y con 30 s de tope (design §9): el dibujo por
    // glifos no debe bloquearlo (R26). Sin variante propia de tiempo agotado,
    // sale el 503 de base no disponible.
    let bytes = match tokio::time::timeout(
        std::time::Duration::from_secs(30),
        crate::pdf::generar_pdf_async(informe, generado),
    )
    .await
    {
        Ok(Ok(Ok(bytes))) => bytes,
        Ok(Ok(Err(crate::pdf::ErrorPdf::DemasiadasPaginas))) => {
            return Err(AppError::LimiteExcedido(
                "El archivo supera las 500 páginas; acota los filtros antes de descargar.",
            ));
        }
        Ok(Ok(Err(crate::pdf::ErrorPdf::DemasiadoGrande))) => {
            return Err(AppError::LimiteExcedido(
                "El archivo supera los 25 MiB; acota los filtros antes de descargar.",
            ));
        }
        Ok(Ok(Err(crate::pdf::ErrorPdf::TiempoAgotado))) => {
            return Err(AppError::BaseNoDisponible);
        }
        Ok(Err(_)) => return Err(AppError::Interno),
        Err(_) => return Err(AppError::BaseNoDisponible),
    };
    if bytes.len() > crate::pdf::MAX_BYTES_ARCHIVO {
        return Err(AppError::LimiteExcedido(
            "El archivo supera los 25 MiB; acota los filtros antes de descargar.",
        ));
    }
    archivo_resp(bytes, "application/pdf", &format!("{nombre_base}.pdf"))
}

/// Carga el modelo de archivo de un guardado completo (todas sus páginas,
/// hasta el tope de 10 000 filas) y la fecha de generación.
async fn cargar_archivo(
    estado: &AppState,
    usuario: &Usuario,
    id: i64,
) -> Result<
    (
        crate::pdf::InformeArchivo,
        crate::pdf::FechaHoraInforme,
        String,
    ),
    AppError,
> {
    let primero = obtener_guardado(&estado.pool, usuario, id, 1, 500).await?;
    let Some(detalle) = primero.detalle.as_ref() else {
        return Err(AppError::ArchivoInvalido(
            "Este informe no tiene detalle disponible para descargar.".to_string(),
        ));
    };
    let total = detalle.total;
    if total == 0 {
        return Err(AppError::ArchivoInvalido(
            "Este informe no tiene filas para descargar; ajusta el periodo o los filtros."
                .to_string(),
        ));
    }
    if total > 10_000 {
        return Err(AppError::LimiteExcedido(
            "La selección supera las 10 000 filas; acota los filtros antes de descargar.",
        ));
    }
    let mut filas = detalle.filas.clone();
    let mut pagina = 1_i64;
    while (filas.len() as i64) < total {
        pagina += 1;
        let siguiente = obtener_guardado(&estado.pool, usuario, id, pagina, 500).await?;
        let Some(pagina_detalle) = siguiente.detalle else {
            break;
        };
        if pagina_detalle.filas.is_empty() {
            break;
        }
        filas.extend(pagina_detalle.filas);
    }
    let generado = fecha_hora_de_ahora(ahora_unix());
    // Nombre del archivo por tipo y fechas ISO, nunca el id interno (2j/4).
    let nombre_base = format!(
        "informe-ejecutivo-{}-{}",
        primero.resumen.desde, primero.resumen.hasta
    );
    Ok((
        crate::casos::informes::archivos::modelo_de_guardado(&primero, &filas),
        generado,
        nombre_base,
    ))
}

/// La fecha y hora de ahora para el archivo, en hora de Ciudad de México.
pub(super) fn fecha_hora_de_ahora(ahora: i64) -> crate::pdf::FechaHoraInforme {
    let local = ahora - 6 * 3_600;
    let (anio, mes, dia) =
        crate::casos::informes::periodo::civil_desde_dias(local.div_euclid(86_400));
    let resto = local.rem_euclid(86_400);
    crate::pdf::FechaHoraInforme {
        anio: anio as i32,
        mes: mes as u8,
        dia: dia as u8,
        hora: (resto / 3_600) as u8,
        minuto: ((resto % 3_600) / 60) as u8,
        segundo: (resto % 60) as u8,
    }
}

pub(super) fn archivo_resp(bytes: Vec<u8>, tipo: &str, nombre: &str) -> Result<Response, AppError> {
    axum::http::Response::builder()
        .header(axum::http::header::CONTENT_TYPE, tipo)
        .header(
            axum::http::header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{nombre}\""),
        )
        .header("X-Content-Type-Options", "nosniff")
        .body(axum::body::Body::from(bytes))
        .map_err(|_| AppError::Interno)
}

/// El detalle del informe guardado en CSV (R28).
#[utoipa::path(get, path = "/api/v2/informes/{id}/csv", operation_id = "descargar_informe_csv",
    tag = "informes", params(("id" = i64, Path, minimum = 1)),
    responses((status = 200, description = "CSV UTF-8", content_type = "text/csv", body = String),
        ErroresDeDescarga, ErroresDeLectura))]
pub async fn csv(
    State(estado): State<AppState>,
    Extension(plaza): Extension<Plaza>,
    usuario: Usuario,
    ruta: Id,
    RawQuery(_): RawQuery,
) -> Result<Response, AppError> {
    let id = informe_de(ruta)?;
    let _reserva = plaza.reservar(usuario.id)?;
    let (informe, _, nombre_base) = cargar_archivo(&estado, &usuario, id).await?;
    let texto = crate::pdf::generar_csv(&informe);
    if texto.len() > crate::pdf::MAX_BYTES_ARCHIVO {
        return Err(AppError::LimiteExcedido(
            "El archivo supera los 25 MiB; acota los filtros antes de descargar.",
        ));
    }
    archivo_resp(
        texto.into_bytes(),
        "text/csv; charset=utf-8",
        &format!("{nombre_base}.csv"),
    )
}

// ── Ayudantes de lista, detalle, guardado, reemplazo y retiro (G) ──────

fn ahora_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn informe_de(ruta: Id) -> Result<i64, AppError> {
    match ruta {
        Ok(Path(id)) if id > 0 => Ok(id),
        _ => Err(AppError::NoEncontradoDe(Recurso::Informe)),
    }
}

fn status_desde(estado: i16) -> StatusCode {
    match estado {
        201 => StatusCode::CREATED,
        _ => StatusCode::OK,
    }
}

/// El cuerpo de guardar/reemplazar solo dice qué consulta se vio: un
/// campo que imponga filas, contadores o autor es un error, no se ignora.
fn informe_nuevo_de(cuerpo: &Value) -> Result<InformeNuevoEntrada, AppError> {
    let objeto = cuerpo
        .as_object()
        .ok_or_else(|| AppError::datos("cuerpo", "debe ser un objeto JSON"))?;
    const PERMITIDOS: &[&str] = &[
        "titulo",
        "cliente_id",
        "desde",
        "hasta",
        "unidad",
        "estado",
        "version_consulta",
    ];
    for clave in objeto.keys() {
        if !PERMITIDOS.contains(&clave.as_str()) {
            return Err(AppError::datos(
                "cuerpo",
                "trae un campo que no corresponde a un informe nuevo; la copia la calcula el servidor",
            ));
        }
    }
    let texto = |clave: &str| -> Result<String, AppError> {
        objeto
            .get(clave)
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
            .ok_or_else(|| AppError::datos(clave, "es obligatorio"))
    };
    let cliente_id = objeto
        .get("cliente_id")
        .and_then(Value::as_i64)
        .filter(|n| *n > 0)
        .ok_or_else(|| AppError::datos("cliente_id", "debe ser un entero positivo"))?;
    let unidad = match objeto.get("unidad") {
        None | Some(Value::Null) => None,
        Some(valor) => Some(
            valor
                .as_i64()
                .filter(|n| *n > 0)
                .ok_or_else(|| AppError::datos("unidad", "debe ser un entero positivo"))?,
        ),
    };
    let estado = match objeto.get("estado") {
        None | Some(Value::Null) => None,
        // 2j/2: un estado fuera del enum del viaje es 400, nunca un 500 de la base.
        Some(Value::String(texto)) if crate::domain::informes::estado_de_viaje_valido(texto) => {
            Some(texto.clone())
        }
        Some(Value::String(_)) => {
            return Err(AppError::datos(
                "estado",
                "debe ser planificado, en_curso, completado o cancelado",
            ));
        }
        Some(_) => {
            return Err(AppError::datos("estado", "debe ser un texto o nulo"));
        }
    };
    Ok(InformeNuevoEntrada {
        titulo: texto("titulo")?,
        cliente_id,
        desde: texto("desde")?,
        hasta: texto("hasta")?,
        unidad,
        estado,
        version_consulta: texto("version_consulta")?,
    })
}

fn totales_de(totales: &crate::db::informes_guardados::Totales) -> IndicadoresDeInforme {
    IndicadoresDeInforme {
        total_tramos: totales.total_tramos,
        a_tiempo: totales.a_tiempo,
        con_retraso: totales.con_retraso,
        en_ruta: totales.en_ruta,
        programados: totales.programados,
        cancelados: totales.cancelados,
        total_incidencias: totales.total_incidencias,
    }
}

fn resumen_de(resumen: ResumenGuardado) -> ResumenDeInforme {
    ResumenDeInforme {
        id: resumen.id,
        titulo: resumen.titulo,
        cliente_id: resumen.cliente_id,
        cliente: resumen.cliente,
        desde: resumen.desde,
        hasta: resumen.hasta,
        creado_en: resumen.creado_en,
        autor_nombre: resumen.autor_nombre,
        origen: match resumen.origen.as_deref() {
            Some("nativo") => Some(OrigenDeInforme::Nativo),
            Some("heredado") => Some(OrigenDeInforme::Heredado),
            _ => None,
        },
        detalle_disponible: resumen.detalle_disponible,
        version: resumen.version,
        totales: totales_de(&resumen.totales),
        puede_reemplazar: resumen.puede_reemplazar,
        puede_retirar: resumen.puede_retirar,
    }
}

fn fila_de(fila: crate::casos::informes::guardados::FilaGuardada) -> FilaDeInforme {
    FilaDeInforme {
        viaje_id: fila.viaje_id,
        folio: fila.folio,
        economico: fila.economico,
        cliente: fila.cliente,
        tramo_numero: fila.tramo_numero,
        ruta: fila.ruta,
        origen: fila.origen,
        destino: fila.destino,
        estado: fila.estado,
        categoria: fila.categoria,
        salida_patio: fila.salida_patio,
        salida_patio_real: fila.salida_patio_real,
        cita_carga: fila.cita_carga,
        cita_carga_real: fila.cita_carga_real,
        salida_carga: fila.salida_carga,
        salida_carga_real: fila.salida_carga_real,
        descarga_programada: fila.descarga_programada,
        descarga_real: fila.descarga_real,
        requiere_regreso_origen: fila.requiere_regreso_origen,
        regreso_origen_programado: fila.regreso_origen_programado,
        regreso_origen_real: fila.regreso_origen_real,
        validacion_gps: fila.validacion_gps.map(|gps| ValidacionGpsDeInforme {
            estado: gps.estado,
            fecha: gps.fecha,
            antiguedad_minutos: gps.antiguedad_minutos,
        }),
        incidencias: fila.incidencias,
    }
}

fn detalle_de(detalle: DetalleGuardado) -> InformeGuardado {
    InformeGuardado {
        resumen: resumen_de(detalle.resumen),
        calculado_en: detalle.calculado_en,
        unidad: detalle.unidad,
        estado: detalle.estado,
        tipos_incidencia: detalle
            .tipos_incidencia
            .into_iter()
            .map(|(tipo, cantidad)| IncidenciasPorTipo { tipo, cantidad })
            .collect(),
        detalle: detalle.detalle.map(|pagina| DetalleDeInforme {
            pagina: pagina.pagina,
            limite: pagina.limite,
            total: pagina.total,
            filas: pagina.filas.into_iter().map(fila_de).collect(),
        }),
    }
}

fn lista_de(lista: ListaGuardada) -> ListaDeInformes {
    ListaDeInformes {
        informes: lista.informes.into_iter().map(resumen_de).collect(),
        total: lista.total,
        pagina: lista.pagina,
        limite: lista.limite,
        solo_lectura: lista.solo_lectura,
    }
}

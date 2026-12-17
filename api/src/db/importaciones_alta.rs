//! INFRASTRUCTURE: el alta de un lote validado (migracion-importar-informes,
//! R16) y los diagnósticos de un lote (R27). Todo corre dentro de la
//! transacción de quien confirma, con las funciones restringidas
//! `tracker_imp_*` de la 0017; esta capa no abre ni confirma nada.

use sqlx::FromRow;

use super::sesion::TransaccionDeUsuario;
use crate::domain::horarios::Instante;

/// Un diagnóstico guardado de un lote, en el orden de la vista (R27).
#[derive(Debug, Clone, FromRow)]
pub struct DiagnosticoDeLote {
    pub hoja: String,
    pub fila: i64,
    pub columna: Option<i64>,
    pub campo: Option<String>,
    pub gravedad: String,
    pub codigo: String,
    pub mensaje: String,
    pub correccion: Option<String>,
}

/// Los conteos de la vista previa y sus avisos, para el evento del lote.
#[derive(Debug, Clone, FromRow)]
pub struct ResumenDeLote {
    pub cliente_id: i64,
    pub version: String,
    pub avisos: i64,
    pub filas_seleccionadas: i64,
    pub filas_nuevas: i64,
    pub filas_omitidas: i64,
    pub filas_con_errores: i64,
}

/// Si el rol efectivo en la base es admin (el token pudo quedarse atrás
/// si el rol cambió a media petición).
pub async fn rol_actual_es_admin(tx: &mut TransaccionDeUsuario) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_rol_actual() IS NOT DISTINCT FROM 'admin'")
        .fetch_one(tx.conexion())
        .await
}

pub async fn crear_unidad(
    tx: &mut TransaccionDeUsuario,
    lote: i64,
    economico: &str,
    placas: Option<&str>,
    equipos: Option<&str>,
    operador_id: i64,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_imp_crear_unidad($1, $2, $3, $4, $5)")
        .bind(lote)
        .bind(economico)
        .bind(placas)
        .bind(equipos)
        .bind(operador_id)
        .fetch_one(tx.conexion())
        .await
}

/// El operador de una unidad existente: la ficha la decidió la revisión;
/// aquí solo se confirma que el viaje pide al mismo operador.
pub async fn operador_de_unidad(
    tx: &mut TransaccionDeUsuario,
    unidad: i64,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar("SELECT operador_id FROM unidades WHERE id = $1")
        .bind(unidad)
        .fetch_optional(tx.conexion())
        .await
}

pub async fn insertar_viaje(
    tx: &mut TransaccionDeUsuario,
    lote: i64,
    unidad: i64,
    folio: &str,
    inicio: &str,
    fin: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_imp_insertar_viaje($1, $2, $3, $4::date, $5::date)")
        .bind(lote)
        .bind(unidad)
        .bind(folio)
        .bind(inicio)
        .bind(fin)
        .fetch_one(tx.conexion())
        .await
}

pub async fn actualizar_fechas(
    tx: &mut TransaccionDeUsuario,
    lote: i64,
    viaje: i64,
    inicio: &str,
    fin: &str,
) -> Result<(), sqlx::Error> {
    let _: bool =
        sqlx::query_scalar("SELECT tracker_imp_actualizar_fechas($1, $2, $3::date, $4::date)")
            .bind(lote)
            .bind(viaje)
            .bind(inicio)
            .bind(fin)
            .fetch_one(tx.conexion())
            .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn insertar_tramo(
    tx: &mut TransaccionDeUsuario,
    lote: i64,
    viaje: i64,
    numero: i64,
    ruta: Option<&str>,
    origen: Option<&str>,
    lugar_carga: Option<&str>,
    destino: Option<&str>,
    instrucciones: Option<&str>,
    salida_patio: Option<Instante>,
    cita_carga: Option<Instante>,
    salida_carga: Option<Instante>,
    descarga: Option<Instante>,
    requiere_regreso: bool,
    regreso: Option<Instante>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT tracker_imp_insertar_tramo($1, $2, $3, $4, $5, $6, $7, $8, \
             to_timestamp($9), to_timestamp($10), to_timestamp($11), to_timestamp($12), \
             $13, to_timestamp($14))",
    )
    .bind(lote)
    .bind(viaje)
    .bind(numero)
    .bind(ruta)
    .bind(origen)
    .bind(lugar_carga)
    .bind(destino)
    .bind(instrucciones)
    .bind(salida_patio)
    .bind(cita_carga)
    .bind(salida_carga)
    .bind(descarga)
    .bind(requiere_regreso)
    .bind(regreso)
    .fetch_one(tx.conexion())
    .await
}

pub async fn insertar_despacho(
    tx: &mut TransaccionDeUsuario,
    lote: i64,
    tramo: i64,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_imp_insertar_despacho($1, $2)")
        .bind(lote)
        .bind(tramo)
        .fetch_one(tx.conexion())
        .await
}

/// Lo que devolvió la función de la firma: el cambio del catálogo, si lo hubo.
#[derive(Debug, Clone)]
pub struct CambioDeRuta {
    pub id: i64,
    pub accion: String,
    pub antes: Option<serde_json::Value>,
    pub despues: Option<serde_json::Value>,
}

#[allow(clippy::too_many_arguments)]
pub async fn registrar_ruta(
    tx: &mut TransaccionDeUsuario,
    lote: i64,
    etiqueta: &str,
    ruta: Option<&str>,
    origen: Option<&str>,
    lugar_carga: Option<&str>,
    destino: Option<&str>,
    instrucciones: Option<&str>,
) -> Result<Option<CambioDeRuta>, sqlx::Error> {
    let fila: Option<(i64, String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT id, accion, antes::text, despues::text \
         FROM tracker_imp_registrar_ruta($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(lote)
    .bind(etiqueta)
    .bind(ruta)
    .bind(origen)
    .bind(lugar_carga)
    .bind(destino)
    .bind(instrucciones)
    .fetch_optional(tx.conexion())
    .await?;
    let Some((id, accion, antes, despues)) = fila else {
        return Ok(None);
    };
    let json = |texto: Option<String>| {
        texto
            .map(|texto| serde_json::from_str(&texto))
            .transpose()
            .map_err(|error| sqlx::Error::Decode(error.into()))
    };
    Ok(Some(CambioDeRuta {
        id,
        accion,
        antes: json(antes)?,
        despues: json(despues)?,
    }))
}

pub async fn cerrar_lote(
    tx: &mut TransaccionDeUsuario,
    lote: i64,
    viajes_nuevos: i64,
    afectados: i64,
    tramos_nuevos: i64,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT tracker_imp_cerrar_lote($1, $2, $3, $4)")
        .bind(lote)
        .bind(viajes_nuevos)
        .bind(afectados)
        .bind(tramos_nuevos)
        .fetch_one(tx.conexion())
        .await
}

/// El cliente y los conteos de la vista, para el evento `lote_importado`.
pub async fn resumen_del_lote(
    tx: &mut TransaccionDeUsuario,
    lote: i64,
) -> Result<Option<ResumenDeLote>, sqlx::Error> {
    sqlx::query_as(
        "SELECT il.cliente_id, il.version, il.avisos, \
                p.total_filas AS filas_seleccionadas, \
                (p.filas_validas - p.filas_duplicadas) AS filas_nuevas, \
                p.filas_duplicadas AS filas_omitidas, \
                p.filas_error AS filas_con_errores \
           FROM importacion_lotes il \
           JOIN import_lotes p ON p.id = il.lote_id \
           JOIN clientes l ON l.id = il.cliente_id \
          WHERE il.lote_id = $1",
    )
    .bind(lote)
    .fetch_optional(tx.conexion())
    .await
}

/// Los diagnósticos del lote en el orden en que se mostraron; los de un lote
/// importado son los de su vista previa. `None` si el lote no existe o es de
/// otra persona: lo deja fuera la RLS de `lote_propio`.
pub async fn diagnosticos_del_lote(
    tx: &mut TransaccionDeUsuario,
    lote: i64,
) -> Result<Option<Vec<DiagnosticoDeLote>>, sqlx::Error> {
    let vista: Option<i64> = sqlx::query_scalar(
        "SELECT coalesce(vista_id, lote_id) FROM importacion_lotes WHERE lote_id = $1",
    )
    .bind(lote)
    .fetch_optional(tx.conexion())
    .await?;
    let Some(vista) = vista else {
        return Ok(None);
    };
    let filas = sqlx::query_as(
        "SELECT hoja, fila, columna::bigint, campo, gravedad, codigo, mensaje, correccion \
           FROM importacion_diagnosticos WHERE lote_id = $1 ORDER BY orden",
    )
    .bind(vista)
    .fetch_all(tx.conexion())
    .await?;
    Ok(Some(filas))
}

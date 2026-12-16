//! R25–R28. Cada consulta conserva el filtro explícito además de RLS.
use super::sesion::TransaccionDeUsuario as Tx;
use crate::{domain::roles::Usuario, error::AppError};
use serde_json::Value;
use sqlx::FromRow;

#[derive(Debug, FromRow)]
pub struct Destino {
    pub id: i64,
    pub cliente_id: i64,
    pub viaje: Option<i64>,
    pub tramo: Option<i64>,
    pub version: String,
    pub vigentes: Option<String>,
    pub programa: Option<String>,
    pub vinculados: Option<Vec<i64>>,
    pub todos_abiertos: bool,
    pub abierto: bool,
    pub fuera_de_ventana: bool,
    pub pendiente: bool,
}

/// Resuelve en bloque toda la página, sin una consulta por despacho.
pub async fn destinos(
    tx: &mut Tx,
    usuario: &Usuario,
    ids: &[i64],
    ahora: f64,
) -> Result<Vec<Destino>, sqlx::Error> {
    sqlx::query_as("SELECT d.id,d.cliente_id,x.viaje,x.tramo,
        coalesce(x.version,encode(sha256(record_send(d)),'hex')) AS version,
        x.actuales::text AS vigentes,x.programa::text AS programa,x.vinculados,
        coalesce(x.todos_abiertos,false) AS todos_abiertos,coalesce(x.abierto,false) AS abierto,
        coalesce(d.planificador_creado_at::date,d.fecha_programada)<to_timestamp($3)::date AS fuera_de_ventana,
        tracker_edicion_pendiente(d.id) AS pendiente
        FROM despachos d
        JOIN unidades u ON u.id=d.unidad_id AND u.cliente_id=d.cliente_id AND u.activo
        JOIN clientes c ON c.id=d.cliente_id AND c.activo
        LEFT JOIN LATERAL tracker_destino_edicion(d) x ON true
        WHERE d.id=ANY($1) AND d.eliminado_at IS NULL
          AND (d.cliente_id=ANY($2) OR (SELECT tracker_rol_actual())='admin')")
        .bind(ids).bind(&usuario.clientes).bind(ahora).fetch_all(tx.conexion()).await
}

#[derive(Debug, FromRow)]
pub struct Fila {
    pub id: i64,
    pub cliente_id: i64,
    pub despacho_id: i64,
    pub estado: String,
    pub motivo: String,
    pub cliente: String,
    pub unidad: Option<String>,
    pub folio: Option<String>,
    pub tramo_numero: Option<i64>,
    pub solicitado_por: Option<String>,
    pub revisado_por: Option<String>,
    pub comentario_admin: Option<String>,
    pub campos_solicitados: String,
    pub valores_actuales: String,
    pub valores_aplicados: Option<String>,
    pub created_at: String,
    pub reviewed_at: Option<String>,
    pub applied_at: Option<String>,
    pub cancelled_at: Option<String>,
    pub version: String,
    pub captura: Option<String>,
}

pub struct Filtros<'a> {
    pub propias: bool,
    pub cliente: Option<i64>,
    pub estado: Option<&'a str>,
    pub atendidas: bool,
    pub pagina: crate::domain::paginacion::Paginacion,
}

pub async fn listar(
    tx: &mut Tx,
    u: &Usuario,
    f: &Filtros<'_>,
) -> Result<(Vec<Fila>, i64, i64, i64), sqlx::Error> {
    let (total,pendientes,atendidas):(i64,i64,i64)=sqlx::query_as(
        "SELECT count(*) FILTER(WHERE $1 OR
            ((s.estado NOT IN ('pendiente','en_revision'))=$5 AND ($6::text IS NULL OR s.estado::text=$6))),
        count(*) FILTER(WHERE s.estado IN ('pendiente','en_revision')),
        count(*) FILTER(WHERE s.estado NOT IN ('pendiente','en_revision'))
        FROM solicitudes_edicion_tramo s WHERE ($4::bigint IS NULL OR s.cliente_id=$4)
          AND (($1 AND s.solicitado_por_usuario_id=$2 AND s.cliente_id=ANY($3)) OR
               (NOT $1 AND (SELECT tracker_rol_actual())='admin'))")
        .bind(f.propias).bind(u.id).bind(&u.clientes).bind(f.cliente).bind(f.atendidas).bind(f.estado)
        .fetch_one(tx.conexion()).await?;
    let filas = filas(tx, u, f, None).await?;
    Ok((filas, total, pendientes, atendidas))
}

pub async fn por_id(tx: &mut Tx, u: &Usuario, id: i64) -> Result<Fila, AppError> {
    filas(
        tx,
        u,
        &Filtros {
            propias: u.rol.es_cliente(),
            cliente: None,
            estado: None,
            atendidas: false,
            pagina: Default::default(),
        },
        Some(id),
    )
    .await?
    .pop()
    .ok_or(AppError::NoEncontrado)
}

async fn filas(
    tx: &mut Tx,
    u: &Usuario,
    f: &Filtros<'_>,
    id: Option<i64>,
) -> Result<Vec<Fila>, sqlx::Error> {
    sqlx::query_as(
        r#"SELECT s.id,s.despacho_id,s.cliente_id,s.estado::text AS estado,
        c.nombre AS cliente,u.economico AS unidad,d.folio,d.tramo_numero,
        a.nombre AS solicitado_por,r.nombre AS revisado_por,s.motivo,s.comentario_admin,
        s.campos_solicitados,s.valores_actuales,s.valores_aplicados,
        to_char(s.created_at,'YYYY-MM-DD"T"HH24:MI:SSTZH:TZM') AS created_at,
        to_char(s.reviewed_at,'YYYY-MM-DD"T"HH24:MI:SSTZH:TZM') AS reviewed_at,
        to_char(s.applied_at,'YYYY-MM-DD"T"HH24:MI:SSTZH:TZM') AS applied_at,
        to_char(s.cancelled_at,'YYYY-MM-DD"T"HH24:MI:SSTZH:TZM') AS cancelled_at,
        encode(sha256(record_send(s)),'hex') AS version,
        CASE WHEN NOT $1 THEN (SELECT e.despues::text FROM bitacora_eventos e
            WHERE e.entidad='solicitud' AND e.entidad_id=s.id AND e.cliente_id=s.cliente_id
                AND e.accion='solicitud_creada' ORDER BY e.id DESC LIMIT 1) END AS captura
        FROM solicitudes_edicion_tramo s
        JOIN clientes c ON c.id=s.cliente_id
        LEFT JOIN (despachos d JOIN unidades u ON u.id=d.unidad_id AND u.cliente_id=d.cliente_id)
          ON d.id=s.despacho_id AND d.cliente_id=s.cliente_id
         AND (NOT $1 OR (d.eliminado_at IS NULL AND u.activo))
        LEFT JOIN usuarios a ON a.id=s.solicitado_por_usuario_id
        LEFT JOIN usuarios r ON r.id=s.revisado_por_usuario_id
        WHERE ($4::bigint IS NULL OR s.cliente_id=$4)
          AND (($1 AND s.solicitado_por_usuario_id=$2 AND s.cliente_id=ANY($3) AND c.activo)
            OR (NOT $1 AND (SELECT tracker_rol_actual())='admin'))
          AND CASE WHEN $7::bigint IS NOT NULL THEN s.id=$7
                   ELSE $1 OR ((s.estado NOT IN ('pendiente','en_revision'))=$5
                      AND ($6::text IS NULL OR s.estado::text=$6)) END
        ORDER BY CASE WHEN $1 THEN s.created_at END DESC,
            CASE WHEN NOT $1 AND NOT $5 THEN s.estado END,
            CASE WHEN NOT $1 AND NOT $5 THEN s.created_at END,
            CASE WHEN NOT $1 AND $5 THEN coalesce(s.applied_at,s.reviewed_at,s.created_at) END DESC,
            s.id DESC LIMIT $8 OFFSET $9"#,
    )
    .bind(f.propias)
    .bind(u.id)
    .bind(&u.clientes)
    .bind(f.cliente)
    .bind(f.atendidas)
    .bind(f.estado)
    .bind(id)
    .bind(f.pagina.limite)
    .bind(f.pagina.desplazamiento())
    .fetch_all(tx.conexion())
    .await
}

pub async fn bloquear(tx: &mut Tx, id: i64) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
        .bind(format!("solicitud:{id}"))
        .execute(tx.conexion())
        .await?;
    Ok(())
}

pub async fn normalizar_hora(
    tx: &mut Tx,
    hora: &str,
    ahora: f64,
) -> Result<(String, bool), sqlx::Error> {
    sqlx::query_as(
        r#"SELECT to_char($1::text::timestamptz,'YYYY-MM-DD"T"HH24:MI:SSTZH:TZM'),
                       $1::text::timestamptz::date < to_timestamp($2)::date"#,
    )
    .bind(hora)
    .bind(ahora)
    .fetch_one(tx.conexion())
    .await
}

pub async fn folio_ocupado(tx: &mut Tx, d: &Destino, folio: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM viajes WHERE cliente_id=$1 AND id<>$2
        AND eliminado_at IS NULL AND btrim(folio) COLLATE ci_ai = btrim($3))",
    )
    .bind(d.cliente_id)
    .bind(d.viaje)
    .bind(folio)
    .fetch_one(tx.conexion())
    .await
}

pub async fn crear(
    tx: &mut Tx,
    d: &Destino,
    motivo: &str,
    cambios: &Value,
    originales: &Value,
    op: &str,
) -> Result<i64, AppError> {
    sqlx::query_scalar::<_, Option<i64>>(
        "SELECT tracker_crear_solicitud($1,$2,$3::text::jsonb,$4::text::jsonb,$5::text::uuid)",
    )
    .bind(d.id)
    .bind(motivo)
    .bind(cambios.to_string())
    .bind(originales.to_string())
    .bind(op)
    .fetch_one(tx.conexion())
    .await?
    .ok_or(AppError::Conflicto)
}

pub async fn resolver(
    tx: &mut Tx,
    id: i64,
    estado: &str,
    comentario: Option<&str>,
    op: &str,
) -> Result<(), AppError> {
    let ok=sqlx::query_scalar::<_,bool>("SELECT tracker_resolver_solicitud($1,$2::text::solicitudes_edicion_tramo_estado,$3,$4::text::uuid)")
        .bind(id).bind(estado).bind(comentario).bind(op)
        .fetch_one(tx.conexion()).await.map_err(|e|if e.as_database_error().is_some_and(|db|db.is_unique_violation()){
            AppError::Conflicto
        }else{AppError::from(e)})?;
    if ok { Ok(()) } else { Err(AppError::Conflicto) }
}

/// Solo admin. Nunca devolver ni guardar en el recibo originales, textos
/// libres, campos de contacto ni el resto del evento interno.
pub async fn efectos(tx: &mut Tx, op: &str) -> Result<Vec<(String, i64, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT entidad,entidad_id,accion FROM bitacora_eventos
         WHERE operacion_id=$1::text::uuid AND (SELECT tracker_rol_actual())='admin' ORDER BY id",
    )
    .bind(op)
    .fetch_all(tx.conexion())
    .await
}

/// N16. El tramo propuesto se valida con sus nuevos valores en el caso de
/// uso. Los demás deben conservar ambos extremos al crear y al aplicar.
pub async fn otros_tramos_completos(
    tx: &mut Tx,
    cliente_id: i64,
    viaje_id: i64,
    tramo_id: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        r#"SELECT NOT EXISTS (
            SELECT FROM viaje_tramos t JOIN viajes v ON v.id = t.viaje_id
            WHERE v.cliente_id = $1 AND v.id = $2 AND t.id <> $3
              AND t.eliminado_at IS NULL AND t.estado <> 'cancelado'
              AND (coalesce(t.origen,'') COLLATE "C" !~ '[^[:space:]]'
                   OR coalesce(t.destino,'') COLLATE "C" !~ '[^[:space:]]')
        )"#,
    )
    .bind(cliente_id)
    .bind(viaje_id)
    .bind(tramo_id)
    .fetch_one(tx.conexion())
    .await
}

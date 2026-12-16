//! Papelera de monitoreo (R22–R24). Solo se atribuye una eliminación a una
//! operación por sus ids explícitos. Las marcas de PHP siguen consultables.
use super::sesion::TransaccionDeUsuario as Tx;
use crate::{domain::paginacion::Paginacion, error::AppError};
use sqlx::{FromRow, Postgres, QueryBuilder};

#[derive(FromRow)]
pub struct Fila {
    pub operacion: String,
    pub version: String,
    pub viaje_id: i64,
    pub entidad: String,
    pub id: i64,
    pub folio: String,
    pub cliente: String,
    pub economico: String,
    pub estado: String,
    pub tramo_numero: Option<i64>,
    pub total_tramos: i64,
    pub eliminado_por: Option<String>,
    pub eliminado_at: String,
    pub eliminado_motivo: Option<String>,
    pub tramos: Vec<i64>,
    pub despachos: Vec<i64>,
    pub bloqueo: Option<String>,
}

// El CTE permite contar y paginar sobre las tres fuentes incluso cuando la
// página solicitada queda fuera de rango. En los importados no hay recibo.
const CONJUNTOS: &str = "
    WITH activas AS (
        SELECT * FROM papelera_operaciones WHERE restaurada_at IS NULL
    ), conjuntos AS (
        SELECT p.operacion_id::text AS operacion, p.viaje_id,
               CASE WHEN NOT p.incluye_viaje THEN p.tramos[1] END AS tramo_id,
               p.eliminado_at, p.actor_id, p.motivo, p.tramos, p.despachos, p.huella
        FROM activas p
        UNION ALL
        SELECT 'viaje-' || v.id, v.id, NULL, v.eliminado_at, v.eliminado_por_usuario_id,
               v.eliminado_motivo, ARRAY[]::bigint[], ARRAY[]::bigint[], NULL
        FROM viajes v WHERE v.eliminado_at IS NOT NULL
          AND NOT EXISTS (SELECT FROM activas p WHERE p.viaje_id=v.id AND p.incluye_viaje)
        UNION ALL
        SELECT 'tramo-' || t.id, t.viaje_id, t.id, t.eliminado_at, t.eliminado_por_usuario_id,
               t.eliminado_motivo, ARRAY[t.id], ARRAY[]::bigint[], NULL
        FROM viaje_tramos t WHERE t.eliminado_at IS NOT NULL
          AND NOT EXISTS (SELECT FROM activas p WHERE p.viaje_id=t.viaje_id AND t.id=ANY(p.tramos))
    ) ";

fn consulta() -> QueryBuilder<Postgres> {
    let mut q = QueryBuilder::<Postgres>::new(CONJUNTOS);
    q.push(r#"
        SELECT p.operacion, p.viaje_id, COALESCE(p.tramo_id,v.id) AS id,
               CASE WHEN p.tramo_id IS NULL THEN 'viaje' ELSE 'tramo' END AS entidad,
               v.folio, c.nombre AS cliente, u.economico,
               COALESCE(t.estado::text, v.estado::text) AS estado, t.tramo_numero,
               CASE WHEN p.huella IS NULL AND p.tramo_id IS NULL
                    THEN (SELECT count(*) FROM viaje_tramos vt WHERE vt.viaje_id=v.id)
                    ELSE cardinality(p.tramos)::bigint END AS total_tramos,
               a.nombre AS eliminado_por,
               to_char(p.eliminado_at,'YYYY-MM-DD"T"HH24:MI:SSTZH:TZM') AS eliminado_at,
               p.motivo AS eliminado_motivo, p.tramos, p.despachos,
               encode(sha256(record_send(ROW(p.operacion, v, p.huella,
                       ARRAY(SELECT vt FROM viaje_tramos vt WHERE vt.viaje_id=v.id ORDER BY vt.id)
               ))),'hex') AS version,
               CASE
                 WHEN p.huella IS NULL THEN 'Requiere revisión'
                 WHEN p.tramo_id IS NOT NULL AND v.eliminado_at IS NOT NULL THEN 'Primero restaura el viaje.'
                 WHEN t.estado IN ('pendiente','en_curso') AND v.estado IN ('completado','cancelado')
                     AND EXISTS (
                       SELECT FROM bitacora_eventos e
                        WHERE e.viaje_id=v.id AND e.entidad='viaje'
                          AND e.despues->>'estado' IN ('completado','cancelado')
                          AND e.antes->>'estado' IS DISTINCT FROM e.despues->>'estado'
                          AND e.id > (SELECT max(id) FROM bitacora_eventos
                                       WHERE operacion_id = p.operacion::uuid)
                     ) THEN 'El viaje se cerró después de esta eliminación.'
                 WHEN p.huella IS DISTINCT FROM tracker_huella_papelera(
                    v.id,p.tramo_id IS NULL,p.tramos,p.despachos) THEN 'Requiere revisión'
                 WHEN u.cliente_id<>v.cliente_id OR NOT u.activo OR NOT c.activo THEN 'Requiere revisión'
                 WHEN NOT EXISTS (SELECT FROM operadores op WHERE op.id=u.operador_id
                                    AND op.cliente_id=v.cliente_id AND op.activo)
                    THEN 'Requiere revisión'
                 WHEN EXISTS (SELECT FROM viajes otro WHERE otro.cliente_id=v.cliente_id
                     AND otro.id<>v.id AND otro.eliminado_at IS NULL
                     AND btrim(otro.folio) COLLATE ci_ai = btrim(v.folio) COLLATE ci_ai)
                    THEN 'Ya existe un viaje con ese folio.'
               END AS bloqueo
        FROM conjuntos p JOIN viajes v ON p.viaje_id=v.id
        JOIN clientes c ON c.id=v.cliente_id JOIN unidades u ON u.id=v.unidad_id
        LEFT JOIN usuarios a ON a.id=p.actor_id
        LEFT JOIN viaje_tramos t ON t.id=p.tramo_id AND t.viaje_id=v.id
        WHERE (SELECT tracker_es_monitoreo()) "#);
    q
}

pub async fn listar(tx: &mut Tx, p: Paginacion) -> Result<(i64, Vec<Fila>), AppError> {
    let total = QueryBuilder::<Postgres>::new(CONJUNTOS)
        .push("SELECT count(*) FROM conjuntos WHERE (SELECT tracker_es_monitoreo())")
        .build_query_scalar()
        .fetch_one(tx.conexion())
        .await?;
    let filas = consulta()
        .push(" ORDER BY p.eliminado_at DESC,p.operacion DESC LIMIT ")
        .push_bind(p.limite)
        .push(" OFFSET ")
        .push_bind(p.desplazamiento())
        .build_query_as()
        .fetch_all(tx.conexion())
        .await?;
    Ok((total, filas))
}

pub async fn fila(tx: &mut Tx, operacion: &str) -> Result<Option<Fila>, AppError> {
    Ok(consulta()
        .push(" AND p.operacion=")
        .push_bind(operacion.to_owned())
        .build_query_as()
        .fetch_optional(tx.conexion())
        .await?)
}

pub async fn viaje_de_operacion(tx: &mut Tx, operacion: &str) -> Result<i64, AppError> {
    let id: Option<i64> =
        sqlx::query_scalar("SELECT viaje_id FROM papelera_operaciones WHERE operacion_id::text=$1")
            .bind(operacion)
            .fetch_optional(tx.conexion())
            .await?;
    if let Some(id) = id {
        return Ok(id);
    }
    if fila(tx, operacion).await?.is_some() {
        return Err(AppError::Conflicto);
    }
    Err(AppError::NoEncontrado)
}

#[derive(FromRow)]
pub struct Vinculo {
    pub id: i64,
    pub numero: i32,
    pub estado: String,
    pub despacho: Option<i64>,
    inequivoco: bool,
}

/// Comprueba ambas direcciones. La clave única del despacho garantiza a
/// lo sumo un candidato, pero dos viajes podrían compartirlo.
pub async fn vinculos(
    tx: &mut Tx,
    viaje: i64,
    tramos: &[i64],
    eliminados: bool,
) -> Result<Vec<Vinculo>, AppError> {
    let filas: Vec<Vinculo> = sqlx::query_as(
        "
        SELECT t.id,t.tramo_numero::int AS numero,t.estado::text,d.id AS despacho,
               (t.eliminado_at IS NOT NULL)=$3 AND
               (d.id IS NULL OR ((d.eliminado_at IS NOT NULL)=$3 AND NOT EXISTS (
                   SELECT FROM viajes ov JOIN viaje_tramos ot ON ot.viaje_id=ov.id
                   WHERE ot.id<>t.id AND ov.cliente_id=d.cliente_id AND ov.unidad_id=d.unidad_id
                     AND ov.folio=d.folio AND ot.tramo_numero=d.tramo_numero
                     AND d.fecha_programada=coalesce(
                         (ot.salida_patio AT TIME ZONE 'America/Mexico_City')::date,ov.fecha_inicio)
               ))) AS inequivoco
        FROM viajes v JOIN unidades u ON u.id=v.unidad_id AND u.cliente_id=v.cliente_id
        JOIN viaje_tramos t ON t.viaje_id=v.id LEFT JOIN despachos d
          ON d.cliente_id=v.cliente_id AND d.unidad_id=v.unidad_id AND d.folio=v.folio
         AND d.tramo_numero=t.tramo_numero
         AND d.fecha_programada=coalesce((t.salida_patio AT TIME ZONE 'America/Mexico_City')::date,v.fecha_inicio)
        WHERE v.id=$1 AND t.id=ANY($2) AND (SELECT tracker_es_monitoreo())
        ORDER BY t.id FOR UPDATE OF t",
    )
    .bind(viaje)
    .bind(tramos)
    .bind(eliminados)
    .fetch_all(tx.conexion())
    .await?;
    if filas.len() != tramos.len() || filas.iter().any(|t| !t.inequivoco) {
        return Err(AppError::Conflicto);
    }
    Ok(filas)
}

pub struct Seleccion {
    pub viaje: i64,
    pub incluye_viaje: bool,
    pub tramos: Vec<i64>,
    pub despachos: Vec<i64>,
}

impl Seleccion {
    /// El conjunto ya está bloqueado y validado. Las tres tablas usan el
    /// mismo instante de base. Un recuento distinto exige revertir todo.
    pub async fn marcar(&self, tx: &mut Tx, nueva: Option<&str>) -> Result<String, AppError> {
        let instante: String = sqlx::query_scalar("SELECT clock_timestamp()::text")
            .fetch_one(tx.conexion())
            .await?;
        let padre = if self.incluye_viaje {
            vec![self.viaje]
        } else {
            vec![]
        };
        for (tabla, ids) in [
            ("viajes", &padre),
            ("viaje_tramos", &self.tramos),
            ("despachos", &self.despachos),
        ] {
            if ids.is_empty() {
                continue;
            }
            let mut q = QueryBuilder::<Postgres>::new("UPDATE ");
            q.push(tabla);
            if let Some(motivo) = nueva {
                q.push(" SET eliminado_at=").push_bind(instante.clone())
                    .push("::text::timestamptz, eliminado_por_usuario_id=tracker_usuario_actual(), eliminado_motivo=")
                    .push_bind(motivo.to_owned()).push(" WHERE eliminado_at IS NULL");
            } else {
                q.push(" SET eliminado_at=NULL, eliminado_por_usuario_id=NULL, eliminado_motivo=NULL WHERE eliminado_at IS NOT NULL");
            }
            let n = q
                .push(" AND id=ANY(")
                .push_bind(ids.clone())
                .push(") AND (SELECT tracker_es_monitoreo())")
                .build()
                .execute(tx.conexion())
                .await?
                .rows_affected();
            if n != ids.len() as u64 {
                return Err(AppError::Conflicto);
            }
        }
        Ok(instante)
    }

    pub async fn registrar(
        &self,
        tx: &mut Tx,
        operacion: &str,
        estado: &str,
        instante: &str,
        motivo: &str,
    ) -> Result<(), AppError> {
        sqlx::query(
          "INSERT INTO papelera_operaciones
           (operacion_id, viaje_id, incluye_viaje, estado_viaje, tramos, estados_tramo,
            despachos, actor_id, eliminado_at, motivo, huella)
           VALUES ($1::text::uuid,$2,$3,$4::text::viajes_estado,$5,
             ARRAY(SELECT estado::text FROM viaje_tramos WHERE viaje_id=$2 AND id=ANY($5) ORDER BY id),
             $6,tracker_usuario_actual(),$7::text::timestamptz,$8,tracker_huella_papelera($2,$3,$5,$6))",
         )
        .bind(operacion)
        .bind(self.viaje)
        .bind(self.incluye_viaje)
        .bind(estado)
        .bind(&self.tramos)
        .bind(&self.despachos)
        .bind(instante)
        .bind(motivo)
        .execute(tx.conexion())
        .await?;
        Ok(())
    }
}

pub async fn cerrar(tx: &mut Tx, operacion: &str) -> Result<(), AppError> {
    let n = sqlx::query(
        "UPDATE papelera_operaciones SET restaurada_at=clock_timestamp()
                   WHERE operacion_id::text=$1 AND restaurada_at IS NULL",
    )
    .bind(operacion)
    .execute(tx.conexion())
    .await?
    .rows_affected();
    if n == 1 {
        Ok(())
    } else {
        Err(AppError::Conflicto)
    }
}

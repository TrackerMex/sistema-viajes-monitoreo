//! INFRASTRUCTURE: plantillas de importación Excel (migracion-importar-informes, R7).
//! Toda consulta corre dentro de `TransaccionDeUsuario` con RLS de `admin`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{FromRow, types::Json as SqlxJson};

use super::sesion::TransaccionDeUsuario;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plantilla {
    pub id: i64,
    pub cliente_id: i64,
    pub nombre: String,
    pub encabezados: Vec<String>,
    pub mapeo: BTreeMap<String, String>,
    pub version: String,
    pub actualizado_en: String,
    pub activo: bool,
}

#[derive(FromRow)]
struct FilaPlantilla {
    id: i64,
    cliente_id: i64,
    nombre: String,
    encabezados: SqlxJson<Vec<String>>,
    mapeo: SqlxJson<BTreeMap<String, String>>,
    version: String,
    actualizado_en: String,
    activo: bool,
}

impl From<FilaPlantilla> for Plantilla {
    fn from(f: FilaPlantilla) -> Self {
        Self {
            id: f.id,
            cliente_id: f.cliente_id,
            nombre: f.nombre,
            encabezados: f.encabezados.0,
            mapeo: f.mapeo.0,
            version: f.version,
            actualizado_en: f.actualizado_en,
            activo: f.activo,
        }
    }
}

impl Plantilla {
    pub fn para_evento(&self) -> Value {
        json!({
            "version": self.version,
            "campos": self.mapeo.keys().cloned().collect::<Vec<_>>(),
            "columnas": self.encabezados.len(),
            "activo": self.activo,
        })
    }
}

pub async fn cliente_activo(
    tx: &mut TransaccionDeUsuario,
    cliente_id: i64,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT EXISTS (SELECT FROM clientes WHERE id = $1 AND activo)")
        .bind(cliente_id)
        .fetch_one(tx.conexion())
        .await
}

pub async fn solo_lectura(tx: &mut TransaccionDeUsuario) -> Result<bool, sqlx::Error> {
    let encendida: bool =
        sqlx::query_scalar("SELECT encendida FROM capacidad_escritura WHERE unica")
            .fetch_one(tx.conexion())
            .await?;
    Ok(!encendida)
}

pub async fn listar_activas(
    tx: &mut TransaccionDeUsuario,
    cliente_id: i64,
) -> Result<Vec<Plantilla>, sqlx::Error> {
    let filas: Vec<FilaPlantilla> = sqlx::query_as(
        "SELECT p.id, p.cliente_id, p.nombre, \
                p.encabezados_json AS encabezados, p.mapeo_json AS mapeo, \
                encode(sha256(record_send(p)), 'hex') AS version, \
                to_char(p.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM') AS actualizado_en, \
                p.activo \
           FROM import_plantillas_excel p \
          WHERE p.cliente_id = $1 AND p.activo \
          ORDER BY p.updated_at DESC, p.id DESC",
    )
    .bind(cliente_id)
    .fetch_all(tx.conexion())
    .await?;
    Ok(filas.into_iter().map(Plantilla::from).collect())
}

pub async fn buscar_por_nombre(
    tx: &mut TransaccionDeUsuario,
    cliente_id: i64,
    nombre: &str,
) -> Result<Option<Plantilla>, sqlx::Error> {
    let fila: Option<FilaPlantilla> = sqlx::query_as(
        "SELECT p.id, p.cliente_id, p.nombre, \
                p.encabezados_json AS encabezados, p.mapeo_json AS mapeo, \
                encode(sha256(record_send(p)), 'hex') AS version, \
                to_char(p.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM') AS actualizado_en, \
                p.activo \
           FROM import_plantillas_excel p \
          WHERE p.cliente_id = $1 AND p.nombre = $2 \
            FOR UPDATE",
    )
    .bind(cliente_id)
    .bind(nombre)
    .fetch_optional(tx.conexion())
    .await?;
    Ok(fila.map(Plantilla::from))
}

pub async fn crear(
    tx: &mut TransaccionDeUsuario,
    cliente_id: i64,
    nombre: &str,
    encabezados: &[String],
    mapeo: &BTreeMap<String, String>,
    usuario_id: i64,
) -> Result<Plantilla, sqlx::Error> {
    let enc_json = serde_json::to_string(encabezados).unwrap_or_else(|_| "[]".into());
    let map_json = serde_json::to_string(mapeo).unwrap_or_else(|_| "{}".into());
    let fila: FilaPlantilla = sqlx::query_as(
        "INSERT INTO import_plantillas_excel \
            (cliente_id, nombre, encabezados_json, mapeo_json, created_by_usuario_id) \
         VALUES ($1, $2, $3::text::jsonb, $4::text::jsonb, $5) \
         RETURNING id, cliente_id, nombre, \
                   encabezados_json AS encabezados, mapeo_json AS mapeo, \
                   encode(sha256(record_send(import_plantillas_excel)), 'hex') AS version, \
                   to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM') AS actualizado_en, \
                   activo",
    )
    .bind(cliente_id)
    .bind(nombre)
    .bind(enc_json)
    .bind(map_json)
    .bind(usuario_id)
    .fetch_one(tx.conexion())
    .await?;
    Ok(fila.into())
}

pub async fn actualizar(
    tx: &mut TransaccionDeUsuario,
    id: i64,
    encabezados: &[String],
    mapeo: &BTreeMap<String, String>,
    usuario_id: i64,
) -> Result<Option<Plantilla>, sqlx::Error> {
    let enc_json = serde_json::to_string(encabezados).unwrap_or_else(|_| "[]".into());
    let map_json = serde_json::to_string(mapeo).unwrap_or_else(|_| "{}".into());
    let fila: Option<FilaPlantilla> = sqlx::query_as(
        "UPDATE import_plantillas_excel \
            SET encabezados_json = $2::text::jsonb, \
                mapeo_json = $3::text::jsonb, \
                activo = true, \
                created_by_usuario_id = $4 \
          WHERE id = $1 \
      RETURNING id, cliente_id, nombre, \
                encabezados_json AS encabezados, mapeo_json AS mapeo, \
                encode(sha256(record_send(import_plantillas_excel)), 'hex') AS version, \
                to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SSTZH:TZM') AS actualizado_en, \
                activo",
    )
    .bind(id)
    .bind(enc_json)
    .bind(map_json)
    .bind(usuario_id)
    .fetch_optional(tx.conexion())
    .await?;
    Ok(fila.map(Plantilla::from))
}

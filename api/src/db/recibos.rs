//! Serializa los intentos de un actor. La transacción del caso contiene
//! también sus eventos y la respuesta previa, sin persistir el cuerpo original.
use super::sesion::TransaccionDeUsuario;
use crate::error::AppError;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub struct Recibo {
    actor: i64,
    clave: String,
    huella: String,
    cliente: Option<i64>,
    solo_admin: bool,
}

impl Recibo {
    pub fn nuevo(
        actor: i64,
        clave: String,
        operacion: &str,
        version: &str,
        cuerpo: &Value,
    ) -> Self {
        let huella = Sha256::digest(format!("{operacion}\n{version}\n{cuerpo}").as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        Self {
            actor,
            clave,
            huella,
            cliente: None,
            solo_admin: false,
        }
    }

    /// Se mantiene el bloqueo aun cuando no existe ningún recibo todavía.
    pub async fn reservar(&self, tx: &mut TransaccionDeUsuario) -> Result<(), AppError> {
        sqlx::query(
            "SELECT pg_advisory_xact_lock(hashtextextended('envio:' || $1 || ':' || $2,0))",
        )
        .bind(self.actor.to_string())
        .bind(&self.clave)
        .execute(tx.conexion())
        .await?;
        Ok(())
    }

    pub async fn anterior(
        &self,
        tx: &mut TransaccionDeUsuario,
    ) -> Result<Option<(i16, String)>, AppError> {
        let fila:Option<(String,i16,String)>=sqlx::query_as(
            "SELECT huella,estado,resultado::text FROM recibos_escritura WHERE actor_id=$1 AND clave=$2::text::uuid")
            .bind(self.actor).bind(&self.clave).fetch_optional(tx.conexion()).await?;
        match fila {
            Some((huella, estado, resultado)) if huella == self.huella => {
                Ok(Some((estado, resultado)))
            }
            Some(_) => Err(AppError::Conflicto),
            None => Ok(None),
        }
    }

    /// Las propuestas de cliente dejan de ser visibles si se pierde su asignación.
    pub fn para_cliente(mut self, cliente_id: i64) -> Self {
        self.cliente = Some(cliente_id);
        self
    }
    pub fn solo_admin(mut self) -> Self {
        self.solo_admin = true;
        self
    }
    pub async fn confirmar(
        &self,
        tx: &mut TransaccionDeUsuario,
        estado: i16,
        resultado: &str,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO recibos_escritura (actor_id,clave,huella,estado,resultado,cliente_id,solo_admin)
        VALUES ($1,$2::text::uuid,$3,$4,$5::text::jsonb,$6,$7)",
        )
        .bind(self.actor)
        .bind(&self.clave)
        .bind(&self.huella)
        .bind(estado)
        .bind(resultado)
        .bind(self.cliente).bind(self.solo_admin)
        .execute(tx.conexion())
        .await
        .map_err(|e| {
            let base = e.as_database_error();
            if base.is_some_and(|d| d.is_unique_violation()) {
                AppError::Conflicto
            } else if let Some(base) =
                base.filter(|d| d.code().as_deref() == Some("42501"))
            {
                // La RLS lo rechaza: el actor perdió su acceso a media petición.
                // Se deja constancia sin datos de la petición (punto 14).
                tracing::warn!(
                    operacion = "confirmar_recibo",
                    restriccion = base.constraint().unwrap_or_default(),
                    tabla = base.table().unwrap_or_default(),
                    "permiso negado por la base al confirmar un recibo"
                );
                AppError::SinPermiso
            } else {
                e.into()
            }
        })?;
        Ok(())
    }
}

pub async fn nueva_operacion(tx: &mut TransaccionDeUsuario) -> Result<String, AppError> {
    Ok(sqlx::query_scalar("SELECT gen_random_uuid()::text")
        .fetch_one(tx.conexion())
        .await?)
}

pub async fn validar_destino(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    tramo: Option<i64>,
) -> Result<(), AppError> {
    let visible: bool = sqlx::query_scalar(
        "SELECT EXISTS (
        SELECT FROM viajes v WHERE v.id=$1 AND v.eliminado_at IS NULL
        AND tracker_es_monitoreo()
        AND ($2::bigint IS NULL OR EXISTS (SELECT FROM viaje_tramos t
             WHERE t.id=$2 AND t.viaje_id=v.id AND t.eliminado_at IS NULL)))",
    )
    .bind(viaje)
    .bind(tramo)
    .fetch_one(tx.conexion())
    .await?;
    if visible {
        Ok(())
    } else {
        Err(AppError::NoEncontrado)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;
    #[test]
    fn r7_huella_cubre_ruta_metodo_version_y_cuerpo_en_orden_canonico() {
        let huella = |ruta, version, cuerpo| {
            Recibo::nuevo(2, "clave".to_owned(), ruta, version, &cuerpo).huella
        };
        let base = huella("PATCH /1", "a", json!({"b":2,"a":1}));
        assert_eq!(base, huella("PATCH /1", "a", json!({"a":1,"b":2})));
        assert_ne!(base, huella("PATCH /1", "b", json!({"a":1,"b":2})));
        assert_ne!(base, huella("PUT /1", "a", json!({"a":1,"b":2})));
        assert_ne!(base, huella("PATCH /2", "a", json!({"a":1,"b":2})));
        assert_ne!(base, huella("PATCH /1", "a", json!({"a":1,"b":null})));
    }
}

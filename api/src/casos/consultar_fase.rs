//! Una sola lectura consistente de la fase y la hora del origen.
use crate::{
    db::{estado_copia, formato::segundos, sesion::transaccion_de_lectura},
    domain::{refresco::esta_atrasado, roles::Usuario},
};
use sqlx::PgPool;
use std::time::SystemTime;

pub struct Fase {
    pub escritura_nativa: bool,
    pub ultimo_refresco: Option<String>,
    pub atrasado: bool,
}

pub async fn consultar_fase(
    pool: &PgPool,
    usuario: &Usuario,
    ahora: SystemTime,
) -> Result<Fase, sqlx::Error> {
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let (escritura_nativa, ultimo_refresco, marca) = estado_copia::para_usuario(&mut tx).await?;
    tx.commit().await?;
    Ok(Fase {
        escritura_nativa,
        ultimo_refresco,
        atrasado: esta_atrasado(escritura_nativa, marca, segundos(ahora)),
    })
}

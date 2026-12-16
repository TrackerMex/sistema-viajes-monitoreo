//! Totales y altas recientes (R4). «Hoy» sale del reloj de la API.

use std::time::SystemTime;

use sqlx::PgPool;

use crate::db::administracion::{self as db, ClienteReciente, CuentaReciente, Totales};
use crate::db::estado_copia;
use crate::db::formato::segundos;
use crate::db::sesion::transaccion_de_lectura;
use crate::domain::roles::Usuario;

pub struct Resumen {
    pub totales: Totales,
    pub clientes: Vec<ClienteReciente>,
    pub cuentas: Vec<CuentaReciente>,
    pub escritura_nativa: bool,
}

pub async fn resumen(
    pool: &PgPool,
    usuario: &Usuario,
    ahora: SystemTime,
) -> Result<Resumen, sqlx::Error> {
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let resumen = Resumen {
        totales: db::totales(&mut tx, segundos(ahora)).await?,
        clientes: db::clientes_recientes(&mut tx).await?,
        cuentas: db::cuentas_recientes(&mut tx).await?,
        escritura_nativa: estado_copia::para_usuario(&mut tx).await?.0,
    };
    tx.commit().await?;
    Ok(resumen)
}

//! APPLICATION: script de reversa del corte (migracion-corte, R10, R30–R35).
//!
//! Exporta desde la captura transaccional de la ventana (0023) la imagen
//! final confirmada por clave, la aplica a MariaDB de forma idempotente
//! (las mismas operaciones dos veces no cambian nada) y la verifica con un
//! lector independiente. Lo que no tiene destino en MariaDB no se inventa:
//! queda como anexo conservado en PostgreSQL (R33). Las credenciales de
//! Clerk nunca vuelven como contraseñas del PHP.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::{AssertSqlSafe, MySqlPool};

use crate::db::corte::{self, Captura};
use crate::domain::corte::{self as dominio};

/// Error de la reversa, con el código de salida que usa el CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorReversa {
    /// Huella del paquete alterada o de otra ventana (sale 3).
    HuellaNoCuadra,
    /// El destino pedido no es el del paquete (sale 3).
    DestinoDistinto,
    /// Ya hay un recibo de otro paquete para esta ventana (sale 3).
    ReciboDeOtroPaquete,
    /// Fallo de base de datos al aplicar o verificar (sale 4).
    Base(String),
}

impl ErrorReversa {
    pub fn codigo(&self) -> u8 {
        match self {
            ErrorReversa::HuellaNoCuadra
            | ErrorReversa::DestinoDistinto
            | ErrorReversa::ReciboDeOtroPaquete => 3,
            ErrorReversa::Base(_) => 4,
        }
    }

    pub fn mensaje(&self) -> String {
        match self {
            ErrorReversa::HuellaNoCuadra => {
                "la huella del paquete no cuadra: se rechaza sin abrirlo (R32)".to_owned()
            }
            ErrorReversa::DestinoDistinto => {
                "el destino no es el del paquete: se rechaza sin aplicar (R13)".to_owned()
            }
            ErrorReversa::ReciboDeOtroPaquete => {
                "ya hay una reversa aplicada de otro paquete para esta ventana (R32)".to_owned()
            }
            ErrorReversa::Base(detalle) => format!("falló la reversa contra la base: {detalle}"),
        }
    }
}

/// Una operación de reversa: la imagen final de una fila en MariaDB.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OperacionReversa {
    pub tabla: String,
    /// Texto estable de la clave: el `id` o el JSON de la clave completa.
    pub clave: String,
    /// Imagen final de la fila (objeto JSON con columnas del destino).
    pub fila: Value,
}

/// Una baja aplicada en MariaDB.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BajaReversa {
    pub tabla: String,
    pub clave: String,
    /// Fila completa anterior, para ubicar la clave en el destino.
    pub fila: Value,
}

/// Parte de una operación sin destino en MariaDB, conservada en PostgreSQL.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnexoReversa {
    pub tabla: String,
    pub clave: String,
    pub motivo: String,
}

/// Paquete de reversa de una ventana: manifiesto completo y verificable.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaqueteReversa {
    pub ventana_id: i64,
    pub destino: String,
    pub operaciones: Vec<OperacionReversa>,
    pub bajas: Vec<BajaReversa>,
    pub anexos: Vec<AnexoReversa>,
    /// SHA-256 del JSON canónico de operaciones y bajas.
    pub huella: String,
}

impl PaqueteReversa {
    /// Recalcula la huella del contenido y la compara con la del manifiesto.
    pub fn huella_cuadra(&self) -> bool {
        self.huella == huella_de(&self.operaciones, &self.bajas)
    }

    /// Resumen legible para `inspeccionar` y el acta (sin valores de fila).
    pub fn resumen(&self) -> String {
        let mut por_tabla: BTreeMap<&str, usize> = BTreeMap::new();
        for op in &self.operaciones {
            *por_tabla.entry(op.tabla.as_str()).or_default() += 1;
        }
        let detalle: Vec<String> = por_tabla
            .iter()
            .map(|(tabla, n)| format!("{tabla}={n}"))
            .collect();
        format!(
            "ventana {} destino {} huella {} operaciones {} bajas {} anexos {} [{}]",
            self.ventana_id,
            self.destino,
            &self.huella[..16.min(self.huella.len())],
            self.operaciones.len(),
            self.bajas.len(),
            self.anexos.len(),
            detalle.join(", ")
        )
    }
}

/// SHA-256 hex del JSON de operaciones y bajas, en el orden del paquete.
fn huella_de(operaciones: &[OperacionReversa], bajas: &[BajaReversa]) -> String {
    let texto = serde_json::json!({
        "operaciones": operaciones,
        "bajas": bajas,
    })
    .to_string();
    let mut hasher = Sha256::new();
    hasher.update(texto.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Texto estable de la clave de una fila capturada.
fn texto_clave(fila: &Value) -> String {
    match fila.get("id") {
        Some(id) => id.to_string(),
        None => fila.to_string(),
    }
}

/// Exporta la imagen final confirmada de la ventana (R31).
pub async fn exportar(
    pool: &sqlx::PgPool,
    ventana_id: i64,
    destino: &str,
) -> Result<PaqueteReversa, ErrorReversa> {
    let capturas: Vec<Captura> = corte::capturas(pool, ventana_id)
        .await
        .map_err(|e| ErrorReversa::Base(e.to_string()))?;
    // Última captura por (tabla, clave): la imagen final manda; una baja
    // posterior borra el alta anterior pero la secuencia queda en corte_cambios.
    let mut ultima: BTreeMap<(String, String), &Captura> = BTreeMap::new();
    for captura in &capturas {
        let fila_clave = if captura.accion == "DELETE" {
            &captura.clave
        } else {
            captura.despues.as_ref().unwrap_or(&captura.clave)
        };
        ultima.insert((captura.tabla.clone(), texto_clave(fila_clave)), captura);
    }
    let mut operaciones: Vec<OperacionReversa> = Vec::new();
    let mut bajas: Vec<BajaReversa> = Vec::new();
    let mut anexos: Vec<AnexoReversa> = Vec::new();
    // Orden del paquete: el de TABLAS_REVERSA y, dentro de cada tabla, la clave.
    let orden = |tabla: &str| {
        dominio::TABLAS_REVERSA
            .iter()
            .position(|t| *t == tabla)
            .unwrap_or(usize::MAX)
    };
    let mut filas: Vec<((String, String), &Captura)> = ultima.into_iter().collect();
    filas.sort_by(|a, b| {
        orden(&a.0.0)
            .cmp(&orden(&b.0.0))
            .then(a.0.0.cmp(&b.0.0))
            .then(a.0.1.cmp(&b.0.1))
    });
    for ((_tabla, clave), captura) in filas {
        if !dominio::esrable_en_mariadb(&captura.tabla) {
            anexos.push(AnexoReversa {
                tabla: captura.tabla.clone(),
                clave: clave.clone(),
                motivo: "sin destino en MariaDB: se conserva en PostgreSQL (R33)".to_owned(),
            });
            continue;
        }
        if captura.accion == "DELETE" {
            bajas.push(BajaReversa {
                tabla: captura.tabla.clone(),
                clave,
                fila: captura.clave.clone(),
            });
            continue;
        }
        let fila = captura.despues.clone().unwrap_or(Value::Null);
        if captura.tabla == "usuarios" && fila.get("password_hash").is_none_or(|v| v.is_null()) {
            // R33: la credencial nativa la administra Clerk; no se convierte
            // en contraseña del PHP ni se deduca un permiso de ella.
            anexos.push(AnexoReversa {
                tabla: captura.tabla.clone(),
                clave,
                motivo:
                    "usuario sin bcrypt heredado: credencial de Clerk, no vuelve a MariaDB (R33)"
                        .to_owned(),
            });
            continue;
        }
        operaciones.push(OperacionReversa {
            tabla: captura.tabla.clone(),
            clave,
            fila,
        });
    }
    let huella = huella_de(&operaciones, &bajas);
    Ok(PaqueteReversa {
        ventana_id,
        destino: destino.to_owned(),
        operaciones,
        bajas,
        anexos,
        huella,
    })
}

/// Inspecciona un paquete sin tocar ninguna base (etapa por defecto, R13).
pub fn inspeccionar(paquete: &PaqueteReversa) -> Result<String, ErrorReversa> {
    if paquete.destino.trim().is_empty() {
        return Err(ErrorReversa::DestinoDistinto);
    }
    if !paquete.huella_cuadra() {
        return Err(ErrorReversa::HuellaNoCuadra);
    }
    Ok(paquete.resumen())
}

/// Resultado de aplicar un paquete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumenAplicacion {
    pub operaciones: usize,
    pub bajas: usize,
    /// `true` si el recibo ya existía y no se reaplicó nada (R32).
    pub ya_aplicado: bool,
}

/// Aplica el paquete a MariaDB (`url_maria`) en una transacción: padres
/// antes que hijos en las altas y orden inverso en las bajas. Repetir el
/// mismo paquete no cambia las filas ya aplicadas. Con `registrar_recibo`
/// deja el recibo único en PostgreSQL tras confirmar en MariaDB.
pub async fn aplicar(
    pool_pg: &sqlx::PgPool,
    url_maria: &str,
    paquete: &PaqueteReversa,
    destino: &str,
    registrar_recibo: bool,
) -> Result<ResumenAplicacion, ErrorReversa> {
    if destino != paquete.destino {
        return Err(ErrorReversa::DestinoDistinto);
    }
    if !paquete.huella_cuadra() {
        return Err(ErrorReversa::HuellaNoCuadra);
    }
    if registrar_recibo {
        if let Some((destino_previo, huella_previa)) = corte::recibo(pool_pg, paquete.ventana_id)
            .await
            .map_err(|e| ErrorReversa::Base(e.to_string()))?
        {
            if huella_previa == paquete.huella && destino_previo == paquete.destino {
                return Ok(ResumenAplicacion {
                    operaciones: paquete.operaciones.len(),
                    bajas: paquete.bajas.len(),
                    ya_aplicado: true,
                });
            }
            return Err(ErrorReversa::ReciboDeOtroPaquete);
        }
    }
    let maria = MySqlPool::connect(url_maria)
        .await
        .map_err(|e| ErrorReversa::Base(e.to_string()))?;
    let resultado = aplicar_en_maria(&maria, paquete).await;
    maria.close().await;
    resultado?;
    if registrar_recibo {
        corte::guardar_recibo(
            pool_pg,
            paquete.ventana_id,
            &paquete.destino,
            &paquete.huella,
            (paquete.operaciones.len() + paquete.bajas.len()) as i64,
        )
        .await
        .map_err(|e| ErrorReversa::Base(e.to_string()))?;
    }
    Ok(ResumenAplicacion {
        operaciones: paquete.operaciones.len(),
        bajas: paquete.bajas.len(),
        ya_aplicado: false,
    })
}

/// Verifica el destino contra el paquete con un lector independiente (R34):
/// cada operación debe estar presente una vez y cada baja, ausente.
pub async fn verificar(
    url_maria: &str,
    paquete: &PaqueteReversa,
) -> Result<dominio::Conciliacion, ErrorReversa> {
    if !paquete.huella_cuadra() {
        return Err(ErrorReversa::HuellaNoCuadra);
    }
    let maria = MySqlPool::connect(url_maria)
        .await
        .map_err(|e| ErrorReversa::Base(e.to_string()))?;
    let resultado = verificar_en_maria(&maria, paquete).await;
    maria.close().await;
    resultado
}

/// Valor enlazable para MariaDB ya convertido a la hora legada.
#[derive(Debug, Clone)]
enum ValorMaria {
    Nulo,
    Entero(i64),
    Real(f64),
    Texto(String),
}

fn convertir(valor: &Value, tipo_columna: &str) -> ValorMaria {
    match valor {
        Value::Null => ValorMaria::Nulo,
        Value::Bool(b) => ValorMaria::Entero(i64::from(*b)),
        Value::Number(n) => match n.as_i64() {
            Some(i) => ValorMaria::Entero(i),
            None => ValorMaria::Real(n.as_f64().unwrap_or(0.0)),
        },
        Value::String(s) => {
            if matches!(tipo_columna, "datetime" | "timestamp" | "date") {
                // Instantes RFC 3339 → DATETIME legado de desfase fijo -06:00.
                let legado = dominio::instante_a_legado(s);
                if tipo_columna == "date" && legado.len() > 10 {
                    return ValorMaria::Texto(legado[..10].to_owned());
                }
                return ValorMaria::Texto(legado);
            }
            // ENUM vacío de MariaDB: el importador lo tolera en lectura; al
            // escribir se conserva el texto tal cual.
            ValorMaria::Texto(s.clone())
        }
        otro => ValorMaria::Texto(otro.to_string()),
    }
}

/// Columnas (nombre, tipo) de una tabla en MariaDB.
async fn columnas_de(
    maria: &MySqlPool,
    tabla: &str,
) -> Result<BTreeMap<String, String>, ErrorReversa> {
    let filas: Vec<(String, String)> = sqlx::query_as(
        "SELECT COLUMN_NAME, DATA_TYPE FROM information_schema.COLUMNS \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ?",
    )
    .bind(tabla)
    .fetch_all(maria)
    .await
    .map_err(|e| ErrorReversa::Base(e.to_string()))?;
    Ok(filas.into_iter().collect())
}

/// Columnas de la clave primaria de una tabla en MariaDB, en orden.
async fn primaria_de(maria: &MySqlPool, tabla: &str) -> Result<Vec<String>, ErrorReversa> {
    let filas: Vec<String> = sqlx::query_scalar(
        "SELECT COLUMN_NAME FROM information_schema.KEY_COLUMN_USAGE \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? AND CONSTRAINT_NAME = 'PRIMARY' \
         ORDER BY ORDINAL_POSITION",
    )
    .bind(tabla)
    .fetch_all(maria)
    .await
    .map_err(|e| ErrorReversa::Base(e.to_string()))?;
    Ok(filas)
}

/// Columnas y valores enlazables de una fila para el destino, ya filtrados.
fn pares_destino(
    tabla: &str,
    fila: &Value,
    columnas: &BTreeMap<String, String>,
) -> Vec<(String, ValorMaria)> {
    let mut pares: Vec<(String, ValorMaria)> = Vec::new();
    if let Some(objeto) = fila.as_object() {
        for (columna, valor) in objeto {
            // `origen` es propio de PostgreSQL: no existe en MariaDB y el
            // filtro de columnas lo descarta solo.
            let _ = tabla;
            if let Some(tipo) = columnas.get(columna.as_str()) {
                pares.push((columna.clone(), convertir(valor, tipo)));
            }
        }
    }
    pares.sort_by(|a, b| a.0.cmp(&b.0));
    pares.dedup_by(|a, b| a.0 == b.0);
    pares
}

fn enlazar<'q>(
    mut consulta: sqlx::query::Query<'q, sqlx::MySql, sqlx::mysql::MySqlArguments>,
    valor: &ValorMaria,
) -> sqlx::query::Query<'q, sqlx::MySql, sqlx::mysql::MySqlArguments> {
    consulta = match valor {
        ValorMaria::Nulo => consulta.bind(None::<String>),
        ValorMaria::Entero(i) => consulta.bind(*i),
        ValorMaria::Real(r) => consulta.bind(*r),
        ValorMaria::Texto(s) => consulta.bind(s.clone()),
    };
    consulta
}

async fn aplicar_en_maria(maria: &MySqlPool, paquete: &PaqueteReversa) -> Result<(), ErrorReversa> {
    let mut tx = maria
        .begin()
        .await
        .map_err(|e| ErrorReversa::Base(e.to_string()))?;
    let mut cache: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for op in &paquete.operaciones {
        let columnas = match cache.get(&op.tabla) {
            Some(c) => c.clone(),
            None => {
                let c = columnas_de(maria, &op.tabla).await?;
                cache.insert(op.tabla.clone(), c.clone());
                c
            }
        };
        let pares = pares_destino(&op.tabla, &op.fila, &columnas);
        if pares.is_empty() {
            return Err(ErrorReversa::Base(format!(
                "la fila de {} no tiene columnas del destino",
                op.tabla
            )));
        }
        let nombres: Vec<&str> = pares.iter().map(|(c, _)| c.as_str()).collect();
        let marcas = vec!["?"; nombres.len()].join(", ");
        let actualiza: Vec<String> = nombres
            .iter()
            .filter(|c| **c != "id")
            .map(|c| format!("`{c}` = VALUES(`{c}`)"))
            .collect();
        let mut sql_texto = format!(
            "INSERT INTO `{}` ({}) VALUES ({})",
            op.tabla,
            nombres
                .iter()
                .map(|c| format!("`{c}`"))
                .collect::<Vec<_>>()
                .join(", "),
            marcas
        );
        if !actualiza.is_empty() {
            sql_texto.push_str(&format!(
                " ON DUPLICATE KEY UPDATE {}",
                actualiza.join(", ")
            ));
        }
        let mut consulta = sqlx::query(AssertSqlSafe(sql_texto));
        for (_, valor) in &pares {
            consulta = enlazar(consulta, valor);
        }
        consulta
            .execute(&mut *tx)
            .await
            .map_err(|e| ErrorReversa::Base(e.to_string()))?;
    }
    // Bajas en orden inverso al de aplicación: hijos antes que padres.
    let mut bajas: Vec<&BajaReversa> = paquete.bajas.iter().collect();
    bajas.sort_by(|a, b| {
        let orden = |t: &str| {
            dominio::TABLAS_REVERSA
                .iter()
                .position(|x| *x == t)
                .unwrap_or(usize::MAX)
        };
        orden(&b.tabla)
            .cmp(&orden(&a.tabla))
            .then(a.clave.cmp(&b.clave))
    });
    for baja in bajas {
        let primaria = primaria_de(maria, &baja.tabla).await?;
        if primaria.is_empty() {
            return Err(ErrorReversa::Base(format!(
                "la tabla {} no tiene clave primaria en el destino",
                baja.tabla
            )));
        }
        let columnas = match cache.get(&baja.tabla) {
            Some(c) => c.clone(),
            None => {
                let c = columnas_de(maria, &baja.tabla).await?;
                cache.insert(baja.tabla.clone(), c.clone());
                c
            }
        };
        let condicion: Vec<String> = primaria.iter().map(|c| format!("`{c}` = ?")).collect();
        let mut consulta = sqlx::query(AssertSqlSafe(format!(
            "DELETE FROM `{}` WHERE {}",
            baja.tabla,
            condicion.join(" AND ")
        )));
        for columna in &primaria {
            let tipo = columnas.get(columna).map(String::as_str).unwrap_or("");
            let valor = baja.fila.get(columna).cloned().unwrap_or(Value::Null);
            consulta = enlazar(consulta, &convertir(&valor, tipo));
        }
        consulta
            .execute(&mut *tx)
            .await
            .map_err(|e| ErrorReversa::Base(e.to_string()))?;
    }
    tx.commit()
        .await
        .map_err(|e| ErrorReversa::Base(e.to_string()))
}

async fn verificar_en_maria(
    maria: &MySqlPool,
    paquete: &PaqueteReversa,
) -> Result<dominio::Conciliacion, ErrorReversa> {
    let mut confirmadas: BTreeSet<String> = BTreeSet::new();
    let mut conciliadas: BTreeSet<String> = BTreeSet::new();
    for op in &paquete.operaciones {
        let id = format!("{}:{}", op.tabla, op.clave);
        confirmadas.insert(id.clone());
        let primaria = primaria_de(maria, &op.tabla).await?;
        let columnas = columnas_de(maria, &op.tabla).await?;
        let condicion: Vec<String> = primaria.iter().map(|c| format!("`{c}` = ?")).collect();
        let mut consulta = sqlx::query_scalar::<_, i64>(AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM `{}` WHERE {}",
            op.tabla,
            condicion.join(" AND ")
        )));
        for columna in &primaria {
            let tipo = columnas.get(columna).map(String::as_str).unwrap_or("");
            let valor = op.fila.get(columna).cloned().unwrap_or(Value::Null);
            consulta = match convertir(&valor, tipo) {
                ValorMaria::Nulo => consulta.bind(None::<String>),
                ValorMaria::Entero(i) => consulta.bind(i),
                ValorMaria::Real(r) => consulta.bind(r),
                ValorMaria::Texto(s) => consulta.bind(s),
            };
        }
        let n: i64 = consulta
            .fetch_one(maria)
            .await
            .map_err(|e| ErrorReversa::Base(e.to_string()))?;
        if n == 1 {
            conciliadas.insert(id);
        }
    }
    for baja in &paquete.bajas {
        // Las bajas confirmadas no deben estar: si están, sobran.
        let primaria = primaria_de(maria, &baja.tabla).await?;
        let columnas = columnas_de(maria, &baja.tabla).await?;
        let condicion: Vec<String> = primaria.iter().map(|c| format!("`{c}` = ?")).collect();
        let mut consulta = sqlx::query_scalar::<_, i64>(AssertSqlSafe(format!(
            "SELECT COUNT(*) FROM `{}` WHERE {}",
            baja.tabla,
            condicion.join(" AND ")
        )));
        for columna in &primaria {
            let tipo = columnas.get(columna).map(String::as_str).unwrap_or("");
            let valor = baja.fila.get(columna).cloned().unwrap_or(Value::Null);
            consulta = match convertir(&valor, tipo) {
                ValorMaria::Nulo => consulta.bind(None::<String>),
                ValorMaria::Entero(i) => consulta.bind(i),
                ValorMaria::Real(r) => consulta.bind(r),
                ValorMaria::Texto(s) => consulta.bind(s),
            };
        }
        let n: i64 = consulta
            .fetch_one(maria)
            .await
            .map_err(|e| ErrorReversa::Base(e.to_string()))?;
        if n > 0 {
            conciliadas.insert(format!("{}:{}", baja.tabla, baja.clave));
        }
    }
    Ok(dominio::conciliar(&confirmadas, &conciliadas))
}

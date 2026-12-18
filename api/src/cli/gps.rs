//! `tracker-api gps …` (mapa-en-vivo, R2, enmienda del 2026-12-17): qué
//! unidad lleva cada equipo GPS confirmado. Los argumentos se validan
//! antes de leer el entorno y de conectarse; la salida nunca lleva la
//! URL de la base ni valores de reportes.

use sqlx::PgPool;

use crate::db::fase::CLAVE_FASE;

pub const USO: &str = "tracker-api gps lista
       tracker-api gps vincular --equipo <identificador> --unidad <id> --por <nombre>
       tracker-api gps desvincular --equipo <identificador> --por <nombre>";

/// Largo máximo del identificador y de `--por`, en caracteres.
const MAXIMO_TEXTO: usize = 100;

/// Lo que pidió el operador, ya validado y normalizado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Orden {
    Lista,
    Vincular {
        equipo: String,
        unidad_id: i64,
        por: String,
    },
    Desvincular {
        equipo: String,
        por: String,
    },
}

/// Lee los argumentos que siguen a `gps`. No lee el entorno.
pub fn leer_argumentos(argumentos: &[String]) -> Result<Orden, String> {
    let Some((subcomando, resto)) = argumentos.split_first() else {
        return Err("falta el subcomando (lista, vincular o desvincular)".to_owned());
    };
    match subcomando.as_str() {
        "lista" => {
            if resto.is_empty() {
                Ok(Orden::Lista)
            } else {
                Err("lista no acepta argumentos".to_owned())
            }
        }
        "vincular" => {
            let valores = leer_opciones(resto, &["--equipo", "--unidad", "--por"])?;
            let (equipo, unidad, por) = (&valores[0], &valores[1], &valores[2]);
            Ok(Orden::Vincular {
                equipo: leer_equipo(equipo)?,
                unidad_id: leer_unidad(unidad)?,
                por: leer_por(por)?,
            })
        }
        "desvincular" => {
            let valores = leer_opciones(resto, &["--equipo", "--por"])?;
            let (equipo, por) = (&valores[0], &valores[1]);
            Ok(Orden::Desvincular {
                equipo: leer_equipo(equipo)?,
                por: leer_por(por)?,
            })
        }
        otro => Err(format!("subcomando desconocido: {otro}")),
    }
}

/// `--opcion <valor>` en cualquier orden, cada una una vez y sin repetir.
/// Devuelve los valores en el orden de `nombres`.
fn leer_opciones(argumentos: &[String], nombres: &[&str]) -> Result<Vec<String>, String> {
    let mut valores: Vec<Option<String>> = vec![None; nombres.len()];
    let mut resto = argumentos.iter();
    while let Some(opcion) = resto.next() {
        let Some(posicion) = nombres.iter().position(|nombre| nombre == &opcion.as_str()) else {
            return Err(format!("argumento de más: «{}»", una_linea(opcion)));
        };
        if valores[posicion].is_some() {
            return Err(format!("{opcion} va una sola vez"));
        }
        let valor = resto
            .next()
            .filter(|valor| !valor.starts_with("--"))
            .ok_or_else(|| format!("falta el valor de {opcion}"))?;
        valores[posicion] = Some(valor.clone());
    }
    let mut salida = Vec::with_capacity(nombres.len());
    for (nombre, valor) in nombres.iter().zip(valores) {
        salida.push(valor.ok_or_else(|| format!("falta {nombre}"))?);
    }
    Ok(salida)
}

fn leer_equipo(texto: &str) -> Result<String, String> {
    let equipo = texto.trim().to_lowercase();
    if equipo.is_empty() {
        return Err("--equipo no puede ir vacío".to_owned());
    }
    if equipo.chars().count() > MAXIMO_TEXTO {
        return Err(format!("--equipo pasa de {MAXIMO_TEXTO} caracteres"));
    }
    if equipo.chars().any(char::is_control) {
        return Err("--equipo no puede llevar caracteres de control".to_owned());
    }
    Ok(equipo)
}

fn leer_unidad(texto: &str) -> Result<i64, String> {
    texto
        .parse::<i64>()
        .ok()
        .filter(|id| *id > 0)
        .ok_or_else(|| format!("«{}» no es un id de unidad", una_linea(texto)))
}

fn leer_por(texto: &str) -> Result<String, String> {
    let por = texto.trim().to_owned();
    if por.is_empty() {
        return Err("--por no puede ir vacío".to_owned());
    }
    if por.chars().count() > MAXIMO_TEXTO {
        return Err(format!("--por pasa de {MAXIMO_TEXTO} caracteres"));
    }
    if por.chars().any(char::is_control) {
        return Err("--por no puede llevar caracteres de control".to_owned());
    }
    Ok(por)
}

fn una_linea(texto: &str) -> String {
    texto
        .chars()
        .take(80)
        .collect::<String>()
        .replace(['\n', '\r'], " ")
}

/// Resultado de una orden: código de salida y texto para la salida
/// estándar (si terminó bien) o la de error.
pub struct Resultado {
    pub codigo: u8,
    pub salida: String,
    pub error: String,
}

fn ok(salida: String) -> Resultado {
    Resultado {
        codigo: 0,
        salida,
        error: String::new(),
    }
}

fn negocio(error: String) -> Resultado {
    Resultado {
        codigo: 2,
        salida: String::new(),
        error,
    }
}

fn de_base(error: &sqlx::Error) -> Resultado {
    Resultado {
        codigo: 3,
        salida: String::new(),
        error: format!("error de base de datos: {error}"),
    }
}

pub async fn correr(orden: Orden, pool: &PgPool) -> Resultado {
    match orden {
        Orden::Lista => lista(pool).await,
        Orden::Vincular {
            equipo,
            unidad_id,
            por,
        } => vincular(pool, &equipo, unidad_id, &por).await,
        Orden::Desvincular { equipo, por } => desvincular(pool, &equipo, &por).await,
    }
}

async fn lista(pool: &PgPool) -> Resultado {
    type FilaDeLista = (
        String,
        i64,
        Option<String>,
        Option<String>,
        Option<bool>,
        Option<bool>,
        String,
        String,
    );
    let filas: Result<Vec<FilaDeLista>, sqlx::Error> = sqlx::query_as(
        "SELECT e.identificador, e.unidad_id, u.economico, c.nombre, \
                u.activo, c.activo, e.confirmado_por, \
                to_char(e.confirmado_at AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS') \
           FROM gps_equipos e \
           LEFT JOIN unidades u ON u.id = e.unidad_id \
           LEFT JOIN clientes c ON c.id = u.cliente_id \
          ORDER BY e.identificador",
    )
    .fetch_all(pool)
    .await;
    match filas {
        Err(error) => de_base(&error),
        Ok(filas) => {
            let mut salida = String::from(
                "equipo\tunidad\teconomico\tcliente\testado\tconfirmado_por\tconfirmado_at\n",
            );
            for (
                equipo,
                unidad_id,
                economico,
                cliente,
                unidad_activa,
                cliente_activo,
                por,
                confirmado_at,
            ) in filas
            {
                let estado = match (unidad_activa, cliente_activo) {
                    (None, _) => "unidad inexistente",
                    (Some(false), _) => "unidad dada de baja",
                    (Some(true), Some(false) | None) => "cliente inactivo",
                    (Some(true), Some(true)) => "activa",
                };
                salida.push_str(&format!(
                    "{equipo}\t{unidad_id}\t{}\t{}\t{estado}\t{}\t{}\n",
                    economico.as_deref().unwrap_or("—"),
                    cliente.as_deref().unwrap_or("—"),
                    una_linea(&por),
                    confirmado_at,
                ));
            }
            ok(salida)
        }
    }
}

/// Abre la transacción, toma los dos bloqueos y comprueba la capacidad.
/// `Err(resultado)` ya es la respuesta del comando (4 o 5).
async fn transaccion(pool: &PgPool) -> Result<sqlx::Transaction<'_, sqlx::Postgres>, Resultado> {
    let mut tx = match pool.begin().await {
        Ok(tx) => tx,
        Err(error) => return Err(de_base(&error)),
    };
    // Si otra transacción está cambiando la fase, no hay respuesta segura:
    // se sale con 4 sin esperar a que termine.
    let libre: Result<bool, sqlx::Error> =
        sqlx::query_scalar("SELECT pg_try_advisory_xact_lock_shared($1)")
            .bind(CLAVE_FASE)
            .fetch_one(&mut *tx)
            .await;
    match libre {
        Ok(true) => {}
        Ok(false) => {
            let _ = tx.rollback().await;
            return Err(Resultado {
                codigo: 4,
                salida: String::new(),
                error: "cambio de fase en curso: inténtalo otra vez en unos segundos".to_owned(),
            });
        }
        Err(error) => return Err(de_base(&error)),
    }
    let encendida: Result<Option<bool>, sqlx::Error> =
        sqlx::query_scalar("SELECT encendida FROM capacidad_escritura WHERE unica")
            .fetch_optional(&mut *tx)
            .await;
    match encendida {
        Ok(Some(true)) => Ok(tx),
        Ok(_) => {
            let _ = tx.rollback().await;
            Err(Resultado {
                codigo: 5,
                salida: String::new(),
                error: "solo lectura: la capacidad de escritura está apagada".to_owned(),
            })
        }
        Err(error) => Err(de_base(&error)),
    }
}

struct UnidadVista {
    economico: String,
    cliente: String,
}

/// La unidad pedida y su cliente, o el motivo por el que no sirve (2).
async fn unidad_vista(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    unidad_id: i64,
) -> Result<UnidadVista, Resultado> {
    let fila: Result<Option<(String, bool, String, bool)>, sqlx::Error> = sqlx::query_as(
        "SELECT u.economico, u.activo, c.nombre, c.activo \
           FROM unidades u JOIN clientes c ON c.id = u.cliente_id \
          WHERE u.id = $1",
    )
    .bind(unidad_id)
    .fetch_optional(&mut **tx)
    .await;
    match fila {
        Err(error) => Err(de_base(&error)),
        Ok(None) => Err(negocio(format!("la unidad {unidad_id} no existe"))),
        Ok(Some((_, false, _, _))) => {
            Err(negocio(format!("la unidad {unidad_id} está dada de baja")))
        }
        Ok(Some((_, _, _, false))) => Err(negocio(format!(
            "la unidad {unidad_id} tiene un cliente inactivo"
        ))),
        Ok(Some((economico, _, cliente, _))) => Ok(UnidadVista { economico, cliente }),
    }
}

async fn vincular(pool: &PgPool, equipo: &str, unidad_id: i64, por: &str) -> Resultado {
    let mut tx = match transaccion(pool).await {
        Ok(tx) => tx,
        Err(resultado) => return resultado,
    };
    // Serializa vínculos del mismo equipo entre operadores concurrentes.
    if let Err(error) =
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('gps_equipo:' || $1, 0))")
            .bind(equipo)
            .execute(&mut *tx)
            .await
    {
        return de_base(&error);
    }
    let vista = match unidad_vista(&mut tx, unidad_id).await {
        Ok(vista) => vista,
        Err(resultado) => {
            let _ = tx.rollback().await;
            return resultado;
        }
    };
    let actual: Result<Option<i64>, sqlx::Error> =
        sqlx::query_scalar("SELECT unidad_id FROM gps_equipos WHERE identificador = $1")
            .bind(equipo)
            .fetch_optional(&mut *tx)
            .await;
    let actual = match actual {
        Ok(actual) => actual,
        Err(error) => return de_base(&error),
    };
    if let Some(actual_id) = actual {
        let _ = tx.rollback().await;
        if actual_id == unidad_id {
            return ok(format!(
                "{equipo} sin cambios: ya está en la unidad {unidad_id} ({})\n",
                vista.cliente
            ));
        }
        let cliente_actual: Result<Option<String>, sqlx::Error> = sqlx::query_scalar(
            "SELECT c.nombre FROM unidades u JOIN clientes c ON c.id = u.cliente_id WHERE u.id = $1",
        )
        .bind(actual_id)
        .fetch_optional(pool)
        .await;
        let nombre_actual = cliente_actual.ok().flatten().unwrap_or_default();
        return negocio(format!(
            "el equipo {equipo} ya está en la unidad {actual_id} ({nombre_actual}); \
             primero hay que desvincularlo y luego vincularlo a la {unidad_id}"
        ));
    }
    let consultas = [
        sqlx::query(
            "INSERT INTO gps_equipos (identificador, unidad_id, confirmado_por) \
             VALUES ($1, $2, $3)",
        )
        .bind(equipo)
        .bind(unidad_id)
        .bind(por),
        sqlx::query(
            "INSERT INTO bitacora_eventos \
                 (operacion_id, actor_nombre, accion, entidad, entidad_id, despues) \
             VALUES (gen_random_uuid(), $1, 'gps_equipo_vinculado', 'gps_equipo', $2, $3)",
        )
        .bind(format!("Operador: {por}"))
        .bind(unidad_id)
        .bind(serde_json::json!({"equipo": equipo, "economico": vista.economico})),
    ];
    for consulta in consultas {
        if let Err(error) = consulta.execute(&mut *tx).await {
            return de_base(&error);
        }
    }
    match tx.commit().await {
        Ok(()) => ok(format!(
            "{equipo} vinculado a la unidad {unidad_id} ({})\n",
            vista.cliente
        )),
        Err(error) => de_base(&error),
    }
}

async fn desvincular(pool: &PgPool, equipo: &str, por: &str) -> Resultado {
    let mut tx = match transaccion(pool).await {
        Ok(tx) => tx,
        Err(resultado) => return resultado,
    };
    if let Err(error) =
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('gps_equipo:' || $1, 0))")
            .bind(equipo)
            .execute(&mut *tx)
            .await
    {
        return de_base(&error);
    }
    let actual: Result<Option<(i64, Option<String>)>, sqlx::Error> = sqlx::query_as(
        "SELECT e.unidad_id, u.economico FROM gps_equipos e \
         LEFT JOIN unidades u ON u.id = e.unidad_id WHERE e.identificador = $1",
    )
    .bind(equipo)
    .fetch_optional(&mut *tx)
    .await;
    let (unidad_id, economico) = match actual {
        Ok(Some(fila)) => fila,
        Ok(None) => {
            let _ = tx.rollback().await;
            return negocio(format!("el equipo {equipo} no está vinculado"));
        }
        Err(error) => return de_base(&error),
    };
    let consultas = [
        sqlx::query("DELETE FROM gps_equipos WHERE identificador = $1").bind(equipo),
        sqlx::query(
            "INSERT INTO bitacora_eventos \
                 (operacion_id, actor_nombre, accion, entidad, entidad_id, antes) \
             VALUES (gen_random_uuid(), $1, 'gps_equipo_desvinculado', 'gps_equipo', $2, $3)",
        )
        .bind(format!("Operador: {por}"))
        .bind(unidad_id)
        .bind(serde_json::json!({
            "equipo": equipo,
            "economico": economico.unwrap_or_default(),
        })),
    ];
    for consulta in consultas {
        if let Err(error) = consulta.execute(&mut *tx).await {
            return de_base(&error);
        }
    }
    match tx.commit().await {
        Ok(()) => ok(format!("{equipo} desvinculado de la unidad {unidad_id}\n")),
        Err(error) => de_base(&error),
    }
}

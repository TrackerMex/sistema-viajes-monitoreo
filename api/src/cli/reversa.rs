//! `tracker-api reversa …` (migracion-corte, R10, R13, R31–R35): etapas
//! inspeccionar (por defecto, sin mutar), exportar, simular, aplicar y
//! verificar. Los argumentos se validan antes de tocar el entorno. La URL
//! de MariaDB destino llega en `REVERSA_MARIADB_URL` y nunca se imprime.

use sqlx::PgPool;

use crate::casos::corte::reversa::{self, ErrorReversa, PaqueteReversa};

pub const USO: &str = "tracker-api reversa inspeccionar --paquete <ruta.json>
       tracker-api reversa exportar --ventana <id> --destino <identificador> --salida <ruta.json>
       tracker-api reversa simular --paquete <ruta.json>
       tracker-api reversa aplicar --paquete <ruta.json> --destino <identificador>
       tracker-api reversa verificar --paquete <ruta.json>";

/// Lo que pidió el operador, ya validado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Orden {
    Inspeccionar {
        paquete: String,
    },
    Exportar {
        ventana_id: i64,
        destino: String,
        salida: String,
    },
    Simular {
        paquete: String,
    },
    Aplicar {
        paquete: String,
        destino: String,
    },
    Verificar {
        paquete: String,
    },
}

/// Resultado de una corrida: texto para stdout, error para stderr y código.
#[derive(Debug, Clone)]
pub struct Resultado {
    pub salida: String,
    pub error: String,
    pub codigo: u8,
}

impl Resultado {
    fn ok(salida: String) -> Self {
        Self {
            salida,
            error: String::new(),
            codigo: 0,
        }
    }
    fn de_error(error: ErrorReversa) -> Self {
        Self {
            salida: String::new(),
            error: error.mensaje(),
            codigo: error.codigo(),
        }
    }
    fn falla(texto: String) -> Self {
        Self {
            salida: String::new(),
            error: texto,
            codigo: 4,
        }
    }
}

/// Lee los argumentos que siguen a `reversa`. No lee el entorno.
pub fn leer_argumentos(argumentos: &[String]) -> Result<Orden, String> {
    let Some((etapa, resto)) = argumentos.split_first() else {
        return Err(
            "falta la etapa (inspeccionar, exportar, simular, aplicar o verificar)".to_owned(),
        );
    };
    match etapa.as_str() {
        "inspeccionar" => {
            let valores = leer_opciones(resto, &["--paquete"])?;
            Ok(Orden::Inspeccionar {
                paquete: valores[0].clone(),
            })
        }
        "exportar" => {
            let valores = leer_opciones(resto, &["--ventana", "--destino", "--salida"])?;
            let ventana_id: i64 = valores[0]
                .parse()
                .map_err(|_| "--ventana debe ser un entero".to_owned())?;
            Ok(Orden::Exportar {
                ventana_id,
                destino: valores[1].clone(),
                salida: valores[2].clone(),
            })
        }
        "simular" => {
            let valores = leer_opciones(resto, &["--paquete"])?;
            Ok(Orden::Simular {
                paquete: valores[0].clone(),
            })
        }
        "aplicar" => {
            let valores = leer_opciones(resto, &["--paquete", "--destino"])?;
            Ok(Orden::Aplicar {
                paquete: valores[0].clone(),
                destino: valores[1].clone(),
            })
        }
        "verificar" => {
            let valores = leer_opciones(resto, &["--paquete"])?;
            Ok(Orden::Verificar {
                paquete: valores[0].clone(),
            })
        }
        otro => Err(format!("etapa desconocida: {otro}")),
    }
}

/// `--opcion <valor>` en cualquier orden, cada una una vez.
fn leer_opciones(argumentos: &[String], nombres: &[&str]) -> Result<Vec<String>, String> {
    let mut valores: Vec<Option<String>> = vec![None; nombres.len()];
    let mut i = 0;
    while i < argumentos.len() {
        let nombre = &argumentos[i];
        let Some(posicion) = nombres.iter().position(|n| *n == nombre.as_str()) else {
            return Err(format!("opción desconocida: {nombre}"));
        };
        if valores[posicion].is_some() {
            return Err(format!("opción repetida: {nombre}"));
        }
        let valor = argumentos
            .get(i + 1)
            .ok_or_else(|| format!("falta el valor de {nombre}"))?;
        valores[posicion] = Some(valor.clone());
        i += 2;
    }
    valores
        .into_iter()
        .enumerate()
        .map(|(posicion, valor)| {
            valor.ok_or_else(|| format!("falta la opción {}", nombres[posicion]))
        })
        .collect()
}

fn leer_paquete(ruta: &str) -> Result<PaqueteReversa, Resultado> {
    let texto = std::fs::read_to_string(ruta)
        .map_err(|e| Resultado::falla(format!("no se pudo leer el paquete: {e}")))?;
    serde_json::from_str(&texto)
        .map_err(|e| Resultado::falla(format!("el paquete no es un JSON válido: {e}")))
}

fn url_maria() -> Result<String, Resultado> {
    std::env::var("REVERSA_MARIADB_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .ok_or_else(|| {
            Resultado::falla("falta REVERSA_MARIADB_URL (MariaDB destino de la reversa)".to_owned())
        })
}

/// Corre la orden: primero el paquete y la huella, y solo entonces las bases.
pub async fn correr(orden: Orden, pool: &PgPool) -> Resultado {
    match orden {
        Orden::Inspeccionar { paquete } => {
            let paquete = match leer_paquete(&paquete) {
                Ok(p) => p,
                Err(r) => return r,
            };
            match reversa::inspeccionar(&paquete) {
                Ok(resumen) => Resultado::ok(format!("{resumen}\n")),
                Err(e) => Resultado::de_error(e),
            }
        }
        Orden::Exportar {
            ventana_id,
            destino,
            salida,
        } => match reversa::exportar(pool, ventana_id, &destino).await {
            Ok(paquete) => {
                let texto = match serde_json::to_string_pretty(&paquete) {
                    Ok(t) => t,
                    Err(e) => return Resultado::falla(format!("no se pudo serializar: {e}")),
                };
                match std::fs::write(&salida, texto) {
                    Ok(()) => Resultado::ok(format!("exportado: {}\n", paquete.resumen())),
                    Err(e) => Resultado::falla(format!("no se pudo escribir el paquete: {e}")),
                }
            }
            Err(e) => Resultado::de_error(e),
        },
        Orden::Simular { paquete } => {
            let paquete = match leer_paquete(&paquete) {
                Ok(p) => p,
                Err(r) => return r,
            };
            let url = match url_maria() {
                Ok(u) => u,
                Err(r) => return r,
            };
            match reversa::aplicar(pool, &url, &paquete, &paquete.destino.clone(), false).await {
                Ok(r) => Resultado::ok(format!(
                    "simulación aplicada: {} operaciones, {} bajas\n",
                    r.operaciones, r.bajas
                )),
                Err(e) => Resultado::de_error(e),
            }
        }
        Orden::Aplicar { paquete, destino } => {
            let paquete = match leer_paquete(&paquete) {
                Ok(p) => p,
                Err(r) => return r,
            };
            let url = match url_maria() {
                Ok(u) => u,
                Err(r) => return r,
            };
            match reversa::aplicar(pool, &url, &paquete, &destino, true).await {
                Ok(r) => Resultado::ok(format!(
                    "reversa aplicada{}: {} operaciones, {} bajas, {} anexos conservados\n",
                    if r.ya_aplicado {
                        " (ya aplicada; recibo comprobado)"
                    } else {
                        ""
                    },
                    r.operaciones,
                    r.bajas,
                    paquete.anexos.len()
                )),
                Err(e) => Resultado::de_error(e),
            }
        }
        Orden::Verificar { paquete } => {
            let paquete = match leer_paquete(&paquete) {
                Ok(p) => p,
                Err(r) => return r,
            };
            let url = match url_maria() {
                Ok(u) => u,
                Err(r) => return r,
            };
            match reversa::verificar(&url, &paquete).await {
                Ok(conciliacion) if conciliacion.cuadra() => Resultado::ok(
                    "verificación cuadra: cero sin destino y cero de más\n".to_owned(),
                ),
                Ok(conciliacion) => Resultado::falla(format!(
                    "la verificación no cuadra: sin destino {:?}, de más {:?}",
                    conciliacion.sin_destino, conciliacion.de_mas
                )),
                Err(e) => Resultado::de_error(e),
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r13_las_argumentos_se_validan_antes_de_tocar_entorno() {
        assert!(leer_argumentos(&[]).is_err());
        assert!(leer_argumentos(&["exportar".into(), "--ventana".into(), "x".into()]).is_err());
        assert!(leer_argumentos(&["aplicar".into(), "--paquete".into(), "p.json".into()]).is_err());
        let orden = leer_argumentos(&[
            "exportar".into(),
            "--salida".into(),
            "p.json".into(),
            "--ventana".into(),
            "7".into(),
            "--destino".into(),
            "ensayo".into(),
        ])
        .unwrap();
        assert_eq!(
            orden,
            Orden::Exportar {
                ventana_id: 7,
                destino: "ensayo".into(),
                salida: "p.json".into()
            }
        );
    }
}

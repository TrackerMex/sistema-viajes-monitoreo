//! Convivencia R16–R18. Los procesos del refresco y del operador ejecutan
//! el mismo importador y la misma conciliación por usuario.
use super::clerk::sincronizar_usuarios::{Sincronizacion, sincronizar_usuarios};
use crate::clerk::backend::ClienteClerk;
use crate::config::ConfigImportador;
use crate::db::{self, refresco};
use crate::domain::ciclo::{AlertaCiclo, ResultadoCiclo, Vigia};
use crate::importador::{self, Modo, Opciones};
use sqlx::{Connection, PgPool};
use std::time::{Duration, Instant};

trait Pasos {
    async fn importar(&mut self, modo: Modo) -> u8;
    async fn sincronizar(&mut self, resultado: &mut ResultadoCiclo) -> u8;
    async fn mantenimiento(&mut self, resultado: &mut ResultadoCiclo);
}

async fn ciclo(pasos: &mut impl Pasos) -> ResultadoCiclo {
    let mut resultado = ResultadoCiclo {
        importador: pasos.importar(Modo::Incremental).await,
        ..Default::default()
    };
    if resultado.importador == 2 {
        resultado.completo = true;
        resultado.importador = pasos.importar(Modo::Completo).await;
    }
    if resultado.importador == 0 {
        resultado.clerk = pasos.sincronizar(&mut resultado).await;
    }
    pasos.mantenimiento(&mut resultado).await;
    resultado
}

pub(crate) struct Refresco {
    pub pool: PgPool,
    pub config: ConfigImportador,
    pub clerk: ClienteClerk,
}

struct SesionDeCiclo<'a> {
    refresco: &'a Refresco,
    fase: db::comando::GuardaComando,
}

impl Pasos for SesionDeCiclo<'_> {
    async fn importar(&mut self, modo: Modo) -> u8 {
        let opciones = Opciones {
            modo,
            destino: self.refresco.config.destino.clone(),
            origen: self.refresco.config.origen.clone(),
            secretos: self.refresco.config.secretos.clone(),
        };
        importador::correr_en_sesion(&opciones, &mut self.fase)
            .await
            .codigo_salida
    }

    async fn sincronizar(&mut self, resultado: &mut ResultadoCiclo) -> u8 {
        let conn = &mut self.fase.conexion;
        match db::vinculos::tomar_bloqueo(conn).await {
            Ok(true) => {}
            Ok(false) => return 4,
            Err(_) => return 1,
        }
        match sincronizar_usuarios(&self.refresco.clerk, conn, false, |_| {}).await {
            Ok(Sincronizacion::SinVinculos) => {
                tracing::info!("vinculos_clerk está vacía, se omite la sincronización");
                0
            }
            Ok(Sincronizacion::Hecha(lineas)) => {
                for linea in lineas {
                    for estado in linea.resultados {
                        *resultado.conteos.entry(estado.clave()).or_default() += 1;
                    }
                }
                if resultado.conteos.contains_key("error") {
                    2
                } else {
                    0
                }
            }
            Ok(Sincronizacion::Detenida(..)) | Err(_) => 1,
        }
    }

    async fn mantenimiento(&mut self, resultado: &mut ResultadoCiclo) {
        if resultado.importador == 0 {
            match refresco::aumentos(&mut self.fase.conexion).await {
                Ok(aumentos) => resultado.aumentos = aumentos,
                Err(_) => tracing::info!("no se pudieron comparar las omisiones del refresco"),
            }
        }
        if refresco::purgar(&mut self.fase.conexion).await.is_err() {
            tracing::info!("no se pudo depurar el historial del refresco");
        }
    }
}

impl Refresco {
    async fn correr_ciclo(&self) -> Result<ResultadoCiclo, u8> {
        let mut fase = db::comando::tomar_para_comando(&self.config.destino)
            .await
            .map_err(|salida| salida.codigo())?;
        // Conservamos el bloqueo del importador incluso entre transacciones,
        // hasta comparar las omisiones de este ciclo y depurar el historial.
        let tomado: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock($1)")
            .bind(importador::CLAVE_BLOQUEO)
            .fetch_one(&mut fase.conexion)
            .await
            .map_err(|_| 1_u8)?;
        if !tomado {
            return Err(4);
        }
        let mut sesion = SesionDeCiclo {
            refresco: self,
            fase,
        };
        let resultado = ciclo(&mut sesion).await;
        let _ = sesion.fase.conexion.close().await;
        Ok(resultado)
    }

    pub async fn ejecutar(self, cada: Option<Duration>, alertar: impl Fn(AlertaCiclo)) -> u8 {
        if db::MIGRATOR.run(&self.pool).await.is_err() {
            alertar(AlertaCiclo::Migraciones);
            return 1;
        }
        if let Err(alerta) = refresco::comprobar_permisos(&self.config.origen).await {
            alertar(alerta);
            return 1;
        }
        let inicio = Instant::now();
        let mut vigia = Vigia::default();
        loop {
            let resultado = match self.correr_ciclo().await {
                Ok(resultado) => resultado,
                Err(importador) => ResultadoCiclo {
                    importador,
                    ..Default::default()
                },
            };
            let codigo = resultado.importador;
            tracing::info!(
                importador = codigo,
                completo = resultado.completo,
                clerk = resultado.clerk,
                "terminó el ciclo de refresco"
            );
            for alerta in vigia.evaluar(resultado, inicio.elapsed()) {
                alertar(alerta);
            }
            let Some(intervalo) = cada else {
                return codigo;
            };
            // Esperar desde el final evita solapar ciclos lentos.
            tokio::time::sleep(intervalo).await;
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::cell::RefCell;

    struct Falso {
        incremental: u8,
        completo: u8,
        clerk: u8,
        pasos: RefCell<Vec<&'static str>>,
    }

    impl Pasos for Falso {
        async fn importar(&mut self, modo: Modo) -> u8 {
            self.pasos.borrow_mut().push(modo.nombre());
            match modo {
                Modo::Incremental => self.incremental,
                Modo::Completo => self.completo,
            }
        }
        async fn sincronizar(&mut self, _: &mut ResultadoCiclo) -> u8 {
            self.pasos.borrow_mut().push("clerk");
            self.clerk
        }
        async fn mantenimiento(&mut self, _: &mut ResultadoCiclo) {
            self.pasos.borrow_mut().push("limpieza");
        }
    }

    #[tokio::test]
    async fn r16_r17_reintenta_solo_el_2_y_sincroniza_solo_despues_de_un_exito() {
        for (incremental, completo, clerk, codigo, alertas) in [
            (0, 0, 0, 0, 0),
            (2, 0, 0, 0, 0),
            (2, 1, 0, 1, 1),
            (2, 3, 0, 3, 1),
            (1, 0, 0, 1, 0),
            (4, 0, 0, 4, 0),
            (3, 0, 0, 3, 1),
            (5, 0, 0, 5, 1),
            (0, 0, 2, 0, 1),
            (0, 0, 4, 0, 0),
        ] {
            let mut falso = Falso {
                incremental,
                completo,
                clerk,
                pasos: RefCell::default(),
            };
            let resultado = ciclo(&mut falso).await;
            assert_eq!(resultado.importador, codigo);
            let mut esperados = vec!["incremental"];
            if incremental == 2 {
                esperados.push("completo");
            }
            if codigo == 0 {
                esperados.push("clerk");
            }
            esperados.push("limpieza");
            assert_eq!(falso.pasos.into_inner(), esperados);
            assert_eq!(
                Vigia::default().evaluar(resultado, Duration::ZERO).len(),
                alertas
            );
        }
    }
}

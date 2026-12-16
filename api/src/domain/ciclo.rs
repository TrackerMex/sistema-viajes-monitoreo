//! Convivencia R15 y R17. Las alertas solo admiten etiquetas del código y conteos.
use std::collections::BTreeMap;
use std::time::Duration;

/// R15 exige una cuenta con SELECT sobre la base de origen o sus tablas.
/// SHOW GRANTS puede incluir una huella de contraseña. Nunca devolvemos sus líneas.
pub fn solo_lectura(permisos: &[String]) -> bool {
    let mut select = false;
    for linea in permisos {
        let Some((permiso, alcance)) = linea
            .strip_prefix("GRANT ")
            .and_then(|s| s.split_once(" ON "))
        else {
            return false;
        };
        let Some((objeto, cuenta)) = alcance.split_once(" TO ") else {
            return false;
        };
        if cuenta.contains("WITH GRANT OPTION") {
            return false;
        }
        match permiso {
            "USAGE" if objeto == "*.*" => {}
            "SELECT" if objeto.contains('.') && !objeto.starts_with("*.") => select = true,
            _ => return false,
        }
    }
    select
}

#[derive(Default, Debug)]
pub(crate) struct ResultadoCiclo {
    pub importador: u8,
    pub completo: bool,
    pub clerk: u8,
    pub conteos: BTreeMap<&'static str, usize>,
    pub aumentos: Vec<(&'static str, i64)>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum AlertaCiclo {
    Migraciones,
    ConexionMaria,
    PermisosMaria,
    Completo(u8),
    Importador(u8),
    Corte,
    Omitidas(&'static str, i64),
    Clerk(u8),
    Usuarios(BTreeMap<&'static str, usize>),
}

impl AlertaCiclo {
    pub fn componente(&self) -> &'static str {
        match self {
            Self::Usuarios(_) | Self::Clerk(_) => "clerk",
            Self::Migraciones | Self::ConexionMaria | Self::PermisosMaria => "refresco",
            _ => "importador",
        }
    }

    pub fn modo(&self) -> &'static str {
        match self {
            Self::Usuarios(_) | Self::Clerk(_) => "sincronizar",
            Self::Migraciones | Self::ConexionMaria | Self::PermisosMaria => "arranque",
            Self::Completo(_) => "completo",
            Self::Omitidas(..) => "omisiones",
            _ => "incremental",
        }
    }

    pub fn codigo(&self) -> Option<u8> {
        match self {
            Self::Usuarios(_) => Some(2),
            Self::Clerk(codigo) | Self::Completo(codigo) | Self::Importador(codigo) => {
                Some(*codigo)
            }
            Self::Corte => Some(5),
            Self::Omitidas(..) => None,
            _ => Some(1),
        }
    }

    pub fn es_aviso(&self) -> bool {
        matches!(self, Self::Omitidas(..) | Self::Usuarios(_))
    }

    pub fn mensaje(&self) -> String {
        match self {
            Self::Migraciones => "no se pudieron aplicar las migraciones del refresco".into(),
            Self::ConexionMaria => "no se pudieron consultar los permisos de MariaDB".into(),
            Self::PermisosMaria => "cuenta de MariaDB con permisos de escritura".into(),
            Self::Completo(codigo) => {
                format!("importador incremental con código 2 y completo con código {codigo}")
            }
            Self::Importador(codigo) => format!("importador incremental con código {codigo}"),
            Self::Corte => "importador con código 5, el corte ya se realizó".into(),
            Self::Omitidas(tabla, n) => format!("aumentaron las filas omitidas en {tabla}={n}"),
            Self::Clerk(codigo) => format!("sincronización con Clerk con código {codigo}"),
            Self::Usuarios(conteos) => {
                let resumen = conteos
                    .iter()
                    .map(|(clave, n)| format!("{clave}={n}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("sincronización con Clerk con código 2, {resumen}")
            }
        }
    }
}

/// Solo vive mientras corre este proceso. El reloj es monótono.
#[derive(Default)]
pub(crate) struct Vigia {
    importador: u64,
    clerk: u64,
    ultimo_corte: Option<Duration>,
}

fn reiterado(racha: &mut u64, codigo: u8) -> bool {
    if !matches!(codigo, 1 | 4) {
        *racha = 0;
        return false;
    }
    *racha += 1;
    *racha % 12 == 3
}

impl Vigia {
    pub fn evaluar(&mut self, resultado: ResultadoCiclo, ahora: Duration) -> Vec<AlertaCiclo> {
        let mut alertas = Vec::new();
        let codigo = resultado.importador;
        let repetido = reiterado(&mut self.importador, codigo);
        if codigo != 5 {
            self.ultimo_corte = None;
        }
        // Un completo fallido ya explica ambos intentos. Evitar una segunda
        // alerta por el mismo fallo si el código también exige avisar.
        if resultado.completo && codigo != 0 {
            alertas.push(AlertaCiclo::Completo(codigo));
        } else if codigo == 3 || repetido {
            alertas.push(AlertaCiclo::Importador(codigo));
        } else if codigo == 5
            && self
                .ultimo_corte
                .is_none_or(|anterior| ahora.saturating_sub(anterior) >= Duration::from_secs(86400))
        {
            self.ultimo_corte = Some(ahora);
            alertas.push(AlertaCiclo::Corte);
        }
        alertas.extend(
            resultado
                .aumentos
                .into_iter()
                .map(|(tabla, n)| AlertaCiclo::Omitidas(tabla, n)),
        );
        if reiterado(&mut self.clerk, resultado.clerk) {
            alertas.push(AlertaCiclo::Clerk(resultado.clerk));
        } else if resultado.clerk == 2 {
            alertas.push(AlertaCiclo::Usuarios(resultado.conteos));
        }
        alertas
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r15_solo_usage_y_select_localizado() {
        let uso = "GRANT USAGE ON *.* TO 'lector'@'%'";
        let lectura = "GRANT SELECT ON `base`.* TO 'lector'@'%'";
        assert!(solo_lectura(&[uso.into(), lectura.into()]));
        for prohibida in [
            "GRANT SELECT ON *.* TO x",
            "GRANT INSERT, SELECT ON base.* TO x",
            "GRANT SELECT ON base.* TO x WITH GRANT OPTION",
            "GRANT SELECT, SHOW VIEW ON base.* TO x",
            "GRANT ALL PRIVILEGES ON base.* TO x",
            "GRANT perfil TO x",
            "",
        ] {
            assert!(!solo_lectura(&[lectura.into(), prohibida.into()]));
        }
        assert!(!solo_lectura(&[]));
    }

    #[test]
    fn r17_avisa_en_3_15_y_27_hasta_que_se_recupera() {
        for es_clerk in [false, true] {
            let mut vigia = Vigia::default();
            for numero in 1..=30 {
                let codigo = if numero % 2 == 0 { 1 } else { 4 };
                let resultado = if es_clerk {
                    ResultadoCiclo {
                        clerk: codigo,
                        ..Default::default()
                    }
                } else {
                    ResultadoCiclo {
                        importador: codigo,
                        ..Default::default()
                    }
                };
                let alertas = vigia.evaluar(resultado, Duration::ZERO);
                assert_eq!(alertas.len(), usize::from(matches!(numero, 3 | 15 | 27)));
                if let Some(alerta) = alertas.first() {
                    assert!(!alerta.es_aviso());
                    assert_eq!(alerta.mensaje().contains("Clerk"), es_clerk);
                }
            }
            assert!(
                vigia
                    .evaluar(ResultadoCiclo::default(), Duration::ZERO)
                    .is_empty()
            );
            for _ in 0..2 {
                assert!(
                    vigia
                        .evaluar(
                            ResultadoCiclo {
                                importador: 1,
                                clerk: 1,
                                ..Default::default()
                            },
                            Duration::ZERO
                        )
                        .is_empty()
                );
            }
        }
    }

    #[test]
    fn r17_fallas_inmediatas_y_limite_de_un_dia_tras_el_corte() {
        let mut vigia = Vigia::default();
        for (minutos, cuantas) in [(0, 1), (1, 0), (1439, 0), (1440, 1), (1441, 0)] {
            let r = ResultadoCiclo {
                importador: 5,
                ..Default::default()
            };
            assert_eq!(
                vigia.evaluar(r, Duration::from_secs(minutos * 60)).len(),
                cuantas
            );
        }
        for (codigo, completo, cuantas) in [
            (0, true, 0),
            (2, true, 1),
            (1, true, 1),
            (3, true, 1),
            (4, true, 1),
            (3, false, 1),
            (5, false, 1),
        ] {
            let r = ResultadoCiclo {
                importador: codigo,
                completo,
                ..Default::default()
            };
            assert_eq!(vigia.evaluar(r, Duration::from_secs(90000)).len(), cuantas);
        }
    }

    #[test]
    fn r17_omisiones_y_clerk_solo_generan_avisos_con_conteos() {
        let resultado = ResultadoCiclo {
            clerk: 2,
            conteos: BTreeMap::from([("error", 2)]),
            aumentos: vec![("viajes", 3)],
            ..Default::default()
        };
        let alertas = Vigia::default().evaluar(resultado, Duration::ZERO);
        assert_eq!(alertas.len(), 2);
        assert!(alertas.iter().all(AlertaCiclo::es_aviso));
        assert!(alertas.iter().any(|a| a.mensaje().contains("error=2")));
        assert!(alertas.iter().any(|a| a.mensaje().contains("viajes=3")));
    }
}

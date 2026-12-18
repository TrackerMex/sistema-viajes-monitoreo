//! Vista pública de un viaje por su enlace (R7, R8): arma el DTO cerrado
//! desde lo que devuelve la función de servicio y recorta por permisos. Sin
//! enlace activo o con el viaje en papelera no hay fila: el mismo 404.

use std::time::SystemTime;

use serde_json::Value;
use sqlx::PgPool;

use crate::db::formato;
use crate::db::seguimiento_publico::{self, FilaPublica};
use crate::domain::mapa::{LugaresDelTramo, Medidas, Recorrido};
use crate::domain::viajes::EstadoViaje;
use crate::error::AppError;

/// Horarios de un tramo: solo salen con `mostrar_horarios` (R7).
#[derive(Debug, Clone, PartialEq)]
pub struct HorariosPublicos {
    pub salida_patio: Option<String>,
    pub cita_carga: Option<String>,
    pub salida_carga: Option<String>,
    pub descarga_programada: Option<String>,
    pub salida_patio_real: Option<String>,
    pub cita_carga_real: Option<String>,
    pub salida_carga_real: Option<String>,
    pub descarga_real: Option<String>,
    pub requiere_regreso_origen: bool,
    pub regreso_origen_programado: Option<String>,
    pub regreso_origen_real: Option<String>,
    /// Descarga real menos programada, en minutos, si están ambas.
    pub diferencia_descarga_minutos: Option<i64>,
}

/// Un tramo de la vista pública: siempre ruta y número; los horarios solo
/// con el permiso.
#[derive(Debug, Clone, PartialEq)]
pub struct TramoPublico {
    pub tramo_numero: i64,
    /// Estado real del tramo (interno: solo para `tramo_en_curso`, R7).
    pub estado: String,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub lugar_carga: Option<String>,
    pub destino: Option<String>,
    pub horarios: Option<HorariosPublicos>,
}

/// El mapa del viaje en curso (mapa-en-vivo, R12).
#[derive(Debug, Clone, PartialEq)]
pub struct MapaPublico {
    pub lugares: LugaresDelTramo,
    pub recorrido: Recorrido,
    pub eta: Option<String>,
}

/// La vista pública completa (R7): nada más que estos campos.
#[derive(Debug, Clone, PartialEq)]
pub struct VistaPublica {
    pub folio: String,
    pub economico: String,
    pub estado: String,
    pub con_retraso: bool,
    /// Solo con `mostrar_operador`.
    pub operador: Option<String>,
    pub mostrar_mapa: bool,
    /// Número del tramo en curso según la regla de Mis viajes (R7): el
    /// primero `en_curso`; sin él, el primero `pendiente`; sin ninguno, el
    /// último. `None` si no hay tramos visibles.
    pub tramo_en_curso: Option<i64>,
    pub tramos: Vec<TramoPublico>,
    /// `None` sin `mostrar_mapa` o si el viaje no está en curso.
    pub mapa: Option<MapaPublico>,
}

fn texto(tramo: &Value, campo: &str) -> Option<String> {
    tramo.get(campo).and_then(Value::as_str).map(str::to_owned)
}

fn horario(tramo: &Value, campo: &str) -> Option<String> {
    texto(tramo, campo).filter(|valor| !valor.is_empty())
}

/// Segundos Unix de un instante RFC 3339, para la diferencia de descarga.
fn segundos(instant_value: &str) -> Option<i64> {
    // El formato que devuelve la función es el de `db::formato::instante`
    // (RFC 3339 con desfase); la diferencia solo importa en minutos.
    let (fecha_hora, resto) = instant_value.split_at(instant_value.len().min(19));
    if fecha_hora.len() != 19 {
        return None;
    }
    let dias = dias_desde_epoch(&fecha_hora[..10])?;
    let hora: i64 = fecha_hora.get(11..13)?.parse().ok()?;
    let minuto: i64 = fecha_hora.get(14..16)?.parse().ok()?;
    let segundo: i64 = fecha_hora.get(17..19)?.parse().ok()?;
    let mut total = dias * 86_400 + hora * 3_600 + minuto * 60 + segundo;
    // Desfase explícito al final (`-06:00` o `Z`): el instante Unix es el
    // civil menos su desfase con signo.
    if let Some(cuerpo) = resto.strip_prefix('-').or_else(|| resto.strip_prefix('+')) {
        let signo: i64 = if resto.starts_with('-') { -1 } else { 1 };
        let horas: i64 = cuerpo.get(..2)?.parse().ok()?;
        let minutos: i64 = cuerpo
            .get(3..5)
            .and_then(|parte| parte.parse().ok())
            .unwrap_or(0);
        total -= signo * (horas * 3_600 + minutos * 60);
    }
    Some(total)
}

fn dias_desde_epoch(fecha: &str) -> Option<i64> {
    let mut partes = fecha.split('-');
    let anio: i64 = partes.next()?.parse().ok()?;
    let mes: i64 = partes.next()?.parse().ok()?;
    let dia: i64 = partes.next()?.parse().ok()?;
    // Días civiles desde 1970-01-01 (algoritmo de días desde la época).
    let anio = if mes <= 2 { anio - 1 } else { anio };
    let era = if anio >= 0 { anio } else { anio - 399 } / 400;
    let yoe = anio - era * 400;
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// Arma la vista desde la fila de la función, recortando por permisos.
fn armar(fila: FilaPublica) -> Result<VistaPublica, AppError> {
    let mut tramos = Vec::new();
    for tramo in fila.tramos.as_array().cloned().unwrap_or_default() {
        let numero = tramo
            .get("tramo_numero")
            .and_then(Value::as_i64)
            .ok_or(AppError::Interno)?;
        let horarios = if fila.mostrar_horarios {
            let programada = horario(&tramo, "descarga_programada");
            let real = horario(&tramo, "descarga_real");
            let diferencia = match (&programada, &real) {
                (Some(p), Some(r)) => match (segundos(p), segundos(r)) {
                    (Some(sp), Some(sr)) => Some((sr - sp) / 60),
                    _ => None,
                },
                _ => None,
            };
            Some(HorariosPublicos {
                salida_patio: horario(&tramo, "salida_patio"),
                cita_carga: horario(&tramo, "cita_carga"),
                salida_carga: horario(&tramo, "salida_carga"),
                descarga_programada: programada,
                salida_patio_real: horario(&tramo, "salida_patio_real"),
                cita_carga_real: horario(&tramo, "cita_carga_real"),
                salida_carga_real: horario(&tramo, "salida_carga_real"),
                descarga_real: real,
                requiere_regreso_origen: tramo
                    .get("requiere_regreso_origen")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                regreso_origen_programado: horario(&tramo, "regreso_origen_programado"),
                regreso_origen_real: horario(&tramo, "regreso_origen_real"),
                diferencia_descarga_minutos: diferencia,
            })
        } else {
            None
        };
        tramos.push(TramoPublico {
            tramo_numero: numero,
            estado: texto(&tramo, "estado").unwrap_or_default(),
            ruta: texto(&tramo, "ruta"),
            origen: texto(&tramo, "origen"),
            lugar_carga: texto(&tramo, "lugar_carga"),
            destino: texto(&tramo, "destino"),
            horarios,
        });
    }
    let tramo_en_curso = {
        let mut ordenados: Vec<&TramoPublico> = tramos.iter().collect();
        ordenados.sort_by_key(|t| t.tramo_numero);
        ordenados
            .iter()
            .find(|t| t.estado == "en_curso")
            .or_else(|| ordenados.iter().find(|t| t.estado == "pendiente"))
            .or_else(|| ordenados.last())
            .map(|t| t.tramo_numero)
    };
    Ok(VistaPublica {
        folio: fila.folio,
        economico: fila.economico,
        estado: fila.estado,
        con_retraso: fila.con_retraso,
        operador: if fila.mostrar_operador {
            fila.operador_nombre
        } else {
            None
        },
        mostrar_mapa: fila.mostrar_mapa,
        tramo_en_curso,
        tramos,
        mapa: None,
    })
}

/// Solo se busca el mapa con su permiso y con el viaje en curso. La función
/// SQL lo vuelve a comprobar.
fn lleva_mapa(vista: &VistaPublica) -> bool {
    vista.mostrar_mapa && vista.estado == EstadoViaje::EnCurso.como_texto()
}

/// La vista pública de la huella dada; sin fila, el 404 único de R8.
pub async fn ver_publico(
    pool: &PgPool,
    huella: &str,
    ahora: SystemTime,
) -> Result<VistaPublica, AppError> {
    let mut tx = seguimiento_publico::transaccion(pool).await?;
    let fila = seguimiento_publico::por_huella(&mut tx, huella)
        .await?
        .ok_or(AppError::EnlaceNoDisponible)?;
    let mut vista = armar(fila)?;
    if lleva_mapa(&vista)
        && let Some(fila) = seguimiento_publico::mapa_por_huella(&mut tx, huella).await?
    {
        let recorrido = Medidas::from(fila.medidas).calcular(formato::segundos(ahora));
        let eta = formato::instantes(&mut tx, &[recorrido.eta_segundos])
            .await?
            .pop()
            .flatten();
        vista.mapa = Some(MapaPublico {
            lugares: fila.lugares.into(),
            recorrido,
            eta,
        });
    }
    tx.commit().await?;
    Ok(vista)
}

#[cfg(test)]
mod pruebas {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use serde_json::json;

    fn fila(mostrar_operador: bool, mostrar_horarios: bool) -> FilaPublica {
        FilaPublica {
            folio: "TN-1".to_owned(),
            economico: "101".to_owned(),
            estado: "en_curso".to_owned(),
            con_retraso: true,
            mostrar_operador,
            mostrar_horarios,
            mostrar_mapa: true,
            operador_nombre: Some("Juan Pérez".to_owned()),
            tramos: json!([{
                "tramo_numero": 1, "estado": "en_curso", "ruta": "León → Querétaro", "origen": "Patio León",
                "lugar_carga": "Silao", "destino": "Querétaro",
                "salida_patio": "2026-12-11T06:00:00-06:00",
                "cita_carga": "2026-12-11T07:00:00-06:00",
                "salida_carga": "2026-12-11T08:00:00-06:00",
                "descarga_programada": "2026-12-11T14:00:00-06:00",
                "salida_patio_real": "2026-12-11T06:30:00-06:00",
                "cita_carga_real": null, "salida_carga_real": null,
                "descarga_real": "2026-12-11T15:30:00-06:00",
                "requiere_regreso_origen": false, "regreso_origen_programado": null
            }]),
        }
    }

    #[test]
    fn r7_sin_permisos_no_salden_operador_ni_horarios() {
        let vista = armar(fila(false, false)).unwrap();
        assert_eq!(vista.operador, None);
        assert_eq!(vista.tramos[0].horarios, None);
        assert_eq!(vista.tramos[0].origen.as_deref(), Some("Patio León"));
    }

    #[test]
    fn r12_el_permiso_del_mapa_no_cambia_al_armar_la_vista() {
        for mapa in [false, true] {
            let mut fila = fila(true, true);
            fila.mostrar_mapa = mapa;
            assert_eq!(armar(fila).unwrap().mostrar_mapa, mapa);
        }
    }

    #[test]
    fn r12_el_mapa_se_busca_solo_con_permiso_y_en_curso() {
        for (mapa, estado, esperado) in [
            (true, "en_curso", true),
            (false, "en_curso", false),
            (true, "planificado", false),
            (true, "completado", false),
            (true, "cancelado", false),
        ] {
            let mut fila = fila(true, true);
            fila.mostrar_mapa = mapa;
            fila.estado = estado.to_owned();
            assert_eq!(
                lleva_mapa(&armar(fila).unwrap()),
                esperado,
                "{mapa} {estado}"
            );
        }
    }

    #[test]
    fn r7_tramo_en_curso_sigue_la_regla_de_mis_viajes_aun_sin_horarios() {
        // Sin mostrar_horarios el estado igual llega (es interno) y la regla
        // aplica: en curso primero, luego primer pendiente, luego el último.
        let con_estados = |estados: &[&str]| {
            let mut fila = fila(false, false);
            fila.tramos = json!(
                estados
                    .iter()
                    .enumerate()
                    .map(|(i, estado)| json!({
                        "tramo_numero": i + 1,
                        "estado": estado,
                        "origen": "Patio León",
                        "destino": "Patio Querétaro",
                    }))
                    .collect::<Vec<_>>()
            );
            fila
        };
        assert_eq!(
            armar(con_estados(&["pendiente", "en_curso", "pendiente"]))
                .unwrap()
                .tramo_en_curso,
            Some(2)
        );
        assert_eq!(
            armar(con_estados(&["completado", "pendiente", "pendiente"]))
                .unwrap()
                .tramo_en_curso,
            Some(2)
        );
        assert_eq!(
            armar(con_estados(&["completado", "cancelado"]))
                .unwrap()
                .tramo_en_curso,
            Some(2)
        );
        assert_eq!(armar(con_estados(&[])).unwrap().tramo_en_curso, None);
        // El permiso de mapa viaja tal cual, sin horarios.
        let vista = armar(con_estados(&["en_curso"])).unwrap();
        assert!(vista.mostrar_mapa);
        assert_eq!(vista.tramos[0].horarios, None);
    }

    #[test]
    fn r7_con_permisos_sale_operador_y_horarios_con_diferencia() {
        let vista = armar(fila(true, true)).unwrap();
        assert_eq!(vista.operador.as_deref(), Some("Juan Pérez"));
        let horarios = vista.tramos[0].horarios.as_ref().unwrap();
        assert_eq!(horarios.diferencia_descarga_minutos, Some(90));
        assert_eq!(horarios.cita_carga_real, None);
    }
}

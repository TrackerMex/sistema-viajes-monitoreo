//! DOMAIN: cálculo de informes del periodo (migracion-importar-informes,
//! R17–R20): clasificación de tramos en las cinco categorías, validación GPS
//! de informe y tipos de incidencia. Puro, sin SQL: quien llama aporta los
//! instantes en segundos unix y el `gps_estado` tal como salió de la base.
//!
//! La clasificación GPS es el puerto fiel de `getInformeGps`/`_getGpsResumen`
//! del JS legado (`legacy/bitacora/src/index.html`): no se infiere de la mera
//! existencia de `gps_timestamp` (duda 8 de la carpeta de la feature).

use serde_json::Value;

use crate::domain::horarios::Instante;

/// Las cinco categorías de un tramo (R18). Cada tramo cae en exactamente una.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum CategoriaTramo {
    ATiempo,
    ConRetraso,
    Cancelado,
    EnCurso,
    Pendiente,
}

impl CategoriaTramo {
    /// El código de la categoría en la API (`categoria`, filtros e indicadores).
    pub fn codigo(self) -> &'static str {
        match self {
            CategoriaTramo::ATiempo => "a_tiempo",
            CategoriaTramo::ConRetraso => "con_retraso",
            CategoriaTramo::EnCurso => "en_ruta",
            CategoriaTramo::Pendiente => "programados",
            CategoriaTramo::Cancelado => "cancelados",
        }
    }

    pub fn texto(self) -> &'static str {
        match self {
            CategoriaTramo::ATiempo => "A tiempo",
            CategoriaTramo::ConRetraso => "Con retraso",
            CategoriaTramo::Cancelado => "Cancelado",
            CategoriaTramo::EnCurso => "En curso",
            CategoriaTramo::Pendiente => "Pendiente",
        }
    }
}

/// Los datos del tramo que la clasificación necesita, ya leídos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TramoParaClasificar {
    pub estado: String,
    pub estado_viaje: String,
    pub descarga_real: Option<Instante>,
    pub descarga_programada: Option<Instante>,
    pub regreso_real: Option<Instante>,
    pub regreso_programado: Option<Instante>,
    pub requiere_regreso: bool,
}

/// Un tramo completado va «Con retraso» solo si algún real comparable
/// (descarga, y regreso cuando se requirió) supera a su programado; el real
/// faltante toma el reloj de cálculo y la diferencia debe ser estrictamente
/// positiva, sin redondear. Un completado conserva su categoría dentro de un
/// viaje cancelado (design §7). La regla `con_retraso` de la 5 solo divide
/// aquí a los completados: aplicada entera marcaría también tramos en curso
/// tardíos y rompería que los cinco conteos sumen el total.
pub fn clasificar_tramo(tramo: &TramoParaClasificar, ahora: Instante) -> CategoriaTramo {
    if tramo.estado == "completado" {
        let tarde = |real: Option<Instante>, programado: Option<Instante>| match programado {
            Some(prog) => real.unwrap_or(ahora) > prog,
            None => false,
        };
        let con_retraso = tarde(tramo.descarga_real, tramo.descarga_programada)
            || (tramo.requiere_regreso && tarde(tramo.regreso_real, tramo.regreso_programado));
        return if con_retraso {
            CategoriaTramo::ConRetraso
        } else {
            CategoriaTramo::ATiempo
        };
    }
    if tramo.estado == "cancelado" || tramo.estado_viaje == "cancelado" {
        return CategoriaTramo::Cancelado;
    }
    if tramo.estado == "en_curso" {
        return CategoriaTramo::EnCurso;
    }
    CategoriaTramo::Pendiente
}

/// Los cinco conteos de R18 y su total.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize)]
pub struct ConteosInforme {
    pub a_tiempo: i64,
    pub con_retraso: i64,
    pub cancelados: i64,
    pub en_curso: i64,
    pub pendientes: i64,
}

impl ConteosInforme {
    pub fn total(&self) -> i64 {
        self.a_tiempo + self.con_retraso + self.cancelados + self.en_curso + self.pendientes
    }

    pub fn sumar(&mut self, categoria: CategoriaTramo) {
        match categoria {
            CategoriaTramo::ATiempo => self.a_tiempo += 1,
            CategoriaTramo::ConRetraso => self.con_retraso += 1,
            CategoriaTramo::Cancelado => self.cancelados += 1,
            CategoriaTramo::EnCurso => self.en_curso += 1,
            CategoriaTramo::Pendiente => self.pendientes += 1,
        }
    }
}

// ---------------------------------------------------------------------------
// Validación GPS de informe (puerto de getInformeGps/_getGpsResumen)
// ---------------------------------------------------------------------------

/// Conceptos GPS que el informe legado revisa, en su orden.
pub const CONCEPTOS_GPS: [&str; 6] = [
    "desactivar_puerta",
    "paro_motor",
    "boton_panico",
    "motor_puerta",
    "camara",
    "ubicacion_correcta",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidacionGps {
    Validado,
    Parcial,
    NoAplica,
    Pendiente,
}

impl ValidacionGps {
    pub fn texto(self) -> &'static str {
        match self {
            ValidacionGps::Validado => "Validado",
            ValidacionGps::Parcial => "Validación parcial",
            ValidacionGps::NoAplica => "No aplica",
            ValidacionGps::Pendiente => "Pendiente de validación",
        }
    }
}

/// El resumen que _getGpsResumen calcula sobre los seis conceptos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResumenGps {
    pub sin_datos: bool,
    pub no_aplica: usize,
    pub aplicables: usize,
    pub validados: usize,
    pub pendientes: usize,
    pub con_validacion: bool,
    pub completo: bool,
}

fn normalizar_clave_gps(clave: &str) -> String {
    match clave {
        "desactivar_puertas" => "desactivar_puerta".to_string(),
        "paro_motor_puerta" => "motor_puerta".to_string(),
        "camaras" => "camara".to_string(),
        "ubicacion" => "ubicacion_correcta".to_string(),
        otra => otra.to_string(),
    }
}

fn estado_valido(valor: &str) -> bool {
    matches!(valor, "ok" | "pending" | "na")
}

/// Puerto de `_parseGpsEstado`: acepta el texto JSON tal como lo guarda la
/// base (objeto de clave→estado, arreglo de `{key, status|ok}` o arreglo
/// legado de strings, que marca `__legacySelectedOnly`). Devuelve los
/// estados por concepto (solo los seis conocidos cuentan para el resumen,
/// igual que en el JS, que filtra por GPS_ITEMS) y si era la forma legada
/// de solo seleccionados.
fn parsear_gps(crudo: Option<&str>) -> (Vec<Option<&'static str>>, bool) {
    let mut por_concepto: Vec<Option<&'static str>> = vec![None; CONCEPTOS_GPS.len()];
    let mut legacy = false;
    let Some(texto) = crudo.map(str::trim).filter(|t| !t.is_empty()) else {
        return (por_concepto, legacy);
    };
    let Ok(valor) = serde_json::from_str::<Value>(texto) else {
        return (por_concepto, legacy);
    };
    let anotar = |clave: &str, estado: &'static str, mapa: &mut Vec<Option<&'static str>>| {
        let clave = normalizar_clave_gps(clave);
        if let Some(pos) = CONCEPTOS_GPS.iter().position(|c| *c == clave) {
            mapa[pos] = Some(estado);
        }
    };
    match &valor {
        Value::Array(items) => {
            for item in items {
                match item {
                    Value::String(nombre) => {
                        legacy = true;
                        anotar(nombre, "ok", &mut por_concepto);
                    }
                    Value::Object(obj) => {
                        let Some(clave) = obj.get("key").and_then(Value::as_str) else {
                            continue;
                        };
                        let estado = obj
                            .get("status")
                            .and_then(Value::as_str)
                            .filter(|s| estado_valido(s))
                            .map(|s| match s {
                                "ok" => "ok",
                                "na" => "na",
                                _ => "pending",
                            })
                            .unwrap_or(
                                if obj.get("ok").and_then(Value::as_bool).unwrap_or(false) {
                                    "ok"
                                } else {
                                    "pending"
                                },
                            );
                        anotar(clave, estado, &mut por_concepto);
                    }
                    _ => {}
                }
            }
        }
        Value::Object(obj) => {
            for (clave, estado) in obj {
                if let Some(s) = estado.as_str().filter(|s| estado_valido(s)) {
                    let estado: &'static str = match s {
                        "ok" => "ok",
                        "na" => "na",
                        _ => "pending",
                    };
                    anotar(clave, estado, &mut por_concepto);
                }
            }
        }
        _ => {}
    }
    (por_concepto, legacy)
}

/// Puerto de `_getGpsResumen` sobre el `gps_estado` crudo de la base.
pub fn resumen_gps(crudo: Option<&str>) -> ResumenGps {
    let (por_concepto, legacy) = parsear_gps(crudo);
    let sin_datos = por_concepto.iter().all(Option::is_none);
    let no_aplica = if legacy {
        0
    } else {
        por_concepto.iter().filter(|e| **e == Some("na")).count()
    };
    let aplicables = por_concepto
        .iter()
        .filter(|e| {
            if legacy {
                **e == Some("ok")
            } else {
                **e != Some("na") && e.is_some()
            }
        })
        .count();
    let validados = por_concepto.iter().filter(|e| **e == Some("ok")).count();
    let pendientes = aplicables - validados.min(aplicables);
    ResumenGps {
        sin_datos,
        no_aplica,
        aplicables,
        validados,
        pendientes,
        con_validacion: !sin_datos && validados > 0,
        completo: !sin_datos && aplicables > 0 && pendientes == 0,
    }
}

/// Puerto de la decisión de `getInformeGps`: completo → Validado; con alguna
/// validación → parcial; sin datos aplicables (y habiendo datos) → No aplica;
/// el resto → Pendiente. La existencia de `gps_timestamp` no decide nada:
/// quien llama pasa el resumen y, si el tramo no trae fecha de validación,
/// la nota es la del legado («Sin fecha de validación» solo con datos y sin
/// fecha, nunca presentado como validado sin validar).
pub fn clasificar_gps(resumen: &ResumenGps) -> ValidacionGps {
    if resumen.completo {
        ValidacionGps::Validado
    } else if resumen.con_validacion {
        ValidacionGps::Parcial
    } else if !resumen.sin_datos && resumen.aplicables == 0 {
        ValidacionGps::NoAplica
    } else {
        ValidacionGps::Pendiente
    }
}

// ---------------------------------------------------------------------------
// Tipos de incidencia (R20, puerto de agruparIncidenciasKpis)
// ---------------------------------------------------------------------------

/// Catálogo `TIPOS_INCIDENCIA` del legado sin el genérico `otro` (custom):
/// valor → etiqueta.
pub const TIPOS_INCIDENCIA: [(&str, &str); 20] = [
    ("desconexion_bateria", "Desconexión de batería"),
    ("boton_panico", "Botón de pánico"),
    ("persecucion", "Persecución"),
    ("accidente_vehicular", "Accidente vehicular"),
    ("robo", "Robo / Asalto"),
    ("despacho_no_recibido", "Despacho No Recibido"),
    ("ausencia_actualizacion", "Ausencia de actualización"),
    ("parada_no_autorizada", "Parada no autorizada"),
    (
        "operador_no_contesta",
        "Operador no contesta más de 2 veces",
    ),
    (
        "faltas_transito",
        "Detención por faltas al reglamento de tránsito",
    ),
    ("falla_mecanica", "Falla mecánica"),
    ("ponchadura_llantas", "Ponchadura de llantas"),
    ("cierre_carreteros", "Cierres carreteros"),
    ("condiciones_climatologicas", "Condiciones climatológicas"),
    ("sin_contacto_operador", "Sin contacto con el operador"),
    ("desvio_ruta", "Desvío de ruta"),
    ("vehiculo_sospechoso", "Vehículo sospechoso"),
    ("salida_destiempo", "Salida a destiempo"),
    (
        "desconocimiento_lugar_entrega",
        "Desconocimiento de lugar de entrega",
    ),
    ("mala_actitud_operador", "Mala actitud del Operador"),
];

fn clave_tipo(texto: &str) -> String {
    texto
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// La etiqueta con la que un tipo crudo cuenta en el desglose (R20): recorta
/// y colapsa espacios, compara clave o etiqueta en minúsculas, aplica los
/// dos alias del legado, manda lo vacío a «Sin tipo» y todo lo demás —
/// sufijos `otro: …` y descripciones libres — a «Otro», sin reproducirlos.
pub fn etiqueta_tipo_incidencia(tipo: &str) -> &'static str {
    let limpia = tipo.split_whitespace().collect::<Vec<_>>().join(" ");
    if limpia.is_empty() {
        return "Sin tipo";
    }
    let clave = clave_tipo(&limpia);
    if clave == "otro" || clave.starts_with("otro:") {
        return "Otro";
    }
    match clave.as_str() {
        "accidente vehicular propio" => return "Accidente vehicular",
        "robo o asalto" => return "Robo / Asalto",
        _ => {}
    }
    for (valor, etiqueta) in TIPOS_INCIDENCIA {
        if clave == valor || clave == clave_tipo(etiqueta) {
            return etiqueta;
        }
    }
    "Otro"
}

/// Los estados de viaje que aceptan los filtros de informes y de guardado
/// (los mismos del enum `viajes_estado`): una sola lista para la ruta y
/// para el caso, para que un texto fuera de ella sea 400 y nunca un 22P02.
pub fn estado_de_viaje_valido(estado: &str) -> bool {
    matches!(
        estado,
        "planificado" | "en_curso" | "completado" | "cancelado"
    )
}

#[cfg(test)]
mod pruebas {
    #![allow(clippy::unwrap_used)]
    use super::*;

    const AHORA: Instante = 1_700_000_000;

    fn clasificar(
        estado: &'static str,
        viaje: &'static str,
        descarga_real: Option<Instante>,
        descarga_prog: Option<Instante>,
    ) -> CategoriaTramo {
        clasificar_tramo(
            &TramoParaClasificar {
                estado: estado.to_string(),
                estado_viaje: viaje.to_string(),
                descarga_real,
                descarga_programada: descarga_prog,
                regreso_real: None,
                regreso_programado: None,
                requiere_regreso: false,
            },
            AHORA,
        )
    }

    #[test]
    fn r18_los_cinco_conteos_suman_el_total_y_el_tardio_en_curso_no_es_con_retraso() {
        // Dos completados (uno tardío), un pendiente, uno en curso tardío y
        // uno cancelado: cinco tramos, uno por categoría (design §7).
        let casos = [
            clasificar("completado", "completado", Some(100), Some(200)),
            clasificar("completado", "completado", Some(300), Some(200)),
            clasificar("pendiente", "planificado", None, None),
            clasificar("en_curso", "en_curso", None, Some(100)),
            clasificar("cancelado", "cancelado", None, None),
        ];
        let mut conteos = ConteosInforme::default();
        for categoria in casos {
            conteos.sumar(categoria);
        }
        assert_eq!(conteos.total(), 5);
        assert_eq!(conteos.a_tiempo, 1);
        assert_eq!(conteos.con_retraso, 1);
        assert_eq!(conteos.cancelados, 1);
        assert_eq!(conteos.en_curso, 1);
        assert_eq!(conteos.pendientes, 1);
    }

    #[test]
    fn r18_el_real_igual_al_programado_no_es_retraso_y_el_faltante_usa_el_reloj() {
        assert_eq!(
            clasificar("completado", "completado", Some(200), Some(200)),
            CategoriaTramo::ATiempo
        );
        // Sin descarga real, el reloj de cálculo manda: ya pasó lo programado.
        assert_eq!(
            clasificar("completado", "completado", None, Some(200)),
            CategoriaTramo::ConRetraso
        );
        // El completado conserva su categoría dentro de un viaje cancelado.
        assert_eq!(
            clasificar("completado", "cancelado", Some(300), Some(200)),
            CategoriaTramo::ConRetraso
        );
        // El regreso requerido también divide: descarga a tiempo, regreso tarde.
        let con_regreso = |requiere: bool| TramoParaClasificar {
            estado: "completado".to_string(),
            estado_viaje: "completado".to_string(),
            descarga_real: Some(100),
            descarga_programada: Some(200),
            regreso_real: Some(AHORA),
            regreso_programado: Some(200),
            requiere_regreso: requiere,
        };
        assert_eq!(
            clasificar_tramo(&con_regreso(true), AHORA),
            CategoriaTramo::ConRetraso
        );
        // Sin regreso requerido, el regreso tardío no divide.
        assert_eq!(
            clasificar_tramo(&con_regreso(false), AHORA),
            CategoriaTramo::ATiempo
        );
    }

    #[test]
    fn r19_el_gps_se_clasifica_desde_los_conceptos_no_desde_la_fecha() {
        let completo = resumen_gps(Some(
            r#"{"camara":"ok","boton_panico":"ok","ubicacion_correcta":"na"}"#,
        ));
        assert_eq!(clasificar_gps(&completo), ValidacionGps::Validado);

        let parcial = resumen_gps(Some(r#"{"camara":"ok","boton_panico":"pending"}"#));
        assert_eq!(clasificar_gps(&parcial), ValidacionGps::Parcial);

        let no_aplica = resumen_gps(Some(r#"{"camara":"na","boton_panico":"na"}"#));
        assert_eq!(clasificar_gps(&no_aplica), ValidacionGps::NoAplica);

        let pendiente = resumen_gps(Some(r#"{"camara":"pending"}"#));
        assert_eq!(clasificar_gps(&pendiente), ValidacionGps::Pendiente);
        assert!(!pendiente.sin_datos && pendiente.pendientes == 1);

        // Sin datos: pendiente, nunca validado (la fecha la pone quien llama).
        let sin_datos = resumen_gps(None);
        assert!(sin_datos.sin_datos);
        assert_eq!(clasificar_gps(&sin_datos), ValidacionGps::Pendiente);
    }

    #[test]
    fn r19_la_forma_legada_y_los_aliases_del_gps_clasifican_igual() {
        // Arreglo legado de strings: seleccionados = ok, sin «na» aplicables.
        let legado = resumen_gps(Some(r#"["camara","ubicacion"]"#));
        assert_eq!(clasificar_gps(&legado), ValidacionGps::Validado);

        // Arreglo de objetos con ok/status y claves con alias.
        let objetos = resumen_gps(Some(
            r#"[{"key":"camaras","ok":true},{"key":"paro_motor_puerta","status":"pending"}]"#,
        ));
        assert_eq!(clasificar_gps(&objetos), ValidacionGps::Parcial);
    }

    #[test]
    fn r20_los_tipos_de_incidencia_se_normalizan_como_el_legado() {
        assert_eq!(etiqueta_tipo_incidencia("robo"), "Robo / Asalto");
        assert_eq!(etiqueta_tipo_incidencia(" Robo o Asalto "), "Robo / Asalto");
        assert_eq!(
            etiqueta_tipo_incidencia("ACCIDENTE  VEHICULAR PROPIO"),
            "Accidente vehicular"
        );
        assert_eq!(etiqueta_tipo_incidencia(""), "Sin tipo");
        assert_eq!(etiqueta_tipo_incidencia("  "), "Sin tipo");
        assert_eq!(
            etiqueta_tipo_incidencia("Otro: se poncho una llanta"),
            "Otro"
        );
        assert_eq!(etiqueta_tipo_incidencia("otro"), "Otro");
        assert_eq!(etiqueta_tipo_incidencia("descripcion libre"), "Otro");
        assert_eq!(etiqueta_tipo_incidencia("boton_panico"), "Botón de pánico");
    }
}

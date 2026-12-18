//! DOMAIN: reglas puras de la ventana de corte (migracion-corte).
//!
//! Sin SQL ni relojes: los plazos se comparan contra duraciones que da el
//! procedimiento, el cotejo del inventario compara conjuntos de ids y la
//! conciliación de la reversa compara conjuntos de operaciones. Los
//! instantes llegan ya resueltos; aquí nadie lee la hora del sistema.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

// ── Plazos de la ventana (design §3, R8/R27/R28) ──────────────────────────

/// Minutos máximos desde **T** (inicio de la pausa) hasta decidir seguir.
pub const DECISION_DESDE_T: u64 = 30;
/// Minutos máximos desde **T** hasta abrir la app nueva (**A** ≤ T+40).
pub const APERTURA_DESDE_T: u64 = 40;
/// Minutos de observación desde **A** antes de confirmar la continuidad.
pub const OBSERVACION_DESDE_A: u64 = 60;
/// Minutos desde la primera señal de falla (**F**) para decidir la vuelta.
pub const DECISION_DESDE_F: u64 = 5;
/// Minutos desde **F** para exportar y simular la reversa.
pub const SIMULAR_DESDE_F: u64 = 15;
/// Minutos desde **F** para aplicar y verificar la reversa.
pub const APLICAR_DESDE_F: u64 = 25;
/// Minutos desde **F** para recuperar el servicio (objetivo de vuelta).
pub const RECUPERAR_DESDE_F: u64 = 30;

/// Una etapa del reloj de la ventana y su límite en minutos transcurridos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtapaVentana {
    /// Decisión de seguir (T+30).
    Decision,
    /// Apertura de la app nueva (T+40).
    Apertura,
    /// Cierre de la observación (A+60).
    Observacion,
    /// Decisión de contingencia (F+5).
    ContingenciaDecidir,
    /// Exportar y simular la reversa (F+15).
    ContingenciaSimular,
    /// Aplicar y verificar la reversa (F+25).
    ContingenciaAplicar,
    /// Recuperar el servicio tras la falla (F+30).
    ContingenciaRecuperar,
}

impl EtapaVentana {
    /// Límite de la etapa en minutos transcurridos desde su origen.
    pub fn limite_minutos(self) -> u64 {
        match self {
            EtapaVentana::Decision => DECISION_DESDE_T,
            EtapaVentana::Apertura => APERTURA_DESDE_T,
            EtapaVentana::Observacion => OBSERVACION_DESDE_A,
            EtapaVentana::ContingenciaDecidir => DECISION_DESDE_F,
            EtapaVentana::ContingenciaSimular => SIMULAR_DESDE_F,
            EtapaVentana::ContingenciaAplicar => APLICAR_DESDE_F,
            EtapaVentana::ContingenciaRecuperar => RECUPERAR_DESDE_F,
        }
    }

    /// `true` si la etapa ya venció: transcurrido estrictamente mayor que el
    /// límite. En el minuto exacto del límite aún hay tiempo de resolver.
    pub fn vencio(self, transcurrido: Duration) -> bool {
        transcurrido > Duration::from_secs(self.limite_minutos() * 60)
    }

    /// Minutos que faltan hasta el límite, con saturación a cero.
    pub fn restante(self, transcurrido: Duration) -> Duration {
        Duration::from_secs(self.limite_minutos() * 60).saturating_sub(transcurrido)
    }
}

/// Decisión de la ventana ante los controles y el reloj (R24, R27, R28).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionVentana {
    /// Todos los controles en verde y dentro de plazo: puede seguir.
    Seguir,
    /// Hay un fallo o el plazo venció sin resolución positiva: volver (R28).
    Volver,
    /// Sin autorización registrada: el silencio mantiene la pausa (R8).
    MantenerPausa,
    /// Un control crítico falló y aún no se decidió: se mantiene la pausa y
    /// corre el plazo de contingencia desde la primera señal.
    Contingencia,
}

/// Decide el estado de la ventana. Nunca autoriza seguir con un control en
/// rojo, con evidencia vencida ni sin la aprobación del responsable (R24).
pub fn decidir(
    controles_en_verde: bool,
    plazo_vencido: bool,
    hay_fallo_critico: bool,
    decision_responsable: bool,
) -> DecisionVentana {
    if hay_fallo_critico {
        return DecisionVentana::Contingencia;
    }
    if !controles_en_verde || plazo_vencido {
        return DecisionVentana::Volver;
    }
    if !decision_responsable {
        return DecisionVentana::MantenerPausa;
    }
    DecisionVentana::Seguir
}

// ── Cotejo del inventario de equivalencias (R1/R2) ────────────────────────

/// Resultado de cotejar dos conjuntos de ids de endpoint legacy.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CotejoInventario {
    /// Ids que están en el esperado y no en el comparado.
    pub faltantes: BTreeSet<String>,
    /// Ids que están en el comparado y no en el esperado.
    pub sobrantes: BTreeSet<String>,
    /// Ids repetidos dentro del comparado.
    pub duplicados: BTreeSet<String>,
}

impl CotejoInventario {
    /// `true` solo si los conjuntos son exactamente iguales, sin repetidos.
    pub fn cuadra(&self) -> bool {
        self.faltantes.is_empty() && self.sobrantes.is_empty() && self.duplicados.is_empty()
    }
}

/// Coteja la lista comparada (con posibles repetidos) contra el esperado.
pub fn cotejar_inventario(esperados: &BTreeSet<String>, comparados: &[String]) -> CotejoInventario {
    let mut vistos: BTreeSet<&str> = BTreeSet::new();
    let mut duplicados: BTreeSet<String> = BTreeSet::new();
    for id in comparados {
        if !vistos.insert(id.as_str()) {
            duplicados.insert(id.clone());
        }
    }
    let presentes: BTreeSet<&str> = comparados.iter().map(String::as_str).collect();
    CotejoInventario {
        faltantes: esperados
            .iter()
            .filter(|id| !presentes.contains(id.as_str()))
            .cloned()
            .collect(),
        sobrantes: presentes
            .iter()
            .filter(|id| !esperados.contains(**id))
            .map(|id| (*id).to_owned())
            .collect(),
        duplicados,
    }
}

/// Una resolución por id del acta: equivalente verificado o retiro aprobado.
/// Sin fecha, sin prueba o sin aprobación individual no resuelve (R2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolucionId {
    pub id: String,
    /// `portado` o `retiro`.
    pub clase: &'static str,
    /// Prueba o evidencia que lo acredita (ruta v2, prueba o sustituto).
    pub evidencia: String,
    /// Fecha `AAAA-MM-DD` de la decisión individual.
    pub fecha: String,
    /// Quién la aprobó (humano o leader por delegación).
    pub aprobado_por: String,
}

impl ResolucionId {
    /// `true` si la resolución es completa: clase válida, evidencia, fecha
    /// con forma de calendario y aprobación con nombre. Una aprobación
    /// global («la feature») no acredita ninguna fila (design §1).
    pub fn completa(&self) -> bool {
        let clase_ok = matches!(self.clase, "portado" | "retiro");
        let fecha_ok = crate::domain::fechas::Fecha::desde_texto(&self.fecha).is_some();
        clase_ok
            && !self.evidencia.trim().is_empty()
            && !self.evidencia.starts_with("feature")
            && fecha_ok
            && !self.aprobado_por.trim().is_empty()
    }
}

// ── Conciliación de la reversa (R31/R34) ──────────────────────────────────

/// Resultado de conciliar operaciones confirmadas contra conciliadas.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Conciliacion {
    /// Confirmadas sin destino ni conservación aprobada: bloquea (R34).
    pub sin_destino: BTreeSet<String>,
    /// Conciliadas que no eran confirmadas (duplicadas o inventadas).
    pub de_mas: BTreeSet<String>,
}

impl Conciliacion {
    /// `true` solo con cero operaciones sin destino y cero de más.
    pub fn cuadra(&self) -> bool {
        self.sin_destino.is_empty() && self.de_mas.is_empty()
    }
}

/// Concilia el conjunto de operaciones confirmadas con el de conciliadas.
pub fn conciliar(confirmadas: &BTreeSet<String>, conciliadas: &BTreeSet<String>) -> Conciliacion {
    Conciliacion {
        sin_destino: confirmadas.difference(conciliadas).cloned().collect(),
        de_mas: conciliadas.difference(confirmadas).cloned().collect(),
    }
}

// ── Conversión de instantes a la hora legada (R32) ────────────────────────

/// Convierte un instante RFC 3339 (`…Z` o con desfase `±HH:MM`) a la hora
/// civil legada de desfase fijo `-06:00`, formato `AAAA-MM-DD HH:MM:SS`.
/// Es la misma convención del importador al leer los `DATETIME` legacy.
/// Si el texto no es un instante reconocible se devuelve tal cual.
pub fn instante_a_legado(texto: &str) -> String {
    match parsear_instante(texto) {
        Some(segundos_utc) => formatear_civil(segundos_utc - 6 * 3600),
        None => texto.to_owned(),
    }
}

/// Segundos desde la época de un instante RFC 3339 común. `None` si la forma
/// no es `AAAA-MM-DDTHH:MM:SS` con fracción opcional y `Z`/`±HH:MM` final.
fn parsear_instante(texto: &str) -> Option<i64> {
    let b = texto.as_bytes();
    if b.len() < 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let numero =
        |desde: usize, hasta: usize| -> Option<i64> { texto.get(desde..hasta)?.parse().ok() };
    let anio = numero(0, 4)?;
    let mes = numero(5, 7)?;
    let dia = numero(8, 10)?;
    let hora = numero(11, 13)?;
    let minuto = numero(14, 16)?;
    let segundo = numero(17, 19)?;
    if !(1..=12).contains(&mes) || dia == 0 || dia > 31 || hora > 23 || minuto > 59 || segundo > 60
    {
        return None;
    }
    let mut resto = &texto[19..];
    if let Some(frac) = resto.strip_prefix('.') {
        let corte = frac.find(|c: char| !c.is_ascii_digit())?;
        resto = &frac[corte..];
    }
    let desfase: i64 = if resto == "Z" {
        0
    } else if resto.len() == 6
        && (resto.starts_with('+') || resto.starts_with('-'))
        && resto.as_bytes()[3] == b':'
    {
        let h: i64 = resto[1..3].parse().ok()?;
        let m: i64 = resto[4..6].parse().ok()?;
        let signo = if resto.starts_with('-') { -1 } else { 1 };
        signo * (h * 3600 + m * 60)
    } else {
        return None;
    };
    let dias = dias_desde_civil(anio, mes, dia);
    Some(dias * 86_400 + hora * 3600 + minuto * 60 + segundo - desfase)
}

/// Días desde 1970-01-01 (algoritmo civil de H. Hinnant).
fn dias_desde_civil(anio: i64, mes: i64, dia: i64) -> i64 {
    let mut y = anio;
    if mes <= 2 {
        y -= 1;
    }
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `AAAA-MM-DD HH:MM:SS` para unos segundos desde la época ya en civil.
fn formatear_civil(segundos: i64) -> String {
    let dias = segundos.div_euclid(86_400);
    let resto = segundos.rem_euclid(86_400);
    // Civil desde días (inverso de Hinnant).
    let z = dias + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    if mes <= 2 {
        y += 1;
    }
    format!(
        "{y:04}-{mes:02}-{dia:02} {:02}:{:02}:{:02}",
        resto / 3600,
        (resto % 3600) / 60,
        resto % 60
    )
}

// ── Tablas representables en MariaDB para la reversa (R32/R33) ────────────

/// Orden de aplicación padre→hijo de las tablas que la reversa escribe en
/// MariaDB. Todo lo demás capturado se conserva como anexo en PostgreSQL
/// y no se aplica (R33): credenciales, bitácora, recibos, mensajes, motor.
pub const TABLAS_REVERSA: &[&str] = &[
    "clientes",
    "usuarios",
    "usuario_clientes",
    "unidades",
    "operadores",
    "viajes",
    "despachos",
    "viaje_tramos",
    "seguimiento_despacho",
    "viaje_incidencias",
    "seguimiento_incidencias",
    "contactos",
    "directorio_monitoreo",
    "solicitudes_edicion_tramo",
];

/// `true` si la tabla capturada tiene destino en MariaDB vía reversa.
pub fn esrable_en_mariadb(tabla: &str) -> bool {
    TABLAS_REVERSA.contains(&tabla)
}

/// Imagen final por clave para exportar: para cada (tabla, clave) gana la
/// última captura; si esa es un DELETE la fila no se exporta como alta y
/// sí como baja. Devuelve (altas/actualizaciones, bajas) por tabla.
pub fn imagen_final(
    capturas: &[(String, String, String, Option<serde_json::Value>)],
) -> BTreeMap<String, Vec<serde_json::Value>> {
    let mut por_clave: BTreeMap<(String, String), Option<serde_json::Value>> = BTreeMap::new();
    for (tabla, clave, accion, despues) in capturas {
        let valor = if accion == "DELETE" {
            None
        } else {
            despues.clone()
        };
        por_clave.insert((tabla.clone(), clave.clone()), valor);
    }
    let mut salida: BTreeMap<String, Vec<serde_json::Value>> = BTreeMap::new();
    for ((tabla, _), valor) in por_clave {
        if let Some(fila) = valor {
            salida.entry(tabla).or_default().push(fila);
        }
    }
    salida
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r8_r27_en_el_limite_aun_hay_tiempo_y_un_segundo_despues_vence() {
        let limite = Duration::from_secs(DECISION_DESDE_T * 60);
        assert!(!EtapaVentana::Decision.vencio(limite));
        assert!(EtapaVentana::Decision.vencio(limite + Duration::from_secs(1)));
        assert_eq!(EtapaVentana::Decision.restante(limite), Duration::ZERO);
        assert_eq!(
            EtapaVentana::ContingenciaRecuperar.restante(Duration::from_secs(60)),
            Duration::from_secs(29 * 60)
        );
    }

    #[test]
    fn r24_r28_sin_aprobacion_o_con_fallo_nunca_se_autoriza_seguir() {
        assert_eq!(decidir(true, false, false, true), DecisionVentana::Seguir);
        assert_eq!(
            decidir(true, false, false, false),
            DecisionVentana::MantenerPausa
        );
        assert_eq!(decidir(true, true, false, true), DecisionVentana::Volver);
        assert_eq!(decidir(false, false, false, true), DecisionVentana::Volver);
        assert_eq!(
            decidir(true, false, true, true),
            DecisionVentana::Contingencia
        );
        assert_eq!(
            decidir(false, true, true, false),
            DecisionVentana::Contingencia
        );
    }

    #[test]
    fn r1_el_cotejo_detecta_faltantes_sobrantes_y_duplicados() {
        let esperados: BTreeSet<String> = ["a", "b", "c"].iter().map(|s| s.to_string()).collect();
        let comparados = vec![
            "a".to_string(),
            "b".to_string(),
            "b".to_string(),
            "x".to_string(),
        ];
        let cotejo = cotejar_inventario(&esperados, &comparados);
        assert!(!cotejo.cuadra());
        assert!(cotejo.faltantes.contains("c"));
        assert!(cotejo.sobrantes.contains("x"));
        assert!(cotejo.duplicados.contains("b"));
        let bien = cotejar_inventario(&esperados, &["a".into(), "b".into(), "c".into()]);
        assert!(bien.cuadra());
    }

    #[test]
    fn r2_una_resolucion_sin_fecha_evidencia_o_aprobacion_no_completa() {
        let bien = ResolucionId {
            id: "POST bitacora:src/api/actualizar_fecha_sheets.php".into(),
            clase: "retiro",
            evidencia: "Sustituto XLSX local de admin (16); cero llamadas a Apps Script".into(),
            fecha: "2026-12-17".into(),
            aprobado_por: "leader (delegación 2026-12-16)".into(),
        };
        assert!(bien.completa());
        for mala in [
            ResolucionId {
                fecha: "2026-13-40".into(),
                ..bien.clone()
            },
            ResolucionId {
                evidencia: "feature migracion-corte".into(),
                ..bien.clone()
            },
            ResolucionId {
                evidencia: "  ".into(),
                ..bien.clone()
            },
            ResolucionId {
                aprobado_por: "  ".into(),
                ..bien.clone()
            },
            ResolucionId {
                clase: "pendiente",
                ..bien.clone()
            },
        ] {
            assert!(!mala.completa(), "{mala:?}");
        }
    }

    #[test]
    fn r34_la_conciliacion_exige_igualdad_de_conjuntos() {
        let confirmadas: BTreeSet<String> = ["1", "2", "3"].iter().map(|s| s.to_string()).collect();
        let conciliadas: BTreeSet<String> = ["1", "2"].iter().map(|s| s.to_string()).collect();
        let mal = conciliar(&confirmadas, &conciliadas);
        assert!(!mal.cuadra() && mal.sin_destino.contains("3"));
        let bien = conciliar(&confirmadas, &confirmadas);
        assert!(bien.cuadra());
    }

    #[test]
    fn r32_instante_rfc3339_a_hora_legada_menos_seis() {
        assert_eq!(
            instante_a_legado("2026-12-17T20:00:00Z"),
            "2026-12-17 14:00:00"
        );
        assert_eq!(
            instante_a_legado("2026-12-17T08:30:00-06:00"),
            "2026-12-17 08:30:00"
        );
        assert_eq!(
            instante_a_legado("2026-12-17T01:00:00.500+02:00"),
            "2026-12-16 17:00:00"
        );
        assert_eq!(instante_a_legado("no-es-fecha"), "no-es-fecha");
        assert_eq!(instante_a_legado("2026-12-17"), "2026-12-17");
    }

    #[test]
    fn r31_la_imagen_final_gana_la_ultima_captura_y_el_borrado_no_vuelve() {
        let capturas = vec![
            (
                "viajes".into(),
                "1".into(),
                "INSERT".into(),
                Some(serde_json::json!({"id": 1})),
            ),
            (
                "viajes".into(),
                "1".into(),
                "UPDATE".into(),
                Some(serde_json::json!({"id": 1, "estado": "completado"})),
            ),
            (
                "viajes".into(),
                "2".into(),
                "INSERT".into(),
                Some(serde_json::json!({"id": 2})),
            ),
            ("viajes".into(), "2".into(), "DELETE".into(), None),
        ];
        let imagen = imagen_final(&capturas);
        assert_eq!(imagen["viajes"].len(), 1);
        assert_eq!(imagen["viajes"][0]["estado"], "completado");
    }
}

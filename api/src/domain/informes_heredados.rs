//! Copias heredadas del sistema anterior (migracion-importar-informes,
//! R24): interpreta el `datos_informe` guardado por el PHP sin inventar
//! nada. Se reconocen dos formas de fila: los pares `{v, t}` (viaje y
//! tramo de la API anterior) y las filas planas de la pantalla antigua.
//! Cualquier otra cosa —JSON inválido, claves incompatibles, filas sin
//! identificar— vale «no disponible»: el resumen se conserva, el detalle
//! no se inventa. La pertenencia (que viaje y tramo sean de este informe)
//! la comprueba la capa de datos; aquí solo se extraen las referencias.

use serde_json::Value;

/// Una fila heredada ya interpretada, con su referencia para comprobar
/// pertenencia contra la base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilaHeredada {
    pub viaje_id: i64,
    pub tramo_numero: Option<i64>,
    pub folio: String,
    pub economico: Option<String>,
    pub cliente: Option<String>,
    pub ruta: Option<String>,
    pub origen: Option<String>,
    pub destino: Option<String>,
    pub estado: Option<String>,
    pub salida_patio: Option<String>,
    pub salida_patio_real: Option<String>,
    pub cita_carga: Option<String>,
    pub cita_carga_real: Option<String>,
    pub salida_carga: Option<String>,
    pub salida_carga_real: Option<String>,
    pub descarga_programada: Option<String>,
    pub descarga_real: Option<String>,
    pub requiere_regreso_origen: Option<bool>,
    pub regreso_origen_programado: Option<String>,
    pub regreso_origen_real: Option<String>,
    pub incidencias: Option<i64>,
}

/// Tope de tamaño de una copia legible (design §8): por encima no se
/// interpreta, vale «no disponible» sin gastar memoria en el parseo.
const MAXIMO_COPIA: usize = 16 * 1024 * 1024;

fn texto(objeto: &Value, claves: &[&str]) -> Option<String> {
    for clave in claves {
        if let Some(valor) = objeto.get(*clave).and_then(Value::as_str) {
            let recortado = valor.trim();
            if !recortado.is_empty() {
                return Some(recortado.to_string());
            }
        }
    }
    None
}

fn entero(objeto: &Value, claves: &[&str]) -> Option<i64> {
    claves
        .iter()
        .find_map(|clave| objeto.get(*clave))
        .and_then(|valor| match valor {
            Value::Number(n) => n
                .as_i64()
                .or_else(|| n.as_u64().and_then(|u| i64::try_from(u).ok())),
            Value::String(s) => s.trim().parse::<i64>().ok(),
            _ => None,
        })
        .filter(|n| *n > 0)
}

fn ruta_de(fila: &Value, origen: &Option<String>, destino: &Option<String>) -> Option<String> {
    if let Some(ruta) = texto(fila, &["ruta"]) {
        return Some(ruta);
    }
    match (origen, destino) {
        (Some(o), Some(d)) => Some(format!("{o} → {d}")),
        (Some(o), None) => Some(o.clone()),
        (None, Some(d)) => Some(d.clone()),
        (None, None) => None,
    }
}

fn incidencias_de(fila: &Value) -> Option<i64> {
    match fila.get("incidencias") {
        Some(Value::Array(lista)) => i64::try_from(lista.len()).ok(),
        Some(Value::Number(n)) => n.as_i64().filter(|v| *v >= 0),
        _ => None,
    }
}

/// Las fechas y banderas comunes, de un objeto viaje/tramo o de una fila
/// plana (mismos nombres de campo en los dos esquemas reconocidos).
struct Fechas {
    salida_patio: Option<String>,
    salida_patio_real: Option<String>,
    cita_carga: Option<String>,
    cita_carga_real: Option<String>,
    salida_carga: Option<String>,
    salida_carga_real: Option<String>,
    descarga_programada: Option<String>,
    descarga_real: Option<String>,
    requiere_regreso: Option<bool>,
    regreso_programado: Option<String>,
    regreso_real: Option<String>,
}

fn fechas_de(objeto: &Value) -> Fechas {
    Fechas {
        salida_patio: texto(objeto, &["salida_patio", "salidaPatio"]),
        salida_patio_real: texto(objeto, &["salida_patio_real", "realSalidaPatio"]),
        cita_carga: texto(objeto, &["cita_carga", "citaCarga"]),
        cita_carga_real: texto(objeto, &["cita_carga_real", "realCitaCarga"]),
        salida_carga: texto(objeto, &["salida_carga", "salidaCarga"]),
        salida_carga_real: texto(objeto, &["salida_carga_real", "realSalidaCarga"]),
        descarga_programada: texto(objeto, &["descarga_programada", "descargaProgramada"]),
        descarga_real: texto(objeto, &["descarga_real", "realDescarga"]),
        requiere_regreso: objeto
            .get("requiere_regreso_origen")
            .and_then(Value::as_bool),
        regreso_programado: texto(objeto, &["regreso_origen_programado"]),
        regreso_real: texto(objeto, &["regreso_origen_real"]),
    }
}

#[allow(clippy::too_many_arguments)]
fn fila_desde(
    viaje_id: i64,
    tramo_numero: Option<i64>,
    folio: String,
    economico: Option<String>,
    cliente: Option<String>,
    origen: Option<String>,
    destino: Option<String>,
    estado: Option<String>,
    ruta: Option<String>,
    fechas: Fechas,
    incidencias: Option<i64>,
) -> FilaHeredada {
    FilaHeredada {
        viaje_id,
        tramo_numero,
        folio,
        economico,
        cliente,
        ruta,
        origen,
        destino,
        estado,
        salida_patio: fechas.salida_patio,
        salida_patio_real: fechas.salida_patio_real,
        cita_carga: fechas.cita_carga,
        cita_carga_real: fechas.cita_carga_real,
        salida_carga: fechas.salida_carga,
        salida_carga_real: fechas.salida_carga_real,
        descarga_programada: fechas.descarga_programada,
        descarga_real: fechas.descarga_real,
        requiere_regreso_origen: fechas.requiere_regreso,
        regreso_origen_programado: fechas.regreso_programado,
        regreso_origen_real: fechas.regreso_real,
        incidencias,
    }
}

/// Interpreta la copia heredada. `None` si no hay detalle legible:
/// ausente, vacía, no es una lista, alguna fila no se reconoce o alguna
/// fila no trae la referencia de viaje (y tramo) para comprobarla.
pub fn interpretar(datos: Option<&str>) -> Option<Vec<FilaHeredada>> {
    let crudo = datos?.trim();
    if crudo.is_empty() || crudo.len() > MAXIMO_COPIA {
        return None;
    }
    let valor: Value = serde_json::from_str(crudo).ok()?;
    let lista = valor.as_array()?;
    if lista.is_empty() {
        return None;
    }
    let mut filas = Vec::with_capacity(lista.len());
    for elemento in lista {
        let objeto = elemento.as_object()?;
        // Par {v, t}: viaje y tramo de la API anterior.
        if let (Some(v), Some(t)) = (objeto.get("v"), objeto.get("t")) {
            let viaje_id = entero(v, &["id"])?;
            if !t.is_object() {
                return None;
            }
            let origen = texto(t, &["origen"]);
            let destino = texto(t, &["destino"]);
            filas.push(fila_desde(
                viaje_id,
                entero(t, &["tramo_numero", "numero"]),
                texto(v, &["folio"]).unwrap_or_default(),
                texto(v, &["economico", "unidad"]),
                texto(v, &["cliente_nombre", "cliente"]),
                origen.clone(),
                destino.clone(),
                texto(t, &["estado", "estatus"]),
                ruta_de(t, &origen, &destino),
                fechas_de(t),
                incidencias_de(t),
            ));
            continue;
        }
        // Fila plana: exige viaje y tramo identificables.
        let viaje_id = entero(elemento, &["viaje_id", "viajeId"])?;
        let tramo_numero = entero(elemento, &["tramo_numero", "tramoNumero"])?;
        let origen = texto(elemento, &["origen"]);
        let destino = texto(elemento, &["destino"]);
        filas.push(fila_desde(
            viaje_id,
            Some(tramo_numero),
            texto(elemento, &["folio"]).unwrap_or_default(),
            texto(elemento, &["economico", "unidad"]),
            texto(elemento, &["cliente_nombre", "cliente"]),
            origen.clone(),
            destino.clone(),
            texto(elemento, &["estatus", "estado"]),
            ruta_de(elemento, &origen, &destino),
            fechas_de(elemento),
            incidencias_de(elemento),
        ));
    }
    Some(filas)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod pruebas {
    use super::*;

    #[test]
    fn r24_pares_v_t_y_filas_planas_se_reconocen() {
        let pares = r#"[{"v":{"id":7,"folio":"T-1","economico":"E-1"},"t":{"tramo_numero":2,"origen":"A","destino":"B","estado":"en_curso","incidencias":[{},{}]}}]"#;
        let filas = interpretar(Some(pares)).unwrap();
        assert_eq!(filas[0].viaje_id, 7);
        assert_eq!(filas[0].tramo_numero, Some(2));
        assert_eq!(filas[0].folio, "T-1");
        assert_eq!(filas[0].ruta.as_deref(), Some("A → B"));
        assert_eq!(filas[0].incidencias, Some(2));

        let planas = r#"[{"viajeId":8,"tramoNumero":1,"folio":"T-2","unidad":"U-9","estatus":"En ruta","incidencias":2}]"#;
        let filas = interpretar(Some(planas)).unwrap();
        assert_eq!(filas[0].viaje_id, 8);
        assert_eq!(filas[0].economico.as_deref(), Some("U-9"));
        assert_eq!(filas[0].estado.as_deref(), Some("En ruta"));
        assert_eq!(filas[0].incidencias, Some(2));
    }

    #[test]
    fn r24_estructuras_invalidas_no_inventan_filas() {
        for datos in [
            None,
            Some(""),
            Some("no json"),
            Some("{}"),
            Some("[]"),
            Some("[{\" folio\":\"x\"}]"),
            Some("[{\"v\":{\"folio\":\"sin id\"},\"t\":{}}]"),
            Some("[{\"viajeId\":3,\"folio\":\"sin tramo\"}]"),
        ] {
            assert_eq!(interpretar(datos), None, "{datos:?}");
        }
    }
}

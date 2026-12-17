//! APPLICATION: del libro y sus opciones a la revisión de sus filas (R10–R15).
//! La vista previa y la confirmación hacen lo mismo con los mismos datos, y por
//! eso sus huellas se pueden comparar.

use std::collections::BTreeMap;
use std::time::SystemTime;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::cliente_activo;
use crate::casos::viajes::programacion::hoy;
use crate::db::importaciones as db;
use crate::db::sesion::TransaccionDeUsuario;
use crate::domain::fechas::Fecha;
use crate::domain::importaciones::Destino;
use crate::domain::importaciones::celdas::{Fila, convertir};
use crate::domain::importaciones::revision::{self, Contexto, Estado, Revision};
use crate::error::{AppError, Recurso};
use crate::excel::{Seleccion, proceso};

pub struct PlantillaUsada {
    pub id: i64,
    pub version: String,
}

/// Las opciones del envío, ya leídas.
pub struct Importacion {
    pub cliente_id: i64,
    pub hoja: String,
    /// `None`: la detectada. `0`: sin encabezados.
    pub fila_encabezado: Option<u32>,
    /// Dato → encabezado.
    pub mapeo: BTreeMap<Destino, String>,
    /// Dato → columna, donde el encabezado se repite.
    pub columnas: BTreeMap<Destino, u32>,
    /// Solo las filas que empiezan ese día.
    pub dia: Option<Fecha>,
    pub plantilla: Option<PlantillaUsada>,
}

impl Importacion {
    fn dia(&self) -> Option<String> {
        self.dia.map(|dia| dia.to_string())
    }

    fn plantilla(&self) -> Value {
        json!(self.plantilla.as_ref().map(|p| (p.id, &p.version)))
    }

    /// El envío para la huella de su recibo: el archivo y las opciones.
    pub fn cuerpo(&self, huella_del_archivo: &str) -> Value {
        json!({
            "archivo": huella_del_archivo,
            "cliente": self.cliente_id,
            "hoja": self.hoja,
            "fila_encabezado": self.fila_encabezado,
            "mapeo": self.mapeo,
            "columnas": self.columnas,
            "dia": self.dia(),
            "plantilla": self.plantilla(),
        })
    }
}

/// SHA-256 en hexadecimal.
pub fn huella(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Lo que sale del libro, sin consultar la base.
pub struct Analisis {
    pub huella_archivo: String,
    /// De las columnas ya resueltas: el mismo libro con otra selección es otra.
    pub huella_seleccion: String,
    pub hoja: String,
    pub fila_encabezado: u32,
    pub columnas: BTreeMap<Destino, u32>,
    pub fuera_de_fecha: u32,
    /// De 1 a 2 000.
    pub filas: Vec<Fila>,
}

/// Va fuera de la transacción: leer el libro puede tardar segundos.
pub async fn analizar(
    importacion: &Importacion,
    huella_archivo: String,
    libro: &[u8],
) -> Result<Analisis, AppError> {
    let seleccion = Seleccion {
        hoja: importacion.hoja.clone(),
        fila_encabezado: importacion.fila_encabezado,
        mapeo: importacion.mapeo.clone(),
        columnas: importacion.columnas.clone(),
        dia: importacion.dia(),
    };
    let leidas = proceso::filas(seleccion, libro).await?;
    if leidas.filas.is_empty() {
        return Err(AppError::datos(
            "archivo",
            if leidas.fuera_de_fecha > 0 {
                "ninguna fila de la hoja es de esa fecha"
            } else {
                "la hoja no tiene filas con datos"
            },
        ));
    }
    let seleccion = json!({
        "cliente": importacion.cliente_id,
        "hoja": importacion.hoja,
        "fila_encabezado": leidas.fila_encabezado,
        "columnas": leidas.columnas,
        "dia": importacion.dia(),
        "plantilla": importacion.plantilla(),
    });
    Ok(Analisis {
        huella_archivo,
        huella_seleccion: huella(seleccion.to_string().as_bytes()),
        hoja: importacion.hoja.clone(),
        fila_encabezado: leidas.fila_encabezado,
        columnas: leidas.columnas,
        fuera_de_fecha: leidas.fuera_de_fecha,
        filas: leidas
            .filas
            .iter()
            .map(|fila| convertir(fila, leidas.epoca))
            .collect(),
    })
}

/// El cliente sigue activo y la plantilla es la que se leyó.
pub async fn comprobar(
    tx: &mut TransaccionDeUsuario,
    importacion: &Importacion,
) -> Result<(), AppError> {
    cliente_activo(tx, importacion.cliente_id).await?;
    if let Some(plantilla) = &importacion.plantilla {
        let vigente = db::version_de_plantilla(tx, importacion.cliente_id, plantilla.id)
            .await?
            .ok_or(AppError::NoEncontradoDe(Recurso::Plantilla))?;
        if vigente != plantilla.version {
            return Err(AppError::ConflictoDelPortal);
        }
    }
    Ok(())
}

pub struct Revisado {
    pub revision: Revision,
    /// Cambia con el estado de una fila o con la versión de una unidad, un
    /// operador o un viaje que el libro toca.
    pub huella_resultado: String,
}

/// Contra lo que hay ahora, sin bloquear: la vista previa.
pub async fn revisar(
    tx: &mut TransaccionDeUsuario,
    cliente_id: i64,
    filas: &[Fila],
    ahora: SystemTime,
) -> Result<Revisado, AppError> {
    let contexto = db::contexto(tx, cliente_id, filas, hoy(ahora)?).await?;
    Ok(revisado(filas, &contexto))
}

/// Con los bloqueos de los demás escritores ya tomados: la confirmación, en la
/// misma transacción que escribe. `Conflicto` si cambió lo que había que
/// bloquear: se revierte y se repite con otra.
pub async fn revalidar(
    tx: &mut TransaccionDeUsuario,
    cliente_id: i64,
    filas: &[Fila],
    ahora: SystemTime,
) -> Result<Revisado, AppError> {
    let contexto = db::contexto_bloqueado(tx, cliente_id, filas, hoy(ahora)?).await?;
    Ok(revisado(filas, &contexto))
}

fn revisado(filas: &[Fila], contexto: &Contexto) -> Revisado {
    let revision = revision::revisar(filas.to_vec(), contexto);
    let de_las_filas: Vec<Value> = revision
        .filas
        .iter()
        .map(|revisada| {
            let hallazgos: Vec<_> = revisada
                .fila
                .hallazgos
                .iter()
                .map(|h| (h.campo, h.codigo))
                .collect();
            let estado = match revisada.estado {
                Estado::Nueva => "nueva",
                Estado::Omitida => "omitida",
                Estado::ConErrores => "con_errores",
            };
            json!([revisada.fila.numero, estado, hallazgos])
        })
        .collect();
    let version = |id: i64, version: &str| json!([id, version]);
    let resultado = json!({
        "filas": de_las_filas,
        "unidades": contexto.unidades.iter().map(|u| version(u.id, &u.version)).collect::<Vec<_>>(),
        "operadores":
            contexto.operadores.iter().map(|o| version(o.id, &o.version)).collect::<Vec<_>>(),
        "viajes": contexto.viajes.iter().map(|v| version(v.id, &v.version)).collect::<Vec<_>>(),
    });
    Revisado {
        revision,
        huella_resultado: huella(resultado.to_string().as_bytes()),
    }
}

//! Los valores de un libro ya revisado, celda por celda y sin armar rangos.

use std::collections::BTreeMap;
use std::io::Cursor;

use calamine::{DataRef, Reader, Xlsx};

use super::paquete::{self, Hoja};
use super::{
    ColumnaLeida, FallaDeOpcion, FilasLeidas, HojaLeida, Orden, Rechazo, Salida, Seleccion, Tope,
    dia,
};
use crate::domain::importaciones::celdas::{Celda, Epoca, FilaLeida, dia_de_la_fila};
use crate::domain::importaciones::columnas::{Columna, Detector, ORDEN_FIJO, resolver, sugerir};
use crate::domain::importaciones::{MAXIMO_DE_CARACTERES, MAXIMO_DE_FILAS, MAXIMO_DE_VALORES};

type Libro<'a> = Xlsx<Cursor<&'a [u8]>>;
/// Columna desde 1 y su valor, sin celdas vacías.
type CeldasDeFila = Vec<(u32, Celda)>;

/// Revisa el libro entero y contesta la orden.
pub fn leer(orden: &Orden, bytes: &[u8]) -> Result<Salida, Rechazo> {
    let hojas = paquete::revisar(bytes)?;
    let mut libro: Libro<'_> = Xlsx::new(Cursor::new(bytes)).map_err(|_| Rechazo::danado())?;
    let epoca = if libro.has_1904_epoch() {
        Epoca::Desde1904
    } else {
        Epoca::Desde1900
    };
    match orden {
        Orden::Hojas {
            hoja,
            fila_encabezado,
        } => {
            let elegidas: Vec<&Hoja> = match hoja {
                Some(nombre) => vec![buscar(&hojas, nombre)?],
                None => hojas.iter().collect(),
            };
            elegidas
                .into_iter()
                .map(|hoja| inspeccionar(&mut libro, hoja, *fila_encabezado, epoca))
                .collect::<Result<_, _>>()
                .map(Salida::Hojas)
        }
        Orden::Filas(seleccion) => seleccionar(
            &mut libro,
            buscar(&hojas, &seleccion.hoja)?,
            seleccion,
            epoca,
        )
        .map(Salida::Filas),
    }
}

/// El envío llega con los textos recortados; el libro puede tener espacios.
fn buscar<'a>(hojas: &'a [Hoja], nombre: &str) -> Result<&'a Hoja, Rechazo> {
    let mut iguales = hojas.iter().filter(|h| h.nombre.trim() == nombre);
    match (iguales.next(), iguales.next()) {
        (Some(hoja), None) => Ok(hoja),
        _ => Err(Rechazo::Opcion {
            campo: "hoja".to_owned(),
            falla: FallaDeOpcion::SinHoja,
        }),
    }
}

fn convertir(valor: &DataRef<'_>) -> Result<Option<Celda>, Rechazo> {
    let texto = |texto: &str| {
        if texto.len() > MAXIMO_DE_CARACTERES && texto.chars().count() > MAXIMO_DE_CARACTERES {
            return Err(Rechazo::Limite(Tope::Caracteres));
        }
        Ok(Some(Celda::Texto(texto.to_owned())).filter(|celda| !celda.vacia()))
    };
    match valor {
        DataRef::Empty => Ok(None),
        DataRef::String(valor) | DataRef::DateTimeIso(valor) | DataRef::DurationIso(valor) => {
            texto(valor)
        }
        DataRef::SharedString(valor) => texto(valor),
        DataRef::Int(numero) => Ok(Some(Celda::Numero(*numero as f64))),
        DataRef::Float(numero) => Ok(Some(Celda::Numero(*numero))),
        DataRef::Bool(valor) => Ok(Some(Celda::Booleano(*valor))),
        DataRef::DateTime(momento) => Ok(Some(Celda::Fecha(momento.as_f64()))),
        DataRef::Error(_) => Ok(Some(Celda::Error)),
    }
}

/// Entrega cada fila con algún dato, en orden.
fn recorrer(
    libro: &mut Libro<'_>,
    hoja: &Hoja,
    mut ver: impl FnMut(u32, CeldasDeFila) -> Result<(), Rechazo>,
) -> Result<(), Rechazo> {
    let mut lector = libro
        .worksheet_cells_reader(&hoja.nombre)
        .map_err(|_| Rechazo::danado())?;
    let (mut actual, mut celdas) = (0, CeldasDeFila::new());
    while let Some(celda) = lector.next_cell().map_err(|_| Rechazo::danado())? {
        let (fila, columna) = celda.get_position();
        if fila + 1 != actual {
            if !celdas.is_empty() {
                ver(actual, std::mem::take(&mut celdas))?;
            }
            actual = fila + 1;
        }
        if let Some(valor) = convertir(celda.get_value())? {
            celdas.push((columna + 1, valor));
        }
    }
    if celdas.is_empty() {
        Ok(())
    } else {
        ver(actual, celdas)
    }
}

struct Inspeccion {
    fila_encabezado: u32,
    columnas: Vec<Columna>,
    ejemplo: CeldasDeFila,
    filas: u32,
}

/// La fila de encabezados pedida o la detectada, con sus columnas.
fn encabezados(
    libro: &mut Libro<'_>,
    hoja: &Hoja,
    pedida: Option<u32>,
    epoca: Epoca,
) -> Result<Inspeccion, Rechazo> {
    let mut detector = Detector::default();
    let mut con_datos: Vec<u32> = Vec::new();
    let (mut encabezado, mut ejemplo): (Option<(u32, CeldasDeFila)>, Option<CeldasDeFila>) =
        (None, None);
    let mut primera: Option<CeldasDeFila> = None;
    recorrer(libro, hoja, |numero, celdas| {
        con_datos.push(numero);
        if primera.is_none() {
            primera = Some(celdas.clone());
        }
        let es_encabezado = match pedida {
            Some(pedida) => numero == pedida,
            None => {
                let textos: Vec<String> = celdas.iter().map(|(_, c)| c.texto(epoca)).collect();
                detector.ver(numero, textos.iter().map(String::as_str));
                detector.fila() == Some(numero)
            }
        };
        if es_encabezado {
            (encabezado, ejemplo) = (Some((numero, celdas)), None);
        } else if encabezado.is_some() && ejemplo.is_none() {
            ejemplo = Some(celdas);
        }
        Ok(())
    })?;
    if encabezado.is_none() && pedida.is_some_and(|fila| fila > 0) {
        return Err(Rechazo::Opcion {
            campo: "fila_encabezado".to_owned(),
            falla: FallaDeOpcion::SinEncabezados,
        });
    }
    let (fila_encabezado, columnas, ejemplo) = match encabezado {
        Some((fila, celdas)) => (
            fila,
            celdas
                .into_iter()
                .map(|(numero, celda)| Columna {
                    numero,
                    encabezado: celda.texto(epoca),
                })
                .collect(),
            ejemplo,
        ),
        None => (
            0,
            (1..)
                .zip(ORDEN_FIJO)
                .map(|(numero, (_, encabezado))| Columna {
                    numero,
                    encabezado: encabezado.to_owned(),
                })
                .collect(),
            primera,
        ),
    };
    let filas = con_datos.iter().filter(|n| **n > fila_encabezado).count();
    Ok(Inspeccion {
        fila_encabezado,
        columnas,
        ejemplo: ejemplo.unwrap_or_default(),
        filas: u32::try_from(filas).unwrap_or(u32::MAX),
    })
}

fn inspeccionar(
    libro: &mut Libro<'_>,
    hoja: &Hoja,
    fila_encabezado: Option<u32>,
    epoca: Epoca,
) -> Result<HojaLeida, Rechazo> {
    let inspeccion = encabezados(libro, hoja, fila_encabezado, epoca)?;
    let destinos = if inspeccion.fila_encabezado == 0 {
        ORDEN_FIJO
            .iter()
            .map(|(destino, _)| Some(*destino))
            .collect()
    } else {
        sugerir(&inspeccion.columnas)
    };
    let ejemplo: BTreeMap<u32, Celda> = inspeccion.ejemplo.into_iter().collect();
    Ok(HojaLeida {
        nombre: hoja.nombre.trim().to_owned(),
        oculta: hoja.oculta,
        fila_encabezado: inspeccion.fila_encabezado,
        columnas: inspeccion
            .columnas
            .into_iter()
            .zip(destinos)
            .map(|(columna, destino)| ColumnaLeida {
                ejemplo: ejemplo
                    .get(&columna.numero)
                    .map(|celda| celda.texto(epoca))
                    .unwrap_or_default(),
                columna,
                destino,
            })
            .collect(),
        filas: inspeccion.filas,
    })
}

fn seleccionar(
    libro: &mut Libro<'_>,
    hoja: &Hoja,
    seleccion: &Seleccion,
    epoca: Epoca,
) -> Result<FilasLeidas, Rechazo> {
    let inspeccion = encabezados(libro, hoja, seleccion.fila_encabezado, epoca)?;
    let columnas = resolver(&inspeccion.columnas, &seleccion.mapeo, &seleccion.columnas).map_err(
        |(clave, falla)| Rechazo::Opcion {
            campo: format!("mapeo.{clave}"),
            falla: FallaDeOpcion::Mapeo(falla),
        },
    )?;
    let filtro = dia(seleccion.dia.as_ref());
    let (mut filas, mut fuera_de_fecha, mut peso) = (Vec::new(), 0, 0);
    recorrer(libro, hoja, |numero, celdas| {
        if numero <= inspeccion.fila_encabezado {
            return Ok(());
        }
        let mut de_la_fila: BTreeMap<u32, Celda> = celdas.into_iter().collect();
        let fila = FilaLeida {
            numero,
            celdas: columnas
                .iter()
                .filter_map(|(destino, columna)| Some((*destino, de_la_fila.remove(columna)?)))
                .collect(),
        };
        // Sin datos en las columnas elegidas es una fila vacía.
        if fila.celdas.is_empty() {
            return Ok(());
        }
        // Una fecha ilegible se queda en la selección, con su error.
        if let (Some(filtro), Some(dia)) = (filtro, dia_de_la_fila(&fila, epoca))
            && dia != filtro
        {
            fuera_de_fecha += 1;
            return Ok(());
        }
        peso += fila.peso();
        if filas.len() == MAXIMO_DE_FILAS {
            return Err(Rechazo::Limite(Tope::Seleccion));
        }
        if peso > MAXIMO_DE_VALORES {
            return Err(Rechazo::Limite(Tope::Valores));
        }
        filas.push(fila);
        Ok(())
    })?;
    Ok(FilasLeidas {
        fila_encabezado: inspeccion.fila_encabezado,
        columnas,
        epoca,
        filas,
        fuera_de_fecha,
    })
}

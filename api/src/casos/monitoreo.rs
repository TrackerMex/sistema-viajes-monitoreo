//! R10–R16. La transacción pertenece al coordinador de escrituras. Los eventos
//! se insertan junto con el recibo solo después de validar todas las entidades.

use crate::db::{eventos::Evento, monitoreo as db, sesion::TransaccionDeUsuario};
use crate::domain::{
    estados::{self, EstadoTramo, Fallo, Tramo},
    viajes::EstadoViaje,
};
use crate::error::AppError;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const REALES: [&str; 6] = [
    "salida_patio_real",
    "cita_carga_real",
    "salida_carga_real",
    "descarga_real",
    "vacio_real",
    "regreso_origen_real",
];
const GPS: [&str; 6] = [
    "desactivar_puerta",
    "paro_motor",
    "boton_panico",
    "motor_puerta",
    "camara",
    "ubicacion_correcta",
];

fn fallo(error: Fallo) -> AppError {
    match error {
        Fallo::Ausente => AppError::NoEncontrado,
        Fallo::Conflicto => AppError::Conflicto,
        Fallo::SeleccionVacia => AppError::datos("tramos", "selecciona al menos un tramo"),
    }
}

fn campos(cuerpo: &Value, admitidos: &[&str]) -> Result<(), AppError> {
    let mapa = cuerpo
        .as_object()
        .filter(|obj| !obj.is_empty())
        .ok_or_else(|| AppError::datos("cuerpo", "envía al menos un campo"))?;
    if let Some(extra) = mapa.keys().find(|k| !admitidos.contains(&k.as_str())) {
        return Err(AppError::datos(extra, "campo no permitido"));
    }
    Ok(())
}

fn validar_captura(cuerpo: &Value) -> Result<(), AppError> {
    let mut permitidos = REALES.to_vec();
    permitidos.push("operador_monitoreo");
    campos(cuerpo, &permitidos)?;
    for campo in REALES {
        if !cuerpo[campo].is_null() && !cuerpo[campo].as_str().is_some_and(estados::instante_valido)
        {
            return Err(AppError::datos(
                campo,
                "indica fecha y hora con segundos y zona horaria",
            ));
        }
    }
    let geo = &cuerpo["operador_monitoreo"];
    if !geo.is_null()
        && !matches!(
            geo.as_str(),
            Some("GEO-01" | "GEO-02" | "GEO-03" | "GEO-04" | "GEO-05" | "GEO-06")
        )
    {
        return Err(AppError::datos(
            "operador_monitoreo",
            "elige de GEO-01 a GEO-06",
        ));
    }
    Ok(())
}

fn gps(cuerpo: &Value) -> Result<Vec<Value>, AppError> {
    campos(cuerpo, &["gps_estado"])?;
    let invalido = || {
        AppError::datos(
            "gps_estado",
            "indica los seis conceptos con ok, pending o na",
        )
    };
    let estados = cuerpo["gps_estado"]
        .as_object()
        .filter(|e| e.len() == GPS.len())
        .ok_or_else(invalido)?;
    GPS.iter()
        .map(|key| {
            let status = estados
                .get(*key)
                .and_then(Value::as_str)
                .filter(|v| matches!(*v, "ok" | "pending" | "na"))
                .ok_or_else(invalido)?;
            Ok(json!({"key": key,"status":status,"ok":status=="ok"}))
        })
        .collect()
}

fn seleccion(cuerpo: &Value) -> Result<(&str, Vec<i64>), AppError> {
    campos(cuerpo, &["motivo", "tramos"])?;
    let motivo = cuerpo["motivo"]
        .as_str()
        .map(str::trim)
        .filter(|m| (10..=500).contains(&m.chars().count()))
        .ok_or_else(|| AppError::datos("motivo", "escribe de 10 a 500 caracteres"))?;
    let invalido = || AppError::datos("tramos", "indica una lista de ids positivos sin repetir");
    let mut unicos = BTreeSet::new();
    let ids = cuerpo["tramos"]
        .as_array()
        .ok_or_else(invalido)?
        .iter()
        .map(|v| {
            v.as_i64()
                .filter(|i| *i > 0 && unicos.insert(*i))
                .ok_or_else(invalido)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok((motivo, ids))
}

fn estado(cuerpo: &Value) -> Result<&str, AppError> {
    campos(cuerpo, &["estado"])?;
    cuerpo["estado"]
        .as_str()
        .ok_or_else(|| AppError::datos("estado", "elige un estado válido"))
}

fn evento_tramo(viaje_id: i64, t: Tramo, accion: &str, antes: Value, despues: Value) -> Evento {
    Evento {
        accion: accion.into(),
        entidad: "tramo".into(),
        entidad_id: t.id,
        viaje_id,
        tramo_numero: Some(t.numero),
        antes: Some(antes),
        despues: Some(despues),
        motivo: None,
    }
}

async fn registrar_uso(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    t: Tramo,
) -> Result<Option<Evento>, AppError> {
    if !db::marcar_cierre(tx, viaje_id, t.id).await? {
        return Ok(None);
    }
    Ok(db::sumar_uso(tx, viaje_id, t.id).await?.map(|uso| Evento {
        accion: "uso_ruta".into(),
        entidad: "tramo_catalogo".into(),
        entidad_id: uso.id,
        viaje_id,
        tramo_numero: Some(t.numero),
        motivo: None,
        antes: Some(json!({"veces_usada":uso.previo,"ultima_vez_usada":uso.anterior})),
        despues: Some(json!({"veces_usada":uso.usos,"ultima_vez_usada":uso.ultima})),
    }))
}

async fn capturar(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    t: &mut Tramo,
    cuerpo: &Value,
) -> Result<Option<Evento>, AppError> {
    validar_captura(cuerpo)?;
    let Some(c) = db::capturar(tx, viaje, t.id, &cuerpo.to_string()).await? else {
        return Ok(None);
    };
    let antes = serde_json::from_str(&c.antes).map_err(|_| AppError::Interno)?;
    let mut despues: Value = serde_json::from_str(&c.despues).map_err(|_| AppError::Interno)?;
    let destino = estados::por_captura(t.estado, c.cambio_real, c.quedan_reales);
    if t.estado != destino {
        t.estado = destino;
        db::estado_tramo(tx, viaje, *t).await?;
        despues["estado"] = json!(destino.texto());
    }
    Ok(Some(evento_tramo(viaje, *t, "seguimiento", antes, despues)))
}

async fn guardar_gps(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    t: Tramo,
    cuerpo: &Value,
) -> Result<Evento, AppError> {
    let lista = Value::Array(gps(cuerpo)?).to_string();
    let (anterior, hora_anterior, hora) = db::gps(tx, viaje, t.id, &lista).await?;
    Ok(evento_tramo(
        viaje,
        t,
        "gps",
        json!({"id":t.id,"gps_estado":anterior,"gps_timestamp":hora_anterior}),
        json!({"id":t.id,"estado":t.estado.texto(),"gps_estado":lista,"gps_timestamp":hora}),
    ))
}

async fn guardar_estados(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    anteriores: &[Tramo],
    actuales: &[Tramo],
    activado: Option<i64>,
    eventos: &mut Vec<Evento>,
) -> Result<(), AppError> {
    for (previo, t) in anteriores.iter().zip(actuales) {
        if t.estado == previo.estado {
            continue;
        }
        if previo.estado == EstadoTramo::Completado {
            db::marcar_cierre(tx, viaje_id, t.id).await?;
        }
        db::estado_tramo(tx, viaje_id, *t).await?;
        let mut despues = json!({"id":t.id,"estado":t.estado.texto()});
        if Some(t.id) == activado {
            despues["activado"] = json!(true);
        } else if t.estado == EstadoTramo::Completado {
            despues["tramo_activado"] = json!(activado);
        }
        eventos.push(evento_tramo(
            viaje_id,
            *t,
            "estado_tramo",
            json!({"id":t.id,"estado":previo.estado.texto()}),
            despues,
        ));
        if t.estado == EstadoTramo::Completado
            && let Some(uso) = registrar_uso(tx, viaje_id, *t).await?
        {
            eventos.push(uso);
        }
    }
    Ok(())
}

async fn guardar_viaje(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    anterior: EstadoViaje,
    destino: EstadoViaje,
    eventos: &mut Vec<Evento>,
) -> Result<(), AppError> {
    if anterior != destino {
        db::estado_viaje(tx, viaje_id, destino.como_texto()).await?;
        eventos.push(Evento {
            accion: "estado_viaje".into(),
            entidad: "viaje".into(),
            entidad_id: viaje_id,
            viaje_id,
            tramo_numero: None,
            antes: Some(json!({"estado":anterior.como_texto()})),
            despues: Some(json!({"id":viaje_id,"estado":destino.como_texto()})),
            motivo: None,
        });
    }
    Ok(())
}

/// Recibe la transacción con la fase y versión ya validadas. Una operación
/// rechazada aborta también recibos y eventos del resto del conjunto.
pub async fn aplicar(
    tx: &mut TransaccionDeUsuario,
    viaje_id: i64,
    tramo_id: Option<i64>,
    accion: &str,
    cuerpo: &Value,
) -> Result<Vec<Evento>, AppError> {
    let anterior: EstadoViaje = db::viaje(tx, viaje_id)
        .await?
        .ok_or(AppError::NoEncontrado)?
        .parse()
        .map_err(|_| AppError::Interno)?;
    let mut tramos = db::tramos(tx, viaje_id).await?;
    let mut eventos = Vec::new();
    let mut destino = None;
    let mut activado = None;
    let previos = tramos.clone();
    match accion {
        "estadoViaje" => {
            let nuevo = estado(cuerpo)?
                .parse()
                .map_err(|_| AppError::datos("estado", "elige un estado de viaje"))?;
            estados::cambiar_viaje(&mut tramos, anterior, nuevo).map_err(fallo)?;
            destino = Some(nuevo);
        }
        "reaperturas" => {
            let (motivo, ids) = seleccion(cuerpo)?;
            estados::reabrir(&mut tramos, anterior, &ids).map_err(fallo)?;
            let id = db::reapertura(tx, viaje_id, anterior.como_texto(), motivo, &ids).await?;
            eventos.push(Evento {
                accion: "reapertura".into(),
                entidad: "reapertura".into(),
                entidad_id: id,
                viaje_id,
                tramo_numero: None,
                antes: None,
                despues: Some(json!({"id":id,"estado_previo":anterior.como_texto(),"tramos":ids})),
                motivo: Some(motivo.into()),
            });
        }
        "seguimiento" | "gps" | "estadoTramo" => {
            let id = tramo_id.ok_or(AppError::NoEncontrado)?;
            let t = tramos
                .iter_mut()
                .find(|t| t.id == id)
                .ok_or(AppError::NoEncontrado)?;
            if !t.estado.abierto()
                || matches!(anterior, EstadoViaje::Completado | EstadoViaje::Cancelado)
            {
                return Err(AppError::Conflicto);
            }
            if accion == "gps" {
                return Ok(vec![guardar_gps(tx, viaje_id, *t, cuerpo).await?]);
            }
            let antes = t.estado;
            if accion == "seguimiento" {
                eventos.extend(capturar(tx, viaje_id, t, cuerpo).await?);
                if t.estado != antes {
                    guardar_viaje(
                        tx,
                        viaje_id,
                        anterior,
                        estados::agregado(&tramos),
                        &mut eventos,
                    )
                    .await?;
                }
                return Ok(eventos);
            }
            let nuevo = EstadoTramo::leer(estado(cuerpo)?)
                .ok_or_else(|| AppError::datos("estado", "elige un estado de tramo"))?;
            activado = estados::cambiar_tramo(&mut tramos, id, nuevo).map_err(fallo)?;
            if antes == nuevo {
                return Ok(eventos);
            }
        }
        _ => return Err(AppError::NoEncontrado),
    }
    guardar_estados(tx, viaje_id, &previos, &tramos, activado, &mut eventos).await?;
    guardar_viaje(
        tx,
        viaje_id,
        anterior,
        destino.unwrap_or_else(|| estados::agregado(&tramos)),
        &mut eventos,
    )
    .await?;
    Ok(eventos)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r12_seis_conceptos_en_orden_estable_con_ok_derivado() -> Result<(), AppError> {
        let mut cuerpo = json!({"gps_estado": {
            "camara": "na",
            "motor_puerta": "pending",
            "desactivar_puerta": "ok",
            "boton_panico": "na",
            "paro_motor": "pending",
            "ubicacion_correcta": "ok"
        }});
        let lista = gps(&cuerpo)?;
        assert_eq!(
            lista[0],
            json!({"key":"desactivar_puerta","status":"ok","ok":true})
        );
        assert_eq!(lista[4], json!({"key":"camara","status":"na","ok":false}));
        cuerpo["gps_estado"]["camara"] = json!("inventado");
        assert!(gps(&cuerpo).is_err());
        assert!(gps(&json!({"gps_estado":{"camara":"na"}})).is_err());
        assert!(gps(&json!({"gps_estado":{},"gps_timestamp":"2026-01-01T00:00:00Z"})).is_err());
        Ok(())
    }

    #[test]
    fn r10_parches_solo_con_reales_o_geo_validos() {
        for campo in REALES {
            assert!(validar_captura(&json!({campo:null})).is_ok());
            assert!(validar_captura(&json!({campo:"2026-02-30T18:00:00Z"})).is_err());
        }
        for n in 1..=6 {
            assert!(validar_captura(&json!({"operador_monitoreo":format!("GEO-0{n}")})).is_ok());
        }
        for invalido in [
            json!({}),
            json!({"operador_monitoreo":"GEO-07"}),
            json!({"estado":"en_curso"}),
            json!({"salida_patio":null}),
        ] {
            assert!(validar_captura(&invalido).is_err());
        }
    }

    #[test]
    fn r16_motivo_en_caracteres_y_seleccion_sin_duplicados() {
        for largo in [9, 10, 500, 501] {
            let cuerpo = json!({"motivo":"á".repeat(largo),"tramos":[3,8]});
            assert_eq!(seleccion(&cuerpo).is_ok(), (10..=500).contains(&largo));
        }
        assert!(seleccion(&json!({"motivo":"Corregir el cierre","tramos":[1,1]})).is_err());
    }
}

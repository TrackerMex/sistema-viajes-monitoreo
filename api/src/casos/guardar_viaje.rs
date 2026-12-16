//! Un único límite transaccional para guardar seguimiento, cierre o nota.
//! El recibo no guarda el cuerpo original ni el texto de una nota.
use crate::db::{
    eventos::{self, Evento},
    fase, programacion,
    recibos::{self, Recibo},
    sesion::transaccion_de_usuario,
    version,
};
use crate::domain::roles::Usuario;
use crate::error::AppError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgPool;

pub struct Cambio {
    pub viaje: i64,
    pub tramo: Option<i64>,
    pub accion: &'static str,
    pub metodo: &'static str,
    pub version: String,
    pub clave: String,
    pub cuerpo: Value,
}

#[derive(Serialize, Deserialize, utoipa::ToSchema)]
pub struct Efecto {
    pub entidad: String,
    pub entidad_id: i64,
    pub accion: String,
    pub despues: Option<Value>,
}

#[derive(Serialize, Deserialize, utoipa::ToSchema)]
pub struct Resultado {
    pub id: i64,
    pub version: String,
    pub efectos: Vec<Efecto>,
    pub siguiente_tramo_id: Option<i64>,
}

fn nota(id: i64, cuerpo: &Value) -> Result<Evento, AppError> {
    if cuerpo.as_object().is_none_or(|m| m.len() != 1)
        || !cuerpo["texto"]
            .as_str()
            .is_some_and(|s| (1..=4000).contains(&s.chars().count()))
    {
        return Err(AppError::datos(
            "texto",
            "envía únicamente la nota de 1 a 4000 caracteres",
        ));
    }
    Ok(Evento {
        accion: "nota_agregada".to_owned(),
        entidad: "viaje".to_owned(),
        entidad_id: id,
        viaje_id: id,
        tramo_numero: None,
        antes: None,
        despues: Some(cuerpo.clone()),
        motivo: None,
    })
}

pub async fn ejecutar(
    pool: &PgPool,
    usuario: &Usuario,
    cambio: Cambio,
) -> Result<(i16, Resultado), AppError> {
    let Cambio {
        viaje,
        tramo,
        accion,
        metodo,
        version,
        clave,
        cuerpo,
    } = cambio;
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    let recurso = format!(
        "{metodo} /viajes/{viaje}/{}/{accion}",
        tramo.unwrap_or_default()
    );
    let recibo = Recibo::nuevo(usuario.id, clave, &recurso, &version, &cuerpo);
    recibo.reservar(&mut tx).await?;
    programacion::bloquear_viaje(&mut tx, viaje).await?;
    recibos::validar_destino(&mut tx, viaje, tramo).await?;
    if let Some((estado, contenido)) = recibo.anterior(&mut tx).await? {
        let resultado = serde_json::from_str(&contenido).map_err(|_| AppError::Interno)?;
        tx.commit().await?;
        return Ok((estado, resultado));
    }
    if version::viaje(&mut tx, viaje).await?.as_deref() != Some(version.as_str()) {
        return Err(AppError::Conflicto);
    }
    let eventos = if accion == "notas" {
        vec![nota(viaje, &cuerpo)?]
    } else if accion == "incidencias" {
        vec![
            super::incidencias::alta(
                &mut tx,
                viaje,
                tramo.ok_or(AppError::NoEncontrado)?,
                &cuerpo,
            )
            .await?,
        ]
    } else {
        super::monitoreo::aplicar(&mut tx, viaje, tramo, accion, &cuerpo).await?
    };
    if accion == "reaperturas" {
        programacion::comprobar_reapertura(&mut tx, viaje).await?;
    }
    let mut id = tramo.unwrap_or(viaje);
    let operacion = recibos::nueva_operacion(&mut tx).await?;
    let mut efectos = Vec::new();
    let mut siguiente_tramo_id = None;
    for evento in eventos {
        let registrado = eventos::registrar(&mut tx, &operacion, &evento).await?;
        if evento.accion == "nota_agregada" {
            id = registrado;
        }
        if matches!(evento.entidad.as_str(), "reapertura" | "incidencia") {
            id = evento.entidad_id;
        }
        if evento.entidad == "tramo"
            && evento
                .despues
                .as_ref()
                .is_some_and(|d| d["activado"] == true)
        {
            siguiente_tramo_id = Some(evento.entidad_id);
        }
        efectos.push(Efecto {
            entidad: evento.entidad,
            entidad_id: evento.entidad_id,
            accion: evento.accion,
            despues: if matches!(accion, "notas" | "incidencias") {
                None
            } else {
                evento.despues
            },
        });
    }
    let version = version::viaje(&mut tx, viaje)
        .await?
        .ok_or(AppError::NoEncontrado)?;
    let estado = if metodo == "POST" { 201 } else { 200 };
    let respuesta = Resultado {
        id,
        version,
        efectos,
        siguiente_tramo_id,
    };
    let texto = serde_json::to_string(&respuesta).map_err(|_| AppError::Interno)?;
    recibo.confirmar(&mut tx, estado, &texto).await?;
    tx.commit().await?;
    Ok((estado, respuesta))
}

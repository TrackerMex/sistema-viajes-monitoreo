//! R17–R21. El alta forma parte del agregado de viaje. Avanzar o anular
//! comprueba la versión de la incidencia individual y conserva su fuente.
use super::guardar_viaje::{Efecto, Resultado};
use crate::{
    db::{
        eventos::{self, Evento},
        fase,
        incidencias::{self, Captura, Fila},
        recibos::{self, Recibo},
        sesion::{TransaccionDeUsuario, transaccion_de_lectura, transaccion_de_usuario},
    },
    domain::{
        estados::instante_valido,
        incidencias::{Origen, permite_avance},
        paginacion::Paginacion,
        roles::Usuario,
    },
    error::AppError,
};
use serde_json::{Value, json};
use sqlx::PgPool;

pub async fn listar(
    pool: &PgPool,
    usuario: &Usuario,
    origen: Origen,
    filtro: &str,
    pagina: Paginacion,
) -> Result<(Vec<Fila>, i64, i64), AppError> {
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let estados: &[&str] = match filtro {
        "activas" => &["abierta", "en_seguimiento"],
        "abiertas" => &["abierta"],
        "en_seguimiento" => &["en_seguimiento"],
        "resueltas" => &["resuelta"],
        "todas" => &["abierta", "en_seguimiento", "resuelta"],
        _ => {
            return Err(AppError::datos(
                "estado",
                "usa un filtro de incidencias válido",
            ));
        }
    };
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let datos = incidencias::pagina(&mut tx, origen, estados, pagina).await?;
    tx.commit().await?;
    Ok(datos)
}

fn campos(cuerpo: &Value, permitidos: &[&str]) -> Result<(), AppError> {
    let objeto = cuerpo
        .as_object()
        .ok_or_else(|| AppError::datos("cuerpo", "se requiere un objeto JSON"))?;
    if let Some(campo) = objeto.keys().find(|k| !permitidos.contains(&k.as_str())) {
        return Err(AppError::datos(campo, "no se admite en esta operación"));
    }
    Ok(())
}

fn opcional<'a>(
    cuerpo: &'a Value,
    nombre: &str,
    maximo: usize,
) -> Result<Option<&'a str>, AppError> {
    match &cuerpo[nombre] {
        Value::Null => Ok(None),
        Value::String(texto) if texto.is_empty() => Ok(None),
        Value::String(texto) if texto.chars().count() <= maximo => Ok(Some(texto)),
        _ => Err(AppError::datos(
            nombre,
            if nombre == "notas" {
                "debe ser texto de hasta 4000 caracteres"
            } else {
                "debe ser texto de hasta 255 caracteres"
            },
        )),
    }
}

pub(super) async fn alta(
    tx: &mut TransaccionDeUsuario,
    viaje: i64,
    tramo: i64,
    cuerpo: &Value,
) -> Result<Evento, AppError> {
    campos(
        cuerpo,
        &["tipo", "fecha", "severidad", "direccion", "notas"],
    )?;
    let tipo = cuerpo["tipo"]
        .as_str()
        .filter(|s| (1..=120).contains(&s.chars().count()))
        .ok_or_else(|| AppError::datos("tipo", "escribe de 1 a 120 caracteres"))?;
    let fecha = cuerpo["fecha"]
        .as_str()
        .filter(|s| instante_valido(s))
        .ok_or_else(|| {
            AppError::datos(
                "fecha",
                "indica la fecha y hora con segundos y zona horaria",
            )
        })?;
    let severidad = match cuerpo.get("severidad") {
        None => "media",
        Some(Value::String(s)) if matches!(s.as_str(), "alta" | "media" | "baja") => s.as_str(),
        _ => return Err(AppError::datos("severidad", "debe ser alta, media o baja")),
    };
    let captura = Captura {
        tipo,
        fecha,
        severidad,
        direccion: opcional(cuerpo, "direccion", 255)?,
        notas: opcional(cuerpo, "notas", 4000)?,
    };
    let fila = incidencias::alta(tx, viaje, tramo, captura).await?;
    Ok(Evento {
        accion: "registrar_incidencia".into(),
        entidad: "incidencia".into(),
        entidad_id: fila.id,
        viaje_id: viaje,
        tramo_numero: numero(&fila)?,
        antes: None,
        despues: Some(
            json!({"origen":"viaje","tipo":fila.tipo,"fecha":fila.fecha,"severidad":fila.severidad,
            "direccion":fila.direccion,"notas":fila.notas,"estado":fila.estado}),
        ),
        motivo: None,
    })
}

fn numero(fila: &Fila) -> Result<Option<i32>, AppError> {
    fila.tramo_numero
        .map(i32::try_from)
        .transpose()
        .map_err(|_| AppError::Interno)
}

pub struct Cambio {
    pub origen: Origen,
    pub id: i64,
    pub anular: bool,
    pub version: String,
    pub clave: String,
    pub cuerpo: Value,
}

pub async fn guardar(
    pool: &PgPool,
    usuario: &Usuario,
    cambio: Cambio,
) -> Result<(i16, Resultado), AppError> {
    let Cambio {
        origen,
        id,
        anular,
        version,
        clave,
        cuerpo,
    } = cambio;
    if !usuario.rol.es_monitoreo() {
        return Err(AppError::SinPermiso);
    }
    let mut tx = transaccion_de_usuario(pool, usuario).await?;
    fase::confirmar_escritura(&mut tx).await?;
    let (metodo, ruta, accion, codigo) = if anular {
        ("POST", "anulaciones", "anular_incidencia", 201)
    } else {
        ("PUT", "estado", "estado_incidencia", 200)
    };
    let recurso = format!("{metodo} /incidencias/{}/{id}/{ruta}", origen.nombre());
    let recibo = Recibo::nuevo(usuario.id, clave, &recurso, &version, &cuerpo);
    recibo.reservar(&mut tx).await?;
    let actual = incidencias::bloquear(&mut tx, origen, id).await?;
    if let Some((codigo, previo)) = recibo.anterior(&mut tx).await? {
        let resultado = serde_json::from_str(&previo).map_err(|_| AppError::Interno)?;
        tx.commit().await?;
        return Ok((codigo, resultado));
    }
    if actual.anulada || actual.version != version {
        return Err(AppError::Conflicto);
    }
    let (estado, motivo) = if anular {
        campos(&cuerpo, &["motivo"])?;
        let motivo = opcional(&cuerpo, "motivo", 255)?
            .ok_or_else(|| AppError::datos("motivo", "escribe de 1 a 255 caracteres"))?;
        (actual.estado.as_str(), Some(motivo))
    } else {
        campos(&cuerpo, &["estado"])?;
        let estado = cuerpo["estado"]
            .as_str()
            .filter(|s| matches!(*s, "abierta" | "en_seguimiento" | "resuelta"))
            .ok_or_else(|| {
                AppError::datos("estado", "debe ser abierta, en_seguimiento o resuelta")
            })?;
        if !permite_avance(&actual.estado, estado) {
            return Err(AppError::Conflicto);
        }
        (estado, None)
    };
    let nueva = incidencias::cambiar(&mut tx, origen, id, estado, anular).await?;
    let operacion = recibos::nueva_operacion(&mut tx).await?;
    let valores =
        |fila: &Fila| json!({"origen":origen.nombre(),"estado":fila.estado,"anulada":fila.anulada});
    let antes = valores(&actual);
    let despues = valores(&nueva);
    let entidad = if let Some(viaje_id) = actual.viaje_id {
        let evento = Evento {
            accion: accion.into(),
            entidad: "incidencia".into(),
            entidad_id: id,
            viaje_id,
            tramo_numero: numero(&actual)?,
            antes: Some(antes),
            despues: Some(despues.clone()),
            motivo: motivo.map(str::to_owned),
        };
        eventos::registrar(&mut tx, &operacion, &evento).await?;
        evento.entidad
    } else {
        eventos::registrar_en_seguimiento(
            &mut tx, &operacion, id, accion, &antes, &despues, motivo,
        )
        .await?;
        "incidencia_seguimiento".into()
    };
    let resultado = Resultado {
        id,
        version: nueva.version,
        efectos: vec![Efecto {
            accion: accion.into(),
            entidad,
            entidad_id: id,
            despues: Some(despues),
        }],
        siguiente_tramo_id: None,
    };
    let contenido = serde_json::to_string(&resultado).map_err(|_| AppError::Interno)?;
    recibo.confirmar(&mut tx, codigo, &contenido).await?;
    tx.commit().await?;
    Ok((codigo, resultado))
}

//! Lo que se hace con un usuario en Clerk (R19–R21, R24): alta, vínculo,
//! reactivación, correo, clave o baneo, solo lo que cambió. Con `simular`,
//! solo las búsquedas (GET), sin cambiar Clerk ni la base.

use sqlx::PgConnection;

use crate::casos::clerk::{Detencion, Linea, Resultado};
use crate::clerk::backend::{ClienteClerk, ErrorClerk};
use crate::clerk::digest::{digest_bcrypt, huella};
use crate::db;
use crate::db::vinculos::{DatosDeUsuario, UsuarioParaClerk, Vinculo};

/// Error de una llamada con el vínculo ya guardado: un 404 es
/// `vinculo_no_encontrado` (posible instancia equivocada); si Clerk no
/// responde, la corrida se detiene.
fn con_vinculo(error: ErrorClerk) -> Result<Resultado, Detencion> {
    match error {
        ErrorClerk::NoResponde(detalle) => Err(Detencion::ClerkNoResponde(detalle)),
        error if error.es_404() => Ok(Resultado::Error("vinculo_no_encontrado".to_owned())),
        ErrorClerk::Respuesta { estado, code } => Ok(Resultado::Error(format!("{estado} {code}"))),
    }
}

/// Error de una llamada sin vínculo (alta).
fn sin_vinculo(error: ErrorClerk) -> Result<Resultado, Detencion> {
    match error {
        ErrorClerk::NoResponde(detalle) => Err(Detencion::ClerkNoResponde(detalle)),
        ErrorClerk::Respuesta { estado, code } => Ok(Resultado::Error(format!("{estado} {code}"))),
    }
}

fn clave_no_importable() -> Resultado {
    Resultado::Error("clave_no_importable".to_owned())
}

fn mismo_correo(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

pub(super) async fn reconciliar(
    clerk: &ClienteClerk,
    conn: &mut PgConnection,
    usuario: &UsuarioParaClerk,
    simular: bool,
) -> Result<Linea, Detencion> {
    let id = usuario.usuario_id;
    match (&usuario.datos, &usuario.vinculo) {
        (Some(datos), None) if datos.activo => alta(clerk, conn, id, datos, simular).await,
        (Some(datos), Some(vinculo)) if datos.activo => {
            let mut linea = Linea {
                usuario_id: id,
                clerk_id: Some(vinculo.clerk_user_id.clone()),
                resultados: Vec::new(),
            };
            actualizar(clerk, conn, id, datos, vinculo, simular, &mut linea).await?;
            if linea.resultados.is_empty() {
                linea.resultados.push(Resultado::SinCambios);
            }
            Ok(linea)
        }
        (_, Some(vinculo)) => baja(clerk, conn, id, vinculo, simular).await,
        // Inactivo sin vínculo: no está en Clerk.
        (_, None) => Ok(Linea {
            usuario_id: id,
            clerk_id: None,
            resultados: vec![Resultado::SinCambios],
        }),
    }
}

/// Activo sin vínculo: lo busca por `external_id` y lo vincula, o lo crea.
async fn alta(
    clerk: &ClienteClerk,
    conn: &mut PgConnection,
    id: i64,
    datos: &DatosDeUsuario,
    simular: bool,
) -> Result<Linea, Detencion> {
    let mut linea = Linea {
        usuario_id: id,
        clerk_id: None,
        resultados: Vec::new(),
    };
    // R21: un hash que no es bcrypt no llega a Clerk.
    let Some(digest) = digest_bcrypt(&datos.hash) else {
        linea.resultados.push(clave_no_importable());
        return Ok(linea);
    };
    let existente = match clerk.buscar_por_external_id(id).await {
        Ok(existente) => existente,
        Err(error) => {
            linea.resultados.push(sin_vinculo(error)?);
            return Ok(linea);
        }
    };
    match existente {
        Some(existente) => {
            // Lo creó una corrida que se cortó antes de guardar el vínculo
            // (R22): se vincula con lo que tiene Clerk y se pone al día. La
            // huella vacía hace que se envíe la clave.
            linea.clerk_id = Some(existente.id.clone());
            linea.resultados.push(Resultado::Vinculado);
            let vinculo = Vinculo {
                clerk_user_id: existente.id,
                correo_enviado: existente.correo_principal,
                huella_clave: None,
                baneado: existente.baneado,
            };
            if !simular {
                db::vinculos::guardar(conn, id, &vinculo).await?;
            }
            actualizar(clerk, conn, id, datos, &vinculo, simular, &mut linea).await?;
        }
        None if simular => linea.resultados.push(Resultado::Creado),
        None => match clerk.crear(id, &datos.correo, &digest).await {
            Ok(creado) => {
                let vinculo = Vinculo {
                    clerk_user_id: creado.id.clone(),
                    correo_enviado: Some(datos.correo.clone()),
                    huella_clave: Some(huella(&datos.hash)),
                    baneado: false,
                };
                db::vinculos::guardar(conn, id, &vinculo).await?;
                linea.clerk_id = Some(creado.id);
                linea.resultados.push(Resultado::Creado);
            }
            Err(error) => linea.resultados.push(sin_vinculo(error)?),
        },
    }
    Ok(linea)
}

/// Activo con vínculo: reactivación, correo y clave, lo que cambió. Con un
/// error, el vínculo no cambia.
async fn actualizar(
    clerk: &ClienteClerk,
    conn: &mut PgConnection,
    id: i64,
    datos: &DatosDeUsuario,
    vinculo: &Vinculo,
    simular: bool,
    linea: &mut Linea,
) -> Result<(), Detencion> {
    let clerk_id = vinculo.clerk_user_id.as_str();
    let huella_actual = huella(&datos.hash);
    let cambia_clave = vinculo.huella_clave.as_deref() != Some(huella_actual.as_str());
    let digest = digest_bcrypt(&datos.hash);
    if cambia_clave && digest.is_none() {
        linea.resultados.push(clave_no_importable());
        return Ok(());
    }

    let mut nuevo = vinculo.clone();
    let mut hechos = Vec::new();
    if vinculo.baneado {
        if !simular && let Err(error) = clerk.quitar_baneo(clerk_id).await {
            linea.resultados.push(con_vinculo(error)?);
            return Ok(());
        }
        nuevo.baneado = false;
        hechos.push(Resultado::Reactivado);
    }
    let cambia_correo = !vinculo
        .correo_enviado
        .as_deref()
        .is_some_and(|enviado| mismo_correo(enviado, &datos.correo));
    if cambia_correo {
        if !simular && let Err(error) = cambiar_correo(clerk, clerk_id, &datos.correo).await {
            linea.resultados.extend(hechos);
            linea.resultados.push(con_vinculo(error)?);
            return Ok(());
        }
        nuevo.correo_enviado = Some(datos.correo.clone());
        hechos.push(Resultado::CorreoActualizado);
    }
    if cambia_clave && let Some(digest) = digest {
        if !simular && let Err(error) = clerk.cambiar_clave(clerk_id, &digest).await {
            linea.resultados.extend(hechos);
            linea.resultados.push(con_vinculo(error)?);
            return Ok(());
        }
        nuevo.huella_clave = Some(huella_actual);
        hechos.push(Resultado::ClaveActualizada);
    }
    if !simular && !hechos.is_empty() {
        db::vinculos::guardar(conn, id, &nuevo).await?;
    }
    linea.resultados.extend(hechos);
    Ok(())
}

/// El correo nuevo como dirección principal y verificada; las demás se
/// borran.
async fn cambiar_correo(
    clerk: &ClienteClerk,
    clerk_id: &str,
    correo: &str,
) -> Result<(), ErrorClerk> {
    let nuevo = clerk.agregar_correo(clerk_id, correo).await?;
    let usuario = clerk.obtener(clerk_id).await?;
    for (correo_id, _) in usuario.correos {
        if correo_id != nuevo {
            clerk.borrar_correo(&correo_id).await?;
        }
    }
    Ok(())
}

/// Inactivo, o vínculo sin usuario: se banea si no lo estaba.
async fn baja(
    clerk: &ClienteClerk,
    conn: &mut PgConnection,
    id: i64,
    vinculo: &Vinculo,
    simular: bool,
) -> Result<Linea, Detencion> {
    let mut linea = Linea {
        usuario_id: id,
        clerk_id: Some(vinculo.clerk_user_id.clone()),
        resultados: Vec::new(),
    };
    if vinculo.baneado {
        linea.resultados.push(Resultado::SinCambios);
        return Ok(linea);
    }
    if !simular {
        if let Err(error) = clerk.banear(&vinculo.clerk_user_id).await {
            linea.resultados.push(con_vinculo(error)?);
            return Ok(linea);
        }
        let baneado = Vinculo {
            baneado: true,
            ..vinculo.clone()
        };
        db::vinculos::guardar(conn, id, &baneado).await?;
    }
    linea.resultados.push(Resultado::Baneado);
    Ok(linea)
}

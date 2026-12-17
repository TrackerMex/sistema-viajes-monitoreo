//! Contactos de emergencia de un cliente y números de emergencia por estado
//! (specs/migracion-portal-cliente, R38–R41).

use sqlx::PgPool;

use super::{Cambio, Diferencias, Envio};
use crate::db;
use crate::db::contactos::{DatosDeContacto, FilaContacto};
use crate::db::sesion::{TransaccionDeUsuario, transaccion_de_lectura};
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::{AppError, Recurso};

/// Los campos de un contacto que vinieron en el cuerpo. Una lista sustituye
/// a la guardada.
#[derive(Default)]
pub struct CambioDeContacto {
    pub nombre: Option<String>,
    pub cargo: Cambio<String>,
    pub area: Cambio<String>,
    pub prioridad: Cambio<String>,
    pub telefonos: Option<Vec<String>>,
    pub correos: Option<Vec<String>>,
    pub acciones: Cambio<String>,
    pub observaciones: Cambio<String>,
}

pub struct NumeroDeEmergencia {
    pub estado: String,
    pub municipio: String,
    pub telefono: String,
}

pub const NO_ENCONTRADO: AppError = AppError::NoEncontradoDe(Recurso::Contacto);

/// Las partes de un texto con varios teléfonos o correos, como
/// `split_contact_values` de `obtener_directorio_monitoreo.php`.
pub fn partes(texto: Option<&str>) -> Vec<String> {
    texto
        .unwrap_or_default()
        .split(['\n', ',', ';', '|', '/'])
        .map(str::trim)
        .filter(|parte| !parte.is_empty())
        .map(str::to_owned)
        .collect()
}

/// De 7 a 20 caracteres entre dígitos, espacios, `+`, `-`, `(` y `)`, con al
/// menos 7 dígitos (design §2).
pub fn telefono_valido(texto: &str) -> bool {
    (7..=20).contains(&texto.len())
        && texto.bytes().filter(u8::is_ascii_digit).count() >= 7
        && texto
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b' ' | b'+' | b'-' | b'(' | b')'))
}

/// Hasta 254 caracteres, con una sola `@`, sin espacios, con un punto en el
/// dominio (design §2) y sin los separadores con que se guardan varios.
pub fn correo_valido(texto: &str) -> bool {
    let Some((usuario, dominio)) = texto.split_once('@') else {
        return false;
    };
    texto.chars().count() <= 254
        && !usuario.is_empty()
        && !dominio.contains('@')
        && dominio
            .split('.')
            .collect::<Vec<_>>()
            .as_slice()
            .split_last()
            .is_some_and(|(ultimo, resto)| {
                !ultimo.is_empty() && !resto.is_empty() && resto.iter().all(|p| !p.is_empty())
            })
        && !texto
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, ',' | ';' | '|' | '/'))
}

/// Como se guardan: uno por línea; sin ninguno, nulo.
fn unir(lista: &[String]) -> Option<String> {
    (!lista.is_empty()).then(|| lista.join("\n"))
}

/// Vacío si el usuario no puede ver el cliente (R38).
pub async fn listar(
    pool: &PgPool,
    usuario: &Usuario,
    cliente: Option<i64>,
) -> Result<Vec<FilaContacto>, AppError> {
    let clientes = match cliente {
        Some(cliente) => FiltroDeCliente::de_un_cliente(usuario, cliente),
        None => super::sus_clientes(usuario),
    };
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let contactos = db::contactos::activos(&mut tx, cliente, &clientes).await?;
    tx.commit().await?;
    Ok(contactos)
}

async fn leer(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    id: i64,
) -> Result<FilaContacto, AppError> {
    db::contactos::leer(tx, id, &super::sus_clientes(usuario))
        .await?
        .ok_or(NO_ENCONTRADO)
}

/// El contacto como queda con el cambio; 400 si queda sin nombre o sin ningún
/// teléfono ni correo (R39).
fn aplicar(
    actual: Option<&FilaContacto>,
    cambio: CambioDeContacto,
) -> Result<DatosDeContacto, AppError> {
    let guardado =
        |campo: fn(&FilaContacto) -> &Option<String>| actual.and_then(|a| campo(a).clone());
    let datos = DatosDeContacto {
        nombre: cambio
            .nombre
            .or_else(|| actual.map(|a| a.nombre.clone()))
            .filter(|nombre| !nombre.trim().is_empty())
            .ok_or_else(|| AppError::datos("nombre", "es obligatorio"))?,
        cargo: cambio.cargo.unwrap_or_else(|| guardado(|a| &a.cargo)),
        area: cambio.area.unwrap_or_else(|| guardado(|a| &a.area)),
        prioridad: cambio
            .prioridad
            .unwrap_or_else(|| guardado(|a| &a.prioridad)),
        telefonos: cambio
            .telefonos
            .map_or_else(|| guardado(|a| &a.telefonos), |lista| unir(&lista)),
        correos: cambio
            .correos
            .map_or_else(|| guardado(|a| &a.correos), |lista| unir(&lista)),
        acciones: cambio.acciones.unwrap_or_else(|| guardado(|a| &a.acciones)),
        observaciones: cambio
            .observaciones
            .unwrap_or_else(|| guardado(|a| &a.observaciones)),
    };
    if partes(datos.telefonos.as_deref()).is_empty() && partes(datos.correos.as_deref()).is_empty()
    {
        return Err(AppError::datos(
            "telefonos",
            "escribe al menos un teléfono o un correo",
        ));
    }
    Ok(datos)
}

fn diferencias(antes: Option<&FilaContacto>, despues: &DatosDeContacto) -> Diferencias {
    let mut d = Diferencias::default();
    d.campo(
        "nombre",
        antes.map(|a| a.nombre.clone()),
        Some(despues.nombre.clone()),
    );
    for (campo, antes, despues) in [
        ("cargo", antes.map(|a| &a.cargo), &despues.cargo),
        ("area", antes.map(|a| &a.area), &despues.area),
        ("prioridad", antes.map(|a| &a.prioridad), &despues.prioridad),
        ("acciones", antes.map(|a| &a.acciones), &despues.acciones),
        (
            "observaciones",
            antes.map(|a| &a.observaciones),
            &despues.observaciones,
        ),
    ] {
        d.campo(campo, antes.cloned().flatten(), despues.clone());
    }
    d.reservado(
        "telefonos",
        antes.and_then(|a| a.telefonos.as_deref()),
        despues.telefonos.as_deref(),
    );
    d.reservado(
        "correos",
        antes.and_then(|a| a.correos.as_deref()),
        despues.correos.as_deref(),
    );
    d
}

/// R39.
pub async fn crear(
    pool: &PgPool,
    usuario: &Usuario,
    envio: Envio,
    cliente: i64,
    cambio: CambioDeContacto,
) -> Result<FilaContacto, AppError> {
    let datos = aplicar(None, cambio)?;
    let mut tx = super::abrir(pool, usuario).await?;
    super::exigir_cliente(&mut tx, usuario, cliente).await?;
    let (recibo, anterior) =
        super::reservar(&mut tx, usuario, envio, "POST /contactos", cliente).await?;
    if let Some(id) = anterior {
        return leer(&mut tx, usuario, id).await;
    }
    let id = db::contactos::insertar(&mut tx, cliente, &datos).await?;
    let mut d = diferencias(None, &datos);
    d.antes.clear();
    let operacion = super::nueva_operacion(&mut tx).await?;
    d.registrar(
        &mut tx,
        &operacion,
        "contacto",
        "contacto_creado",
        id,
        cliente,
    )
    .await?;
    let creado = leer(&mut tx, usuario, id).await?;
    super::confirmar(tx, &recibo, 201, id).await?;
    Ok(creado)
}

/// Lee un contacto activo, ya con su bloqueo, para que dos cambios a la vez no
/// partan de la misma versión.
async fn leer_para_cambiar(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    id: i64,
    version: &str,
) -> Result<FilaContacto, AppError> {
    db::contactos::bloquear(tx, id).await?;
    let actual = leer(tx, usuario, id).await?;
    if !actual.activo {
        return Err(NO_ENCONTRADO);
    }
    super::comprobar_version(version, &actual.version)?;
    Ok(actual)
}

/// R39. Se guarda por `id`: hacerlo dos veces no duplica el contacto, como le
/// pasaba al PHP con su `legacy_key`.
pub async fn cambiar(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    envio: Envio,
    cambio: CambioDeContacto,
) -> Result<FilaContacto, AppError> {
    let mut tx = super::abrir(pool, usuario).await?;
    let cliente = leer(&mut tx, usuario, id).await?.cliente_id;
    let version = envio.version.clone();
    let operacion = format!("PATCH /contactos/{id}");
    let (recibo, anterior) = super::reservar(&mut tx, usuario, envio, &operacion, cliente).await?;
    if anterior.is_some() {
        return leer(&mut tx, usuario, id).await;
    }
    let actual = leer_para_cambiar(&mut tx, usuario, id, &version).await?;
    let datos = aplicar(Some(&actual), cambio)?;
    let d = diferencias(Some(&actual), &datos);
    if !d.vacias() {
        let clientes = super::sus_clientes(usuario);
        super::exigir_una(db::contactos::actualizar(&mut tx, id, &clientes, &datos).await?)?;
        let operacion = super::nueva_operacion(&mut tx).await?;
        d.registrar(
            &mut tx,
            &operacion,
            "contacto",
            "contacto_cambiado",
            id,
            cliente,
        )
        .await?;
    }
    let guardado = leer(&mut tx, usuario, id).await?;
    super::confirmar(tx, &recibo, 200, id).await?;
    Ok(guardado)
}

/// R40.
pub async fn dar_de_baja(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    envio: Envio,
) -> Result<(), AppError> {
    let mut tx = super::abrir(pool, usuario).await?;
    let cliente = leer(&mut tx, usuario, id).await?.cliente_id;
    let version = envio.version.clone();
    let operacion = format!("DELETE /contactos/{id}");
    let (recibo, anterior) = super::reservar(&mut tx, usuario, envio, &operacion, cliente).await?;
    if anterior.is_some() {
        return Ok(());
    }
    leer_para_cambiar(&mut tx, usuario, id, &version).await?;
    let clientes = super::sus_clientes(usuario);
    super::exigir_una(db::contactos::dar_de_baja(&mut tx, id, &clientes).await?)?;
    let mut d = Diferencias::default();
    d.campo("activo", true, false);
    let operacion = super::nueva_operacion(&mut tx).await?;
    d.registrar(
        &mut tx,
        &operacion,
        "contacto",
        "contacto_baja",
        id,
        cliente,
    )
    .await?;
    super::confirmar(tx, &recibo, 204, id).await
}

/// R41: estado y municipio en mayúsculas, teléfono sin espacios y sin filas
/// vacías, como `obtener_numeros_emergencia.php`. La ruta solo deja pasar a
/// monitoreo.
pub async fn numeros_de_emergencia(
    pool: &PgPool,
    usuario: &Usuario,
) -> Result<Vec<NumeroDeEmergencia>, AppError> {
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let filas = db::contactos::numeros_de_emergencia(&mut tx).await?;
    tx.commit().await?;
    let mayusculas = |texto: Option<String>| texto.unwrap_or_default().trim().to_uppercase();
    Ok(filas
        .into_iter()
        .map(|(estado, municipio, numero)| NumeroDeEmergencia {
            estado: mayusculas(estado),
            municipio: mayusculas(municipio),
            telefono: numero.unwrap_or_default().split_whitespace().collect(),
        })
        .filter(|n| !(n.estado.is_empty() && n.municipio.is_empty() && n.telefono.is_empty()))
        .collect())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn r38_separa_telefonos_y_correos_como_el_php() {
        assert_eq!(
            partes(Some("4775000010; 4775000011 / 4775000012,\n4775000013|")),
            ["4775000010", "4775000011", "4775000012", "4775000013"]
        );
        assert!(partes(Some(" , / ")).is_empty());
        assert!(partes(None).is_empty());
    }

    #[test]
    fn r39_formato_de_telefonos() {
        for bueno in ["4771234", "+52 (477) 555-0199", "477 555 0199"] {
            assert!(telefono_valido(bueno), "{bueno}");
        }
        for malo in [
            "",
            "477123",
            "(477) 12",
            "477555019x",
            "4775550199;",
            "123456789012345678901",
        ] {
            assert!(!telefono_valido(malo), "{malo}");
        }
    }

    #[test]
    fn r39_formato_de_correos() {
        let largo = format!("{}@b.mx", "a".repeat(250));
        for bueno in [
            "ana@b.mx",
            "ana.lopez+x@sub.ejemplo.com",
            "ñandú@ejemplo.mx",
        ] {
            assert!(correo_valido(bueno), "{bueno}");
        }
        for malo in [
            "",
            "ana",
            "@b.mx",
            "ana@",
            "ana@b",
            "ana@.mx",
            "ana@b.",
            "a@b@c.mx",
            "a na@b.mx",
            "ana@b..mx",
            "a,b@c.mx",
            "a/b@c.mx",
            &largo,
        ] {
            assert!(!correo_valido(malo), "{malo}");
        }
    }
}

//! Operadores de un cliente (specs/migracion-portal-cliente, R31–R34).

use sqlx::PgPool;

use super::{Cambio, Diferencias, Envio};
use crate::db;
use crate::db::operadores::FilaOperador;
use crate::db::programacion::bloquear_texto;
use crate::db::sesion::{TransaccionDeUsuario, transaccion_de_lectura};
use crate::domain::roles::Usuario;
use crate::domain::viajes::FiltroDeCliente;
use crate::error::{AppError, Recurso};

pub struct AltaDeOperador {
    pub cliente_id: i64,
    pub nombre: String,
    pub telefonos: Option<String>,
}

#[derive(Default)]
pub struct CambioDeOperador {
    pub nombre: Option<String>,
    pub telefonos: Cambio<String>,
}

pub const NO_ENCONTRADO: AppError = AppError::NoEncontradoDe(Recurso::Operador);

/// Serializa a quienes dejan un nombre en el catálogo del cliente, comparado
/// como en R32 (R10). Va justo después del recibo y antes de los de unidad y
/// operador: nadie más lo toma, así que no se cruza con ellos. Una baja no lo
/// necesita, porque solo libera el nombre, y ninguna ruta reactiva operadores.
async fn bloquear_nombre(
    tx: &mut TransaccionDeUsuario,
    cliente: i64,
    actual: &str,
    nuevo: Option<&str>,
) -> Result<(), AppError> {
    bloquear_texto(tx, "nombre_de_operador", cliente, actual, nuevo).await
}

/// Vacío si el usuario no puede ver el cliente (R31).
pub async fn listar(
    pool: &PgPool,
    usuario: &Usuario,
    cliente: i64,
) -> Result<Vec<FilaOperador>, AppError> {
    let clientes = FiltroDeCliente::de_un_cliente(usuario, cliente);
    let mut tx = transaccion_de_lectura(pool, usuario).await?;
    let operadores = db::operadores::activos_del_cliente(&mut tx, cliente, &clientes).await?;
    tx.commit().await?;
    Ok(operadores)
}

async fn leer(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    id: i64,
) -> Result<FilaOperador, AppError> {
    db::operadores::leer(tx, id, &super::sus_clientes(usuario))
        .await?
        .ok_or(NO_ENCONTRADO)
}

/// R32.
pub async fn crear(
    pool: &PgPool,
    usuario: &Usuario,
    envio: Envio,
    datos: AltaDeOperador,
) -> Result<FilaOperador, AppError> {
    let mut tx = super::abrir(pool, usuario).await?;
    super::exigir_cliente(&mut tx, usuario, datos.cliente_id).await?;
    let (recibo, anterior) = super::reservar(
        &mut tx,
        usuario,
        envio,
        "POST /operadores",
        datos.cliente_id,
    )
    .await?;
    if let Some(id) = anterior {
        return leer(&mut tx, usuario, id).await;
    }
    bloquear_nombre(&mut tx, datos.cliente_id, &datos.nombre, None).await?;
    if db::operadores::nombre_en_uso(&mut tx, datos.cliente_id, &datos.nombre, None).await? {
        return Err(AppError::OperadorRepetido);
    }
    let id = db::operadores::insertar(
        &mut tx,
        datos.cliente_id,
        &datos.nombre,
        datos.telefonos.as_deref(),
    )
    .await
    .map_err(|error| super::repetido(error, AppError::OperadorRepetido))?;
    let mut d = Diferencias::default();
    d.campo("nombre", None, Some(datos.nombre));
    d.reservado("telefonos", None, datos.telefonos.as_deref());
    d.antes.clear();
    let operacion = super::nueva_operacion(&mut tx).await?;
    d.registrar(
        &mut tx,
        &operacion,
        "operador",
        "operador_creado",
        id,
        datos.cliente_id,
    )
    .await?;
    let creado = leer(&mut tx, usuario, id).await?;
    super::confirmar(tx, &recibo, 201, id).await?;
    Ok(creado)
}

/// R33. El nombre nuevo se copia al texto `operador` de sus unidades.
pub async fn cambiar(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    envio: Envio,
    cambio: CambioDeOperador,
) -> Result<FilaOperador, AppError> {
    let clientes = super::sus_clientes(usuario);
    let mut tx = super::abrir(pool, usuario).await?;
    let previo = leer(&mut tx, usuario, id).await?;
    let cliente = previo.cliente_id;
    let version = envio.version.clone();
    let operacion = format!("PATCH /operadores/{id}");
    let (recibo, anterior) = super::reservar(&mut tx, usuario, envio, &operacion, cliente).await?;
    if anterior.is_some() {
        return leer(&mut tx, usuario, id).await;
    }

    if let Some(nombre) = &cambio.nombre {
        bloquear_nombre(&mut tx, cliente, &previo.nombre, Some(nombre)).await?;
    }
    // Las unidades van antes que su operador, como en los demás escritores.
    let ids = |unidades: &[db::unidades::FilaUnidad]| -> Vec<i64> {
        unidades.iter().map(|unidad| unidad.id).collect()
    };
    let previas = ids(&db::unidades::del_operador(&mut tx, id, false, &clientes).await?);
    db::unidades::bloquear(&mut tx, &previas).await?;
    db::operadores::bloquear(&mut tx, &[id]).await?;
    let actual = leer(&mut tx, usuario, id).await?;
    if !actual.activo {
        return Err(NO_ENCONTRADO);
    }
    let unidades = db::unidades::del_operador(&mut tx, id, false, &clientes).await?;
    super::comprobar_version(&version, &actual.version)?;
    if ids(&unidades) != previas {
        return Err(AppError::ConflictoDelPortal);
    }

    let nombre = cambio.nombre.unwrap_or_else(|| actual.nombre.clone());
    let telefonos = cambio.telefonos.unwrap_or_else(|| actual.telefonos.clone());
    let mut d = Diferencias::default();
    d.campo("nombre", actual.nombre.clone(), nombre.clone());
    d.reservado(
        "telefonos",
        actual.telefonos.as_deref(),
        telefonos.as_deref(),
    );
    if !d.vacias() {
        let renombrado = nombre != actual.nombre;
        if renombrado && db::operadores::nombre_en_uso(&mut tx, cliente, &nombre, Some(id)).await? {
            return Err(AppError::OperadorRepetido);
        }
        let filas =
            db::operadores::actualizar(&mut tx, id, &clientes, &nombre, telefonos.as_deref())
                .await
                .map_err(|error| super::repetido(error, AppError::OperadorRepetido))?;
        super::exigir_una(filas)?;
        let operacion = super::nueva_operacion(&mut tx).await?;
        d.registrar(
            &mut tx,
            &operacion,
            "operador",
            "operador_cambiado",
            id,
            cliente,
        )
        .await?;
        for unidad in unidades.into_iter().filter(|_| renombrado) {
            let mut d = Diferencias::default();
            d.campo("operador", unidad.operador, Some(nombre.clone()));
            if d.vacias() {
                continue;
            }
            super::exigir_una(
                db::unidades::copiar_nombre_del_operador(&mut tx, unidad.id, &clientes, &nombre)
                    .await?,
            )?;
            d.registrar(
                &mut tx,
                &operacion,
                "unidad",
                "unidad_cambiada",
                unidad.id,
                cliente,
            )
            .await?;
        }
    }
    let guardado = leer(&mut tx, usuario, id).await?;
    super::confirmar(tx, &recibo, 200, id).await?;
    Ok(guardado)
}

/// R34 (decisión 10).
pub async fn dar_de_baja(
    pool: &PgPool,
    usuario: &Usuario,
    id: i64,
    envio: Envio,
) -> Result<(), AppError> {
    let clientes = super::sus_clientes(usuario);
    let mut tx = super::abrir(pool, usuario).await?;
    let cliente = leer(&mut tx, usuario, id).await?.cliente_id;
    let version = envio.version.clone();
    let operacion = format!("DELETE /operadores/{id}");
    let (recibo, anterior) = super::reservar(&mut tx, usuario, envio, &operacion, cliente).await?;
    if anterior.is_some() {
        return Ok(());
    }
    db::operadores::bloquear(&mut tx, &[id]).await?;
    let actual = leer(&mut tx, usuario, id).await?;
    if !actual.activo {
        return Err(NO_ENCONTRADO);
    }
    super::comprobar_version(&version, &actual.version)?;
    if let Some(unidad) = db::unidades::del_operador(&mut tx, id, true, &clientes)
        .await?
        .into_iter()
        .min_by(|a, b| a.economico.cmp(&b.economico))
    {
        return Err(AppError::OperadorAsignado(unidad.economico));
    }
    super::exigir_una(db::operadores::dar_de_baja(&mut tx, id, &clientes).await?)?;
    let mut d = Diferencias::default();
    d.campo("activo", true, false);
    let operacion = super::nueva_operacion(&mut tx).await?;
    d.registrar(
        &mut tx,
        &operacion,
        "operador",
        "operador_baja",
        id,
        cliente,
    )
    .await?;
    super::confirmar(tx, &recibo, 204, id).await
}

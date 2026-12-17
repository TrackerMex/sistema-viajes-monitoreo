//! El cuerpo de cada escritura, campo por campo (R15). Un campo desconocido,
//! nulo o de otro tipo es un 400. Los errores nombran campos de la operación
//! y su regla; nunca repiten lo que llegó.

use axum::extract::{Path, rejection::PathRejection};
use serde_json::{Map, Value};

use crate::domain::administracion::{
    self as dominio, CambioDeCliente, CambioDeCuenta, ClienteDelAlta, CuentaNueva,
};
use crate::domain::roles::Rol;
use crate::error::AppError;

const NOMBRE: &str = "escribe de 1 a 150 caracteres en un renglón";
const ESTADO: &str = "indica true o false";

struct Campos(Map<String, Value>);

impl Campos {
    fn nuevos(cuerpo: Value, admitidos: &[&str]) -> Result<Self, AppError> {
        match cuerpo {
            Value::Object(campos) if campos.keys().all(|k| admitidos.contains(&k.as_str())) => {
                Ok(Self(campos))
            }
            _ => Err(AppError::datos(
                "cuerpo",
                "hay un campo que no corresponde a esta operación",
            )),
        }
    }

    fn tiene(&self, campo: &str) -> bool {
        self.0.contains_key(campo)
    }

    fn nombre(&self, campo: &str) -> Result<String, AppError> {
        self.0
            .get(campo)
            .and_then(Value::as_str)
            .and_then(dominio::nombre)
            .ok_or_else(|| AppError::datos(campo, NOMBRE))
    }

    fn correo(&self) -> Result<String, AppError> {
        self.0
            .get("correo")
            .and_then(Value::as_str)
            .and_then(dominio::correo)
            .ok_or_else(|| {
                AppError::datos("correo", "escribe un correo válido de hasta 190 caracteres")
            })
    }

    fn activo(&self) -> Result<bool, AppError> {
        self.0
            .get("activo")
            .and_then(Value::as_bool)
            .ok_or_else(|| AppError::datos("activo", ESTADO))
    }

    /// `admin` se reconoce para contestar 409 `reservado_al_operador`.
    fn rol(&self) -> Result<Rol, AppError> {
        self.0
            .get("rol")
            .and_then(Value::as_str)
            .and_then(|rol| rol.parse().ok())
            .ok_or_else(|| {
                AppError::datos("rol", "elige monitorista, cliente_editor o cliente_lector")
            })
    }

    fn id(&self, campo: &str) -> Result<i64, AppError> {
        self.0
            .get(campo)
            .and_then(id)
            .ok_or_else(|| AppError::datos(campo, "elige un cliente del catálogo"))
    }

    /// Un conjunto: ordenado y sin repetidos.
    fn clientes(&self) -> Result<Vec<i64>, AppError> {
        let mut ids: Vec<i64> = self
            .0
            .get("cliente_ids")
            .and_then(Value::as_array)
            .and_then(|lista| lista.iter().map(id).collect())
            .ok_or_else(|| AppError::datos("cliente_ids", "envía una lista de ids de cliente"))?;
        ids.sort_unstable();
        ids.dedup();
        Ok(ids)
    }
}

fn id(valor: &Value) -> Option<i64> {
    valor.as_i64().filter(|id| *id > 0)
}

/// El id de la ruta: entero y positivo.
pub fn id_de_ruta(ruta: Result<Path<i64>, PathRejection>) -> Result<i64, AppError> {
    ruta.ok()
        .map(|Path(id)| id)
        .filter(|id| *id > 0)
        .ok_or_else(|| AppError::datos("id", "debe ser un entero positivo"))
}

pub fn cliente_nuevo(cuerpo: Value) -> Result<String, AppError> {
    Campos::nuevos(cuerpo, &["nombre"])?.nombre("nombre")
}

pub fn cambio_de_cliente(cuerpo: Value) -> Result<CambioDeCliente, AppError> {
    let campos = Campos::nuevos(cuerpo, &["nombre", "activo"])?;
    match (campos.tiene("nombre"), campos.tiene("activo")) {
        (true, false) => Ok(CambioDeCliente::Nombre(campos.nombre("nombre")?)),
        (false, true) => Ok(CambioDeCliente::Activo(campos.activo()?)),
        _ => Err(AppError::datos("cuerpo", "envía solo nombre o solo activo")),
    }
}

pub fn cuenta_nueva(cuerpo: Value) -> Result<CuentaNueva, AppError> {
    let campos = Campos::nuevos(cuerpo, &["nombre", "correo", "rol", "cliente_ids"])?;
    let cuenta = CuentaNueva {
        nombre: campos.nombre("nombre")?,
        correo: campos.correo()?,
        rol: campos.rol()?,
        clientes: campos.clientes()?,
    };
    if cuenta.rol == Rol::Monitorista && !cuenta.clientes.is_empty() {
        return Err(AppError::datos(
            "cliente_ids",
            "un monitorista ve todos los clientes; envía la lista vacía",
        ));
    }
    Ok(cuenta)
}

pub fn cambio_de_cuenta(cuerpo: Value) -> Result<CambioDeCuenta, AppError> {
    let campos = Campos::nuevos(cuerpo, &["nombre", "rol", "activo"])?;
    let ficha = campos.tiene("nombre") || campos.tiene("rol");
    match (ficha, campos.tiene("activo")) {
        (true, false) => Ok(CambioDeCuenta::Ficha {
            nombre: campos
                .tiene("nombre")
                .then(|| campos.nombre("nombre"))
                .transpose()?,
            rol: campos.tiene("rol").then(|| campos.rol()).transpose()?,
        }),
        (false, true) => Ok(CambioDeCuenta::Activo(campos.activo()?)),
        _ => Err(AppError::datos(
            "cuerpo",
            "envía nombre y rol, o solo activo",
        )),
    }
}

pub fn asignacion(cuerpo: Value) -> Result<Vec<i64>, AppError> {
    Campos::nuevos(cuerpo, &["cliente_ids"])?.clientes()
}

pub fn cliente_y_usuario(cuerpo: Value) -> Result<(ClienteDelAlta, CuentaNueva), AppError> {
    let campos = Campos::nuevos(
        cuerpo,
        &["cliente_id", "cliente_nombre", "nombre", "correo", "rol"],
    )?;
    let cliente = match (campos.tiene("cliente_id"), campos.tiene("cliente_nombre")) {
        (true, false) => ClienteDelAlta::Existente(campos.id("cliente_id")?),
        (false, true) => ClienteDelAlta::Nuevo(campos.nombre("cliente_nombre")?),
        _ => {
            return Err(AppError::datos(
                "cliente_id",
                "elige un cliente o escribe cliente_nombre, no los dos",
            ));
        }
    };
    let cuenta = CuentaNueva {
        nombre: campos.nombre("nombre")?,
        correo: campos.correo()?,
        rol: campos.rol()?,
        clientes: Vec::new(),
    };
    if cuenta.rol == Rol::Monitorista {
        return Err(AppError::datos(
            "rol",
            "elige cliente_editor o cliente_lector",
        ));
    }
    Ok((cliente, cuenta))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn r15_rechaza_lo_desconocido_lo_nulo_y_lo_de_otro_tipo_sin_repetirlo() {
        let secreto = "marcador-privado";
        let errores = [
            cliente_nuevo(json!({"nombre": "Uno", secreto: secreto})).unwrap_err(),
            cliente_nuevo(json!({"nombre": null})).unwrap_err(),
            cliente_nuevo(json!({"nombre": [secreto]})).unwrap_err(),
            cambio_de_cliente(json!({"nombre": "Uno", "activo": true})).unwrap_err(),
            cambio_de_cliente(json!({"activo": 1})).unwrap_err(),
            cambio_de_cliente(json!({"activo": "true"})).unwrap_err(),
            cambio_de_cuenta(json!({"nombre": "Uno", "activo": true})).unwrap_err(),
            cambio_de_cuenta(json!({"nombre": "Uno", "rol": null})).unwrap_err(),
            cambio_de_cuenta(json!({"rol": "editor"})).unwrap_err(),
            cambio_de_cuenta(json!({"correo": "x@x.mx"})).unwrap_err(),
            asignacion(json!({"cliente_ids": null})).unwrap_err(),
            asignacion(json!({"cliente_ids": [0]})).unwrap_err(),
            asignacion(json!({"cliente_ids": ["1"]})).unwrap_err(),
            asignacion(json!({"cliente_ids": 1})).unwrap_err(),
            cuenta_nueva(
                json!({"nombre": "Uno", "correo": secreto, "rol": "monitorista",
                                "cliente_ids": []}),
            )
            .unwrap_err(),
            cuenta_nueva(
                json!({"nombre": "Uno", "correo": "x@x.mx", "rol": "monitorista",
                                "cliente_ids": [1]}),
            )
            .unwrap_err(),
            cuenta_nueva(json!({"nombre": "Uno", "correo": "x@x.mx", "rol": "monitorista"}))
                .unwrap_err(),
            cliente_y_usuario(
                json!({"cliente_id": 1, "cliente_nombre": "Dos", "nombre": "Uno",
                                     "correo": "x@x.mx", "rol": "cliente_lector"}),
            )
            .unwrap_err(),
            cliente_y_usuario(json!({"nombre": "Uno", "correo": "x@x.mx",
                                     "rol": "cliente_lector"}))
            .unwrap_err(),
            cliente_y_usuario(json!({"cliente_id": 1, "nombre": "Uno", "correo": "x@x.mx",
                                     "rol": "monitorista"}))
            .unwrap_err(),
        ];
        for error in errores {
            assert_eq!(error.codigo(), "datos_invalidos");
            assert!(!error.mensaje().contains(secreto), "{}", error.mensaje());
        }
    }

    #[test]
    fn r11_los_ids_repetidos_son_un_conjunto() {
        assert_eq!(
            asignacion(json!({"cliente_ids": [2, 1, 2]})).unwrap(),
            [1, 2]
        );
        assert!(asignacion(json!({"cliente_ids": []})).unwrap().is_empty());
    }
}

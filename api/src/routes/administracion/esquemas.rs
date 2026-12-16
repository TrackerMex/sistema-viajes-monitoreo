//! Esquemas de `/api/v2/admin` en el contrato OpenAPI. Los de entrada solo
//! describen el cuerpo: lo valida `entrada` campo por campo.

use serde::Serialize;
use utoipa::ToSchema;

use crate::casos::administracion::crear_cliente_usuario::AltaCombinada;
use crate::casos::administracion::resumen::Resumen;
use crate::db::administracion as db;
use crate::routes::auth::RolEfectivo;

/// Un cliente del catálogo, activo o no (R2).
#[derive(Debug, Serialize, ToSchema)]
pub struct ClienteAdmin {
    pub id: i64,
    pub nombre: String,
    pub slug: String,
    pub activo: bool,
    #[schema(format = DateTime)]
    pub created_at: String,
    pub unidades_activas: i64,
    /// Usuarios con este cliente asignado, también los inactivos.
    pub usuarios_asignados: i64,
    /// Versión opaca de la ficha para `If-Match`.
    pub version: String,
}

impl From<db::Cliente> for ClienteAdmin {
    fn from(c: db::Cliente) -> Self {
        Self {
            id: c.id,
            nombre: c.nombre,
            slug: c.slug,
            activo: c.activo,
            created_at: c.created_at,
            unidades_activas: c.unidades_activas,
            usuarios_asignados: c.usuarios_asignados,
            version: c.version,
        }
    }
}

/// Un cliente asignado a una cuenta, activo o no (R3).
#[derive(Debug, Serialize, ToSchema)]
pub struct ClienteAsignado {
    pub id: i64,
    pub nombre: String,
    pub activo: bool,
}

/// De dónde sale el rol efectivo de una cuenta.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum OrigenDeRol {
    Decision,
    Automatico,
}

/// Por qué una cuenta activa no tiene rol efectivo.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum MotivoDeRevision {
    AdminLegacy,
    EditorLegacy,
    LectorSinClientes,
    RolLegacyCambio,
}

/// Una cuenta del catálogo, activa o no (R3).
#[derive(Debug, Serialize, ToSchema)]
pub struct CuentaAdmin {
    pub id: i64,
    pub nombre: String,
    pub correo: String,
    pub activo: bool,
    #[schema(format = DateTime)]
    pub created_at: String,
    /// Rol efectivo: `null` si la cuenta está inactiva o pendiente de revisión.
    #[schema(value_type = Option<RolEfectivo>, required = true)]
    pub rol: Option<String>,
    #[schema(value_type = Option<OrigenDeRol>, required = true)]
    pub origen: Option<String>,
    #[schema(value_type = Option<MotivoDeRevision>, required = true)]
    pub motivo: Option<String>,
    /// Si tiene vínculo con Clerk. Sin él, la cuenta no puede entrar.
    pub vinculado: bool,
    /// Por nombre, con los inactivos que conserva como historial.
    pub clientes: Vec<ClienteAsignado>,
    /// Versión opaca de la ficha para `If-Match`.
    pub version: String,
}

impl From<db::Cuenta> for CuentaAdmin {
    fn from(c: db::Cuenta) -> Self {
        Self {
            id: c.id,
            nombre: c.nombre,
            correo: c.correo,
            activo: c.activo,
            created_at: c.created_at,
            rol: c.rol,
            origen: c.origen,
            motivo: c.motivo,
            vinculado: c.vinculado,
            clientes: c
                .clientes
                .into_iter()
                .map(|cliente| ClienteAsignado {
                    id: cliente.id,
                    nombre: cliente.nombre,
                    activo: cliente.activo,
                })
                .collect(),
            version: c.version,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct ListaClientesAdmin {
    pub clientes: Vec<ClienteAdmin>,
    /// Si la aplicación acepta escrituras (la misma lectura que `/api/v2/fase`).
    pub escritura_nativa: bool,
}

#[derive(Serialize, ToSchema)]
pub struct ListaCuentasAdmin {
    pub usuarios: Vec<CuentaAdmin>,
    /// Si la aplicación acepta escrituras (la misma lectura que `/api/v2/fase`).
    pub escritura_nativa: bool,
}

#[derive(Serialize, ToSchema)]
pub struct ClienteReciente {
    pub id: i64,
    pub nombre: String,
    pub activo: bool,
    #[schema(format = DateTime)]
    pub created_at: String,
}

#[derive(Serialize, ToSchema)]
pub struct CuentaReciente {
    pub id: i64,
    pub nombre: String,
    pub correo: String,
    #[schema(value_type = Option<RolEfectivo>, required = true)]
    pub rol: Option<String>,
    pub activo: bool,
    #[schema(format = DateTime)]
    pub created_at: String,
}

/// Totales y altas recientes (R4).
#[derive(Serialize, ToSchema)]
pub struct ResumenAdmin {
    pub clientes_activos: i64,
    pub usuarios_activos: i64,
    pub unidades_activas: i64,
    /// Despachos programados para hoy en Ciudad de México, con la papelera.
    pub despachos_hoy: i64,
    /// Hasta cinco, también inactivos.
    pub clientes_recientes: Vec<ClienteReciente>,
    /// Hasta cinco, también inactivos.
    pub usuarios_recientes: Vec<CuentaReciente>,
    /// Si la aplicación acepta escrituras (la misma lectura que `/api/v2/fase`).
    pub escritura_nativa: bool,
}

impl From<Resumen> for ResumenAdmin {
    fn from(r: Resumen) -> Self {
        Self {
            clientes_activos: r.totales.clientes_activos,
            usuarios_activos: r.totales.usuarios_activos,
            unidades_activas: r.totales.unidades_activas,
            despachos_hoy: r.totales.despachos_hoy,
            clientes_recientes: r
                .clientes
                .into_iter()
                .map(|c| ClienteReciente {
                    id: c.id,
                    nombre: c.nombre,
                    activo: c.activo,
                    created_at: c.created_at,
                })
                .collect(),
            usuarios_recientes: r
                .cuentas
                .into_iter()
                .map(|c| CuentaReciente {
                    id: c.id,
                    nombre: c.nombre,
                    correo: c.correo,
                    rol: c.rol,
                    activo: c.activo,
                    created_at: c.created_at,
                })
                .collect(),
            escritura_nativa: r.escritura_nativa,
        }
    }
}

/// Los dos ids del alta combinada (R10).
#[derive(Serialize, ToSchema)]
pub struct AltaClienteUsuario {
    pub cliente_id: i64,
    pub usuario_id: i64,
}

impl From<AltaCombinada> for AltaClienteUsuario {
    fn from(a: AltaCombinada) -> Self {
        Self {
            cliente_id: a.cliente_id,
            usuario_id: a.usuario_id,
        }
    }
}

/// Roles que concede la web. `admin` queda en el canal de operador.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum RolAsignable {
    Monitorista,
    ClienteEditor,
    ClienteLector,
}

/// Roles del alta combinada de cliente y usuario.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum RolDeCliente {
    ClienteEditor,
    ClienteLector,
}

#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ClienteNuevo {
    #[schema(min_length = 1, max_length = 150)]
    pub nombre: String,
}

/// Exactamente uno de los dos campos.
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CambioDeCliente {
    #[schema(min_length = 1, max_length = 150, nullable = false)]
    pub nombre: Option<String>,
    #[schema(nullable = false)]
    pub activo: Option<bool>,
}

#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CuentaNueva {
    #[schema(min_length = 1, max_length = 150)]
    pub nombre: String,
    #[schema(format = Email, max_length = 190)]
    pub correo: String,
    pub rol: RolAsignable,
    /// Al menos un cliente activo para un rol cliente; vacío para `monitorista`.
    pub cliente_ids: Vec<i64>,
}

/// `nombre` y/o `rol`, o solo `activo`.
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CambioDeCuenta {
    #[schema(min_length = 1, max_length = 150, nullable = false)]
    pub nombre: Option<String>,
    #[schema(nullable = false)]
    pub rol: Option<RolAsignable>,
    #[schema(nullable = false)]
    pub activo: Option<bool>,
}

#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AsignacionDeClientes {
    /// El conjunto completo: lo que no está se retira.
    pub cliente_ids: Vec<i64>,
}

/// Exactamente uno de `cliente_id` (activo) o `cliente_nombre` (nuevo).
#[derive(Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ClienteYUsuarioNuevos {
    #[schema(minimum = 1, nullable = false)]
    pub cliente_id: Option<i64>,
    #[schema(min_length = 1, max_length = 150, nullable = false)]
    pub cliente_nombre: Option<String>,
    #[schema(min_length = 1, max_length = 150)]
    pub nombre: String,
    #[schema(format = Email, max_length = 190)]
    pub correo: String,
    pub rol: RolDeCliente,
}

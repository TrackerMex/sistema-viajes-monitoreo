//! DOMAIN: lo que se puede pedir al leer viajes (specs/migracion-lectura-viajes,
//! R5–R15, R19): estados, órdenes, filtros ya validados y el filtro de
//! cliente de cada rol.
//!
//! Reglas que calcula PostgreSQL (fragmentos SQL de `db/viajes.rs`, escritos
//! una sola vez y usados por el listado, el detalle y los KPI):
//!
//! - **Tramo visible:** fuera de la papelera y no `cancelado`; con
//!   `estado=cancelado` o `incluir_cancelados`, también los `cancelado`.
//! - **Viaje visible:** fuera de la papelera, de un cliente activo, con una
//!   unidad activa y con un tramo visible; con `incluir_cancelados`, también
//!   un viaje `cancelado` sin tramos visibles.
//! - **Tramo con retraso** (R10, como `obtener_viajes.php` y
//!   `_calcRetrasoTramo` del PHP): un tramo visible no `cancelado` en que,
//!   con «ahora» del reloj de la API en lugar de cada real que falta,
//!   - está `pendiente` o `en_curso` y el real de `salida_patio` es posterior
//!     a la programada;
//!   - está `en_curso` y el real de `cita_carga` es posterior;
//!   - el real de `descarga_programada` es posterior;
//!   - requiere regreso a origen y el real del regreso es posterior.
//! - **Viaje con retraso:** no `cancelado` y con un tramo con retraso.
//!   **Viaje con incidencias:** con una incidencia en un tramo visible.
//! - **Orden de salida:** la `salida_patio` más temprana de sus tramos
//!   visibles, o su `created_at`.
//! - **Campos internos** (enmienda E3): `operador_monitoreo`, las notas de
//!   las incidencias y las `observaciones` del seguimiento solo los recibe
//!   monitoreo, y solo monitoreo filtra por monitorista.

use std::fmt;
use std::str::FromStr;

use crate::domain::fechas::Fecha;
use crate::domain::paginacion::Paginacion;
use crate::domain::roles::{Rol, Usuario};

/// El rol recibe los campos internos y puede filtrar por monitorista (E3):
/// solo monitoreo. A los roles cliente no les salen en el JSON.
pub fn ve_campos_internos(rol: Rol) -> bool {
    rol.es_monitoreo()
}

/// Un tramo con al menos estos usos en el catálogo es una ruta frecuente
/// (`RUTA_FRECUENTE_MIN_USOS` de `obtener_viajes.php`).
pub const RUTA_FRECUENTE_MIN_USOS: i64 = 5;

/// Estado de un viaje: el texto del enum `viajes_estado` de PostgreSQL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EstadoViaje {
    Planificado,
    EnCurso,
    Completado,
    Cancelado,
}

impl EstadoViaje {
    pub const TODOS: [EstadoViaje; 4] = [
        Self::Planificado,
        Self::EnCurso,
        Self::Completado,
        Self::Cancelado,
    ];

    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Planificado => "planificado",
            Self::EnCurso => "en_curso",
            Self::Completado => "completado",
            Self::Cancelado => "cancelado",
        }
    }
}

/// El texto no es un estado de viaje.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desconocido;

impl FromStr for EstadoViaje {
    type Err = Desconocido;

    fn from_str(texto: &str) -> Result<Self, Desconocido> {
        Self::TODOS
            .into_iter()
            .find(|estado| estado.como_texto() == texto)
            .ok_or(Desconocido)
    }
}

impl fmt::Display for EstadoViaje {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.como_texto())
    }
}

/// Orden del listado (R8). Todos terminan con el `id` como último criterio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OrdenViajes {
    /// `fecha_inicio` desc, `created_at` desc.
    #[default]
    Reciente,
    /// Orden de salida asc, con retraso primero, más incidencias primero,
    /// `created_at` asc.
    SalidaAsc,
    /// Orden de salida desc, con retraso primero, más incidencias primero.
    SalidaDesc,
    /// `en_curso`, `planificado`, `completado`, `cancelado`; luego orden de
    /// salida desc.
    Estado,
    /// Más incidencias primero, con retraso primero, orden de salida desc.
    Incidencias,
}

impl OrdenViajes {
    pub const TODOS: [OrdenViajes; 5] = [
        Self::Reciente,
        Self::SalidaAsc,
        Self::SalidaDesc,
        Self::Estado,
        Self::Incidencias,
    ];

    pub fn como_texto(self) -> &'static str {
        match self {
            Self::Reciente => "reciente",
            Self::SalidaAsc => "salida_asc",
            Self::SalidaDesc => "salida_desc",
            Self::Estado => "estado",
            Self::Incidencias => "incidencias",
        }
    }
}

impl FromStr for OrdenViajes {
    type Err = Desconocido;

    fn from_str(texto: &str) -> Result<Self, Desconocido> {
        Self::TODOS
            .into_iter()
            .find(|orden| orden.como_texto() == texto)
            .ok_or(Desconocido)
    }
}

/// De qué clientes puede leer una consulta (R19). `Todos` solo para
/// monitoreo sin `clientes` en la petición, o en la prueba de R20 (RLS).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FiltroDeCliente {
    Todos,
    /// Solo estos ids; vacío no deja pasar nada.
    Clientes(Vec<i64>),
}

impl FiltroDeCliente {
    /// El filtro de `usuario` con los `pedidos` de la petición: monitoreo ve
    /// los pedidos o todos; un rol cliente, los suyos que pidió o todos los
    /// suyos.
    pub fn para(usuario: &Usuario, pedidos: Option<&[i64]>) -> Self {
        match (usuario.rol.es_monitoreo(), pedidos) {
            (true, None) => Self::Todos,
            (true, Some(pedidos)) => Self::Clientes(pedidos.to_vec()),
            (false, None) => Self::Clientes(usuario.clientes.clone()),
            (false, Some(pedidos)) => Self::Clientes(
                pedidos
                    .iter()
                    .copied()
                    .filter(|id| usuario.clientes.contains(id))
                    .collect(),
            ),
        }
    }

    /// Para un rol cliente, solo `cliente` si es suyo (R14).
    pub fn de_un_cliente(usuario: &Usuario, cliente: i64) -> Self {
        Self::para(usuario, Some(&[cliente]))
    }
}

/// Los filtros de R7, ya validados.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FiltrosDeViajes {
    pub unidad: Option<i64>,
    pub desde: Option<Fecha>,
    pub hasta: Option<Fecha>,
    pub estado: Option<EstadoViaje>,
    /// Sin espacios a los lados; se busca como texto, sin comodines.
    pub q: Option<String>,
    /// Sin espacios a los lados.
    pub monitorista: Option<String>,
    pub solo_activos: bool,
    pub con_incidencias: bool,
    pub con_retraso: bool,
    pub incluir_cancelados: bool,
    /// Motor de reglas (R16): `Some(true)` solo viajes en riesgo (alerta
    /// activa sin retraso), `Some(false)` los que no lo están.
    pub en_riesgo: Option<bool>,
}

impl FiltrosDeViajes {
    /// Los tramos `cancelado` son visibles (Términos, «Tramo visible»).
    pub fn con_tramos_cancelados(&self) -> bool {
        self.incluir_cancelados || self.estado == Some(EstadoViaje::Cancelado)
    }
}

/// Una petición de `GET /api/v2/viajes` ya validada.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsultaDeViajes {
    pub filtros: FiltrosDeViajes,
    pub orden: OrdenViajes,
    pub paginacion: Paginacion,
    /// `con_tramos` (por omisión, sí).
    pub con_tramos: bool,
    pub incluir_resumen: bool,
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn e3_solo_monitoreo_ve_los_campos_internos() {
        assert!(ve_campos_internos(Rol::Admin));
        assert!(ve_campos_internos(Rol::Monitorista));
        assert!(!ve_campos_internos(Rol::ClienteEditor));
        assert!(!ve_campos_internos(Rol::ClienteLector));
    }

    fn usuario(rol: Rol, clientes: &[i64]) -> Usuario {
        Usuario {
            id: 1,
            rol,
            clientes: clientes.to_vec(),
        }
    }

    #[test]
    fn r19_monitoreo_ve_todo_salvo_que_pida_clientes() {
        let admin = usuario(Rol::Admin, &[]);
        assert_eq!(FiltroDeCliente::para(&admin, None), FiltroDeCliente::Todos);
        assert_eq!(
            FiltroDeCliente::para(&admin, Some(&[3, 1])),
            FiltroDeCliente::Clientes(vec![3, 1])
        );
    }

    #[test]
    fn r19_un_rol_cliente_solo_ve_los_suyos_que_pidio() {
        for rol in [Rol::ClienteLector, Rol::ClienteEditor] {
            let cliente = usuario(rol, &[2, 4]);
            assert_eq!(
                FiltroDeCliente::para(&cliente, None),
                FiltroDeCliente::Clientes(vec![2, 4])
            );
            assert_eq!(
                FiltroDeCliente::para(&cliente, Some(&[1, 4])),
                FiltroDeCliente::Clientes(vec![4])
            );
            assert_eq!(
                FiltroDeCliente::de_un_cliente(&cliente, 1),
                FiltroDeCliente::Clientes(vec![])
            );
        }
    }

    #[test]
    fn r8_los_cinco_ordenes_se_leen_de_su_texto() {
        for orden in OrdenViajes::TODOS {
            assert_eq!(orden.como_texto().parse::<OrdenViajes>(), Ok(orden));
        }
        assert_eq!(OrdenViajes::default(), OrdenViajes::Reciente);
        assert!("fecha".parse::<OrdenViajes>().is_err());
    }

    #[test]
    fn r7_con_estado_cancelado_los_tramos_cancelados_son_visibles() {
        let mut filtros = FiltrosDeViajes::default();
        assert!(!filtros.con_tramos_cancelados());
        filtros.estado = Some(EstadoViaje::Cancelado);
        assert!(filtros.con_tramos_cancelados());
        filtros.estado = Some(EstadoViaje::EnCurso);
        filtros.incluir_cancelados = true;
        assert!(filtros.con_tramos_cancelados());
    }
}

//! Qué tablas copia el importador y cómo las refresca el modo incremental
//! (specs/migracion-importador/design.md, «Catálogo»).
//!
//! Es una lista fija, no lo que haya en el esquema `public`: así las tablas
//! que solo existen en PostgreSQL (la de corridas del importador, las de
//! PostGIS y `sqlx migrate`, y las que lleguen con otras features) quedan
//! fuera solas (R7).

use serde::Serialize;

/// Las 29 tablas de `db/migrations/0001_base.sql`: las 28 de
/// `legacy/bitacora/docker/db/01_schema.sql` más `operadores` del
/// Planificador.
pub const TABLAS: [&str; 29] = [
    "clientes",
    "usuarios",
    "unidades",
    "usuario_clientes",
    "usuario_tabs",
    "viajes",
    "viaje_tramos",
    "viaje_incidencias",
    "viaje_reaperturas",
    "despachos",
    "despacho_lectores",
    "seguimiento_despacho",
    "seguimiento_incidencias",
    "despacho_origen_destino",
    "solicitudes_edicion_tramo",
    "tramos_catalogo",
    "import_plantillas_excel",
    "import_lotes",
    "import_lote_errores",
    "informes_guardados",
    "directorio_monitoreo",
    "contactos",
    "numeros_emergencia_estado",
    "migration_map",
    "notificaciones",
    "notificacion_viajes",
    "notificacion_lecturas",
    "notificaciones_estado",
    "operadores",
];

/// Las 7 tablas que el PHP borra físicamente (`docs/stack.md` §6.2): un
/// borrado no deja un `updated_at` que sondear, así que el modo incremental
/// las recarga completas aunque tengan esa columna.
///
/// - `migration_map` (unidades y despachos pasan a ventana con autorrecarga en R19):
///   `legacy/bitacora/src/migracion/limpiar_historico_google_sheets.php:35`, `:48`, `:59`.
/// - `usuario_tabs`: `legacy/bitacora/src/admin/admin_common.php:226`,
///   `legacy/bitacora/src/usuarios/crear_usuario_cliente.php:161`,
///   `legacy/planificador/src/api/planificador.php:804`.
/// - `viaje_incidencias`: `legacy/bitacora/src/api/viajes.php:951`,
///   `legacy/planificador/src/api/viajes.php:1934`.
/// - `seguimiento_incidencias`: `legacy/bitacora/src/seguimiento/guardar_seguimiento.php:447`.
/// - `informes_guardados`: `legacy/bitacora/src/informe/eliminar_informe.php:37`.
pub const CON_BORRADO_FISICO: [&str; 5] = [
    "migration_map",
    "usuario_tabs",
    "viaje_incidencias",
    "seguimiento_incidencias",
    "informes_guardados",
];

/// Cómo reconoce una exclusión a sus tablas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Patron {
    /// El nombre exacto.
    Nombre(&'static str),
    /// Todas las tablas que empiezan así.
    Prefijo(&'static str),
}

/// Una tabla, o una familia de tablas, del origen que el importador no lee,
/// con el motivo que va al reporte (migracion-esquema-produccion, R9).
#[derive(Clone, Copy, Debug)]
pub struct Exclusion {
    pub patron: Patron,
    pub motivo: &'static str,
}

/// Las exclusiones. Una tabla excluida que está en `TABLAS`
/// (`import_lote_errores`) se trata como vacía en el origen: queda vacía en
/// PostgreSQL en los dos modos.
pub const EXCLUSIONES: [Exclusion; 5] = [
    Exclusion {
        patron: Patron::Prefijo("migracion_backup_"),
        motivo: "respaldo de una consolidación puntual de producción; ningún PHP lo usa",
    },
    Exclusion {
        patron: Patron::Prefijo("backup_cierre_caida_"),
        motivo: "respaldo del cierre a mano del 2026-09-30: sus filas siguen en viajes y \
                 viaje_tramos, y ningún PHP lo usa",
    },
    Exclusion {
        patron: Patron::Nombre("contacto_correos"),
        motivo: "vacía; solo la usaba un PHP borrado en legacy/bitacora 449ab73",
    },
    Exclusion {
        patron: Patron::Nombre("contacto_telefonos"),
        motivo: "vacía; solo la usaba un PHP borrado en legacy/bitacora 449ab73",
    },
    Exclusion {
        patron: Patron::Nombre("import_lote_errores"),
        motivo: "ningún PHP la lee, tiene el 95 % de las filas y la corrida incremental la \
                 releía entera (pregunta 1): queda vacía en PostgreSQL",
    },
];

/// Columnas de tablas importadas que solo existen en PostgreSQL: no se buscan
/// en el origen ni se avisan, y cada fila importada toma su `DEFAULT`.
/// - `usuarios.origen`: `legacy` por omisión (migracion-administracion).
const COLUMNAS_NATIVAS: [(&str, &str); 1] = [("usuarios", "origen")];

/// La tabla propia del importador en PostgreSQL (R22).
pub const TABLA_CORRIDAS: &str = "importador_corridas";

/// Columna que sondea el modo incremental (R20).
pub const COLUMNA_SONDEO: &str = "updated_at";

pub fn esta_en_catalogo(tabla: &str) -> bool {
    TABLAS.contains(&tabla)
}

pub fn es_nativa(tabla: &str, columna: &str) -> bool {
    COLUMNAS_NATIVAS.contains(&(tabla, columna))
}

/// La exclusión que alcanza a `tabla`, si la hay.
pub fn exclusion(tabla: &str) -> Option<&'static Exclusion> {
    EXCLUSIONES.iter().find(|e| match e.patron {
        Patron::Nombre(nombre) => tabla == nombre,
        Patron::Prefijo(prefijo) => tabla.starts_with(prefijo),
    })
}

pub fn es_excluida(tabla: &str) -> bool {
    exclusion(tabla).is_some()
}

/// Cómo refresca el modo incremental una tabla (R20).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Estrategia {
    /// Solo las filas con `updated_at` dentro de la ventana; sin borrados.
    PorUpdatedAt,
    /// Todas las filas, y se borran las que ya no están en el origen.
    Recarga,
}

/// La regla se evalúa contra el origen real: si una tabla no tiene
/// `updated_at` en el origen (o no existe en él), pasa sola a recarga.
pub fn estrategia(tabla: &str, origen_tiene_updated_at: bool) -> Estrategia {
    if origen_tiene_updated_at && !CON_BORRADO_FISICO.contains(&tabla) {
        Estrategia::PorUpdatedAt
    } else {
        Estrategia::Recarga
    }
}

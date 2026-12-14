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
/// - `unidades`, `despachos`, `migration_map`:
///   `legacy/bitacora/src/migracion/limpiar_historico_google_sheets.php:35`, `:48`, `:59`.
/// - `usuario_tabs`: `legacy/bitacora/src/admin/admin_common.php:226`,
///   `legacy/bitacora/src/usuarios/crear_usuario_cliente.php:161`,
///   `legacy/planificador/src/api/planificador.php:804`.
/// - `viaje_incidencias`: `legacy/bitacora/src/api/viajes.php:951`,
///   `legacy/planificador/src/api/viajes.php:1934`.
/// - `seguimiento_incidencias`: `legacy/bitacora/src/seguimiento/guardar_seguimiento.php:447`.
/// - `informes_guardados`: `legacy/bitacora/src/informe/eliminar_informe.php:37`.
pub const CON_BORRADO_FISICO: [&str; 7] = [
    "unidades",
    "despachos",
    "migration_map",
    "usuario_tabs",
    "viaje_incidencias",
    "seguimiento_incidencias",
    "informes_guardados",
];

/// Tablas del origen que no se importan: `migracion_backup_*` son respaldos
/// de una consolidación puntual de producción. `01_schema.sql` las omite y
/// ningún PHP las usa (`db/migrations/README.md`).
pub const PREFIJO_EXCLUIDAS: &str = "migracion_backup_";

/// La tabla propia del importador en PostgreSQL (R22).
pub const TABLA_CORRIDAS: &str = "importador_corridas";

/// Columna que sondea el modo incremental (R20).
pub const COLUMNA_SONDEO: &str = "updated_at";

pub fn esta_en_catalogo(tabla: &str) -> bool {
    TABLAS.contains(&tabla)
}

pub fn es_excluida(tabla: &str) -> bool {
    tabla.starts_with(PREFIJO_EXCLUIDAS)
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

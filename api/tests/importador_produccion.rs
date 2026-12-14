//! El importador con la forma de producción
//! (specs/migracion-esquema-produccion, R9–R14): exclusiones, omisiones,
//! únicas parciales, fechas implausibles, la estructura de producción con
//! datos sintéticos y el origen de desarrollo.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::importador::correr_bien;
use comun::maria::{self, BaseMaria};
use sqlx::PgPool;
use tracker_api::importador::Modo;
use tracker_api::importador::reporte::{Reporte, TipoAviso};

// ── R14 ─────────────────────────────────────────────────────────────────

/// Las columnas del Planificador que 01_schema.sql no tiene (R6 de
/// migracion-importador).
const DEL_PLANIFICADOR: [&str; 11] = [
    "clientes.permite_viajes_simultaneos",
    "despachos.eliminado_motivo",
    "despachos.eliminado_por_usuario_id",
    "despachos.planificador_campos_editados",
    "despachos.planificador_creado_at",
    "despachos.planificador_editado_at",
    "despachos.planificador_editado_por_usuario_id",
    "directorio_monitoreo.legacy_key",
    "tramos_catalogo.origen_tipo",
    "tramos_catalogo.ultima_vez_usada",
    "unidades.operador_id",
];

/// Las 7 columnas de producción que añade la 0003 (R4).
const DE_PRODUCCION: [&str; 7] = [
    "contactos.departamento",
    "despacho_origen_destino.cliente_id",
    "despacho_origen_destino.despacho_id",
    "despachos.created_by",
    "informes_guardados.created_at",
    "migration_map.migrated_at",
    "usuario_tabs.created_at",
];

/// Los avisos de un tipo, como `tabla.columna` (o `tabla`), en orden.
fn avisos(reporte: &Reporte, tipo: TipoAviso) -> Vec<String> {
    let mut lista: Vec<String> = reporte
        .esquema
        .iter()
        .filter(|a| a.tipo == tipo)
        .map(|a| match &a.columna {
            Some(columna) => format!("{}.{columna}", a.tabla),
            None => a.tabla.clone(),
        })
        .collect();
    lista.sort();
    lista
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_el_origen_de_desarrollo_importa_con_0_y_lista_las_columnas_que_no_tiene(pool: PgPool) {
    for (archivos, con_planificador) in [
        (maria::CON_SEED, true),
        (maria::SEED_SIN_PLANIFICADOR, false),
    ] {
        let base = BaseMaria::nueva(archivos).await;
        let reporte = correr_bien(Modo::Completo, &pool, &base).await;

        let bloquean: Vec<_> = reporte.esquema.iter().filter(|a| a.bloquea).collect();
        assert!(bloquean.is_empty(), "{bloquean:?}");

        let mut esperadas: Vec<String> = DE_PRODUCCION.map(str::to_owned).to_vec();
        if !con_planificador {
            esperadas.extend(DEL_PLANIFICADOR.map(str::to_owned));
        }
        esperadas.sort();
        assert_eq!(
            avisos(&reporte, TipoAviso::ColumnaAusente),
            esperadas,
            "con planificador.sql: {con_planificador}"
        );

        let tablas_ausentes: Vec<String> = if con_planificador {
            Vec::new()
        } else {
            vec!["operadores".to_owned()]
        };
        assert_eq!(avisos(&reporte, TipoAviso::TablaAusente), tablas_ausentes);
        assert!(
            reporte
                .esquema
                .iter()
                .all(|a| matches!(a.tipo, TipoAviso::ColumnaAusente | TipoAviso::TablaAusente)),
            "{:?}",
            reporte.esquema
        );
    }
}

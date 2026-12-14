//! El importador con la forma de producción
//! (specs/migracion-esquema-produccion, R9–R14): exclusiones, omisiones,
//! únicas parciales, fechas implausibles, la estructura de producción con
//! datos sintéticos y el origen de desarrollo.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::importador::{correr_bien, filas};
use comun::maria::{self, BaseMaria};
use sqlx::PgPool;
use tracker_api::importador::Modo;
use tracker_api::importador::reporte::{Reporte, TipoAviso};

// ── R9 ──────────────────────────────────────────────────────────────────

/// Una fila en cada tabla que excluye R9, sobre un origen de desarrollo. La
/// de `import_lote_errores` lleva un NUL: si el importador la leyera,
/// terminaría con código 2 (caracter_nul).
const CON_EXCLUIDAS: &str = "\
    CREATE TABLE migracion_backup_corp_oj011_20260826 ( \
        tabla VARCHAR(32) NOT NULL, registro_id INT UNSIGNED NOT NULL, \
        PRIMARY KEY (tabla, registro_id)); \
    INSERT INTO migracion_backup_corp_oj011_20260826 VALUES ('viajes', 1); \
    CREATE TABLE backup_cierre_caida_20260930_viajes ( \
        id INT UNSIGNED NOT NULL DEFAULT 0, folio VARCHAR(100) NOT NULL DEFAULT ''); \
    INSERT INTO backup_cierre_caida_20260930_viajes VALUES (1, 'F-1'); \
    CREATE TABLE contacto_correos ( \
        id INT NOT NULL PRIMARY KEY, contacto_id INT NOT NULL, correo VARCHAR(255) NOT NULL); \
    INSERT INTO contacto_correos VALUES (1, 1, 'ana@example.com'); \
    CREATE TABLE contacto_telefonos ( \
        id INT NOT NULL PRIMARY KEY, contacto_id INT NOT NULL, telefono VARCHAR(20) NOT NULL); \
    INSERT INTO contacto_telefonos VALUES (1, 1, 'tel-inventado'); \
    INSERT INTO import_lotes (id, cliente_id) VALUES (1, 1); \
    INSERT INTO import_lote_errores (id, lote_id, mensaje) \
         VALUES (1, 1, CONCAT('con', CHAR(0), 'nul'));";

const EXCLUIDAS: [&str; 5] = [
    "backup_cierre_caida_20260930_viajes",
    "contacto_correos",
    "contacto_telefonos",
    "import_lote_errores",
    "migracion_backup_corp_oj011_20260826",
];

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_las_tablas_excluidas_no_se_leen_se_avisan_con_su_motivo_y_quedan_vacias(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    base.ejecutar(CON_EXCLUIDAS).await;

    for modo in [Modo::Completo, Modo::Incremental] {
        if modo == Modo::Incremental {
            // Una fila que dejó una corrida anterior, de antes de la exclusión.
            sqlx::query(
                "INSERT INTO import_lote_errores (id, lote_id, mensaje) VALUES (7, 1, 'previa')",
            )
            .execute(&pool)
            .await
            .unwrap();
        }
        let reporte = correr_bien(modo, &pool, &base).await;

        let excluidas: Vec<_> = reporte
            .esquema
            .iter()
            .filter(|a| a.tipo == TipoAviso::TablaExcluida)
            .collect();
        assert_eq!(
            avisos(&reporte, TipoAviso::TablaExcluida),
            EXCLUIDAS,
            "{modo:?}"
        );
        for aviso in excluidas {
            assert!(!aviso.bloquea, "{aviso:?}");
            assert!(aviso.detalle.len() > 20, "sin motivo: {aviso:?}");
        }
        assert!(avisos(&reporte, TipoAviso::TablaDesconocida).is_empty());

        assert_eq!(filas(&pool, "import_lote_errores").await, 0, "{modo:?}");
        assert_eq!(filas(&pool, "import_lotes").await, 1, "{modo:?}");
        let resumen = reporte
            .tablas
            .iter()
            .find(|t| t.tabla == "import_lote_errores")
            .unwrap();
        assert_eq!(
            (resumen.filas_origen, resumen.huella_cuadra),
            (Some(0), Some(true)),
            "{modo:?}"
        );
    }
}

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
        // R9: 01_schema.sql tiene import_lote_errores, que no se lee.
        assert_eq!(
            avisos(&reporte, TipoAviso::TablaExcluida),
            ["import_lote_errores"]
        );
        assert!(
            reporte.esquema.iter().all(|a| matches!(
                a.tipo,
                TipoAviso::ColumnaAusente | TipoAviso::TablaAusente | TipoAviso::TablaExcluida
            )),
            "{:?}",
            reporte.esquema
        );
    }
}

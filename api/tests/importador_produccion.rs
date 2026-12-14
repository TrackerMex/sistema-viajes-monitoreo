//! El importador con la forma de producción
//! (specs/migracion-esquema-produccion, R9–R14): exclusiones, omisiones,
//! únicas parciales, fechas implausibles, la estructura de producción con
//! datos sintéticos y el origen de desarrollo.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::importador::{correr, correr_bien, filas};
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

// ── R10 ─────────────────────────────────────────────────────────────────

/// Filas inventadas sobre la estructura de producción: lo mínimo para
/// colgar huérfanas de ellas.
const BASE_PRODUCCION: &str = "\
    INSERT INTO clientes (id, nombre, slug) VALUES (1, 'Cliente Uno', 'cliente-uno'); \
    INSERT INTO usuarios (id, email, password_hash) VALUES (1, 'ana@example.com', 'x'); \
    INSERT INTO operadores (id, cliente_id, nombre) VALUES (1, 1, 'Operador Uno'); \
    INSERT INTO unidades (id, cliente_id, economico, operador_id) VALUES (1, 1, 'U-1', 1); \
    INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio) \
         VALUES (1, 1, 1, 'F-1', '2026-12-01'), (2, 1, 1, 'F-2', '2026-12-02'); \
    INSERT INTO viaje_tramos (id, viaje_id, tramo_numero) VALUES (1, 1, 1), (2, 2, 1); \
    INSERT INTO seguimiento_despacho (id, folio, unidad, fecha_programada) \
         VALUES (1, 'F-1', 'U-1', '2026-12-01'); \
    INSERT INTO seguimiento_incidencias (id, seguimiento_id, tipo) VALUES (1, 1, 'retraso');";

/// Huérfanas de FK `CASCADE` y lo que cuelga de ellas:
/// - `seguimiento_incidencias` 15, como la de producción;
/// - `viaje_tramos` 500 y, por `CASCADE`, la incidencia 7 que apunta a él;
/// - `operadores` 50 y, por `SET NULL`, la unidad 1 que lo tiene asignado;
/// - `usuario_clientes` (1, 999), de clave compuesta.
const HUERFANAS_CASCADE: &str = "\
    INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (1, 1), (1, 999); \
    INSERT INTO seguimiento_incidencias (id, seguimiento_id, tipo) VALUES (15, 999, 'retraso'); \
    INSERT INTO viaje_tramos (id, viaje_id, tramo_numero) VALUES (500, 999, 1); \
    INSERT INTO viaje_incidencias (id, viaje_id, tramo_id, tipo, fecha) \
         VALUES (7, 1, 500, 'robo', '2026-12-01 10:00:00'); \
    INSERT INTO operadores (id, cliente_id, nombre) VALUES (50, 999, 'Operador sin cliente'); \
    UPDATE unidades SET operador_id = 50 WHERE id = 1;";

/// La estructura de producción con `sql` encima.
async fn produccion_con(sql: &str) -> BaseMaria {
    let base = BaseMaria::nueva(&[maria::PRODUCCION]).await;
    base.ejecutar(sql).await;
    base
}

/// Las correcciones de una regla: (tabla, columna, clave, FK), en orden.
fn correcciones(reporte: &Reporte, regla: &str) -> Vec<(String, String, String, String)> {
    let json = serde_json::to_value(&reporte.correcciones).unwrap();
    let mut lista: Vec<_> = json
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["regla"] == regla)
        .map(|c| {
            (
                c["tabla"].as_str().unwrap().to_owned(),
                c["columna"].as_str().unwrap().to_owned(),
                c["clave"].to_string(),
                c["foranea"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    lista.sort();
    lista
}

fn fila(
    tabla: &str,
    columna: &str,
    clave: &str,
    foranea: &str,
) -> (String, String, String, String) {
    (
        tabla.to_owned(),
        columna.to_owned(),
        clave.to_owned(),
        foranea.to_owned(),
    )
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_una_huerfana_cascade_se_omite_con_sus_dependientes_y_se_reporta(pool: PgPool) {
    let base = produccion_con(&format!("{BASE_PRODUCCION} {HUERFANAS_CASCADE}")).await;

    for modo in [Modo::Completo, Modo::Incremental, Modo::Incremental] {
        let reporte = correr_bien(modo, &pool, &base).await;
        assert_eq!(
            correcciones(&reporte, "huerfana_omitida"),
            [
                fila(
                    "operadores",
                    "cliente_id",
                    r#"{"id":"50"}"#,
                    "fk_operadores_cliente"
                ),
                fila(
                    "seguimiento_incidencias",
                    "seguimiento_id",
                    r#"{"id":"15"}"#,
                    "fk_seguimiento_incidencias_seg"
                ),
                fila(
                    "usuario_clientes",
                    "cliente_id",
                    r#"{"cliente_id":"999","usuario_id":"1"}"#,
                    "fk_usuario_clientes_cliente"
                ),
                fila(
                    "viaje_incidencias",
                    "tramo_id",
                    r#"{"id":"7"}"#,
                    "fk_viaje_incidencias_tramo"
                ),
                fila(
                    "viaje_tramos",
                    "viaje_id",
                    r#"{"id":"500"}"#,
                    "fk_viaje_tramos_viaje"
                ),
            ],
            "{modo:?}"
        );
        assert_eq!(
            correcciones(&reporte, "huerfana_a_nulo"),
            [fila("unidades", "operador_id", r#"{"id":"1"}"#, "")],
            "{modo:?}"
        );
        assert!(
            reporte.texto().contains("huerfana_omitida"),
            "la salida estándar no cuenta las omisiones:\n{}",
            reporte.texto()
        );
        for t in &reporte.tablas {
            assert_eq!(t.huella_cuadra, Some(true), "{modo:?}: {}", t.tabla);
        }
        let origen = |tabla: &str| {
            reporte
                .tablas
                .iter()
                .find(|t| t.tabla == tabla)
                .and_then(|t| t.filas_origen)
        };
        assert_eq!(origen("viaje_tramos"), Some(2), "{modo:?}");
        assert_eq!(origen("seguimiento_incidencias"), Some(1), "{modo:?}");
        assert_eq!(origen("usuario_clientes"), Some(1), "{modo:?}");

        let (sin_omitidas, operador): (bool, Option<i64>) = sqlx::query_as(
            "SELECT NOT EXISTS (SELECT 1 FROM seguimiento_incidencias WHERE id = 15) \
                AND NOT EXISTS (SELECT 1 FROM viaje_tramos WHERE id = 500) \
                AND NOT EXISTS (SELECT 1 FROM viaje_incidencias WHERE id = 7) \
                AND NOT EXISTS (SELECT 1 FROM operadores WHERE id = 50), \
                    (SELECT operador_id FROM unidades WHERE id = 1)",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!((sin_omitidas, operador), (true, None), "{modo:?}");
    }

    // Una fila que ya estaba en PostgreSQL y queda huérfana sale de él: el
    // viaje 2 se borra en el origen con las FK apagadas.
    base.ejecutar("DELETE FROM viajes WHERE id = 2;").await;
    let reporte = correr_bien(Modo::Incremental, &pool, &base).await;
    assert!(
        correcciones(&reporte, "huerfana_omitida").contains(&fila(
            "viaje_tramos",
            "viaje_id",
            r#"{"id":"2"}"#,
            "fk_viaje_tramos_viaje"
        )),
        "{:?}",
        reporte.correcciones
    );
    assert_eq!(filas(&pool, "viaje_tramos").await, 1);
    assert_eq!(filas(&pool, "viajes").await, 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_una_fila_que_apunta_por_restrict_a_una_omitida_termina_con_2(pool: PgPool) {
    // Con la FK de unidades a clientes en CASCADE (como antes de la 0003), la
    // unidad 9 sin cliente se omite; el viaje 9 la usa por una FK RESTRICT.
    sqlx::raw_sql(
        "ALTER TABLE unidades DROP CONSTRAINT fk_unidades_cliente, \
             ADD CONSTRAINT fk_unidades_cliente FOREIGN KEY (cliente_id) \
                 REFERENCES clientes (id) ON DELETE CASCADE",
    )
    .execute(&pool)
    .await
    .unwrap();
    let base = produccion_con(&format!(
        "{BASE_PRODUCCION} \
         INSERT INTO unidades (id, cliente_id, economico) VALUES (9, 999, 'U-9'); \
         INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio) \
              VALUES (9, 1, 9, 'F-9', '2026-12-09');"
    ))
    .await;

    for modo in [Modo::Completo, Modo::Incremental] {
        let reporte = correr(modo, &pool, &base).await;
        assert_eq!(reporte.codigo_salida, 2, "{modo:?}: {}", reporte.texto());
        let problemas = serde_json::to_value(&reporte.problemas).unwrap();
        let casos: Vec<(String, String, String)> = problemas
            .as_array()
            .unwrap()
            .iter()
            .map(|p| {
                (
                    format!("{}.{}", p["tabla"].as_str().unwrap(), p["clave"]),
                    p["tipo"].as_str().unwrap().to_owned(),
                    p["foranea"].as_str().unwrap_or_default().to_owned(),
                )
            })
            .collect();
        assert_eq!(
            casos,
            [(
                r#"viajes.{"id":"9"}"#.to_owned(),
                "depende_de_omitida".to_owned(),
                "fk_viajes_unidad".to_owned()
            )],
            "{modo:?}"
        );
        assert_eq!(
            filas(&pool, "viajes").await,
            0,
            "{modo:?}: escribió con código 2"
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

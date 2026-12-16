//! Origen de solo lectura y comparación de esquemas (R4, R5, R6, R7).
//!
//! Necesitan las bases de compose.dev.yml arriba (ver AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::importador::{correr, correr_bien, filas};
use comun::maria::{self, BaseMaria};
use sqlx::PgPool;
use tracker_api::importador::Modo;
use tracker_api::importador::reporte::{Reporte, TipoAviso};

/// Filas de las tablas que el seed llena, para ver que nada cambió.
async fn foto(pool: &PgPool) -> Vec<i64> {
    let mut conteos = Vec::new();
    for tabla in [
        "clientes",
        "usuarios",
        "viajes",
        "viaje_tramos",
        "despachos",
    ] {
        conteos.push(filas(pool, tabla).await);
    }
    conteos
}

fn avisos(reporte: &Reporte, tipo: TipoAviso) -> Vec<(String, Option<String>, bool)> {
    reporte
        .esquema
        .iter()
        .filter(|a| a.tipo == tipo)
        .map(|a| (a.tabla.clone(), a.columna.clone(), a.bloquea))
        .collect()
}

async fn ultima_corrida(pool: &PgPool) -> (i16, Option<String>) {
    sqlx::query_as(
        "SELECT codigo_salida, marca_origen::text FROM importador_corridas ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

// ── R4 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r4_basta_una_cuenta_con_solo_select_y_el_origen_queda_igual(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;

    // El usuario del importador solo tiene SELECT.
    let mut root = base.admin().await;
    let permisos: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SHOW GRANTS FOR '{}'@'%'",
        base.usuario
    )))
    .fetch_all(&mut root)
    .await
    .unwrap();
    let solo_select = format!("GRANT SELECT ON `{}`.* TO", base.nombre);
    assert!(
        permisos
            .iter()
            .all(|p| p.starts_with("GRANT USAGE ON *.*") || p.starts_with(&solo_select)),
        "{permisos:?}"
    );
    assert!(permisos.iter().any(|p| p.starts_with(&solo_select)));

    let antes = base.checksums().await;
    correr_bien(Modo::Completo, &pool, &base).await;
    correr_bien(Modo::Incremental, &pool, &base).await;
    let despues = base.checksums().await;
    assert_eq!(antes, despues, "el importador cambió el origen");
    assert_eq!(antes.len(), 29, "28 tablas del esquema más operadores");
}

// ── R5 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_tabla_del_origen_fuera_del_catalogo_termina_con_2_sin_escribir(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    let antes = foto(&pool).await;

    base.ejecutar(
        "CREATE TABLE bitacora_nueva (id INT PRIMARY KEY); \
         INSERT INTO viajes (cliente_id, unidad_id, folio, fecha_inicio) \
         VALUES (1, 1, 'R5', '2026-12-11');",
    )
    .await;
    for modo in [Modo::Completo, Modo::Incremental] {
        let reporte = correr(modo, &pool, &base).await;
        assert_eq!(reporte.codigo_salida, 2, "{}", reporte.texto());
        assert_eq!(
            avisos(&reporte, TipoAviso::TablaDesconocida),
            [("bitacora_nueva".to_owned(), None, true)]
        );
        assert!(reporte.texto().contains("bitacora_nueva"));
        assert_eq!(foto(&pool).await, antes, "escribió con el esquema distinto");
    }
    let (codigo, marca) = ultima_corrida(&pool).await;
    assert_eq!((codigo, marca), (2, None));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_columna_del_origen_que_no_existe_en_postgres_termina_con_2(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    base.ejecutar(
        "ALTER TABLE viajes ADD COLUMN prioridad INT NULL; \
         ALTER TABLE operadores ADD COLUMN licencia VARCHAR(30) NULL;",
    )
    .await;

    let reporte = correr(Modo::Completo, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 2, "{}", reporte.texto());
    let mut columnas = avisos(&reporte, TipoAviso::ColumnaDesconocida);
    columnas.sort();
    assert_eq!(
        columnas,
        [
            ("operadores".to_owned(), Some("licencia".to_owned()), true),
            ("viajes".to_owned(), Some("prioridad".to_owned()), true),
        ]
    );
    assert_eq!(foto(&pool).await, [0, 0, 0, 0, 0]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r5_las_tablas_migracion_backup_se_ignoran(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    base.ejecutar(
        "CREATE TABLE migracion_backup_corp_oj011_20260826 (id INT PRIMARY KEY, dato TEXT); \
         INSERT INTO migracion_backup_corp_oj011_20260826 VALUES (1, 'respaldo');",
    )
    .await;
    let reporte = correr_bien(Modo::Completo, &pool, &base).await;
    // migracion-esquema-produccion: la tabla de respaldo y import_lote_errores
    // se avisan como excluidas sin bloquear (R9), y el origen de desarrollo
    // da además los avisos de las 7 columnas de producción que no tiene (R4).
    assert_eq!(
        avisos(&reporte, TipoAviso::TablaExcluida),
        [
            ("import_lote_errores".to_owned(), None, false),
            (
                "migracion_backup_corp_oj011_20260826".to_owned(),
                None,
                false
            ),
        ]
    );
    assert!(
        reporte.esquema.iter().all(|a| !a.bloquea
            && matches!(a.tipo, TipoAviso::ColumnaAusente | TipoAviso::TablaExcluida)),
        "{:?}",
        reporte.esquema
    );
}

// ── R6 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_sin_las_columnas_del_planificador_usa_sus_default_y_las_lista(pool: PgPool) {
    // 01_schema.sql y el seed, sin la tabla operadores ni las 11 columnas.
    // Tampoco tiene las 7 columnas de producción de la 0003
    // (migracion-esquema-produccion, R4 y R14).
    let base = BaseMaria::nueva(maria::SEED_SIN_PLANIFICADOR).await;

    let reporte = correr_bien(Modo::Completo, &pool, &base).await;

    assert_eq!(
        avisos(&reporte, TipoAviso::TablaAusente),
        [("operadores".to_owned(), None, false)]
    );
    let mut columnas: Vec<String> = avisos(&reporte, TipoAviso::ColumnaAusente)
        .into_iter()
        .map(|(tabla, columna, bloquea)| {
            assert!(!bloquea);
            format!("{tabla}.{}", columna.unwrap())
        })
        .collect();
    columnas.sort();
    assert_eq!(
        columnas,
        [
            "clientes.permite_viajes_simultaneos",
            "contactos.departamento",
            "despacho_origen_destino.cliente_id",
            "despacho_origen_destino.despacho_id",
            "despachos.created_by",
            "despachos.eliminado_motivo",
            "despachos.eliminado_por_usuario_id",
            "despachos.planificador_campos_editados",
            "despachos.planificador_creado_at",
            "despachos.planificador_editado_at",
            "despachos.planificador_editado_por_usuario_id",
            "directorio_monitoreo.legacy_key",
            "informes_guardados.created_at",
            "migration_map.migrated_at",
            "tramos_catalogo.origen_tipo",
            "tramos_catalogo.ultima_vez_usada",
            "unidades.operador_id",
            "usuario_tabs.created_at",
        ]
    );

    assert_eq!(filas(&pool, "operadores").await, 0);
    let (simultaneos, origen_tipo, operador): (bool, String, Option<i64>) = sqlx::query_as(
        "SELECT (SELECT bool_or(permite_viajes_simultaneos) FROM clientes), \
                (SELECT min(origen_tipo) FROM tramos_catalogo), \
                (SELECT max(operador_id) FROM unidades)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (simultaneos, origen_tipo.as_str(), operador),
        (false, "manual", None)
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_columna_not_null_sin_default_que_falta_en_el_origen_termina_con_2(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    sqlx::query("ALTER TABLE viajes ADD COLUMN ruta_obligatoria text NOT NULL")
        .execute(&pool)
        .await
        .unwrap();

    let reporte = correr(Modo::Completo, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 2, "{}", reporte.texto());
    assert_eq!(
        avisos(&reporte, TipoAviso::ColumnaAusenteObligatoria),
        [(
            "viajes".to_owned(),
            Some("ruta_obligatoria".to_owned()),
            true
        )]
    );
    assert_eq!(filas(&pool, "clientes").await, 0);
}

// ── R7 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_tablas_fuera_del_catalogo_no_se_tocan(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    sqlx::raw_sql(
        "CREATE TABLE ajena_sin_fk (id int PRIMARY KEY, nota text); \
         INSERT INTO ajena_sin_fk VALUES (1, 'se queda');",
    )
    .execute(&pool)
    .await
    .unwrap();
    let srid = filas(&pool, "spatial_ref_sys").await;

    correr_bien(Modo::Completo, &pool, &base).await;
    correr_bien(Modo::Incremental, &pool, &base).await;
    correr_bien(Modo::Completo, &pool, &base).await;

    assert_eq!(filas(&pool, "ajena_sin_fk").await, 1);
    assert_eq!(filas(&pool, "spatial_ref_sys").await, srid);
    assert_eq!(filas(&pool, "importador_corridas").await, 3);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_una_fk_ajena_hacia_el_catalogo_impide_vaciarlo(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    sqlx::raw_sql(
        "CREATE TABLE registro_externo_prueba (id int PRIMARY KEY, \
             usuario_id bigint REFERENCES usuarios (id) ON DELETE CASCADE); \
         INSERT INTO registro_externo_prueba VALUES (1, 1);",
    )
    .execute(&pool)
    .await
    .unwrap();
    let antes = foto(&pool).await;

    // Completo vaciaría usuarios (y con CASCADE, el evento): código 2.
    // Incremental borraría usuarios ausentes con CASCADE: también 2.
    for modo in [Modo::Completo, Modo::Incremental] {
        let reporte = correr(modo, &pool, &base).await;
        assert_eq!(reporte.codigo_salida, 2, "{modo:?}: {}", reporte.texto());
        let ajenas = avisos(&reporte, TipoAviso::ForaneaAjena);
        assert_eq!(ajenas.len(), 1, "{ajenas:?}");
        assert_eq!(ajenas[0].0, "registro_externo_prueba");
        assert_eq!(foto(&pool).await, antes);
        assert_eq!(filas(&pool, "registro_externo_prueba").await, 1);
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_una_fk_ajena_sin_arrastre_solo_impide_el_modo_completo(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    sqlx::raw_sql(
        "CREATE TABLE registro_externo_prueba (id int PRIMARY KEY, \
             usuario_id bigint REFERENCES usuarios (id) ON DELETE RESTRICT); \
         INSERT INTO registro_externo_prueba VALUES (1, 1);",
    )
    .execute(&pool)
    .await
    .unwrap();

    let completo = correr(Modo::Completo, &pool, &base).await;
    assert_eq!(completo.codigo_salida, 2, "{}", completo.texto());

    // Sin arrastre, el incremental no borra filas ajenas: puede correr.
    correr_bien(Modo::Incremental, &pool, &base).await;
    assert_eq!(filas(&pool, "registro_externo_prueba").await, 1);
}

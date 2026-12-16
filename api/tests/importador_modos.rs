//! Modos completo e incremental, registro de corridas e idempotencia
//! (R19, R20, R21, R22, R23).
//!
//! Necesitan las bases de compose.dev.yml arriba (ver AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::collections::BTreeMap;

use comun::importador::{correr, correr_bien, filas};
use comun::maria::{self, BaseMaria};
use sqlx::{AssertSqlSafe, ConnectOptions, PgPool};
use tracker_api::importador::catalogo::{Estrategia, TABLAS};
use tracker_api::importador::reporte::{Reporte, ResumenTabla};
use tracker_api::importador::verificacion::filas_canonicas;
use tracker_api::importador::{MARGEN_VENTANA_MINUTOS, Modo};

/// Cada tabla del catálogo tiene en PostgreSQL exactamente las filas del
/// origen, columna por columna (texto canónico de la huella).
async fn igual_al_origen(pool: &PgPool, base: &BaseMaria) {
    let mut maria = base.lector().connect().await.unwrap();
    let mut pg = pool.acquire().await.unwrap();
    let todas = filas_canonicas(&mut maria, &mut pg).await.unwrap();
    assert_eq!(todas.len(), TABLAS.len());
    for (tabla, (de_maria, de_pg)) in todas {
        assert_eq!(de_maria, de_pg, "{tabla} no quedó igual al origen");
    }
}

/// Ids de una tabla de PostgreSQL, en orden.
async fn ids(pool: &PgPool, tabla: &str) -> Vec<i64> {
    sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT id FROM \"{tabla}\" ORDER BY id"
    )))
    .fetch_all(pool)
    .await
    .unwrap()
}

// ── R19 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_completo_deja_exactamente_las_filas_del_snapshot(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    igual_al_origen(&pool, &base).await;

    // En el origen: se borra un viaje (y en cascada sus tramos), cambia otro y llega uno
    // nuevo. En PostgreSQL: una fila que el origen no tiene.
    base.ejecutar(
        "SET FOREIGN_KEY_CHECKS = 1; \
         DELETE FROM viajes WHERE id = 4; \
         UPDATE viajes SET notas = 'cambió' WHERE id = 1; \
         INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio) \
         VALUES (10, 1, 1, 'NUEVO-10', '2026-12-12');",
    )
    .await;
    sqlx::query("INSERT INTO clientes (id, nombre, slug) VALUES (99, 'Solo en PG', 'solo-pg')")
        .execute(&pool)
        .await
        .unwrap();

    let reporte = correr_bien(Modo::Completo, &pool, &base).await;

    assert_eq!(ids(&pool, "viajes").await, [1, 2, 3, 10]);
    assert_eq!(ids(&pool, "clientes").await, [1, 2]);
    assert!(reporte.tablas.iter().all(|t| t.recargada));
    let clientes = reporte
        .tablas
        .iter()
        .find(|t| t.tabla == "clientes")
        .unwrap();
    assert_eq!((clientes.borradas, clientes.insertadas), (3, 2));
    igual_al_origen(&pool, &base).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_completo_sobre_un_origen_vacio_vacia_el_catalogo(pool: PgPool) {
    let con_datos = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &con_datos).await;
    assert!(filas(&pool, "viaje_tramos").await > 0);

    let vacia = BaseMaria::nueva(maria::SOLO_ESQUEMA).await;
    correr_bien(Modo::Completo, &pool, &vacia).await;
    // 01_schema.sql solo inserta la fila de notificaciones_estado.
    for tabla in TABLAS {
        let esperadas = i64::from(tabla == "notificaciones_estado");
        assert_eq!(filas(&pool, tabla).await, esperadas, "{tabla}");
    }
    igual_al_origen(&pool, &vacia).await;
}

/// El resumen de una tabla en el reporte.
fn tabla<'a>(reporte: &'a Reporte, nombre: &str) -> &'a ResumenTabla {
    reporte.tablas.iter().find(|t| t.tabla == nombre).unwrap()
}

/// (insertadas, actualizadas, borradas) de una tabla.
fn movimientos(reporte: &Reporte, nombre: &str) -> (u64, u64, u64) {
    let t = tabla(reporte, nombre);
    (t.insertadas, t.actualizadas, t.borradas)
}

/// La marca de una corrida como hora del origen (`AAAA-MM-DD HH:MM:SS`).
fn hora_origen(reporte: &Reporte) -> String {
    let marca = reporte.marca_origen.as_deref().unwrap();
    marca.trim_end_matches("-06:00").replacen('T', " ", 1)
}

/// Posición física (`ctid`) de cada fila: cambia si la fila se reescribe.
async fn versiones(pool: &PgPool, tabla: &str) -> Vec<String> {
    sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT ctid::text FROM \"{tabla}\" ORDER BY 1"
    )))
    .fetch_all(pool)
    .await
    .unwrap()
}

/// El texto canónico de todas las tablas de PostgreSQL.
async fn foto_pg(pool: &PgPool, base: &BaseMaria) -> BTreeMap<String, BTreeMap<String, String>> {
    let mut maria = base.lector().connect().await.unwrap();
    let mut pg = pool.acquire().await.unwrap();
    filas_canonicas(&mut maria, &mut pg)
        .await
        .unwrap()
        .into_iter()
        .map(|(tabla, (_, de_pg))| (tabla, de_pg))
        .collect()
}

/// Seed con todas las fechas de control en 2020: fuera de cualquier ventana.
async fn base_antigua() -> BaseMaria {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let mut sql = String::new();
    for tabla in [
        "clientes",
        "usuarios",
        "viajes",
        "viaje_tramos",
        "seguimiento_despacho",
        "tramos_catalogo",
        "directorio_monitoreo",
        "notificaciones_estado",
        "operadores",
        "unidades",
        "despachos",
    ] {
        sql.push_str(&format!(
            "UPDATE `{tabla}` SET updated_at = '2020-01-01 00:00:00'; "
        ));
    }
    base.ejecutar(&sql).await;
    base
}

// ── R20 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r20_sin_corrida_previa_el_incremental_trae_todo(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let reporte = correr_bien(Modo::Incremental, &pool, &base).await;
    assert_eq!(movimientos(&reporte, "viajes"), (4, 0, 0));
    assert_eq!(movimientos(&reporte, "viaje_tramos"), (11, 0, 0));
    igual_al_origen(&pool, &base).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r20_por_updated_at_solo_lee_la_ventana_y_las_demas_se_recargan(pool: PgPool) {
    let base = base_antigua().await;
    let primera = correr_bien(Modo::Completo, &pool, &base).await;
    let marca = hora_origen(&primera);

    // Dentro de la ventana: una fila nueva, una que cambió con su updated_at
    // al día y otra que cambió con un updated_at 5 minutos anterior a la
    // marca (una transacción del PHP que se confirmó después del snapshot).
    base.ejecutar(&format!(
        "INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio) \
         VALUES (20, 1, 1, 'NUEVO-20', '2026-12-12'); \
         UPDATE viajes SET notas = 'al día' WHERE id = 1; \
         UPDATE viajes SET notas = 'tarde', \
                updated_at = DATE_SUB('{marca}', INTERVAL 5 MINUTE) WHERE id = 2; \
         SET FOREIGN_KEY_CHECKS = 1; \
         DELETE FROM viaje_incidencias; \
         DELETE FROM usuario_clientes WHERE usuario_id = 3;"
    ))
    .await;
    assert_eq!(MARGEN_VENTANA_MINUTOS, 10);

    let reporte = correr_bien(Modo::Incremental, &pool, &base).await;

    let viajes = tabla(&reporte, "viajes");
    assert_eq!(viajes.estrategia, Estrategia::PorUpdatedAt);
    assert!(!viajes.recargada, "{:?}", viajes.motivo_recarga);
    assert_eq!(movimientos(&reporte, "viajes"), (1, 2, 0));
    for (nombre, estrategia) in [
        ("viaje_incidencias", Estrategia::Recarga),
        ("usuario_clientes", Estrategia::Recarga),
        ("clientes", Estrategia::PorUpdatedAt),
        ("operadores", Estrategia::PorUpdatedAt),
        ("despachos", Estrategia::PorUpdatedAt),
        ("unidades", Estrategia::PorUpdatedAt),
    ] {
        assert_eq!(tabla(&reporte, nombre).estrategia, estrategia, "{nombre}");
    }
    assert_eq!(movimientos(&reporte, "viaje_incidencias"), (0, 0, 1));
    assert_eq!(movimientos(&reporte, "usuario_clientes"), (0, 0, 2));
    assert_eq!(movimientos(&reporte, "clientes"), (0, 0, 0));
    let por_updated_at = reporte
        .tablas
        .iter()
        .filter(|t| t.estrategia == Estrategia::PorUpdatedAt)
        .count();
    assert_eq!(por_updated_at, 14);
    igual_al_origen(&pool, &base).await;
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r20_no_reescribe_las_filas_que_no_cambiaron(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    base.ejecutar("UPDATE viajes SET notas = 'cambió' WHERE id = 1;")
        .await;
    let mut antes = BTreeMap::new();
    for nombre in TABLAS {
        antes.insert(nombre, versiones(&pool, nombre).await);
    }

    let reporte = correr_bien(Modo::Incremental, &pool, &base).await;

    assert_eq!(movimientos(&reporte, "viajes"), (0, 1, 0));
    for nombre in TABLAS {
        let despues = versiones(&pool, nombre).await;
        if nombre == "viajes" {
            let iguales = antes[nombre].iter().filter(|v| despues.contains(v)).count();
            assert_eq!(iguales, antes[nombre].len() - 1, "solo cambia una fila");
        } else {
            assert_eq!(antes[nombre], despues, "{nombre} se reescribió sin cambios");
            assert_eq!(movimientos(&reporte, nombre), (0, 0, 0), "{nombre}");
        }
    }
}

// ── R21 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_una_tabla_por_updated_at_que_no_cuadra_se_recarga_y_se_anota(pool: PgPool) {
    let base = base_antigua().await;
    correr_bien(Modo::Completo, &pool, &base).await;

    // Cambia una fila sin tocar su updated_at y se borra otra: la ventana no
    // las ve.
    base.ejecutar(
        "UPDATE clientes SET nombre = 'Sin updated_at', updated_at = updated_at WHERE id = 2; \
         DELETE FROM directorio_monitoreo ORDER BY id LIMIT 1;",
    )
    .await;

    let reporte = correr_bien(Modo::Incremental, &pool, &base).await;

    for nombre in ["clientes", "directorio_monitoreo"] {
        let resumen = tabla(&reporte, nombre);
        assert_eq!(resumen.estrategia, Estrategia::PorUpdatedAt);
        assert!(resumen.recargada, "{nombre} no se recargó");
        assert!(
            resumen.motivo_recarga.as_deref().unwrap().contains("R21"),
            "{:?}",
            resumen.motivo_recarga
        );
        assert_eq!(resumen.huella_cuadra, Some(true));
    }
    assert_eq!(movimientos(&reporte, "clientes"), (0, 1, 0));
    assert_eq!(movimientos(&reporte, "directorio_monitoreo"), (0, 0, 1));
    assert!(!tabla(&reporte, "viajes").recargada);
    assert!(reporte.texto().contains("recarga completa"));
    igual_al_origen(&pool, &base).await;
}

// ── R22 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r22_cada_corrida_queda_registrada_y_solo_las_correctas_llevan_marca(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let completo = correr_bien(Modo::Completo, &pool, &base).await;
    base.ejecutar("UPDATE viajes SET estado = '' WHERE id = 2;")
        .await;
    let fallida = correr(Modo::Incremental, &pool, &base).await;
    assert_eq!(fallida.codigo_salida, 2);

    type Fila = (String, i16, Option<bool>, bool, serde_json::Value);
    let corridas: Vec<Fila> = sqlx::query_as(
        "SELECT modo, codigo_salida, marca_origen = $1::timestamptz, \
                terminada_at >= iniciada_at, resumen \
           FROM importador_corridas ORDER BY id",
    )
    .bind(completo.marca_origen.as_deref().unwrap())
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(corridas.len(), 2);

    let (modo, codigo, misma_marca, en_orden, resumen) = &corridas[0];
    assert_eq!(
        (modo.as_str(), *codigo, *misma_marca, *en_orden),
        ("completo", 0, Some(true), true)
    );
    assert_eq!(resumen["tablas"].as_array().unwrap().len(), TABLAS.len());
    assert_eq!(resumen["codigo_salida"], 0);

    let (modo, codigo, marca, _, resumen) = &corridas[1];
    assert_eq!((modo.as_str(), *codigo, *marca), ("incremental", 2, None));
    // Solo conteos por tabla y columna, no la lista fila por fila.
    assert_eq!(
        resumen["problemas"],
        serde_json::json!([{ "tabla": "viajes", "columna": "estado", "tipo": "enum_invalido", "filas": 1 }])
    );

    // La base no admite la marca de una corrida fallida (no cuenta para R20).
    let rechazo = sqlx::query(
        "INSERT INTO importador_corridas \
            (modo, iniciada_at, terminada_at, codigo_salida, marca_origen, resumen) \
         VALUES ('incremental', now(), now(), 3, now(), '{}')",
    )
    .execute(&pool)
    .await;
    assert!(rechazo.is_err());
}

// ── R23 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r23_dos_corridas_seguidas_sin_cambios_dejan_lo_mismo(pool: PgPool) {
    // Con correcciones de R14, que deben ser estables entre corridas.
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    base.ejecutar(
        "UPDATE clientes SET nombre = CONCAT(nombre, '  ') WHERE id = 1; \
         UPDATE unidades SET activo = 5, operador_id = 999 WHERE id = 2; \
         UPDATE viaje_tramos SET salida_patio = '0000-00-00 00:00:00' WHERE id = 3;",
    )
    .await;
    let combinaciones = [
        (Modo::Completo, Modo::Completo),
        (Modo::Completo, Modo::Incremental),
        (Modo::Incremental, Modo::Completo),
        (Modo::Incremental, Modo::Incremental),
    ];
    for (primera, segunda) in combinaciones {
        sqlx::raw_sql("TRUNCATE importador_corridas")
            .execute(&pool)
            .await
            .unwrap();
        correr_bien(primera, &pool, &base).await;
        let tras_la_primera = foto_pg(&pool, &base).await;
        let reporte = correr_bien(segunda, &pool, &base).await;
        assert_eq!(
            foto_pg(&pool, &base).await,
            tras_la_primera,
            "{primera:?} y luego {segunda:?}"
        );
        if segunda == Modo::Incremental {
            for resumen in &reporte.tablas {
                assert_eq!(
                    (resumen.insertadas, resumen.actualizadas, resumen.borradas),
                    (0, 0, 0),
                    "{primera:?} y luego incremental: {}",
                    resumen.tabla
                );
                assert_eq!(resumen.huella_cuadra, Some(true));
            }
        }
        igual_al_origen(&pool, &base).await;
    }
}

/// La limpieza manual heredada borra despachos con vínculos en varias tablas.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r19_el_borrado_fisico_se_detecta_y_reconcilia_en_la_misma_corrida(pool: PgPool) {
    let base = BaseMaria::en_fecha_ancla(maria::CON_ESCENARIO).await;
    base.ejecutar(
        "SET FOREIGN_KEY_CHECKS=1;
 ALTER TABLE despacho_origen_destino ADD COLUMN despacho_id INT UNSIGNED NULL,
 ADD CONSTRAINT fk_origen_desp FOREIGN KEY(despacho_id) REFERENCES despachos(id) ON DELETE SET NULL;
 UPDATE despacho_origen_destino SET despacho_id=6 WHERE folio='LB-0201';
 INSERT INTO unidades (id,cliente_id,economico) VALUES(81,2,'EXTRA-81');",
    )
    .await;
    correr_bien(Modo::Completo, &pool, &base).await;
    let inicial: (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT
            (SELECT count(*) FROM despacho_lectores WHERE despacho_id=6),
            (SELECT count(*) FROM solicitudes_edicion_tramo WHERE despacho_id=6),
            (SELECT count(*) FROM seguimiento_despacho WHERE despacho_id=6),
            (SELECT count(*) FROM despacho_origen_destino WHERE despacho_id=6)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(inicial, (1, 2, 1, 1));
    base.ejecutar("SET FOREIGN_KEY_CHECKS=1; DELETE FROM despachos WHERE id=6; DELETE FROM unidades WHERE id=81;").await;
    let reporte = correr_bien(Modo::Incremental, &pool, &base).await;
    for nombre in ["despachos", "unidades"] {
        let r = tabla(&reporte, nombre);
        assert_eq!(r.estrategia, Estrategia::PorUpdatedAt);
        assert!(r.recargada);
    }
    let actual: (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT
            (SELECT count(*) FROM despacho_lectores WHERE despacho_id=6),
            (SELECT count(*) FROM solicitudes_edicion_tramo WHERE despacho_id=6),
            (SELECT count(*) FROM seguimiento_despacho WHERE id=2 AND despacho_id IS NULL),
            (SELECT count(*) FROM despacho_origen_destino WHERE folio='LB-0201' AND despacho_id IS NULL)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(actual, (0, 0, 1, 1));
    igual_al_origen(&pool, &base).await;
}

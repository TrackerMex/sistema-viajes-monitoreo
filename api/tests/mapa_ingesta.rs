//! Datos del mapa en vivo (specs/mapa-en-vivo, R1–R3): tablas, índices y RLS
//! de `0021_mapa_en_vivo.sql`, el receptor de posiciones y la purga.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::lectura::{BAJIO, EDITOR_BAJIO, LECTOR_BAJIO, LECTOR_NORTE, MONITORISTA, escenario};
use sqlx::{AssertSqlSafe, PgPool};
use tracker_api::db::sesion::transaccion_de_usuario;
use tracker_api::domain::roles::{Rol, Usuario};

/// Unidades del escenario: TN-101 (cliente 1) y LB-201 (cliente 2).
const UNIDAD_NORTE: i64 = 1;
const UNIDAD_BAJIO: i64 = 3;

fn usuario(id: i64, rol: Rol, clientes: &[i64]) -> Usuario {
    Usuario {
        id,
        rol,
        clientes: clientes.to_vec(),
    }
}

/// Una posición como si ya la hubiera recibido el servidor, sin pasar por él.
async fn posicion(pool: &PgPool, unidad: i64, cliente: i64, ts: &str) {
    sqlx::query(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         VALUES ($1, $2, $3::text::timestamptz, ST_MakePoint(-101.68, 21.12)::geography, 60, 90)",
    )
    .bind(unidad)
    .bind(cliente)
    .bind(ts)
    .execute(pool)
    .await
    .unwrap();
}

async fn ubicacion(pool: &PgPool, texto: &str, lat: f64, lng: f64) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO ubicaciones (texto_normalizado, etiqueta, punto) \
         VALUES (tracker_normalizar_lugar($1), $1, ST_MakePoint($3, $2)::geography) RETURNING id",
    )
    .bind(texto)
    .bind(lat)
    .bind(lng)
    .fetch_one(pool)
    .await
    .unwrap()
}

// ── R1 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_columnas_geograficas_indices_y_clave_de_deduplicacion(pool: PgPool) {
    let geograficas: Vec<(String, String, String, i32)> = sqlx::query_as(
        "SELECT f_table_name::text, f_geography_column::text, type, srid FROM geography_columns \
          ORDER BY 1, 2",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let esperadas = [
        ("posiciones_gps", "punto", "Point"),
        ("ubicaciones", "geocerca", "Polygon"),
        ("ubicaciones", "punto", "Point"),
    ]
    .map(|(tabla, columna, tipo)| (tabla.to_owned(), columna.to_owned(), tipo.to_owned(), 4326));
    assert_eq!(geograficas, esperadas);

    let indices: Vec<(String, String, bool)> = sqlx::query_as(
        "SELECT t.relname::text, \
                am.amname || ' ' || (SELECT string_agg(pg_get_indexdef(i.indexrelid, n, true) \
                    || CASE WHEN am.amname = 'btree' AND i.indoption[n - 1] & 1 = 1 \
                            THEN ' DESC' ELSE '' END, ', ' ORDER BY n) \
                  FROM generate_series(1, i.indnkeyatts) n), \
                i.indisunique \
           FROM pg_index i JOIN pg_class x ON x.oid = i.indexrelid \
           JOIN pg_class t ON t.oid = i.indrelid JOIN pg_am am ON am.oid = x.relam \
          WHERE t.relname IN ('ubicaciones', 'posiciones_gps') ORDER BY 1, 2",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    for (tabla, indice, unico) in [
        ("ubicaciones", "btree texto_normalizado", true),
        ("ubicaciones", "gist punto", false),
        ("ubicaciones", "gist geocerca", false),
        ("posiciones_gps", "btree unidad_id, ts DESC", true),
        (
            "posiciones_gps",
            "btree unidad_id, cliente_id, ts DESC",
            false,
        ),
        ("posiciones_gps", "btree ts", false),
        ("posiciones_gps", "gist punto", false),
    ] {
        assert!(
            indices.contains(&(tabla.to_owned(), indice.to_owned(), unico)),
            "falta {tabla} ({indice}), único: {unico}. Hay: {indices:?}"
        );
    }

    posicion(&pool, 1, 1, "2026-12-11T12:00:00-06:00").await;
    let repetida = sqlx::query(
        "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
         SELECT unidad_id, cliente_id, ts, punto, velocidad, rumbo FROM posiciones_gps",
    )
    .execute(&pool)
    .await
    .unwrap_err();
    assert!(repetida.as_database_error().unwrap().is_unique_violation());
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_un_cliente_solo_ve_sus_posiciones_y_ninguna_ubicacion_aun_con_sql_directo(
    pool: PgPool,
) {
    escenario(&pool).await;
    posicion(&pool, UNIDAD_NORTE, 1, "2026-12-11T11:00:00-06:00").await;
    posicion(&pool, UNIDAD_NORTE, 1, "2026-12-11T11:05:00-06:00").await;
    posicion(&pool, UNIDAD_BAJIO, BAJIO, "2026-12-11T11:00:00-06:00").await;
    ubicacion(&pool, "Patio León", 21.1167, -101.6833).await;

    for (quien, posiciones, ubicaciones) in [
        (
            usuario(MONITORISTA, Rol::Monitorista, &[]),
            vec![1, 1, 3],
            1,
        ),
        (
            usuario(LECTOR_BAJIO, Rol::ClienteLector, &[BAJIO]),
            vec![3],
            0,
        ),
        (
            usuario(EDITOR_BAJIO, Rol::ClienteEditor, &[BAJIO]),
            vec![3],
            0,
        ),
        (
            usuario(LECTOR_NORTE, Rol::ClienteLector, &[1]),
            vec![1, 1],
            0,
        ),
        // Aunque la API se equivocara de clientes, mandan los de la base.
        (usuario(LECTOR_BAJIO, Rol::Monitorista, &[1, 2]), vec![3], 0),
        (usuario(999, Rol::Admin, &[]), vec![], 0),
    ] {
        let mut tx = transaccion_de_usuario(&pool, &quien).await.unwrap();
        let vistas: Vec<i64> =
            sqlx::query_scalar("SELECT unidad_id FROM posiciones_gps ORDER BY unidad_id, ts")
                .fetch_all(tx.conexion())
                .await
                .unwrap();
        assert_eq!(vistas, posiciones, "posiciones de {quien:?}");
        let lugares: i64 = sqlx::query_scalar("SELECT count(*) FROM ubicaciones")
            .fetch_one(tx.conexion())
            .await
            .unwrap();
        assert_eq!(lugares, ubicaciones, "ubicaciones de {quien:?}");
        tx.rollback().await.unwrap();
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_nadie_con_sesion_escribe_posiciones_y_un_cliente_no_cambia_ubicaciones(pool: PgPool) {
    escenario(&pool).await;
    posicion(&pool, UNIDAD_BAJIO, BAJIO, "2026-12-11T11:00:00-06:00").await;
    ubicacion(&pool, "Patio León", 21.1167, -101.6833).await;
    let monitorista = usuario(MONITORISTA, Rol::Monitorista, &[]);
    let editor = usuario(EDITOR_BAJIO, Rol::ClienteEditor, &[BAJIO]);
    for quien in [&monitorista, &editor] {
        for sentencia in [
            "INSERT INTO posiciones_gps (unidad_id, cliente_id, ts, punto, velocidad, rumbo) \
             VALUES (3, 2, now(), ST_MakePoint(0, 0)::geography, 0, 0)",
            "UPDATE posiciones_gps SET velocidad = 0",
            "DELETE FROM posiciones_gps",
            "DELETE FROM ubicaciones",
            "INSERT INTO ubicaciones (texto_normalizado, etiqueta, punto) \
             VALUES ('x', 'x', ST_MakePoint(0, 0)::geography)",
            "SELECT tracker_registrar_posicion('LB-201', now(), 0, 0, 0, 0)",
            "SELECT tracker_purgar_posiciones(now(), 10)",
            "SELECT * FROM tracker_enlace_mapa('x')",
        ] {
            let mut tx = transaccion_de_usuario(&pool, quien).await.unwrap();
            let error = sqlx::query(sentencia)
                .execute(tx.conexion())
                .await
                .expect_err(sentencia);
            assert_eq!(
                error.as_database_error().unwrap().code().as_deref(),
                Some("42501"),
                "{sentencia}: {error}"
            );
            tx.rollback().await.unwrap();
        }
    }
    // El permiso de columna es de tracker_app; la política deja a cada quien lo suyo.
    for (quien, cambiadas) in [(&monitorista, 1), (&editor, 0)] {
        let mut tx = transaccion_de_usuario(&pool, quien).await.unwrap();
        let hecho = sqlx::query("UPDATE ubicaciones SET verificado = true")
            .execute(tx.conexion())
            .await
            .unwrap();
        assert_eq!(hecho.rows_affected(), cambiadas, "{quien:?}");
        tx.rollback().await.unwrap();
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_las_funciones_dejan_pg_temp_al_final_y_solo_las_ejecuta_quien_debe(pool: PgPool) {
    let funciones: Vec<(String, Option<String>, bool, bool, bool)> = sqlx::query_as(
        "SELECT proname::text, \
                (SELECT c FROM unnest(proconfig) c WHERE c LIKE 'search_path=%'), \
                has_function_privilege('public', oid, 'EXECUTE'), \
                has_function_privilege('tracker_app', oid, 'EXECUTE'), \
                has_function_privilege('tracker_servicio', oid, 'EXECUTE') \
           FROM pg_proc WHERE proname IN ('tracker_normalizar_lugar', 'tracker_tramo_en_curso', \
                'tracker_ventana_del_viaje', 'tracker_lugares_de_tramos', \
                'tracker_registrar_posicion', 'tracker_purgar_posiciones', 'tracker_enlace_mapa') \
          ORDER BY proname",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let vistas: Vec<(&str, bool, bool)> = funciones
        .iter()
        .map(|(nombre, _, _, app, servicio)| (nombre.as_str(), *app, *servicio))
        .collect();
    assert_eq!(
        vistas,
        [
            ("tracker_enlace_mapa", false, true),
            ("tracker_lugares_de_tramos", true, false),
            ("tracker_normalizar_lugar", true, false),
            ("tracker_purgar_posiciones", false, true),
            ("tracker_registrar_posicion", false, true),
            ("tracker_tramo_en_curso", true, false),
            ("tracker_ventana_del_viaje", true, false),
        ]
    );
    for (nombre, ruta, publica, _, _) in &funciones {
        assert!(!publica, "{nombre} la puede ejecutar cualquiera");
        assert_eq!(
            ruta.as_deref(),
            Some("search_path=pg_catalog, public, pg_temp"),
            "{nombre}"
        );
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_un_lugar_se_reconoce_sin_importar_acentos_mayusculas_ni_espacios(pool: PgPool) {
    for (texto, esperado) in [
        ("CEDIS Querétaro", Some("cedis queretaro")),
        ("  Cedis\t QUERÉTARO ", Some("cedis queretaro")),
        // La misma letra compuesta y descompuesta.
        ("Pen\u{0303}a", Some("pena")),
        ("Peña", Some("pena")),
        ("   ", None),
    ] {
        let normalizado: Option<String> = sqlx::query_scalar("SELECT tracker_normalizar_lugar($1)")
            .bind(texto)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(normalizado.as_deref(), esperado, "{texto:?}");
    }
    // La clave siempre está normalizada: si no, ningún viaje la encontraría.
    let error = sqlx::query(AssertSqlSafe(
        "INSERT INTO ubicaciones (texto_normalizado, etiqueta, punto) \
         VALUES ('CEDIS Querétaro', 'CEDIS Querétaro', ST_MakePoint(0, 0)::geography)",
    ))
    .execute(&pool)
    .await
    .unwrap_err();
    assert!(error.as_database_error().unwrap().is_check_violation());
}

//! El importador con la forma de producción
//! (specs/migracion-esquema-produccion, R9–R14): exclusiones, omisiones,
//! únicas parciales, fechas implausibles, la estructura de producción con
//! datos sintéticos y el origen de desarrollo.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::importador::{correr, correr_bien, filas};
use comun::maria::{self, BaseMaria};
use comun::tablas_maria;
use sqlx::{AssertSqlSafe, PgPool};
use tracker_api::importador::Modo;
use tracker_api::importador::conversion::fecha_implausible;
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

/// Una cadena de dos niveles de dependientes `CASCADE` bajo una huérfana,
/// con `fk_viajes_cliente` y `fk_unidades_cliente` en `CASCADE` en la prueba:
/// - el viaje 9 (cliente 999) es huérfano;
/// - su tramo 90 depende de él (primer nivel);
/// - la incidencia 70 apunta a un viaje válido (el 1) y solo se alcanza por
///   el tramo 90 (segundo nivel).
///
/// Además, el viaje 9 usa la unidad 9, también huérfana: depende de ella por
/// `fk_viajes_unidad` (`RESTRICT`), pero como el viaje también se omite, no es
/// un problema.
const CADENA_CASCADE: &str = "\
    INSERT INTO unidades (id, cliente_id, economico) VALUES (9, 999, 'U-9'); \
    INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio) \
         VALUES (9, 999, 9, 'F-9', '2026-12-09'); \
    INSERT INTO viaje_tramos (id, viaje_id, tramo_numero) VALUES (90, 9, 1); \
    INSERT INTO viaje_incidencias (id, viaje_id, tramo_id, tipo, fecha) \
         VALUES (70, 1, 90, 'robo', '2026-12-09 10:00:00');";

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_la_omision_sigue_la_cadena_cascade_a_cualquier_profundidad(pool: PgPool) {
    sqlx::raw_sql(
        "ALTER TABLE viajes DROP CONSTRAINT fk_viajes_cliente, \
             ADD CONSTRAINT fk_viajes_cliente FOREIGN KEY (cliente_id) \
                 REFERENCES clientes (id) ON DELETE CASCADE; \
         ALTER TABLE unidades DROP CONSTRAINT fk_unidades_cliente, \
             ADD CONSTRAINT fk_unidades_cliente FOREIGN KEY (cliente_id) \
                 REFERENCES clientes (id) ON DELETE CASCADE;",
    )
    .execute(&pool)
    .await
    .unwrap();
    let base = produccion_con(&format!("{BASE_PRODUCCION} {CADENA_CASCADE}")).await;

    for modo in [Modo::Completo, Modo::Incremental] {
        let reporte = correr_bien(modo, &pool, &base).await;
        assert!(
            reporte.problemas.is_empty(),
            "{modo:?}: {:?}",
            reporte.problemas
        );
        assert_eq!(
            correcciones(&reporte, "huerfana_omitida"),
            [
                fila(
                    "unidades",
                    "cliente_id",
                    r#"{"id":"9"}"#,
                    "fk_unidades_cliente"
                ),
                fila(
                    "viaje_incidencias",
                    "tramo_id",
                    r#"{"id":"70"}"#,
                    "fk_viaje_incidencias_tramo"
                ),
                fila(
                    "viaje_tramos",
                    "viaje_id",
                    r#"{"id":"90"}"#,
                    "fk_viaje_tramos_viaje"
                ),
                fila("viajes", "cliente_id", r#"{"id":"9"}"#, "fk_viajes_cliente"),
            ],
            "{modo:?}"
        );
        for t in &reporte.tablas {
            assert_eq!(t.huella_cuadra, Some(true), "{modo:?}: {}", t.tabla);
        }
        let presentes: i64 = sqlx::query_scalar(
            "SELECT (SELECT count(*) FROM unidades WHERE id = 9) \
                  + (SELECT count(*) FROM viajes WHERE id = 9) \
                  + (SELECT count(*) FROM viaje_tramos WHERE id = 90) \
                  + (SELECT count(*) FROM viaje_incidencias WHERE id = 70)",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            presentes, 0,
            "{modo:?}: una fila de la cadena llegó a PostgreSQL"
        );
        assert_eq!(filas(&pool, "viajes").await, 2, "{modo:?}");
    }
}

// ── R11 ─────────────────────────────────────────────────────────────────

/// Operadores que chocan o no en `uk_cliente_nombre`, la única parcial de
/// PostgreSQL (`WHERE activo`), sin la única completa de MariaDB:
/// - el 2 choca con el 1 (ci_ai) y los dos están activos;
/// - el 3 y el 4 no chocan: están inactivos;
/// - el 5 tiene el nombre del 1, pero está inactivo.
///
/// Todos con un `updated_at` viejo: en incremental quedan fuera de la ventana.
const OPERADORES_REPETIDOS: &str = "\
    ALTER TABLE operadores DROP INDEX uk_cliente_nombre; \
    INSERT INTO operadores (id, cliente_id, nombre, activo) \
         VALUES (2, 1, 'operador uno', 1), (3, 1, 'Inactivo', 0), (4, 1, 'inactivo', 0), \
                (5, 1, 'Operador Uno', 0); \
    UPDATE operadores SET updated_at = '2020-01-01 00:00:00';";

/// Los choques del reporte: (tabla, restricción, claves).
fn duplicadas(reporte: &Reporte) -> Vec<(String, String, String)> {
    let problemas = serde_json::to_value(&reporte.problemas).unwrap();
    problemas
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["tipo"] == "duplicada")
        .map(|p| {
            (
                p["tabla"].as_str().unwrap().to_owned(),
                p["restriccion"].as_str().unwrap().to_owned(),
                p["claves"].to_string(),
            )
        })
        .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_un_choque_en_una_unica_parcial_termina_con_2_y_solo_cuentan_las_que_cumplen(
    pool: PgPool,
) {
    let base = produccion_con(&format!("{BASE_PRODUCCION} {OPERADORES_REPETIDOS}")).await;
    let reporte = correr(Modo::Completo, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 2, "{}", reporte.texto());
    assert_eq!(
        duplicadas(&reporte),
        [(
            "operadores".to_owned(),
            "uk_cliente_nombre".to_owned(),
            r#"[{"id":"1"},{"id":"2"}]"#.to_owned()
        )]
    );
    assert_eq!(reporte.problemas.len(), 1, "{:?}", reporte.problemas);
    assert_eq!(filas(&pool, "operadores").await, 0);

    // Sin el 2, los inactivos repetidos no chocan.
    base.ejecutar("DELETE FROM operadores WHERE id = 2;").await;
    correr_bien(Modo::Completo, &pool, &base).await;
    assert_eq!(filas(&pool, "operadores").await, 4);

    // En incremental, el 6 (en la ventana) choca con el 1, que ya está en
    // PostgreSQL y no se relee; el 5, inactivo, no cuenta.
    base.ejecutar(
        "INSERT INTO operadores (id, cliente_id, nombre, activo) VALUES (6, 1, 'OPERADOR UNO', 1);",
    )
    .await;
    let reporte = correr(Modo::Incremental, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 2, "{}", reporte.texto());
    assert_eq!(
        duplicadas(&reporte),
        [(
            "operadores".to_owned(),
            "uk_cliente_nombre".to_owned(),
            r#"[{"id":"1"},{"id":"6"}]"#.to_owned()
        )]
    );
    assert_eq!(filas(&pool, "operadores").await, 4);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_una_unica_de_expresion_bloquea_antes_de_leer_filas(pool: PgPool) {
    sqlx::raw_sql("CREATE UNIQUE INDEX uq_prueba_expresion ON clientes (lower(slug))")
        .execute(&pool)
        .await
        .unwrap();
    let base = produccion_con(BASE_PRODUCCION).await;

    for modo in [Modo::Completo, Modo::Incremental] {
        let reporte = correr(modo, &pool, &base).await;
        assert_eq!(reporte.codigo_salida, 2, "{modo:?}: {}", reporte.texto());
        let bloquean: Vec<_> = reporte.esquema.iter().filter(|a| a.bloquea).collect();
        assert_eq!(bloquean.len(), 1, "{modo:?}: {bloquean:?}");
        assert_eq!(bloquean[0].tipo, TipoAviso::UnicaDeExpresion);
        assert_eq!(bloquean[0].tabla, "clientes");
        assert!(
            bloquean[0].detalle.contains("uq_prueba_expresion"),
            "{:?}",
            bloquean[0]
        );
        assert!(reporte.problemas.is_empty(), "{modo:?}: leyó filas");
        assert_eq!(filas(&pool, "clientes").await, 0, "{modo:?}");
    }
}

// ── R12 ─────────────────────────────────────────────────────────────────

#[test]
fn r12_los_limites_de_una_fecha_plausible() {
    // (valor ya convertido, límite que rebasa con la marca en 2026)
    let casos = [
        ("1999-12-31", Some("anterior_a_2000")),
        ("2000-01-01", None),
        ("0201-05-04", Some("anterior_a_2000")),
        ("1999-12-31 23:59:59-06:00", Some("anterior_a_2000")),
        ("1999-12-31 23:59:59.999999-06:00", Some("anterior_a_2000")),
        ("2000-01-01 00:00:00-06:00", None),
        ("1970-01-01 00:00:00-06:00", Some("anterior_a_2000")),
        ("2026-12-14 10:00:00-06:00", None),
        ("2027-12-31", None),
        ("2027-12-31 23:59:59-06:00", None),
        ("2027-12-31 23:59:59.500000-06:00", Some("posterior_a_2027")),
        ("2028-01-01", Some("posterior_a_2027")),
        ("2028-01-01 00:00:00-06:00", Some("posterior_a_2027")),
        ("2207-03-01 08:00:00-06:00", Some("posterior_a_2027")),
    ];
    for (valor, limite) in casos {
        assert_eq!(fecha_implausible(valor, 2026).as_deref(), limite, "{valor}");
    }
    // El límite de arriba sigue a la marca.
    assert_eq!(fecha_implausible("2028-01-01", 2027).as_deref(), None);
}

/// Fechas fuera de los límites, sin tocar el resto:
/// - el viaje 3 empieza en 1999 y tiene un `updated_at` viejo, fuera de la
///   ventana del incremental;
/// - el tramo 3 tiene una cita en 2099;
/// - el tramo de catálogo 1 tiene el «nunca» del PHP (1970-01-01), que no se
///   observa, y el 2 un día después, que sí.
const FECHAS_IMPLAUSIBLES: &str = "\
    INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio, updated_at) \
         VALUES (3, 1, 1, 'F-3', '1999-12-31', '2020-01-01 00:00:00'); \
    INSERT INTO viaje_tramos (id, viaje_id, tramo_numero, cita_carga) \
         VALUES (3, 1, 2, '2099-01-01 10:00:00'); \
    INSERT INTO tramos_catalogo (id, cliente_id, etiqueta, ultima_vez_usada) \
         VALUES (1, 1, 'Nunca', '1970-01-01 00:00:00'), (2, 1, 'Casi nunca', '1970-01-02 00:00:00');";

/// (tabla, columna, clave, tipo, límite) de cada observación, en orden.
fn observaciones(reporte: &Reporte) -> Vec<(String, String, String, String, String)> {
    let json = serde_json::to_value(reporte).unwrap();
    let mut lista: Vec<_> = json["observaciones"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| {
            (
                o["tabla"].as_str().unwrap().to_owned(),
                o["columna"].as_str().unwrap().to_owned(),
                o["clave"].to_string(),
                o["tipo"].as_str().unwrap().to_owned(),
                o["limite"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    lista.sort();
    lista
}

fn observacion(
    tabla: &str,
    columna: &str,
    clave: &str,
    limite: &str,
) -> (String, String, String, String, String) {
    (
        tabla.to_owned(),
        columna.to_owned(),
        clave.to_owned(),
        "fecha_implausible".to_owned(),
        limite.to_owned(),
    )
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_una_fecha_implausible_se_copia_tal_cual_y_se_observa(pool: PgPool) {
    let base = produccion_con(&format!("{BASE_PRODUCCION} {FECHAS_IMPLAUSIBLES}")).await;

    let reporte = correr_bien(Modo::Completo, &pool, &base).await;
    let anio: i32 = reporte.marca_origen.as_deref().unwrap()[..4]
        .parse()
        .unwrap();
    let posterior = format!("posterior_a_{}", anio + 1);
    assert_eq!(
        observaciones(&reporte),
        [
            observacion(
                "tramos_catalogo",
                "ultima_vez_usada",
                r#"{"id":"2"}"#,
                "anterior_a_2000"
            ),
            observacion("viaje_tramos", "cita_carga", r#"{"id":"3"}"#, &posterior),
            observacion("viajes", "fecha_inicio", r#"{"id":"3"}"#, "anterior_a_2000"),
        ]
    );
    for t in &reporte.tablas {
        assert_eq!(t.huella_cuadra, Some(true), "{}", t.tabla);
    }
    assert!(
        reporte.correcciones.is_empty(),
        "{:?}",
        reporte.correcciones
    );
    let (inicio, cita): (String, String) = sqlx::query_as(
        "SELECT (SELECT fecha_inicio::text FROM viajes WHERE id = 3), \
                (SELECT to_char(cita_carga AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI') \
                   FROM viaje_tramos WHERE id = 3)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (inicio.as_str(), cita.as_str()),
        ("1999-12-31", "2099-01-01 16:00")
    );

    // La salida estándar las cuenta; el resumen de importador_corridas solo
    // lleva conteos, sin claves.
    let texto = reporte.texto();
    assert!(
        texto.contains(
            "observación: viajes.fecha_inicio fecha_implausible anterior_a_2000: 1 filas"
        ),
        "{texto}"
    );
    let resumen = reporte.resumen();
    assert_eq!(resumen["observaciones"].as_array().unwrap().len(), 3);
    assert!(
        !resumen["observaciones"].to_string().contains("clave"),
        "{}",
        resumen["observaciones"]
    );

    // En incremental, solo las filas que copia la corrida: el viaje 3 queda
    // fuera de la ventana.
    let reporte = correr_bien(Modo::Incremental, &pool, &base).await;
    let tablas: Vec<String> = observaciones(&reporte).into_iter().map(|o| o.0).collect();
    assert!(!tablas.contains(&"viajes".to_owned()), "{tablas:?}");
    assert!(tablas.contains(&"viaje_tramos".to_owned()), "{tablas:?}");
}

// ── R13 ─────────────────────────────────────────────────────────────────

/// Las tablas de la estructura de producción que no se leen (R9).
const EXCLUIDAS_DE_PRODUCCION: [&str; 6] = [
    "backup_cierre_caida_20260930_tramos",
    "backup_cierre_caida_20260930_viajes",
    "contacto_correos",
    "contacto_telefonos",
    "import_lote_errores",
    "migracion_backup_corp_oj011_20260826",
];

/// Las 7 columnas de producción que la 0003 suma a PostgreSQL (R4).
const DE_R4: [(&str, &str); 7] = [
    ("contactos", "departamento"),
    ("despacho_origen_destino", "cliente_id"),
    ("despacho_origen_destino", "despacho_id"),
    ("despachos", "created_by"),
    ("informes_guardados", "created_at"),
    ("migration_map", "migrated_at"),
    ("usuario_tabs", "created_at"),
];

/// Las columnas de PostgreSQL que producción no tiene (R6): quedan en NULL.
const DE_R6: [(&str, &str); 10] = [
    ("contactos", "activo"),
    ("contactos", "correo"),
    ("contactos", "created_at"),
    ("contactos", "notas"),
    ("contactos", "telefono"),
    ("despacho_origen_destino", "created_at"),
    ("despacho_origen_destino", "lugar_carga"),
    ("migration_map", "created_at"),
    ("migration_map", "updated_at"),
    ("seguimiento_incidencias", "created_at"),
];

/// Las columnas que ensancha la 0003 (R5), con la longitud que debe tener el
/// valor más largo del fixture: la de producción, o más de 255 en las que
/// pasan a `text`.
const ENSANCHADAS: [(&str, &str, i64); 17] = [
    ("clientes", "slug", 160),
    ("despacho_origen_destino", "destino", 256),
    ("despacho_origen_destino", "origen", 256),
    ("despacho_origen_destino", "unidad", 100),
    ("despachos", "destino", 256),
    ("despachos", "lugar_carga", 256),
    ("despachos", "origen", 256),
    ("despachos", "ruta", 150),
    ("directorio_monitoreo", "prioridad", 190),
    ("numeros_emergencia_estado", "estado", 255),
    ("numeros_emergencia_estado", "municipio", 255),
    ("seguimiento_incidencias", "direccion", 256),
    ("seguimiento_incidencias", "tipo", 255),
    ("unidades", "economico", 100),
    ("unidades", "equipos", 256),
    ("unidades", "placas", 100),
    ("unidades", "telefonos", 256),
];

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_la_estructura_de_produccion_con_datos_sinteticos_importa_con_0(pool: PgPool) {
    let base = BaseMaria::nueva(&[maria::PRODUCCION, maria::PRODUCCION_SINTETICA]).await;

    // El fixture cubre lo que pide R13.
    let tablas = tablas_maria(&mut base.admin().await).await;
    assert_eq!(tablas.len(), 30, "{tablas:?}");
    for tabla in &tablas {
        let n = base
            .numero(&format!("SELECT COUNT(*) FROM `{tabla}`"))
            .await;
        assert!(n >= 1, "el fixture no tiene filas en {tabla}");
    }
    for (tabla, columna) in DE_R4 {
        let n = base
            .numero(&format!("SELECT COUNT(`{columna}`) FROM `{tabla}`"))
            .await;
        assert!(n >= 1, "el fixture no tiene un valor en {tabla}.{columna}");
    }
    for (tabla, columna, longitud) in ENSANCHADAS {
        let n = base
            .numero(&format!(
                "SELECT MAX(CHAR_LENGTH(`{columna}`)) FROM `{tabla}`"
            ))
            .await;
        assert!(n >= longitud, "{tabla}.{columna}: {n} < {longitud}");
    }
    assert_eq!(
        base.numero("SELECT MAX(tab_index) FROM usuario_tabs").await,
        i64::from(i32::MAX)
    );

    let mut tiempos = Vec::new();
    for (vuelta, modo) in [Modo::Completo, Modo::Incremental, Modo::Incremental]
        .into_iter()
        .enumerate()
    {
        let inicio = std::time::Instant::now();
        let reporte = correr_bien(modo, &pool, &base).await;
        tiempos.push(format!("{modo:?} {:?}", inicio.elapsed()));

        assert!(
            reporte.esquema.iter().all(|a| !a.bloquea),
            "{modo:?}: {:?}",
            reporte.esquema
        );
        assert_eq!(
            avisos(&reporte, TipoAviso::TablaExcluida),
            EXCLUIDAS_DE_PRODUCCION,
            "{modo:?}"
        );
        assert!(reporte.problemas.is_empty(), "{:?}", reporte.problemas);
        assert!(
            reporte.correcciones.is_empty(),
            "{:?}",
            reporte.correcciones
        );
        // Las 4 tablas de notificaciones del catálogo no existen en producción.
        let ausentes = avisos(&reporte, TipoAviso::TablaAusente);
        assert_eq!(ausentes.len(), 4, "{ausentes:?}");
        for t in &reporte.tablas {
            assert_eq!(t.huella_cuadra, Some(true), "{modo:?}: {}", t.tabla);
            let vacia = t.tabla == "import_lote_errores" || ausentes.contains(&t.tabla);
            assert!(
                vacia || t.filas_origen.is_some_and(|n| n >= 1),
                "{modo:?}: {} sin filas",
                t.tabla
            );
        }
        assert_eq!(filas(&pool, "import_lote_errores").await, 0, "{modo:?}");
        for (tabla, columna) in DE_R6 {
            let llenas: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
                "SELECT count({columna}) FROM {tabla}"
            )))
            .fetch_one(&pool)
            .await
            .unwrap();
            assert_eq!(llenas, 0, "{modo:?}: {tabla}.{columna}");
        }
        for (tabla, columna) in DE_R4 {
            let llenas: i64 = sqlx::query_scalar(AssertSqlSafe(format!(
                "SELECT count({columna}) FROM {tabla}"
            )))
            .fetch_one(&pool)
            .await
            .unwrap();
            assert!(llenas >= 1, "{modo:?}: {tabla}.{columna}");
        }
        if vuelta == 2 {
            for t in &reporte.tablas {
                assert_eq!(
                    (t.insertadas, t.actualizadas, t.borradas),
                    (0, 0, 0),
                    "segunda incremental: {}",
                    t.tabla
                );
            }
        }
    }
    eprintln!("R13: {}", tiempos.join(", "));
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

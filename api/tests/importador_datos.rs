//! Claves e identidades, fechas de control y datos que no se importan tal
//! cual (R10, R11, R12, R13, R14, R15).
//!
//! Necesitan las bases de compose.dev.yml arriba (ver AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::importador::{
    binario, correr, correr_bien, filas, identidades, mover_identidades, todo,
};
use comun::maria::{self, BaseMaria};
use sqlx::{AssertSqlSafe, PgPool};
use tracker_api::importador::Modo;
use tracker_api::importador::reporte::Reporte;

/// El valor que recibiría el siguiente `INSERT` sin `id`.
async fn siguiente_id(pool: &PgPool, tabla: &str) -> i64 {
    sqlx::query_scalar(AssertSqlSafe(format!(
        "SELECT nextval(pg_get_serial_sequence('public.{tabla}', 'id'))"
    )))
    .fetch_one(pool)
    .await
    .unwrap()
}

/// `(id, epoch de created_at, epoch de updated_at)` de una tabla de PostgreSQL.
async fn fechas_pg(pool: &PgPool, tabla: &str) -> Vec<(i64, i64, i64)> {
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT id, extract(epoch FROM created_at)::bigint, \
                extract(epoch FROM updated_at)::bigint \
           FROM \"{tabla}\" ORDER BY id"
    )))
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Lo mismo en el origen, leído con -06:00 fijo.
async fn fechas_maria(base: &BaseMaria, tabla: &str) -> Vec<(i64, i64, i64)> {
    let mut conn = base.admin().await;
    sqlx::raw_sql("SET time_zone = '-06:00'")
        .execute(&mut conn)
        .await
        .unwrap();
    sqlx::query_as(AssertSqlSafe(format!(
        "SELECT CAST(id AS SIGNED), \
                TIMESTAMPDIFF(SECOND, '1970-01-01 00:00:00', created_at) + 21600, \
                TIMESTAMPDIFF(SECOND, '1970-01-01 00:00:00', updated_at) + 21600 \
           FROM `{tabla}` ORDER BY id"
    )))
    .fetch_all(&mut conn)
    .await
    .unwrap()
}

// ── R10 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_mismas_claves_e_identidades_que_siguen_al_origen(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    // AUTO_INCREMENT de viajes en 51 aunque el mayor id sea 4.
    base.ejecutar(
        "INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio) \
         VALUES (50, 1, 1, 'TEMPORAL', '2026-12-11'); \
         DELETE FROM viajes WHERE id = 50;",
    )
    .await;

    correr_bien(Modo::Completo, &pool, &base).await;

    let ids: Vec<i64> = sqlx::query_scalar("SELECT id FROM viajes ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(ids, [1, 2, 3, 4]);
    assert_eq!(
        siguiente_id(&pool, "viajes").await,
        51,
        "AUTO_INCREMENT del origen"
    );
    assert_eq!(siguiente_id(&pool, "viaje_tramos").await, 12, "max(id) + 1");
    assert_eq!(siguiente_id(&pool, "contactos").await, 1, "tabla vacía");
    assert_eq!(siguiente_id(&pool, "operadores").await, 3);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r10_sin_auto_increment_en_el_origen_usa_max_mas_uno(pool: PgPool) {
    // Sin la tabla operadores en el origen, su identidad queda en 1; con filas
    // en PostgreSQL de una corrida anterior, el completo las borra igual.
    let base = BaseMaria::nueva(maria::SEED_SIN_PLANIFICADOR).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    assert_eq!(siguiente_id(&pool, "operadores").await, 1);
    assert_eq!(siguiente_id(&pool, "clientes").await, 3);
}

// ── R11 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_created_at_y_updated_at_llegan_tal_cual(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    base.ejecutar(
        "UPDATE clientes SET created_at = '2020-01-02 03:04:05', \
                             updated_at = '2021-06-07 08:09:10' WHERE id = 1;",
    )
    .await;

    correr_bien(Modo::Completo, &pool, &base).await;
    for tabla in [
        "clientes",
        "usuarios",
        "viajes",
        "viaje_tramos",
        "operadores",
    ] {
        assert_eq!(
            fechas_pg(&pool, tabla).await,
            fechas_maria(&base, tabla).await,
            "{tabla}"
        );
    }

    // La fila cambia en el origen sin que cambie su updated_at: el
    // incremental la actualiza y conserva el updated_at del origen.
    base.ejecutar(
        "UPDATE clientes SET nombre = 'Otro nombre', updated_at = updated_at WHERE id = 1;",
    )
    .await;
    correr_bien(Modo::Incremental, &pool, &base).await;
    let nombre: String = sqlx::query_scalar("SELECT nombre FROM clientes WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(nombre, "Otro nombre");
    assert_eq!(
        fechas_pg(&pool, "clientes").await,
        fechas_maria(&base, "clientes").await
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_fuera_de_una_corrida_tocar_updated_at_sigue_funcionando(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    base.ejecutar("UPDATE clientes SET updated_at = '2021-06-07 08:09:10' WHERE id = 1;")
        .await;
    correr_bien(Modo::Completo, &pool, &base).await;

    let (antes, despues): (bool, bool) = sqlx::query_as(
        "WITH previo AS (SELECT updated_at FROM clientes WHERE id = 1), \
              cambio AS (UPDATE clientes SET nombre = 'Cambio en la app' WHERE id = 1 \
                         RETURNING updated_at) \
         SELECT (SELECT updated_at < now() - interval '1 year' FROM previo), \
                (SELECT updated_at = now() FROM cambio)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(
        antes && despues,
        "el trigger no puso now() fuera de una corrida"
    );
    assert!(filas(&pool, "clientes").await > 0);
}

// ── R12 a R15 ───────────────────────────────────────────────────────────

/// Filas de las tablas que tocan los casos, para ver que nada cambió.
async fn conteos(pool: &PgPool) -> Vec<i64> {
    let mut conteos = Vec::new();
    for tabla in [
        "clientes",
        "unidades",
        "viajes",
        "viaje_tramos",
        "usuario_tabs",
        "tramos_catalogo",
        "import_plantillas_excel",
    ] {
        conteos.push(filas(pool, tabla).await);
    }
    conteos
}

/// `(tabla, columna, tipo, clave)` de cada problema o corrección, ordenados.
fn casos(lista: &serde_json::Value, campo_tipo: &str) -> Vec<(String, String, String, String)> {
    let mut casos: Vec<_> = lista
        .as_array()
        .unwrap()
        .iter()
        .map(|caso| {
            (
                caso["tabla"].as_str().unwrap().to_owned(),
                caso["columna"].as_str().unwrap_or_default().to_owned(),
                caso[campo_tipo].as_str().unwrap().to_owned(),
                caso["clave"].to_string(),
            )
        })
        .collect();
    casos.sort();
    casos
}

fn caso(tabla: &str, columna: &str, tipo: &str, clave: &str) -> (String, String, String, String) {
    (tabla.into(), columna.into(), tipo.into(), clave.into())
}

/// Un valor de cada tipo de R12, con textos marcados con SECRETO para R15.
/// El texto largo va en `unidades.operador` y el entero fuera de rango pasa
/// de 2^31: la 0003 (migracion-esquema-produccion, R5) ensanchó
/// `unidades.economico` a 100 y `usuario_tabs.tab_index` a `integer`.
const VALORES_PROBLEMATICOS: &str = "\
    ALTER TABLE unidades MODIFY operador VARCHAR(200) NULL; \
    UPDATE unidades SET operador = CONCAT('SECRETO-', REPEAT('x', 152)) WHERE id = 2; \
    UPDATE viajes SET notas = CONCAT('SECRETO', CHAR(0), 'NUL') WHERE id = 1; \
    ALTER TABLE viajes MODIFY estado \
        ENUM('planificado','en_curso','completado','cancelado','pausado') NOT NULL; \
    UPDATE viajes SET estado = 'pausado' WHERE id = 3; \
    UPDATE viajes SET estado = 'no-existe' WHERE id = 4; \
    SET SESSION check_constraint_checks = 0; \
    INSERT INTO import_plantillas_excel (id, cliente_id, mapeo_json) \
         VALUES (1, 1, '{\"SECRETO\": roto'); \
    ALTER TABLE usuario_tabs MODIFY tab_index INT UNSIGNED NOT NULL; \
    UPDATE usuario_tabs SET tab_index = 3000000000 WHERE usuario_id = 2 AND tab_index = 4; \
    UPDATE viajes SET fecha_inicio = '0000-00-00' WHERE id = 2; \
    UPDATE clientes SET created_at = '2026-00-15 10:00:00' WHERE id = 2; \
    ALTER TABLE tramos_catalogo MODIFY duracion_estimada_horas DECIMAL(8,2) NULL; \
    UPDATE tramos_catalogo SET duracion_estimada_horas = 12345.67;";

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_valores_que_postgres_no_guarda_terminan_con_2_y_se_listan_todos(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    let antes = conteos(&pool).await;
    base.ejecutar(VALORES_PROBLEMATICOS).await;

    for modo in [Modo::Completo, Modo::Incremental] {
        let reporte = correr(modo, &pool, &base).await;
        assert_eq!(reporte.codigo_salida, 2, "{modo:?}: {}", reporte.texto());
        let problemas = serde_json::to_value(&reporte.problemas).unwrap();
        assert_eq!(
            casos(&problemas, "tipo"),
            [
                caso("clientes", "created_at", "fecha_invalida", r#"{"id":"2"}"#),
                caso(
                    "import_plantillas_excel",
                    "mapeo_json",
                    "json_invalido",
                    r#"{"id":"1"}"#
                ),
                caso(
                    "tramos_catalogo",
                    "duracion_estimada_horas",
                    "decimal_fuera_de_rango",
                    r#"{"id":"1"}"#
                ),
                caso("unidades", "operador", "texto_largo", r#"{"id":"2"}"#),
                caso(
                    "usuario_tabs",
                    "tab_index",
                    "entero_fuera_de_rango",
                    r#"{"tab_index":"3000000000","usuario_id":"2"}"#
                ),
                caso("viajes", "estado", "enum_invalido", r#"{"id":"3"}"#),
                caso("viajes", "estado", "enum_invalido", r#"{"id":"4"}"#),
                caso("viajes", "fecha_inicio", "fecha_invalida", r#"{"id":"2"}"#),
                caso("viajes", "notas", "caracter_nul", r#"{"id":"1"}"#),
            ],
            "{modo:?}"
        );
        let largo = problemas
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["tipo"] == "texto_largo")
            .unwrap();
        assert_eq!(
            (largo["longitud"].as_u64(), largo["maximo"].as_u64()),
            (Some(160), Some(150))
        );
        assert_eq!(
            conteos(&pool).await,
            antes,
            "{modo:?}: escribió con problemas"
        );
    }
}

/// R12, tipo `nulo_en_columna_obligatoria`: el origen admite NULL donde
/// PostgreSQL no (aquí, `clientes.nombre` tras quitarle el NOT NULL).
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_un_nulo_en_una_columna_obligatoria_de_postgres_termina_con_2(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    let antes = conteos(&pool).await;
    base.ejecutar(
        "ALTER TABLE clientes MODIFY nombre VARCHAR(150) NULL; \
         UPDATE clientes SET nombre = NULL WHERE id = 2;",
    )
    .await;

    for modo in [Modo::Completo, Modo::Incremental] {
        let reporte = correr(modo, &pool, &base).await;
        assert_eq!(reporte.codigo_salida, 2, "{modo:?}: {}", reporte.texto());
        let problemas = serde_json::to_value(&reporte.problemas).unwrap();
        assert_eq!(
            casos(&problemas, "tipo"),
            [caso(
                "clientes",
                "nombre",
                "nulo_en_columna_obligatoria",
                r#"{"id":"2"}"#
            )],
            "{modo:?}"
        );
        assert_eq!(
            conteos(&pool).await,
            antes,
            "{modo:?}: escribió con problemas"
        );
    }
}

/// Huérfanas en FK CASCADE y RESTRICT, y choques en claves de PostgreSQL.
/// Desde migracion-esquema-produccion (R10), la de CASCADE (el tramo 500) se
/// omite y solo la de RESTRICT es un problema.
const HUERFANAS_Y_DUPLICADOS: &str = "\
    INSERT INTO viaje_tramos (id, viaje_id, tramo_numero) VALUES (500, 999, 1); \
    INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio) \
         VALUES (500, 999, 1, 'HUERFANO', '2026-12-11'); \
    ALTER TABLE clientes DROP INDEX uq_clientes_slug; \
    INSERT INTO clientes (id, nombre, slug) VALUES (3, 'Copia', 'transportes-del-norte'); \
    ALTER TABLE unidades MODIFY economico VARCHAR(50) COLLATE utf8mb4_bin NOT NULL; \
    INSERT INTO unidades (id, cliente_id, economico) VALUES (4, 1, 'tn-101');";

/// (tabla, clave) de las filas omitidas (R10 de migracion-esquema-produccion).
fn omitidas_de(reporte: &Reporte) -> Vec<(String, String)> {
    let correcciones = serde_json::to_value(&reporte.correcciones).unwrap();
    correcciones
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["regla"] == "huerfana_omitida")
        .map(|c| {
            (
                c["tabla"].as_str().unwrap().to_owned(),
                c["clave"].to_string(),
            )
        })
        .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_huerfanas_cascade_o_restrict_y_duplicados_terminan_con_2(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    base.ejecutar(HUERFANAS_Y_DUPLICADOS).await;

    let reporte = correr(Modo::Completo, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 2, "{}", reporte.texto());
    let problemas = serde_json::to_value(&reporte.problemas).unwrap();
    let mut huerfanas: Vec<(String, String, String)> = problemas
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["tipo"] == "huerfana")
        .map(|p| {
            (
                p["tabla"].as_str().unwrap().to_owned(),
                p["foranea"].as_str().unwrap().to_owned(),
                p["clave"].to_string(),
            )
        })
        .collect();
    huerfanas.sort();
    assert_eq!(
        huerfanas,
        [(
            "viajes".into(),
            "fk_viajes_cliente".into(),
            r#"{"id":"500"}"#.into()
        )]
    );
    let omitidas = omitidas_de(&reporte);
    assert_eq!(
        omitidas,
        [("viaje_tramos".to_owned(), r#"{"id":"500"}"#.to_owned())]
    );
    let mut duplicadas: Vec<(String, String, String)> = problemas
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
        .collect();
    duplicadas.sort();
    assert_eq!(
        duplicadas,
        [
            (
                "clientes".into(),
                "uq_clientes_slug".into(),
                r#"[{"id":"1"},{"id":"3"}]"#.into()
            ),
            (
                "unidades".into(),
                "uq_unidades_cliente_economico".into(),
                r#"[{"id":"1"},{"id":"4"}]"#.into()
            ),
        ]
    );
    assert_eq!(problemas.as_array().unwrap().len(), 3);
    assert_eq!(conteos(&pool).await, [0, 0, 0, 0, 0, 0, 0]);
}

/// Los choques del reporte: tabla, restricción y claves de las filas.
fn duplicadas(problemas: &serde_json::Value) -> Vec<(String, String, String)> {
    let mut duplicadas: Vec<(String, String, String)> = problemas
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
        .collect();
    duplicadas.sort();
    duplicadas
}

async fn clientes_pg(pool: &PgPool) -> Vec<(String, String)> {
    sqlx::query_as("SELECT id::text, slug FROM clientes ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// En incremental la tabla de paso solo tiene la ventana: un choque con una
/// fila que ya está en PostgreSQL (y fuera de la ventana) también es R13.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_en_incremental_un_choque_con_una_fila_que_ya_estaba_termina_con_2(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    // El origen no tiene la restricción, y el cliente 1 queda fuera de la
    // ventana del incremental.
    base.ejecutar(
        "ALTER TABLE clientes DROP INDEX uq_clientes_slug; \
         UPDATE clientes SET updated_at = '2020-01-01 00:00:00';",
    )
    .await;
    correr_bien(Modo::Completo, &pool, &base).await;
    let antes = (conteos(&pool).await, clientes_pg(&pool).await);
    let caso_1_3 = (
        "clientes".to_owned(),
        "uq_clientes_slug".to_owned(),
        r#"[{"id":"1"},{"id":"3"}]"#.to_owned(),
    );
    let caso_4_5 = (
        "clientes".to_owned(),
        "uq_clientes_slug".to_owned(),
        r#"[{"id":"4"},{"id":"5"}]"#.to_owned(),
    );

    // El PHP crea un cliente con el slug del 1: choca con una fila que ya
    // está en PostgreSQL y no está en la ventana.
    base.ejecutar(
        "INSERT INTO clientes (id, nombre, slug) VALUES (3, 'Copia', 'transportes-del-norte');",
    )
    .await;
    let reporte = correr(Modo::Incremental, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 2, "{}", reporte.texto());
    let problemas = serde_json::to_value(&reporte.problemas).unwrap();
    assert_eq!(duplicadas(&problemas), std::slice::from_ref(&caso_1_3));
    assert_eq!(problemas.as_array().unwrap().len(), 1, "{problemas}");
    assert_eq!(
        (conteos(&pool).await, clientes_pg(&pool).await),
        antes,
        "escribió con problemas"
    );

    // Y dos clientes nuevos con un mismo slug: los dos choques, cada uno con
    // sus claves.
    base.ejecutar(
        "INSERT INTO clientes (id, nombre, slug) VALUES \
           (4, 'Otra', 'slug-repetido'), (5, 'Otra más', 'slug-repetido');",
    )
    .await;
    let reporte = correr(Modo::Incremental, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 2, "{}", reporte.texto());
    let problemas = serde_json::to_value(&reporte.problemas).unwrap();
    assert_eq!(duplicadas(&problemas), [caso_1_3, caso_4_5]);
    assert_eq!(problemas.as_array().unwrap().len(), 2, "{problemas}");
    assert_eq!(
        (conteos(&pool).await, clientes_pg(&pool).await),
        antes,
        "escribió con problemas"
    );
}

/// Un caso de cada corrección de R14.
const CORREGIBLES: &str = "\
    UPDATE clientes SET nombre = CONCAT(nombre, '   ') WHERE id = 1; \
    UPDATE unidades SET activo = 2 WHERE id = 3; \
    UPDATE viaje_tramos SET salida_patio = '0000-00-00 00:00:00' WHERE id = 1; \
    UPDATE viajes SET fecha_fin = '2026-00-15' WHERE id = 1; \
    SET SESSION sql_mode = 'ALLOW_INVALID_DATES'; \
    UPDATE viaje_tramos SET cita_carga = '2026-02-30 10:00:00' WHERE id = 2; \
    UPDATE unidades SET operador_id = 999 WHERE id = 2;";

/// R13 «sin cambios» también vale para las identidades (bloqueante 1 de la
/// revisión 1, junto con R18).
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_con_codigo_2_las_identidades_quedan_como_antes(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    mover_identidades(&pool, 1000).await;
    let antes = identidades(&pool).await;
    base.ejecutar(HUERFANAS_Y_DUPLICADOS).await;

    for modo in [Modo::Completo, Modo::Incremental] {
        let reporte = correr(modo, &pool, &base).await;
        assert_eq!(reporte.codigo_salida, 2, "{modo:?}: {}", reporte.texto());
        assert_eq!(identidades(&pool).await, antes, "{modo:?}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r14_corrige_los_cuatro_casos_y_termina_normalmente(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    base.ejecutar(CORREGIBLES).await;

    let reporte = correr_bien(Modo::Completo, &pool, &base).await;
    let correcciones = serde_json::to_value(&reporte.correcciones).unwrap();
    assert_eq!(
        casos(&correcciones, "regla"),
        [
            caso("clientes", "nombre", "espacios_finales", r#"{"id":"1"}"#),
            caso(
                "unidades",
                "activo",
                "booleano_distinto_de_0_y_1",
                r#"{"id":"3"}"#
            ),
            caso(
                "unidades",
                "operador_id",
                "huerfana_a_nulo",
                r#"{"id":"2"}"#
            ),
            caso(
                "viaje_tramos",
                "cita_carga",
                "fecha_invalida_a_nulo",
                r#"{"id":"2"}"#
            ),
            caso(
                "viaje_tramos",
                "salida_patio",
                "fecha_invalida_a_nulo",
                r#"{"id":"1"}"#
            ),
            caso(
                "viajes",
                "fecha_fin",
                "fecha_invalida_a_nulo",
                r#"{"id":"1"}"#
            ),
        ]
    );
    // La huella cuadró con las correcciones aplicadas al origen (R16).
    assert!(reporte.tablas.iter().all(|t| t.huella_cuadra == Some(true)));

    let (nombre, activo, operador): (String, bool, Option<i64>) = sqlx::query_as(
        "SELECT (SELECT nombre FROM clientes WHERE id = 1), \
                (SELECT activo FROM unidades WHERE id = 3), \
                (SELECT operador_id FROM unidades WHERE id = 2)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (nombre.as_str(), activo, operador),
        ("Transportes del Norte", true, None)
    );
    let nulos: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM viaje_tramos \
                  WHERE (id = 1 AND salida_patio IS NULL) OR (id = 2 AND cita_carga IS NULL)) \
              + (SELECT count(*) FROM viajes WHERE id = 1 AND fecha_fin IS NULL)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(nulos, 3);

    // La segunda corrida reporta las mismas correcciones y deja lo mismo.
    let otra = correr_bien(Modo::Incremental, &pool, &base).await;
    assert!(otra.tablas.iter().all(|t| t.huella_cuadra == Some(true)));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r15_ni_el_reporte_ni_la_salida_ni_las_trazas_llevan_valores(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    base.ejecutar(
        "UPDATE usuarios SET password_hash = 'SECRETO-HASH', nombre = 'SECRETO-NOMBRE  ' \
          WHERE id = 1; \
         UPDATE unidades SET telefonos = 'SECRETO-TEL', operador_id = 999 WHERE id = 1; \
         UPDATE clientes SET nombre = 'SECRETO-CLIENTE   ' WHERE id = 1;",
    )
    .await;
    let destino = comun::url_postgres_de(&pool);
    let origen = base.url_lector();
    let ruta = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("reporte-r15-{}.json", base.nombre));
    let variables = [
        ("DATABASE_URL", destino.as_str()),
        ("LEGACY_DATABASE_URL", origen.as_str()),
        ("RUST_LOG", "trace"),
    ];
    let argumentos = ["importar", "completo", "--reporte", ruta.to_str().unwrap()];

    // Una corrida correcta con correcciones…
    let salida = binario(&argumentos, &variables, std::time::Duration::from_secs(120));
    assert_eq!(salida.status.code(), Some(0), "{}", todo(&salida));
    let mut visto = todo(&salida);
    visto.push_str(&std::fs::read_to_string(&ruta).unwrap());

    // …y una con problemas de cada tipo.
    base.ejecutar(VALORES_PROBLEMATICOS).await;
    let salida = binario(&argumentos, &variables, std::time::Duration::from_secs(120));
    assert_eq!(salida.status.code(), Some(2), "{}", todo(&salida));
    visto.push_str(&todo(&salida));
    visto.push_str(&std::fs::read_to_string(&ruta).unwrap());
    let corridas: Vec<String> = sqlx::query_scalar("SELECT resumen::text FROM importador_corridas")
        .fetch_all(&pool)
        .await
        .unwrap();
    visto.push_str(&corridas.join("\n"));

    assert!(visto.contains("espacios_finales") && visto.contains("texto_largo"));
    for prohibido in [
        "SECRETO",
        "Transportes del Norte",
        "admin@bitacora.local",
        "$2y$",
        "QRT1012",
    ] {
        assert!(!visto.contains(prohibido), "salió «{prohibido}»:\n{visto}");
    }
    std::fs::remove_file(&ruta).unwrap();
}

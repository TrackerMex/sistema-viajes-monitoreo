//! Conteos y huellas, resumen y reporte, y reversión si algo no cuadra
//! (R16, R17, R18).
//!
//! Necesitan las bases de compose.dev.yml arriba (ver AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::time::Duration;

use comun::importador::{
    binario, correr, correr_bien, filas, identidades, mover_identidades, todo,
};
use comun::maria::{self, BaseMaria};
use comun::url_postgres_de;
use sqlx::{ConnectOptions, PgPool};
use tracker_api::importador::Modo;
use tracker_api::importador::catalogo::TABLAS;
use tracker_api::importador::verificacion::{Huella, huellas};

/// Conteo y huella de cada tabla en las dos bases; con `cambio`, medidas
/// dentro de una transacción de PostgreSQL que aplica ese SQL y se revierte.
async fn medir(
    pool: &PgPool,
    base: &BaseMaria,
    cambio: Option<&str>,
) -> std::collections::BTreeMap<String, (Huella, Huella)> {
    let mut maria = base.lector().connect().await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    if let Some(sql) = cambio {
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql.to_owned()))
            .execute(&mut *tx)
            .await
            .unwrap();
    }
    let medidas = huellas(&mut maria, &mut tx).await.unwrap();
    tx.rollback().await.unwrap();
    medidas
}

/// Todo PostgreSQL, como texto canónico por tabla: para ver que una corrida
/// fallida no dejó nada.
async fn foto(pool: &PgPool, base: &BaseMaria) -> Vec<(String, Huella)> {
    medir(pool, base, None)
        .await
        .into_iter()
        .map(|(tabla, (_, de_pg))| (tabla, de_pg))
        .collect()
}

async fn crear_trigger(pool: &PgPool, tabla: &str, momento: &str, cuerpo: &str) {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "CREATE FUNCTION alterar_{tabla}() RETURNS trigger LANGUAGE plpgsql AS $$ \
         BEGIN {cuerpo} RETURN NEW; END; $$; \
         CREATE TRIGGER alterar_{tabla} BEFORE {momento} ON {tabla} \
         FOR EACH ROW EXECUTE FUNCTION alterar_{tabla}();"
    )))
    .execute(pool)
    .await
    .unwrap();
}

async fn ultima_corrida(pool: &PgPool) -> (i16, Option<String>) {
    sqlx::query_as(
        "SELECT codigo_salida, marca_origen::text FROM importador_corridas \
          ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

// ── R16 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_cada_tabla_cuadra_en_conteo_y_huella_antes_de_confirmar(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let reporte = correr_bien(Modo::Completo, &pool, &base).await;

    assert_eq!(reporte.tablas.len(), TABLAS.len());
    for tabla in &reporte.tablas {
        assert_eq!(tabla.huella_cuadra, Some(true), "{}", tabla.tabla);
        assert_eq!(tabla.filas_origen, tabla.filas_postgres, "{}", tabla.tabla);
    }
    let medidas = medir(&pool, &base, None).await;
    assert_eq!(medidas.len(), TABLAS.len());
    for (tabla, (de_maria, de_pg)) in medidas {
        assert_eq!(de_maria, de_pg, "{tabla}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r16_la_huella_no_depende_del_orden_y_ve_cualquier_columna(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;

    // Las mismas filas en otro orden físico: misma huella.
    let reordenada = medir(
        &pool,
        &base,
        Some(
            "CREATE TEMP TABLE copia AS SELECT * FROM usuario_tabs; \
             DELETE FROM usuario_tabs; \
             INSERT INTO usuario_tabs SELECT * FROM copia \
              ORDER BY usuario_id DESC, tab_index DESC;",
        ),
    )
    .await;
    let (de_maria, de_pg) = &reordenada["usuario_tabs"];
    assert_eq!(de_maria, de_pg);

    // Un cambio en una sola columna de una sola fila, de cada tipo, la mueve.
    let cambios = [
        (
            "viajes",
            "UPDATE viajes SET notas = coalesce(notas, '') || '.' WHERE id = 1",
        ),
        (
            "viajes",
            "UPDATE viajes SET notas = CASE WHEN notas IS NULL THEN '' END WHERE id = 3",
        ),
        (
            "viajes",
            "UPDATE viajes SET fecha_inicio = fecha_inicio + 1 WHERE id = 1",
        ),
        (
            "viajes",
            "UPDATE viajes SET estado = 'cancelado' WHERE id = 1",
        ),
        (
            "viaje_tramos",
            "UPDATE viaje_tramos SET salida_patio = salida_patio + interval '1 second' WHERE id = 1",
        ),
        (
            "clientes",
            "UPDATE clientes SET activo = NOT activo WHERE id = 1",
        ),
        (
            "clientes",
            "UPDATE clientes SET nombre = upper(nombre) || 'x' WHERE id = 1",
        ),
        ("usuarios", "UPDATE usuarios SET id = 77 WHERE id = 3"),
    ];
    for (tabla, sql) in cambios {
        let medidas = medir(&pool, &base, Some(sql)).await;
        let (de_maria, de_pg) = &medidas[tabla];
        assert_ne!(de_maria, de_pg, "la huella no vio: {sql}");
    }
}

// ── R17 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r17_imprime_una_linea_por_tabla_y_escribe_el_reporte_json(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    // Una corrección de R14 (a): espacios finales en una columna ci_ai.
    base.ejecutar("UPDATE clientes SET nombre = CONCAT(nombre, '  ') WHERE id = 1;")
        .await;
    let carpeta = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let ruta = carpeta.join(format!("reporte-r17-{}.json", base.nombre));
    let destino = url_postgres_de(&pool);
    let origen = base.url_lector();
    let variables = [
        ("DATABASE_URL", destino.as_str()),
        ("LEGACY_DATABASE_URL", origen.as_str()),
    ];

    let salida = binario(
        &["importar", "completo", "--reporte", ruta.to_str().unwrap()],
        &variables,
        Duration::from_secs(120),
    );
    assert_eq!(salida.status.code(), Some(0), "{}", todo(&salida));
    let stdout = String::from_utf8_lossy(&salida.stdout);
    for tabla in TABLAS {
        let linea = stdout
            .lines()
            .find(|l| l.split_whitespace().next() == Some(tabla))
            .unwrap_or_else(|| panic!("falta la línea de {tabla}: {stdout}"));
        for campo in [
            "origen",
            "postgres",
            "insertadas",
            "actualizadas",
            "borradas",
            "huella cuadra",
        ] {
            assert!(linea.contains(campo), "{linea}");
        }
        assert!(linea.contains("recarga completa"), "{linea}");
    }
    assert!(
        stdout.contains("corrección R14 a: clientes.nombre"),
        "{stdout}"
    );

    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&ruta).unwrap()).unwrap();
    assert_eq!(json["modo"], "completo");
    assert_eq!(json["codigo_salida"], 0);
    assert!(json["marca_origen"].as_str().unwrap().ends_with("-06:00"));
    let tablas = json["tablas"].as_array().unwrap();
    assert_eq!(tablas.len(), TABLAS.len());
    let viajes = tablas.iter().find(|t| t["tabla"] == "viajes").unwrap();
    for campo in [
        "filas_origen",
        "filas_postgres",
        "insertadas",
        "actualizadas",
        "borradas",
        "recargada",
        "huella_cuadra",
    ] {
        assert!(!viajes[campo].is_null(), "falta {campo}: {viajes}");
    }
    assert_eq!(viajes["filas_origen"], 4);
    assert_eq!(
        json["correcciones"],
        serde_json::json!([{
            "tabla": "clientes",
            "columna": "nombre",
            "clave": { "id": "1" },
            "regla": "espacios_finales"
        }])
    );
    assert_eq!(json["problemas"], serde_json::json!([]));

    // Con un problema (R12), el reporte lo lista con su clave primaria.
    base.ejecutar("UPDATE viajes SET estado = '' WHERE id = 2;")
        .await;
    let salida = binario(
        &[
            "importar",
            "incremental",
            "--reporte",
            ruta.to_str().unwrap(),
        ],
        &variables,
        Duration::from_secs(120),
    );
    assert_eq!(salida.status.code(), Some(2), "{}", todo(&salida));
    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&ruta).unwrap()).unwrap();
    assert_eq!(json["modo"], "incremental");
    assert_eq!(json["codigo_salida"], 2);
    assert_eq!(
        json["problemas"],
        serde_json::json!([{
            "tabla": "viajes",
            "columna": "estado",
            "clave": { "id": "2" },
            "tipo": "enum_invalido"
        }])
    );
    std::fs::remove_file(&ruta).unwrap();
}

// ── R18 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_si_una_huella_no_cuadra_revierte_todo_y_termina_con_3(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    let antes = foto(&pool, &base).await;

    // Algo en PostgreSQL altera lo que el importador escribe en viajes.
    crear_trigger(&pool, "viajes", "INSERT", "NEW.notas := 'alterado';").await;
    base.ejecutar("UPDATE viajes SET folio = 'R18' WHERE id = 1;")
        .await;

    let reporte = correr(Modo::Completo, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 3, "{}", reporte.texto());
    assert!(reporte.mensaje.contains("viajes"), "{}", reporte.mensaje);
    let viajes = reporte.tablas.iter().find(|t| t.tabla == "viajes").unwrap();
    assert_eq!(viajes.huella_cuadra, Some(false));
    assert_eq!(foto(&pool, &base).await, antes, "no revirtió");
    assert_eq!(ultima_corrida(&pool).await, (3, None));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_en_incremental_tras_recargar_si_sigue_sin_cuadrar_termina_con_3(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    correr_bien(Modo::Completo, &pool, &base).await;
    let antes = foto(&pool, &base).await;

    crear_trigger(
        &pool,
        "clientes",
        "INSERT OR UPDATE",
        "NEW.slug := NEW.slug || '-alterado';",
    )
    .await;
    base.ejecutar("UPDATE clientes SET nombre = 'Nuevo' WHERE id = 1;")
        .await;

    let reporte = correr(Modo::Incremental, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 3, "{}", reporte.texto());
    assert!(reporte.mensaje.contains("clientes"), "{}", reporte.mensaje);
    let clientes = reporte
        .tablas
        .iter()
        .find(|t| t.tabla == "clientes")
        .unwrap();
    assert!(clientes.recargada, "debía intentar la recarga de R21 antes");
    assert_eq!(foto(&pool, &base).await, antes, "no revirtió");
}

/// Una corrida correcta y luego las identidades lejos de lo que pondría
/// cualquier corrida: si una corrida fallida las toca, se nota.
async fn con_identidades_movidas(pool: &PgPool, base: &BaseMaria) -> Vec<(String, (i64, bool))> {
    correr_bien(Modo::Completo, pool, base).await;
    mover_identidades(pool, 1000).await;
    let antes: Vec<_> = identidades(pool).await.into_iter().collect();
    assert!(antes.len() > 20, "{antes:?}");
    assert!(antes.iter().all(|(_, (valor, _))| *valor >= 1000));
    antes
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_tras_un_codigo_3_las_identidades_quedan_como_antes(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let antes = con_identidades_movidas(&pool, &base).await;
    crear_trigger(&pool, "viajes", "INSERT", "NEW.notas := 'alterado';").await;
    base.ejecutar("UPDATE viajes SET folio = 'R18' WHERE id = 1;")
        .await;

    let reporte = correr(Modo::Completo, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 3, "{}", reporte.texto());
    let despues: Vec<_> = identidades(&pool).await.into_iter().collect();
    assert_eq!(despues, antes, "la corrida revertida movió identidades");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_tras_un_codigo_3_en_incremental_con_recarga_las_identidades_quedan_como_antes(
    pool: PgPool,
) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let antes = con_identidades_movidas(&pool, &base).await;
    crear_trigger(
        &pool,
        "clientes",
        "INSERT OR UPDATE",
        "NEW.slug := NEW.slug || '-alterado';",
    )
    .await;
    base.ejecutar("UPDATE clientes SET nombre = 'Nuevo' WHERE id = 1;")
        .await;

    let reporte = correr(Modo::Incremental, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 3, "{}", reporte.texto());
    let despues: Vec<_> = identidades(&pool).await.into_iter().collect();
    assert_eq!(despues, antes, "la corrida revertida movió identidades");
}

/// R3: un error al confirmar (aquí, un trigger diferido que falla en el
/// `COMMIT`) llega después de ajustar las identidades: también se revierten.
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r3_si_falla_el_commit_las_identidades_quedan_como_antes(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    let antes = con_identidades_movidas(&pool, &base).await;
    let filas_antes = foto(&pool, &base).await;
    sqlx::raw_sql(
        "CREATE FUNCTION fallar_al_confirmar() RETURNS trigger LANGUAGE plpgsql AS $$ \
         BEGIN RAISE EXCEPTION 'falla al confirmar'; END; $$; \
         CREATE CONSTRAINT TRIGGER fallar_al_confirmar AFTER INSERT ON viajes \
         DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION fallar_al_confirmar();",
    )
    .execute(&pool)
    .await
    .unwrap();

    let reporte = correr(Modo::Completo, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 1, "{}", reporte.texto());
    assert!(reporte.mensaje.contains("P0001"), "{}", reporte.mensaje);
    assert_eq!(foto(&pool, &base).await, filas_antes, "no revirtió");
    let despues: Vec<_> = identidades(&pool).await.into_iter().collect();
    assert_eq!(despues, antes, "la corrida revertida movió identidades");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r18_un_json_distinto_tambien_descuadra(pool: PgPool) {
    let base = BaseMaria::nueva(maria::CON_SEED).await;
    base.ejecutar(
        "INSERT INTO import_plantillas_excel (id, cliente_id, mapeo_json) \
         VALUES (1, 1, '{\"folio\": \"A\"}');",
    )
    .await;
    crear_trigger(
        &pool,
        "import_plantillas_excel",
        "INSERT",
        "NEW.mapeo_json := '{\"folio\": \"B\"}';",
    )
    .await;

    let reporte = correr(Modo::Completo, &pool, &base).await;
    assert_eq!(reporte.codigo_salida, 3, "{}", reporte.texto());
    assert!(
        reporte.mensaje.contains("import_plantillas_excel"),
        "{}",
        reporte.mensaje
    );
    assert_eq!(filas(&pool, "import_plantillas_excel").await, 0);
    assert_eq!(filas(&pool, "clientes").await, 0);
}

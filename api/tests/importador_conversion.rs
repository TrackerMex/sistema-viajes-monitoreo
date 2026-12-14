//! Conversión de valores de MariaDB a PostgreSQL (R8, R9): la función pura
//! `importador::conversion::convertir` y una corrida de punta a punta.
//!
//! Las de punta a punta necesitan las bases de compose.dev.yml arriba.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::importador::correr_bien;
use comun::maria::{self, BaseMaria};
use sqlx::PgPool;
use tracker_api::importador::Modo;
use tracker_api::importador::conversion::{Problema, Regla, Salida, TipoDestino, convertir};

/// Un cliente, una unidad y un viaje mínimos (ids 1), en una base vacía.
const BASE_MINIMA: &str = "\
    INSERT INTO clientes (id, nombre, slug) VALUES (1, 'Cliente', 'cliente'); \
    INSERT INTO unidades (id, cliente_id, economico) VALUES (1, 1, 'U-1'); \
    INSERT INTO viajes (id, cliente_id, unidad_id, folio, fecha_inicio) \
         VALUES (1, 1, 1, 'F-1', '2026-12-11');";

fn valor(texto: &str) -> Salida {
    Salida::Valor(Some(texto.to_owned()))
}

/// Un instante de PostgreSQL en UTC, `AAAA-MM-DDTHH:MM:SSZ`.
async fn utc(pool: &PgPool, sql: &str) -> String {
    let consulta =
        format!("SELECT to_char(({sql}) AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')");
    sqlx::query_scalar(sqlx::AssertSqlSafe(consulta))
        .fetch_one(pool)
        .await
        .unwrap()
}

// ── R8 ──────────────────────────────────────────────────────────────────

#[test]
fn r8_datetime_se_lee_con_el_desfase_fijo_menos_6() {
    let instante = TipoDestino::Instante;
    assert_eq!(
        convertir(Some("2026-12-11 09:30:00"), &instante, true),
        valor("2026-12-11 09:30:00-06:00")
    );
    // En julio de 2022 México tenía horario de verano: no importa.
    assert_eq!(
        convertir(Some("2022-07-01 10:00:00"), &instante, true),
        valor("2022-07-01 10:00:00-06:00")
    );
    assert_eq!(
        convertir(Some("2026-12-11 09:30:00.250000"), &instante, false),
        valor("2026-12-11 09:30:00.250000-06:00")
    );
    assert_eq!(
        convertir(Some("2026-12-11"), &TipoDestino::Fecha, false),
        valor("2026-12-11")
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r8_datetime_timestamp_y_date_llegan_como_el_mismo_instante(pool: PgPool) {
    let base = BaseMaria::nueva(maria::SOLO_ESQUEMA).await;
    base.ejecutar(BASE_MINIMA).await;
    base.ejecutar(
        "INSERT INTO viaje_tramos (id, viaje_id, salida_patio, cita_carga) \
         VALUES (1, 1, '2026-12-11 09:30:00', '2022-07-01 10:00:00'); \
         SET time_zone = '+00:00'; \
         INSERT INTO tramos_catalogo (id, cliente_id, etiqueta, created_at, updated_at) \
         VALUES (1, 1, 'T', '2026-12-11 15:30:00', '2026-12-11 15:30:00');",
    )
    .await;

    correr_bien(Modo::Completo, &pool, &base).await;

    assert_eq!(
        utc(&pool, "SELECT salida_patio FROM viaje_tramos WHERE id = 1").await,
        "2026-12-11T15:30:00Z"
    );
    assert_eq!(
        utc(&pool, "SELECT cita_carga FROM viaje_tramos WHERE id = 1").await,
        "2022-07-01T16:00:00Z",
        "el horario de verano de 2022 no debe mover la hora"
    );
    assert_eq!(
        utc(&pool, "SELECT created_at FROM tramos_catalogo WHERE id = 1").await,
        "2026-12-11T15:30:00Z",
        "un TIMESTAMP conserva su instante"
    );
    let fecha: String = sqlx::query_scalar("SELECT fecha_inicio::text FROM viajes WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(fecha, "2026-12-11");
}

// ── R9 ──────────────────────────────────────────────────────────────────

#[test]
fn r9_enum_booleanos_numeros_y_texto_se_convierten_sin_perdida() {
    let estado = TipoDestino::Enum(vec!["planificado".into(), "en_curso".into()]);
    assert_eq!(
        convertir(Some("en_curso"), &estado, false),
        valor("en_curso")
    );

    let booleano = TipoDestino::Booleano;
    assert_eq!(convertir(Some("0"), &booleano, false), valor("false"));
    assert_eq!(convertir(Some("1"), &booleano, false), valor("true"));

    let bigint = TipoDestino::desde_postgres("bigint", "", None).unwrap();
    assert_eq!(
        convertir(Some("4294967295"), &bigint, false),
        valor("4294967295")
    );
    let decimal = TipoDestino::desde_postgres("numeric(5,2)", "", None).unwrap();
    assert_eq!(convertir(Some("123.45"), &decimal, true), valor("123.45"));
    assert_eq!(convertir(Some("-0.50"), &decimal, true), valor("-0.50"));

    let texto = TipoDestino::desde_postgres("text", "", None).unwrap();
    let raro = "Ñandú 🚚 José\nlínea 2\tcon tab y espacios al final   ";
    assert_eq!(convertir(Some(raro), &texto, true), valor(raro));
    assert_eq!(convertir(None, &texto, true), Salida::Valor(None));
}

#[test]
fn r9_json_conserva_el_valor() {
    let json = TipoDestino::Json;
    let texto = r#"{"b": 1,   "a": [1, 2, "ñ"]}"#;
    assert_eq!(convertir(Some(texto), &json, false), valor(texto));
}

#[test]
fn r9_tipos_de_postgres_que_entiende_el_importador() {
    let casos = [
        ("smallint", "", true),
        ("integer", "", true),
        ("bigint", "", true),
        ("boolean", "", true),
        ("text", "", true),
        ("character varying(150)", "ci_ai", true),
        ("numeric(5,2)", "", true),
        ("jsonb", "", true),
        ("date", "", true),
        ("timestamp with time zone", "", true),
        ("bytea", "", false),
        ("geometry", "", false),
    ];
    for (formato, collation, entiende) in casos {
        assert_eq!(
            TipoDestino::desde_postgres(formato, collation, None).is_some(),
            entiende,
            "{formato}"
        );
    }
    assert_eq!(
        TipoDestino::desde_postgres("character varying(150)", "ci_ai", None),
        Some(TipoDestino::Texto {
            maximo: Some(150),
            ci_ai: true
        })
    );
}

#[test]
fn r9_valores_que_no_caben_no_se_convierten_en_silencio() {
    // Lo que no es R9 cae en R12 o R14: nunca se trunca ni se redondea.
    let decimal = TipoDestino::desde_postgres("numeric(5,2)", "", None).unwrap();
    assert_eq!(
        convertir(Some("1234.5"), &decimal, true),
        Salida::Problema(Problema::DecimalFueraDeRango)
    );
    assert_eq!(
        convertir(Some("1.234"), &decimal, true),
        Salida::Problema(Problema::DecimalFueraDeRango)
    );
    let entero = TipoDestino::desde_postgres("integer", "", None).unwrap();
    assert_eq!(
        convertir(Some("2147483648"), &entero, false),
        Salida::Problema(Problema::EnteroFueraDeRango)
    );
    assert_eq!(
        convertir(Some("7"), &TipoDestino::Booleano, false),
        Salida::Corregido {
            valor: Some("true".to_owned()),
            regla: Regla::BooleanoDistintoDe0Y1
        }
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r9_enum_boolean_json_numeros_y_texto_llegan_iguales(pool: PgPool) {
    let base = BaseMaria::nueva(maria::SOLO_ESQUEMA).await;
    base.ejecutar(BASE_MINIMA).await;
    base.ejecutar(
        "UPDATE clientes SET activo = 0 WHERE id = 1; \
         UPDATE viajes SET estado = 'en_curso', \
                notas = 'Ñandú 🚚 José\\nlínea 2\\tfin con espacios   ' WHERE id = 1; \
         INSERT INTO usuarios (id, email, password_hash, nombre, role) \
         VALUES (1, 'a@b.mx', 'x', 'Usuario', 'editor'); \
         INSERT INTO tramos_catalogo \
                (id, cliente_id, etiqueta, duracion_estimada_horas, veces_usada, es_favorito) \
         VALUES (1, 1, 'T', 123.45, 4294967295, 1); \
         INSERT INTO import_plantillas_excel (id, cliente_id, mapeo_json, encabezados_json) \
         VALUES (1, 1, '{\"b\": 1,   \"a\": [1, 2, \"ñ\"]}', NULL);",
    )
    .await;

    correr_bien(Modo::Completo, &pool, &base).await;

    let (activo, estado, notas): (bool, String, String) = sqlx::query_as(
        "SELECT c.activo, v.estado::text, v.notas \
           FROM clientes c JOIN viajes v ON v.cliente_id = c.id WHERE c.id = 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(!activo);
    assert_eq!(estado, "en_curso");
    assert_eq!(notas, "Ñandú 🚚 José\nlínea 2\tfin con espacios   ");

    let rol: String = sqlx::query_scalar("SELECT role::text FROM usuarios WHERE id = 1")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rol, "editor");

    let (horas, veces, favorito): (String, i64, bool) = sqlx::query_as(
        "SELECT duracion_estimada_horas::text, veces_usada, es_favorito \
           FROM tramos_catalogo WHERE id = 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (horas.as_str(), veces, favorito),
        ("123.45", 4_294_967_295, true)
    );

    let mismo_json: bool = sqlx::query_scalar(
        "SELECT mapeo_json = '{\"a\": [1, 2, \"ñ\"], \"b\": 1}'::jsonb \
                AND encabezados_json IS NULL \
           FROM import_plantillas_excel WHERE id = 1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(mismo_json, "el JSON no llegó con el mismo valor");
}

//! Qué unidad lleva cada equipo GPS (specs/mapa-en-vivo, R2, enmienda del
//! 2026-12-17): la tabla `gps_equipos` y los comandos `tracker-api gps`.
//!
//! Necesita la base PostgreSQL de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::process::Output;
use std::time::Duration;

use comun::importador::{binario, todo};
use comun::lectura::{BAJIO, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, escenario};
use serde_json::{Value, json};
use sqlx::PgPool;
use tracker_api::db::sesion::transaccion_de_usuario;
use tracker_api::domain::roles::{Rol, Usuario};

/// Unidades: 911 y 912 de dos clientes con el mismo económico, 913 dada de
/// baja y 914 de un cliente inactivo.
const UNIDADES: &str = "
INSERT INTO clientes (id, nombre, slug, activo) OVERRIDING SYSTEM VALUE VALUES
  (901, 'Cliente A', 'a', true), (902, 'Cliente B', 'b', true), (903, 'Cliente C', 'c', false);
INSERT INTO unidades (id, cliente_id, economico, equipos, activo) OVERRIDING SYSTEM VALUE VALUES
  (911, 901, 'T-01', 'EQ-1', true), (912, 902, 'T-01', NULL, true),
  (913, 901, 'T-03', NULL, false), (914, 903, 'T-04', NULL, true);
SELECT tracker_cambiar_fase(true, 'prueba');";

async fn sembrar(pool: &PgPool) {
    sqlx::raw_sql(UNIDADES).execute(pool).await.unwrap();
}

fn gps(pool: &PgPool, argumentos: &[&str]) -> Output {
    let url = comun::url_postgres_de(pool);
    let mut todos = vec!["gps"];
    todos.extend_from_slice(argumentos);
    binario(&todos, &[("DATABASE_URL", &url)], Duration::from_secs(30))
}

/// Corre la orden y exige su código y un texto de su salida.
fn exigir(pool: &PgPool, argumentos: &[&str], codigo: i32, texto: &str) -> String {
    let output = gps(pool, argumentos);
    let salida = todo(&output);
    assert_eq!(
        output.status.code(),
        Some(codigo),
        "{argumentos:?}: {salida}"
    );
    assert!(
        salida.contains(texto),
        "{argumentos:?} sin «{texto}»: {salida}"
    );
    salida
}

fn vincular<'a>(equipo: &'a str, unidad: &'a str) -> [&'a str; 7] {
    [
        "vincular", "--equipo", equipo, "--unidad", unidad, "--por", "Ana",
    ]
}

fn desvincular(equipo: &str) -> [&str; 5] {
    ["desvincular", "--equipo", equipo, "--por", "Bea"]
}

/// (equipo, unidad, quién), por equipo.
async fn equipos(pool: &PgPool) -> Vec<(String, i64, String)> {
    sqlx::query_as(
        "SELECT identificador, unidad_id, confirmado_por FROM gps_equipos ORDER BY identificador",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

type Evento = (String, String, i64, Option<i64>, String, Value, Value);

/// (acción, entidad, entidad_id, cliente_id, actor, antes, después), en orden.
async fn eventos(pool: &PgPool) -> Vec<Evento> {
    sqlx::query_as::<_, (String, String, i64, Option<i64>, String, String, String)>(
        "SELECT accion, entidad, entidad_id, cliente_id, actor_nombre, \
                coalesce(antes, 'null')::text, coalesce(despues, 'null')::text \
           FROM bitacora_eventos ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
    .into_iter()
    .map(|(accion, entidad, id, cliente, actor, antes, despues)| {
        (
            accion,
            entidad,
            id,
            cliente,
            actor,
            serde_json::from_str(&antes).unwrap(),
            serde_json::from_str(&despues).unwrap(),
        )
    })
    .collect()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_vincular_desvincular_y_lista_con_su_evento(pool: PgPool) {
    sembrar(&pool).await;
    // Se guarda normalizado y se reconoce escrito de otra forma.
    let salida = exigir(&pool, &vincular(" Eq-7 ", "911"), 0, "eq-7");
    assert!(
        salida.contains("911") && salida.contains("Cliente A"),
        "{salida}"
    );
    exigir(&pool, &vincular("EQ-7", "911"), 0, "sin cambios");
    assert_eq!(
        equipos(&pool).await,
        [("eq-7".to_owned(), 911, "Ana".to_owned())]
    );
    // Una unidad puede llevar varios.
    exigir(&pool, &vincular("EQ-8", "911"), 0, "eq-8");
    let lista = exigir(
        &pool,
        &["lista"],
        0,
        "eq-7\t911\tT-01\tCliente A\tactiva\tAna",
    );
    assert!(
        lista.starts_with("equipo\tunidad\teconomico\tcliente\testado\tconfirmado_por\t"),
        "{lista}"
    );
    assert_eq!(lista.trim().lines().count(), 3, "{lista}");

    exigir(&pool, &desvincular(" eq-7"), 0, "eq-7");
    assert_eq!(equipos(&pool).await.len(), 1);
    exigir(&pool, &desvincular("EQ-7"), 2, "no está vinculado");

    let de = |equipo: &str| json!({"equipo": equipo, "economico": "T-01"});
    let evento = |accion: &str, actor: &str, antes: Value, despues: Value| -> Evento {
        (
            accion.to_owned(),
            "gps_equipo".to_owned(),
            911,
            None,
            format!("Operador: {actor}"),
            antes,
            despues,
        )
    };
    assert_eq!(
        eventos(&pool).await,
        [
            evento("gps_equipo_vinculado", "Ana", Value::Null, de("eq-7")),
            evento("gps_equipo_vinculado", "Ana", Value::Null, de("eq-8")),
            evento("gps_equipo_desvinculado", "Bea", de("eq-7"), Value::Null),
        ],
        "lo que no cambió nada no deja evento"
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_un_equipo_de_otra_unidad_no_se_mueve_sin_desvincularlo(pool: PgPool) {
    sembrar(&pool).await;
    exigir(&pool, &vincular("EQ-7", "911"), 0, "eq-7");
    let salida = exigir(&pool, &vincular("eq-7", "912"), 2, "911");
    assert!(
        salida.contains("Cliente A") && salida.contains("desvincular"),
        "{salida}"
    );
    assert_eq!(
        equipos(&pool).await,
        [("eq-7".to_owned(), 911, "Ana".to_owned())]
    );
    assert_eq!(eventos(&pool).await.len(), 1);

    exigir(&pool, &desvincular("EQ-7"), 0, "eq-7");
    exigir(&pool, &vincular("EQ-7", "912"), 0, "Cliente B");
    assert_eq!(
        equipos(&pool).await,
        [("eq-7".to_owned(), 912, "Ana".to_owned())]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_dos_operadores_a_la_vez_dejan_el_equipo_en_una_sola_unidad(pool: PgPool) {
    sembrar(&pool).await;
    let (uno, otro) = std::thread::scope(|hilos| {
        let uno = hilos.spawn(|| gps(&pool, &vincular("EQ-7", "911")));
        let otro = hilos.spawn(|| gps(&pool, &vincular("EQ-7", "912")));
        (uno.join().unwrap(), otro.join().unwrap())
    });
    let mut codigos = [uno.status.code(), otro.status.code()];
    codigos.sort();
    assert_eq!(
        codigos,
        [Some(0), Some(2)],
        "{} {}",
        todo(&uno),
        todo(&otro)
    );
    assert_eq!(equipos(&pool).await.len(), 1);
    assert_eq!(eventos(&pool).await.len(), 1);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_vincular_exige_una_unidad_activa_de_un_cliente_activo(pool: PgPool) {
    sembrar(&pool).await;
    for (unidad, motivo) in [
        ("999", "no existe"),
        ("913", "dada de baja"),
        ("914", "cliente inactivo"),
    ] {
        exigir(&pool, &vincular("EQ-7", unidad), 2, motivo);
    }
    assert_eq!(equipos(&pool).await, []);
    assert_eq!(eventos(&pool).await, []);

    // La lista dice por qué un equipo confirmado dejó de valer.
    exigir(&pool, &vincular("EQ-7", "911"), 0, "eq-7");
    for (cambio, estado) in [
        (
            "UPDATE unidades SET activo = false WHERE id = 911",
            "unidad dada de baja",
        ),
        (
            "UPDATE unidades SET activo = true WHERE id = 911; \
             UPDATE clientes SET activo = false WHERE id = 901",
            "cliente inactivo",
        ),
        (
            "UPDATE gps_equipos SET unidad_id = 999",
            "unidad inexistente",
        ),
    ] {
        sqlx::raw_sql(cambio).execute(&pool).await.unwrap();
        exigir(&pool, &["lista"], 0, estado);
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_los_equipos_solo_cambian_con_la_escritura_encendida(pool: PgPool) {
    sembrar(&pool).await;
    exigir(&pool, &vincular("EQ-7", "911"), 0, "eq-7");
    sqlx::raw_sql("SELECT tracker_cambiar_fase(false, 'prueba')")
        .execute(&pool)
        .await
        .unwrap();
    exigir(&pool, &vincular("EQ-8", "911"), 5, "solo lectura");
    exigir(&pool, &desvincular("EQ-7"), 5, "solo lectura");
    exigir(&pool, &["lista"], 0, "eq-7");
    let mut cambio = pool.begin().await.unwrap();
    sqlx::query("SELECT tracker_cambiar_fase(true, 'prueba')")
        .execute(&mut *cambio)
        .await
        .unwrap();
    exigir(&pool, &desvincular("EQ-7"), 4, "cambio de fase en curso");
    cambio.rollback().await.unwrap();
    assert_eq!(equipos(&pool).await.len(), 1);
    assert_eq!(eventos(&pool).await.len(), 1);
}

#[test]
fn r2_argumentos_de_gps_invalidos_terminan_con_1_y_el_uso_sin_conectarse() {
    let largo = "x".repeat(101);
    for argumentos in [
        vec!["gps"],
        vec!["gps", "borrar"],
        vec!["gps", "lista", "--todos"],
        vec!["gps", "vincular", "--equipo", "EQ-7", "--por", "Ana"],
        vec!["gps", "vincular", "--equipo", "EQ-7", "--unidad", "911"],
        vec!["gps", "vincular", "--unidad", "911", "--por", "Ana"],
        vec![
            "gps", "vincular", "--equipo", " ", "--unidad", "911", "--por", "Ana",
        ],
        vec![
            "gps", "vincular", "--equipo", &largo, "--unidad", "911", "--por", "Ana",
        ],
        vec![
            "gps", "vincular", "--equipo", "EQ\n7", "--unidad", "911", "--por", "Ana",
        ],
        vec![
            "gps", "vincular", "--equipo", "--unidad", "911", "--por", "Ana",
        ],
        vec![
            "gps", "vincular", "--equipo", "EQ-7", "--unidad", "0", "--por", "Ana",
        ],
        vec![
            "gps", "vincular", "--equipo", "EQ-7", "--unidad", "T-01", "--por", "Ana",
        ],
        vec!["gps", "desvincular", "--equipo", "EQ-7"],
        vec!["gps", "desvincular", "--equipo", "EQ-7", "--por", " "],
        vec![
            "gps",
            "desvincular",
            "--equipo",
            "A",
            "--equipo",
            "B",
            "--por",
            "Ana",
        ],
        vec![
            "gps",
            "desvincular",
            "--equipo",
            "EQ-7",
            "--unidad",
            "9",
            "--por",
            "Ana",
        ],
    ] {
        let output = binario(&argumentos, &[], Duration::from_secs(10));
        let texto = todo(&output);
        assert_eq!(output.status.code(), Some(1), "{argumentos:?}: {texto}");
        assert!(texto.contains("uso:"), "{argumentos:?}: {texto}");
        assert!(!texto.contains("DATABASE_URL"), "{argumentos:?}: {texto}");
    }
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_nadie_con_sesion_lee_ni_escribe_los_equipos_aun_con_sql_directo(pool: PgPool) {
    escenario(&pool).await;
    sqlx::raw_sql(
        "INSERT INTO gps_equipos (identificador, unidad_id, confirmado_por) \
         VALUES ('eq-7', 3, 'prueba')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let con_rls: bool = sqlx::query_scalar(
        "SELECT relrowsecurity FROM pg_class WHERE oid = 'public.gps_equipos'::regclass",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(con_rls);
    for (id, rol, clientes) in [
        (EDITOR_BAJIO, Rol::ClienteEditor, vec![BAJIO]),
        (LECTOR_BAJIO, Rol::ClienteLector, vec![BAJIO]),
        (MONITORISTA, Rol::Monitorista, vec![]),
    ] {
        let quien = Usuario { id, rol, clientes };
        for sentencia in [
            "SELECT * FROM gps_equipos",
            "SELECT count(*) FROM gps_equipos",
            "INSERT INTO gps_equipos (identificador, unidad_id, confirmado_por) \
             VALUES ('eq-8', 3, 'yo')",
            "UPDATE gps_equipos SET unidad_id = 1",
            "DELETE FROM gps_equipos",
            "TRUNCATE gps_equipos",
        ] {
            let mut tx = transaccion_de_usuario(&pool, &quien).await.unwrap();
            let error = sqlx::query(sentencia)
                .execute(tx.conexion())
                .await
                .expect_err(sentencia);
            assert_eq!(
                error.as_database_error().unwrap().code().as_deref(),
                Some("42501"),
                "{quien:?}, {sentencia}: {error}"
            );
            tx.rollback().await.unwrap();
        }
    }
    // El rol del receptor tampoco: solo pasa por la función.
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SET LOCAL ROLE tracker_servicio")
        .execute(&mut *tx)
        .await
        .unwrap();
    let error = sqlx::query("SELECT * FROM gps_equipos")
        .execute(&mut *tx)
        .await
        .unwrap_err();
    assert_eq!(
        error.as_database_error().unwrap().code().as_deref(),
        Some("42501")
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r2_el_evento_de_un_equipo_solo_lo_ve_monitoreo_y_nadie_lo_inventa(pool: PgPool) {
    escenario(&pool).await;
    sqlx::raw_sql("SELECT tracker_cambiar_fase(true, 'prueba')")
        .execute(&pool)
        .await
        .unwrap();
    // LB-201, del cliente de estos dos usuarios.
    exigir(&pool, &vincular("EQ-7", "3"), 0, "eq-7");
    let cuantos = "SELECT count(*) FROM bitacora_eventos WHERE entidad = 'gps_equipo'";
    for (id, rol, clientes, ve) in [
        (MONITORISTA, Rol::Monitorista, vec![], 1),
        (EDITOR_BAJIO, Rol::ClienteEditor, vec![BAJIO], 0),
        (LECTOR_BAJIO, Rol::ClienteLector, vec![BAJIO], 0),
    ] {
        let quien = Usuario { id, rol, clientes };
        let mut tx = transaccion_de_usuario(&pool, &quien).await.unwrap();
        let vistos: i64 = sqlx::query_scalar(cuantos)
            .fetch_one(tx.conexion())
            .await
            .unwrap();
        assert_eq!(vistos, ve, "{quien:?}");
        let inventado = sqlx::query(
            "INSERT INTO bitacora_eventos (operacion_id, actor_id, actor_nombre, accion, entidad, \
                                           entidad_id) \
             SELECT gen_random_uuid(), u.id, u.nombre, 'gps_equipo_vinculado', 'gps_equipo', 3 \
               FROM usuarios u WHERE u.id = $1",
        )
        .bind(id)
        .execute(tx.conexion())
        .await
        .unwrap_err();
        assert_eq!(
            inventado.as_database_error().unwrap().code().as_deref(),
            Some("42501"),
            "{quien:?}: {inventado}"
        );
        tx.rollback().await.unwrap();
    }
    // Tampoco el dueño escribe un evento de equipo con cliente o campos de más.
    for (campos, valores) in [
        ("cliente_id", "2"),
        ("folio", "'F-1'"),
        ("despues", "'{\"secreto\": \"x\"}'::jsonb"),
        ("motivo", "'x'"),
    ] {
        let error = sqlx::query(sqlx::AssertSqlSafe(format!(
            "INSERT INTO bitacora_eventos (operacion_id, actor_nombre, accion, entidad, \
                                           entidad_id, {campos}) \
             VALUES (gen_random_uuid(), 'Operador: Ana', 'gps_equipo_vinculado', 'gps_equipo', \
                     3, {valores})"
        )))
        .execute(&pool)
        .await
        .unwrap_err();
        assert!(
            error.as_database_error().unwrap().is_check_violation(),
            "{campos}: {error}"
        );
    }
}

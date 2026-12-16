//! migracion-lectura-viajes, R19–R21: aislamiento por cliente de las rutas
//! de lectura, con el filtro explícito de la consulta y con RLS.
//!
//! Necesita las bases de compose.dev.yml arriba (AGENTS.md §9.4).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::lectura::{LECTOR_BAJIO, LECTOR_DOS_CLIENTES, escenario};
use sqlx::PgPool;
use tracker_api::db::sesion::transaccion_de_usuario;
use tracker_api::domain::roles::{Rol, Usuario};

fn lector(id: i64, clientes: &[i64]) -> Usuario {
    Usuario {
        id,
        rol: Rol::ClienteLector,
        clientes: clientes.to_vec(),
    }
}

/// Ids que `usuario` ve de `tabla` sin ningún filtro: solo RLS.
async fn ids_por_rls(pool: &PgPool, usuario: &Usuario, tabla: &str) -> Vec<i64> {
    let mut tx = transaccion_de_usuario(pool, usuario).await.unwrap();
    let consulta = match tabla {
        "seguimiento_despacho" => "SELECT id FROM seguimiento_despacho ORDER BY id",
        "despacho_origen_destino" => "SELECT id FROM despacho_origen_destino ORDER BY id",
        "seguimiento_incidencias" => {
            "SELECT seguimiento_id FROM seguimiento_incidencias ORDER BY 1"
        }
        otra => panic!("tabla sin consulta: {otra}"),
    };
    let ids = sqlx::query_scalar(consulta)
        .fetch_all(tx.conexion())
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    ids
}

// ── R21 ─────────────────────────────────────────────────────────────────

/// En el escenario, seguimiento: 1 (cliente 1), 2 (cliente 2), 3 (sin
/// cliente, despacho 12 del cliente 2) y 4 (sin cliente ni despacho).
/// Origen-destino, todos sin cliente: 1 (TN-0102 de hoy, despacho 3 del
/// cliente 1), 2 (LB-0201 de hace 2 días, despacho 6 del cliente 2) y 3
/// (ZZ-0001, sin despacho).
#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_un_cliente_ve_seguimiento_y_origen_destino_por_su_despacho(pool: PgPool) {
    escenario(&pool).await;

    let bajio = lector(LECTOR_BAJIO, &[2]);
    assert_eq!(
        ids_por_rls(&pool, &bajio, "seguimiento_despacho").await,
        vec![2, 3],
        "seguimiento de Bajío: el suyo y el que no tiene cliente pero sí su despacho"
    );
    assert_eq!(
        ids_por_rls(&pool, &bajio, "despacho_origen_destino").await,
        vec![2],
        "origen-destino de Bajío: el que tiene un despacho suyo"
    );
    assert_eq!(
        ids_por_rls(&pool, &bajio, "seguimiento_incidencias").await,
        vec![2]
    );

    let dos = lector(LECTOR_DOS_CLIENTES, &[1, 2]);
    assert_eq!(
        ids_por_rls(&pool, &dos, "seguimiento_despacho").await,
        vec![1, 2, 3]
    );
    assert_eq!(
        ids_por_rls(&pool, &dos, "despacho_origen_destino").await,
        vec![1, 2]
    );
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r21_la_fila_con_cliente_ajeno_no_se_ve_aunque_su_despacho_sea_propio(pool: PgPool) {
    escenario(&pool).await;
    // El seguimiento 3 pasa a ser del cliente 1, con el despacho 12 de Bajío:
    // manda su cliente_id. El origen-destino 2 pasa al cliente 1: se sigue
    // viendo por su despacho (como el EXISTS del PHP).
    sqlx::raw_sql(
        "UPDATE seguimiento_despacho SET cliente_id = 1 WHERE id = 3; \
         UPDATE despacho_origen_destino SET cliente_id = 2 WHERE id = 3;",
    )
    .execute(&pool)
    .await
    .unwrap();

    let bajio = lector(LECTOR_BAJIO, &[2]);
    assert_eq!(
        ids_por_rls(&pool, &bajio, "seguimiento_despacho").await,
        vec![2]
    );
    assert_eq!(
        ids_por_rls(&pool, &bajio, "despacho_origen_destino").await,
        vec![2, 3],
        "el 3 por su cliente_id, el 2 por su despacho"
    );
}

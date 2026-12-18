//! migracion-corte, R31: la captura de la ventana solo existe con ventana
//! activa, conserva la secuencia completa (altas, cambios y bajas, también
//! compensadas) y cubre toda tabla mutable clasificada.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use sqlx::PgPool;
use tracker_api::db::corte;

async fn cliente(pool: &PgPool, id: i64, nombre: &str) {
    sqlx::query("INSERT INTO clientes (id, nombre, slug) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(nombre)
        .bind(format!("corte-{id}"))
        .execute(pool)
        .await
        .unwrap();
}

async fn ventana_activa(pool: &PgPool) -> i64 {
    corte::crear_ventana(
        pool,
        "ensayo",
        "prueba",
        "responsable",
        "suplente",
        "activa",
    )
    .await
    .unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r31_sin_ventana_no_captura_y_con_ventana_captura_la_secuencia(pool: PgPool) {
    // Sin ventana activa el disparador no guarda nada (la convivencia y la
    // carga del importador nunca entran en la captura).
    cliente(&pool, 101, "Sin ventana").await;
    assert_eq!(
        corte::capturas(&pool, 999_999).await.unwrap().len(),
        0,
        "no debe haber capturas sin ventana"
    );

    let ventana = ventana_activa(&pool).await;
    cliente(&pool, 102, "Con ventana").await;
    sqlx::query("UPDATE clientes SET nombre = 'Renombrado' WHERE id = 102")
        .execute(&pool)
        .await
        .unwrap();
    // Alta y baja compensadas: la secuencia conserva ambas (R31), aunque la
    // imagen final de la fila ya no exista.
    cliente(&pool, 103, "Efímero").await;
    sqlx::query("DELETE FROM clientes WHERE id = 103")
        .execute(&pool)
        .await
        .unwrap();

    let capturas = corte::capturas(&pool, ventana).await.unwrap();
    let de_clientes: Vec<_> = capturas.iter().filter(|c| c.tabla == "clientes").collect();
    assert_eq!(de_clientes.len(), 4, "{capturas:?}");
    assert_eq!(de_clientes[0].accion, "INSERT");
    assert_eq!(de_clientes[1].accion, "UPDATE");
    assert_eq!(
        de_clientes[1].despues.as_ref().unwrap()["nombre"],
        "Renombrado"
    );
    assert_eq!(de_clientes[2].accion, "INSERT");
    assert_eq!(de_clientes[3].accion, "DELETE");
    assert!(de_clientes[3].despues.is_none());
    assert_eq!(de_clientes[3].clave["nombre"], "Efímero");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r31_toda_tabla_mutable_esta_clasificada(pool: PgPool) {
    // Excluidas con motivo: infraestructura de sqlx/PostGIS, la corrida del
    // importador, la fase común (se gobierna por su propio bloqueo), los
    // mapas del importador, catálogos de referencia sin captura y las
    // propias tablas del corte.
    let excluidas = [
        "_sqlx_migrations",
        "spatial_ref_sys",
        "importador_corridas",
        "capacidad_escritura",
        "migration_map",
        "usuario_tabs",
        "notificaciones_estado",
        "numeros_emergencia_estado",
        "corte_ventanas",
        "corte_cambios",
        "corte_recibos_reversa",
    ];
    let tablas: Vec<String> = sqlx::query_scalar(
        "SELECT c.relname::text FROM pg_class c \
           JOIN pg_namespace n ON n.oid = c.relnamespace \
          WHERE n.nspname = 'public' AND c.relkind IN ('r', 'p') \
            AND NOT EXISTS (SELECT 1 FROM pg_depend d \
                             WHERE d.classid = 'pg_class'::regclass \
                               AND d.objid = c.oid AND d.deptype = 'e')",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let con_disparador: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT event_object_table::text FROM information_schema.triggers \
          WHERE trigger_name LIKE 'trg_corte_captura_%'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let sin_clasificar: Vec<&String> = tablas
        .iter()
        .filter(|t| !excluidas.contains(&t.as_str()) && !con_disparador.contains(*t))
        .collect();
    assert!(
        sin_clasificar.is_empty(),
        "tabla mutable sin clasificación en la 0023 (R31): {sin_clasificar:?}"
    );
}

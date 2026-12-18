//! migracion-corte, R10/R30–R35: la reversa exporta la imagen final
//! confirmada, se simula sobre una copia, se aplica dos veces sin duplicar
//! y se verifica conciliada; lo sin destino queda como anexo (R33).

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use comun::maria::{self, BaseMaria};
use sqlx::PgPool;
use tracker_api::casos::corte::reversa::{self, ErrorReversa};
use tracker_api::db::corte;

/// URL root de MariaDB para el destino de la reversa (la misma cuenta con la
/// que las pruebas del importador crean sus bases).
fn url_root(base: &BaseMaria) -> String {
    let admin = std::env::var("LEGACY_ADMIN_DATABASE_URL").expect("LEGACY_ADMIN_DATABASE_URL");
    let admin = admin.trim_end_matches('/');
    format!("{admin}/{}", base.nombre)
}

async fn escribir_nativo(pool: &PgPool, ventana: i64) {
    let _ = ventana;
    sqlx::query("INSERT INTO clientes (id, nombre, slug) VALUES (9001, 'Cliente Corte', 'corte')")
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO unidades (id, cliente_id, economico) VALUES (9002, 9001, 'TN-CORTE-1')",
    )
    .execute(pool)
    .await
    .unwrap();
    sqlx::query("UPDATE unidades SET economico = 'TN-CORTE-2' WHERE id = 9002")
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO operadores (id, cliente_id, nombre) VALUES (9003, 9001, 'Operador Corte')",
    )
    .execute(pool)
    .await
    .unwrap();
    // Alta y baja compensadas: la imagen final no debe aplicar nada.
    sqlx::query("INSERT INTO clientes (id, nombre, slug) VALUES (9004, 'Efímero', 'efimero')")
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM clientes WHERE id = 9004")
        .execute(pool)
        .await
        .unwrap();
    // Usuario importado con bcrypt: sí tiene destino. Usuario nativo sin
    // hash (Clerk): anexo, nunca credencial del PHP (R33).
    sqlx::query(
        "INSERT INTO usuarios (id, email, password_hash, nombre, role, origen) \
         VALUES (9005, 'viejo@corte.test', '$2y$10$hashsintetico', 'Viejo', 'admin', 'legacy')",
    )
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO usuarios (id, email, password_hash, nombre, role, origen) \
         VALUES (9006, 'nuevo@corte.test', NULL, 'Nuevo', 'admin', 'nativo')",
    )
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r32_r34_simular_aplicar_dos_veces_y_verificar(pool: PgPool) {
    let ventana = corte::crear_ventana(
        &pool,
        "ensayo",
        "prueba",
        "responsable",
        "suplente",
        "activa",
    )
    .await
    .unwrap();
    escribir_nativo(&pool, ventana).await;

    let paquete = reversa::exportar(&pool, ventana, "ensayo-corte")
        .await
        .unwrap();
    assert!(reversa::inspeccionar(&paquete).is_ok());
    let tablas: Vec<&str> = paquete
        .operaciones
        .iter()
        .map(|o| o.tabla.as_str())
        .collect();
    assert!(tablas.contains(&"clientes"), "{tablas:?}");
    assert!(tablas.contains(&"unidades"), "{tablas:?}");
    assert!(
        paquete.operaciones.iter().all(|o| o.clave != "9004"),
        "la baja compensada no aplica: {paquete:?}"
    );
    assert_eq!(paquete.bajas.len(), 1);
    assert!(
        paquete
            .anexos
            .iter()
            .any(|a| a.tabla == "usuarios" && a.clave == "9006"),
        "el usuario de Clerk es anexo: {:?}",
        paquete.anexos
    );
    assert!(
        !paquete
            .anexos
            .iter()
            .any(|a| a.tabla == "clientes" && a.clave == "9004"),
        "la baja compensada sí tiene destino (DELETE)"
    );

    // Huella alterada: se rechaza sin aplicar (R32).
    let mut danado = paquete.clone();
    danado.huella = "0".repeat(64);
    assert_eq!(
        reversa::aplicar(&pool, "mysql://invalido", &danado, "ensayo-corte", false)
            .await
            .unwrap_err(),
        ErrorReversa::HuellaNoCuadra
    );
    // Destino distinto: se rechaza (R13).
    assert_eq!(
        reversa::aplicar(&pool, "mysql://invalido", &paquete, "otro-destino", false)
            .await
            .unwrap_err(),
        ErrorReversa::DestinoDistinto
    );

    // Simulación sobre una copia aislada de MariaDB, nunca sobre la única.
    let simulacion = BaseMaria::nueva(maria::CON_SEED).await;
    let url_sim = url_root(&simulacion);
    let aplicada = reversa::aplicar(&pool, &url_sim, &paquete, "ensayo-corte", false)
        .await
        .unwrap();
    assert!(!aplicada.ya_aplicado);
    assert!(
        reversa::verificar(&url_sim, &paquete)
            .await
            .unwrap()
            .cuadra()
    );

    // Aplicación real con recibo y repetición idempotente (R10/R32).
    let destino = BaseMaria::nueva(maria::CON_SEED).await;
    let url_dest = url_root(&destino);
    let primera = reversa::aplicar(&pool, &url_dest, &paquete, "ensayo-corte", true)
        .await
        .unwrap();
    assert!(!primera.ya_aplicado);
    let segunda = reversa::aplicar(&pool, &url_dest, &paquete, "ensayo-corte", true)
        .await
        .unwrap();
    assert!(segunda.ya_aplicado, "la segunda vez no reaplica");
    assert!(
        reversa::verificar(&url_dest, &paquete)
            .await
            .unwrap()
            .cuadra()
    );

    // Conteos en el destino: el cliente nuevo está una sola vez y el
    // efímero no está; la unidad lleva su última imagen.
    let mut conn = destino.admin().await;
    let n_cliente: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM clientes WHERE id = 9001")
        .fetch_one(&mut conn)
        .await
        .unwrap();
    let n_efimero: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM clientes WHERE id = 9004")
        .fetch_one(&mut conn)
        .await
        .unwrap();
    let economico: String = sqlx::query_scalar("SELECT economico FROM unidades WHERE id = 9002")
        .fetch_one(&mut conn)
        .await
        .unwrap();
    assert_eq!(n_cliente, 1);
    assert_eq!(n_efimero, 0);
    assert_eq!(economico, "TN-CORTE-2");
}

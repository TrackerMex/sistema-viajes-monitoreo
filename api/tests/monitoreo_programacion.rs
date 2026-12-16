//! R7, R13, R15, R24 y R28. Contención real entre transacciones de
//! distintas unidades. Se observa al bloqueador, sin sleeps ni carreras.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use sqlx::{Executor, PgPool};
use std::time::Duration;
use tracker_api::db::{
    fase::confirmar_escritura,
    monitoreo::sumar_uso,
    programacion::{bloquear_para_restaurar, bloquear_para_solicitud, bloquear_viaje},
    sesion::{TransaccionDeUsuario, transaccion_de_usuario},
};
use tracker_api::domain::roles::{Rol, Usuario};

async fn preparar(pool: &PgPool) {
    pool.execute(
        "INSERT INTO clientes(id,nombre,slug) VALUES (1,'Norte','norte'),(2,'Sur','sur');
         INSERT INTO unidades(id,cliente_id,economico) VALUES (1,1,'U1'),(2,1,'U2'),(3,2,'U3');
         INSERT INTO viajes(id,cliente_id,unidad_id,folio,fecha_inicio) VALUES
           (11,1,1,'  CAFÉ  ','2026-12-16'),(22,1,2,'OTRO','2026-12-16'),
           (33,2,3,'CAFÉ','2026-12-16');
         INSERT INTO viaje_tramos(id,viaje_id,tramo_numero,origen,destino) VALUES
           (111,11,1,'A','B'),(112,11,2,'B','A'),(221,22,1,'B','A'),(222,22,2,'A','B');
         INSERT INTO tramos_catalogo(id,cliente_id,etiqueta,firma_ruta) VALUES
           (1,1,'Ida','a||b'),(2,1,'Vuelta','b||a');
         INSERT INTO usuarios(id,email,password_hash,nombre,role)
           VALUES (1,'admin@example.com','x','Ana','admin');
         INSERT INTO decisiones_rol(usuario_id,rol,rol_legacy_al_decidir,decidido_por)
           VALUES (1,'admin','admin','Prueba');
         SELECT tracker_cambiar_fase(true,'prueba de programación');",
    )
    .await
    .unwrap();
}

async fn abrir(pool: &PgPool) -> (TransaccionDeUsuario, i32) {
    let mut tx = transaccion_de_usuario(
        pool,
        &Usuario {
            id: 1,
            rol: Rol::Admin,
            clientes: vec![],
        },
    )
    .await
    .unwrap();
    confirmar_escritura(&mut tx).await.unwrap();
    let pid = sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(tx.conexion())
        .await
        .unwrap();
    (tx, pid)
}

async fn esperar_bloqueo(pool: &PgPool, primero: i32, segundo: i32) {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let espera: bool = sqlx::query_scalar("SELECT $1 = ANY(pg_blocking_pids($2))")
                .bind(primero)
                .bind(segundo)
                .fetch_one(pool)
                .await
                .unwrap();
            if espera {
                return;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("la segunda transacción debe esperar a la primera");
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_r24_r28_folio_unicode_comparte_bloqueo_entre_restauracion_y_solicitud(pool: PgPool) {
    preparar(&pool).await;
    let (mut una, a) = abrir(&pool).await;
    let (mut otra, b) = abrir(&pool).await;
    bloquear_para_restaurar(&mut una, 11).await.unwrap();
    // El mismo texto en otro cliente no ocupa el recurso.
    let (mut ajena, _) = abrir(&pool).await;
    tokio::time::timeout(Duration::from_secs(5), bloquear_viaje(&mut ajena, 33))
        .await
        .unwrap()
        .unwrap();
    ajena.commit().await.unwrap();

    // U+00C9 y E + U+0301 son equivalentes para la unicidad en PostgreSQL.
    let solicitud = bloquear_para_solicitud(&mut otra, 22, Some("cafe\u{301}"));
    tokio::pin!(solicitud);
    tokio::select! {
        r=&mut solicitud=>panic!("el folio equivalente se adelantó: {r:?}"),
        ()=esperar_bloqueo(&pool,a,b)=>{}
    }
    una.commit().await.unwrap();
    solicitud.await.unwrap();
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_r15_cierres_de_rutas_en_orden_inverso_no_se_interbloquean(pool: PgPool) {
    preparar(&pool).await;
    let (mut una, a) = abrir(&pool).await;
    let (mut otra, b) = abrir(&pool).await;
    bloquear_viaje(&mut una, 11).await.unwrap();
    bloquear_viaje(&mut otra, 22).await.unwrap();
    assert!(sumar_uso(&mut una, 11, 111).await.unwrap().is_some());
    {
        let vuelta = sumar_uso(&mut otra, 22, 221);
        tokio::pin!(vuelta);
        tokio::select! {
            r=&mut vuelta=>panic!("el cierre inverso tomó la segunda ruta antes de tiempo: {:?}",r.err()),
            ()=esperar_bloqueo(&pool,a,b)=>{}
        }
        assert!(sumar_uso(&mut una, 11, 112).await.unwrap().is_some());
        una.commit().await.unwrap();
        assert!(vuelta.await.unwrap().is_some());
    }
    assert!(sumar_uso(&mut otra, 22, 222).await.unwrap().is_some());
    otra.commit().await.unwrap();
    let usos: Vec<i64> = sqlx::query_scalar("SELECT veces_usada FROM tramos_catalogo ORDER BY id")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(usos, [2, 2]);
}

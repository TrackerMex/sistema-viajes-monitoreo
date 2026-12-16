//! Estado de la copia y comprobación del contenedor.
#![allow(clippy::unwrap_used, clippy::expect_used)]
mod comun;
use axum::http::{Method, StatusCode, header};
use comun::lectura::{
    ADMIN, Api, EDITOR_BAJIO, LECTOR_BAJIO, MONITORISTA, SIN_CLIENTES, escenario,
};
use serde_json::json;
use sqlx::PgPool;
use std::time::{Duration, Instant};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

async fn salud(estado: u16, retraso: u64) -> bool {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let direccion = listener.local_addr().unwrap();
    let servidor = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buffer = [0; 512];
        let leidos = socket.read(&mut buffer).await.unwrap();
        assert!(buffer[..leidos].starts_with(b"GET /api/v2/salud HTTP/1.1\r\n"));
        tokio::time::sleep(Duration::from_secs(retraso)).await;
        let _ = socket
            .write_all(
                format!("HTTP/1.1 {estado} respuesta\r\nContent-Length: 0\r\n\r\n").as_bytes(),
            )
            .await;
    });
    let salida = tokio::task::spawn_blocking(move || {
        std::process::Command::new(env!("CARGO_BIN_EXE_tracker-api"))
            .env_clear()
            .env("API_ADDR", direccion.to_string())
            .arg("salud")
            .status()
            .unwrap()
    })
    .await
    .unwrap();
    if retraso == 0 && salida.success() {
        servidor.await.unwrap();
    } else {
        servidor.abort();
    }
    salida.success()
}
#[tokio::test]
async fn r3_salud_solo_acepta_200_local_en_tres_segundos() {
    assert!(salud(200, 0).await);
    assert!(!salud(503, 0).await);
    assert!(!salud(2000, 0).await);
    let inicio = Instant::now();
    assert!(!salud(200, 8).await);
    assert!(inicio.elapsed() < Duration::from_secs(4));
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r20_fase_pide_sesion_no_se_cachea_y_distingue_copia_atrasada_y_desconocida(pool: PgPool) {
    escenario(&pool).await;
    let api = Api::nueva(pool.clone()).await;
    let ruta = "/api/v2/fase";
    assert_eq!(
        api.pedir(Method::POST, ruta, None).await.estado,
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(
        api.pedir(Method::GET, ruta, None).await.estado,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        api.get(ruta, SIN_CLIENTES).await.estado,
        StatusCode::FORBIDDEN
    );
    sqlx::query("DELETE FROM importador_corridas")
        .execute(&pool)
        .await
        .unwrap();
    for usuario in [ADMIN, MONITORISTA, LECTOR_BAJIO, EDITOR_BAJIO] {
        let r = api.get(ruta, usuario).await;
        assert_eq!(r.estado, StatusCode::OK);
        assert_eq!(r.cabecera(header::CACHE_CONTROL), "no-store");
        assert_eq!(
            r.json(),
            json!({"escritura_nativa":false,"solo_lectura":true,"ultimo_refresco":null,"atrasado":true})
        );
    }
    sqlx::query(
        "INSERT INTO importador_corridas
            (modo, iniciada_at, terminada_at, codigo_salida, marca_origen, resumen)
         VALUES
            ('completo', now(), now(), 0, '2026-12-11 11:45:00-06', '{}'),
            ('incremental', now(), now(), 1, NULL, '{}')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let r = api.ok(ruta, ADMIN).await;
    assert_eq!(r["ultimo_refresco"], "2026-12-11T11:45:00-06:00");
    assert_eq!(r["atrasado"], false);
    sqlx::query("UPDATE importador_corridas SET marca_origen=marca_origen-interval '1 second'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(api.ok(ruta, ADMIN).await["atrasado"], true);
    sqlx::query("SELECT tracker_cambiar_fase(true,'prueba')")
        .execute(&pool)
        .await
        .unwrap();
    let r = api.ok(ruta, ADMIN).await;
    assert_eq!(r["solo_lectura"], false);
    assert_eq!(r["escritura_nativa"], true);
    assert_eq!(r["atrasado"], false);
    sqlx::query("DELETE FROM capacidad_escritura")
        .execute(&pool)
        .await
        .unwrap();
    let r = api.get(ruta, ADMIN).await;
    assert_eq!(r.estado, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(r.error().0, "base_no_disponible");
}

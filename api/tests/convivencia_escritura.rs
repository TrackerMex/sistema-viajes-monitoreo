//! migracion-convivencia-lectura, R12. La única ruta que escribe aquí se
//! monta en este binario de prueba, nunca en el router de producción.

#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::body::{Body, to_bytes};
use axum::extract::State;
use axum::http::{Method, Request, StatusCode, header};
use axum::routing::post;
use axum::{Json, Router};
use comun::clerk::{capturar_trazas, estado};
use comun::lectura::{ADMIN, Api, EDITOR_BAJIO};
use serde_json::{Value, json};
use sqlx::{Executor, PgPool};
use tower::ServiceExt;
use tracker_api::db::{fase, sesion};
use tracker_api::error::AppError;
use tracker_api::routes::AppState;
use tracker_api::routes::auth::UsuarioAdmin;
use tracker_api::routes::escritura::{EscrituraDeNotificaciones, EscrituraNativa};

const NEUTRO: &str = "La aplicación está en modo de solo lectura.";
const MARCAS: &str = "La aplicación está en modo solo lectura durante la convivencia. Las marcas de lectura se habilitarán tras el corte.";

async fn preparar(pool: &PgPool) -> Api {
    pool.execute(
        "INSERT INTO clientes(id, nombre, slug) VALUES (2, 'Bajío', 'bajio');
         INSERT INTO usuarios(id, email, password_hash, nombre, role) VALUES
            (1, 'admin@example.com', 'x', 'Admin', 'admin'),
            (5, 'editor@example.com', 'x', 'Editor', 'editor');
         INSERT INTO usuario_clientes(usuario_id, cliente_id) VALUES (5, 2);
         INSERT INTO decisiones_rol(usuario_id, rol, rol_legacy_al_decidir, decidido_por) VALUES
            (1, 'admin', 'admin', 'Prueba'), (5, 'cliente_editor', 'editor', 'Prueba');
         INSERT INTO vinculos_clerk(usuario_id, clerk_user_id) VALUES
            (1, 'user_escenario1'), (5, 'user_escenario5');
         CREATE TABLE prueba_escritura (usuario_id bigint);
         GRANT INSERT ON prueba_escritura TO tracker_app;",
    )
    .await
    .unwrap();
    let mut api = Api::nueva(pool.clone()).await;
    let state = estado(
        pool.clone(),
        api.jwks.verificador(api.reloj_de_tokens.clone()),
    );
    let pruebas = Router::new()
        .route("/prueba", post(escribir))
        .route("/marcas", post(marcar))
        .with_state(state);
    api.app = api.app.merge(pruebas);
    api
}

async fn escribir(
    UsuarioAdmin(usuario): UsuarioAdmin,
    _: EscrituraNativa,
    State(state): State<AppState>,
    Json(datos): Json<Value>,
) -> Result<StatusCode, AppError> {
    // Cambio entre la guarda y la relectura, desde otra conexión.
    let mut tx = sesion::transaccion_de_usuario(&state.pool, &usuario)
        .await
        .unwrap();
    if datos["apagar"] == true {
        state
            .pool
            .execute("SELECT tracker_cambiar_fase(false, 'vuelta')")
            .await
            .unwrap();
    }
    fase::confirmar_escritura(&mut tx).await?;
    sqlx::query("INSERT INTO prueba_escritura VALUES ($1)")
        .bind(usuario.id)
        .execute(tx.conexion())
        .await
        .unwrap();
    tx.commit().await.unwrap();
    Ok(StatusCode::NO_CONTENT)
}

async fn marcar(_: UsuarioAdmin, _: EscrituraDeNotificaciones, _: Json<Value>) {}

async fn pedir(
    api: &Api,
    metodo: Method,
    ruta: &str,
    usuario: Option<i64>,
    cuerpo: &'static str,
) -> (StatusCode, Value) {
    let mut peticion = Request::builder()
        .method(metodo)
        .uri(ruta)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(id) = usuario {
        peticion = peticion.header(
            header::AUTHORIZATION,
            format!("Bearer {}", api.token_de(id, true)),
        );
    }
    let respuesta = api
        .app
        .clone()
        .oneshot(peticion.body(Body::from(cuerpo)).unwrap())
        .await
        .unwrap();
    let estado = respuesta.status();
    let bytes = to_bytes(respuesta.into_body(), 65536).await.unwrap();
    (
        estado,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn rechazo(mensaje: &str) -> (StatusCode, Value) {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        json!({"error":{"code":"solo_lectura", "message":mensaje}}),
    )
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_sesion_rol_fase_json_y_relectura_antes_de_escribir(pool: PgPool) {
    let api = preparar(&pool).await;
    let rota = r#"{"x":"#;
    for (usuario, estado, codigo) in [
        (None, StatusCode::UNAUTHORIZED, "sin_sesion"),
        (Some(EDITOR_BAJIO), StatusCode::FORBIDDEN, "sin_permiso"),
    ] {
        let (http, error) = pedir(&api, Method::POST, "/prueba", usuario, rota).await;
        assert_eq!(http, estado);
        assert_eq!(error["error"]["code"], codigo);
    }
    for (ruta, mensaje) in [("/prueba", NEUTRO), ("/marcas", MARCAS)] {
        assert_eq!(
            pedir(&api, Method::POST, ruta, Some(ADMIN), rota).await,
            rechazo(mensaje)
        );
    }
    pool.execute("SELECT tracker_cambiar_fase(true, 'corte')")
        .await
        .unwrap();
    assert_eq!(
        pedir(&api, Method::POST, "/prueba", Some(ADMIN), rota)
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        pedir(
            &api,
            Method::POST,
            "/prueba",
            Some(ADMIN),
            r#"{"apagar":true}"#
        )
        .await,
        rechazo(NEUTRO)
    );
    assert_eq!(
        pedir(&api, Method::POST, "/prueba", Some(ADMIN), "{}").await,
        rechazo(NEUTRO)
    );
    pool.execute("SELECT tracker_cambiar_fase(true, 'corte')")
        .await
        .unwrap();
    assert_eq!(
        pedir(&api, Method::POST, "/prueba", Some(ADMIN), "{}")
            .await
            .0,
        StatusCode::NO_CONTENT
    );

    // Tanto una lectura sin fila como una consulta fallida cierran la guarda.
    for sql in [
        "DELETE FROM capacidad_escritura",
        "ALTER TABLE capacidad_escritura RENAME TO capacidad_no_disponible",
    ] {
        pool.execute(sql).await.unwrap();
        let (trazas, guarda) = capturar_trazas();
        let r = pedir(
            &api,
            Method::POST,
            "/prueba",
            Some(ADMIN),
            r#"{"dato":"NO-REGISTRAR"}"#,
        )
        .await;
        drop(guarda);
        assert_eq!(r, rechazo(NEUTRO));
        let texto = trazas.texto();
        assert!(texto.contains("WARN") && texto.contains("fase de escritura"));
        assert!(!texto.contains("NO-REGISTRAR") && !texto.contains("Bearer "));
    }
    let cambios: Vec<i64> = sqlx::query_scalar("SELECT usuario_id FROM prueba_escritura")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(cambios, [ADMIN]);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_todas_las_escrituras_de_openapi_rechazan_sin_tocar_filas(pool: PgPool) {
    let api = preparar(&pool).await;
    // Testigo transaccional: detecta incluso UPDATE que no modifica valores.
    pool.execute(
        "CREATE TABLE cambios(tabla text);
         CREATE FUNCTION anotar_cambio() RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER
         SET search_path = public, pg_temp AS $$
         BEGIN INSERT INTO cambios VALUES(TG_TABLE_NAME); RETURN NULL; END $$;
         DO $$ DECLARE tabla text; BEGIN
           FOR tabla IN SELECT tablename FROM pg_tables WHERE schemaname = 'public'
             AND tablename NOT IN ('cambios','spatial_ref_sys','_sqlx_migrations')
           LOOP
             EXECUTE format('CREATE TRIGGER detectar_cambio AFTER INSERT OR UPDATE OR DELETE
                             ON %I FOR EACH ROW EXECUTE FUNCTION anotar_cambio()', tabla);
           END LOOP;
         END $$;",
    )
    .await
    .unwrap();
    let contrato = api.ok("/api/v2/openapi.json", ADMIN).await;
    let mut cantidad = 0;
    for (plantilla, operaciones) in contrato["paths"].as_object().unwrap() {
        let ruta = plantilla
            .split('/')
            .map(|p| if p.starts_with('{') { "1" } else { p })
            .collect::<Vec<_>>()
            .join("/");
        for metodo in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
            if operaciones
                .get(metodo.as_str().to_ascii_lowercase())
                .is_none()
            {
                continue;
            }
            cantidad += 1;
            // Las marcas de planificaciones (12) y de mensajes (23, R8).
            let es_marca = ruta.starts_with("/api/v2/notificaciones/") && ruta.contains("/marcar-");
            let mensaje = if es_marca { MARCAS } else { NEUTRO };
            for usuario in [ADMIN, EDITOR_BAJIO] {
                let r = pedir(&api, metodo.clone(), &ruta, Some(usuario), r#"{"x":"#).await;
                if ruta.starts_with("/api/v2/ubicaciones") && metodo == Method::PATCH {
                    // Segunda excepción deliberada (mapa-en-vivo, R6): verificar
                    // una ubicación sí corre en convivencia (sin EscrituraNativa;
                    // política evento_ubicacion de la 0021). Con el cuerpo
                    // truncado de esta sonda, el extractor responde 400 y no se
                    // toca ninguna fila (lo afirma `cambios` al final); que con
                    // un cuerpo válido sí escribe ya lo prueba
                    // mapa_ubicaciones.rs en convivencia.
                    if r.0 == StatusCode::FORBIDDEN {
                        // El cliente ni llega al cuerpo: la guarda de monitoreo lo frena.
                        assert_eq!(r.1["error"]["code"], "sin_permiso", "{metodo} {ruta}");
                    } else {
                        assert_eq!(
                            r.0,
                            StatusCode::BAD_REQUEST,
                            "{metodo} {ruta}, usuario {usuario}"
                        );
                        assert_eq!(r.1["error"]["code"], "datos_invalidos", "{metodo} {ruta}");
                    }
                } else if ruta == "/api/v2/gps/ingesta" {
                    // Excepción verificada (mapa-en-vivo, R2): el receptor de
                    // GPS corre siempre, sin EscrituraNativa, y sin el secreto
                    // del proveedor responde 401 sin tocar ninguna fila (lo
                    // afirma la aserción de `cambios` al final).
                    assert_eq!(
                        r.0,
                        StatusCode::UNAUTHORIZED,
                        "{metodo} {ruta}, usuario {usuario}"
                    );
                    assert_eq!(r.1["error"]["code"], "gps_no_autorizado", "{metodo} {ruta}");
                } else if r.0 == StatusCode::FORBIDDEN {
                    assert_eq!(r.1["error"]["code"], "sin_permiso");
                } else {
                    assert_eq!(r, rechazo(mensaje), "{metodo} {ruta}, usuario {usuario}");
                }
            }
        }
    }
    if cantidad == 0 {
        eprintln!("R12: OpenAPI todavía no declara escrituras. Se prueba la ruta local.");
    }
    let cambios: Vec<String> = sqlx::query_scalar("SELECT tabla FROM cambios")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(cambios.is_empty(), "filas modificadas en {cambios:?}");
}

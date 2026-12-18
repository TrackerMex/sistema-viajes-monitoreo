//! migracion-auth-roles, R1, R6, R7 y R11–R13: del usuario de Clerk al de
//! PostgreSQL. El token se firma con las llaves de prueba (`comun::clerk`) y
//! el vínculo se crea a mano en `vinculos_clerk`.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod comun;

use std::path::Path;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use axum::routing::get;
use axum::{Json, Router};
use comun::clerk::{JwksLocal, RelojDePrueba, estado, llave_principal, reclamos};
use comun::lectura::escenario;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use tracker_api::domain::roles::Usuario;
use tracker_api::routes::auth::{UsuarioAdmin, UsuarioCliente, UsuarioMonitoreo};
use tracker_api::routes::router;

const SIN_ACCESO: &str = r#"{"error":{"code":"sin_acceso","message":"Tu cuenta no tiene acceso a Tracker. Pide a un administrador de monitoreo que la revise."}}"#;
const DOBLE_FACTOR: &str = r#"{"error":{"code":"doble_factor_requerido","message":"Para entrar como monitoreo activa el doble factor en tu cuenta."}}"#;
const SIN_PERMISO: &str =
    r#"{"error":{"code":"sin_permiso","message":"Tu rol no tiene permiso para esta sección."}}"#;
const SIN_SESION: &str = r#"{"error":{"code":"sin_sesion","message":"Tu sesión no es válida o ya venció. Vuelve a iniciar sesión."}}"#;

/// Clientes y usuarios de las pruebas, con su vínculo de Clerk:
/// - `user_lector` (1): lector de Norte (1) y Bajío (2), y de Sierra (3),
///   inactivo: `cliente_lector` automático;
/// - `user_editor` (2): editor de Bajío con decisión `cliente_editor`;
/// - `user_monitorista` (3): editor con decisión `monitorista`;
/// - `user_admin` (4): admin con decisión `admin`;
/// - `user_inactivo` (5): lector inactivo de Norte;
/// - `user_sinRol` (6): editor sin decisión (pendiente);
/// - `user_huerfano`: vínculo hacia el usuario 99, que no existe.
const USUARIOS: &str = "
INSERT INTO clientes (id, nombre, slug, activo) VALUES
  (1, 'Transportes del Norte', 'tn', true),
  (2, 'Logística Bajío', 'lb', true),
  (3, 'Sierra Gorda', 'sg', false);
INSERT INTO usuarios (id, email, password_hash, nombre, role, activo) VALUES
  (1, 'lector@example.com', 'x', 'Lector Dos Clientes', 'lector', true),
  (2, 'editor@example.com', 'x', 'Editor Bajío', 'editor', true),
  (3, 'monitorista@example.com', 'x', 'Monitorista GEO-01', 'editor', true),
  (4, 'admin@example.com', 'x', 'Administrador', 'admin', true),
  (5, 'inactivo@example.com', 'x', 'Dado de Baja', 'lector', false),
  (6, 'pendiente@example.com', 'x', 'Editor Pendiente', 'editor', true);
INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES
  (1, 2), (1, 1), (1, 3), (2, 2), (5, 1), (6, 1);
INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) VALUES
  (2, 'cliente_editor', 'editor', 'Ana'),
  (3, 'monitorista', 'editor', 'Ana'),
  (4, 'admin', 'admin', 'Ana');
INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) VALUES
  (1, 'user_lector'), (2, 'user_editor'), (3, 'user_monitorista'), (4, 'user_admin'),
  (5, 'user_inactivo'), (6, 'user_sinRol'), (99, 'user_huerfano');
";

struct Api {
    app: Router,
    jwks: JwksLocal,
    reloj: std::sync::Arc<RelojDePrueba>,
}

impl Api {
    async fn nueva(pool: PgPool) -> Self {
        let jwks = JwksLocal::con_la_principal().await;
        let reloj = RelojDePrueba::nuevo();
        let estado = estado(pool, jwks.verificador(reloj.clone()));
        let pruebas = Router::new()
            .route(
                "/prueba/usuario",
                get(|usuario: Usuario| async move {
                    Json(json!({
                        "id": usuario.id,
                        "rol": usuario.rol.como_texto(),
                        "clientes": usuario.clientes,
                    }))
                }),
            )
            .route(
                "/prueba/monitoreo",
                get(|_: UsuarioMonitoreo| async { "ok" }),
            )
            .route(
                "/prueba/administracion",
                get(|_: UsuarioAdmin| async { "ok" }),
            )
            .route("/prueba/cliente", get(|_: UsuarioCliente| async { "ok" }))
            .with_state(estado.clone());
        Self {
            app: router(estado).merge(pruebas),
            jwks,
            reloj,
        }
    }

    /// Un token de `sub` con el segundo factor verificado, o sin él.
    fn token(&self, sub: &str, segundo_factor: bool) -> String {
        let mut reclamos = reclamos(&self.jwks.emisor, &self.reloj);
        reclamos["sub"] = json!(sub);
        reclamos["fva"] = if segundo_factor {
            json!([3, 3])
        } else {
            json!([3, -1])
        };
        llave_principal().firmar(&reclamos)
    }

    /// GET `ruta` con el token de `sub`; devuelve estado, cabeceras y cuerpo.
    async fn pedir(&self, ruta: &str, token: Option<&str>) -> (StatusCode, String, String) {
        let mut peticion = Request::get(ruta);
        if let Some(token) = token {
            peticion = peticion.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let respuesta = self
            .app
            .clone()
            .oneshot(peticion.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let estado = respuesta.status();
        let cache = respuesta
            .headers()
            .get(header::CACHE_CONTROL)
            .map(|valor| valor.to_str().unwrap().to_owned())
            .unwrap_or_default();
        let cuerpo = to_bytes(respuesta.into_body(), 64 * 1024).await.unwrap();
        (estado, cache, String::from_utf8(cuerpo.to_vec()).unwrap())
    }

    async fn como(&self, ruta: &str, sub: &str) -> (StatusCode, String) {
        let token = self.token(sub, true);
        let (estado, _, cuerpo) = self.pedir(ruta, Some(&token)).await;
        (estado, cuerpo)
    }
}

// ── R6 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r6_sin_vinculo_sin_usuario_inactivo_o_sin_rol_responden_403_sin_acceso(pool: PgPool) {
    sqlx::raw_sql(USUARIOS).execute(&pool).await.unwrap();
    let api = Api::nueva(pool).await;

    for sub in [
        "user_sinVinculo",
        "user_huerfano",
        "user_inactivo",
        "user_sinRol",
    ] {
        for ruta in ["/api/v2/auth/yo", "/prueba/usuario"] {
            let (estado, cuerpo) = api.como(ruta, sub).await;
            assert_eq!(estado, StatusCode::FORBIDDEN, "{sub} {ruta}");
            assert_eq!(cuerpo, SIN_ACCESO, "{sub} {ruta}");
        }
    }
    let (estado, _) = api.como("/prueba/usuario", "user_lector").await;
    assert_eq!(estado, StatusCode::OK);
}

// ── R7 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r7_el_extractor_entrega_id_rol_efectivo_y_clientes_activos(pool: PgPool) {
    sqlx::raw_sql(USUARIOS).execute(&pool).await.unwrap();
    let api = Api::nueva(pool).await;

    for (sub, esperado) in [
        (
            "user_lector",
            json!({"id": 1, "rol": "cliente_lector", "clientes": [1, 2]}),
        ),
        (
            "user_editor",
            json!({"id": 2, "rol": "cliente_editor", "clientes": [2]}),
        ),
        (
            "user_monitorista",
            json!({"id": 3, "rol": "monitorista", "clientes": []}),
        ),
        (
            "user_admin",
            json!({"id": 4, "rol": "admin", "clientes": []}),
        ),
    ] {
        let (estado, cuerpo) = api.como("/prueba/usuario", sub).await;
        assert_eq!(estado, StatusCode::OK, "{sub}: {cuerpo}");
        assert_eq!(
            serde_json::from_str::<Value>(&cuerpo).unwrap(),
            esperado,
            "{sub}"
        );
    }
}

// ── R11 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r11_monitoreo_sin_segundo_factor_recibe_403_en_toda_ruta_con_sesion(pool: PgPool) {
    sqlx::raw_sql(USUARIOS).execute(&pool).await.unwrap();
    let api = Api::nueva(pool).await;

    for sub in ["user_monitorista", "user_admin"] {
        let mut sin_fva = reclamos(&api.jwks.emisor, &api.reloj);
        sin_fva["sub"] = json!(sub);
        sin_fva.as_object_mut().unwrap().remove("fva");
        let tokens = [api.token(sub, false), llave_principal().firmar(&sin_fva)];
        for token in &tokens {
            for ruta in ["/api/v2/auth/yo", "/prueba/usuario", "/prueba/monitoreo"] {
                let (estado, _, cuerpo) = api.pedir(ruta, Some(token)).await;
                assert_eq!(estado, StatusCode::FORBIDDEN, "{sub} {ruta}");
                assert_eq!(cuerpo, DOBLE_FACTOR, "{sub} {ruta}");
            }
        }
        // fva [3, 0]: el segundo factor se verificó hace menos de un minuto.
        let mut recien = reclamos(&api.jwks.emisor, &api.reloj);
        recien["sub"] = json!(sub);
        recien["fva"] = json!([3, 0]);
        let (estado, _, cuerpo) = api
            .pedir("/api/v2/auth/yo", Some(&llave_principal().firmar(&recien)))
            .await;
        assert_eq!(estado, StatusCode::OK, "{sub}: {cuerpo}");
    }

    // Un rol cliente no lo necesita.
    for sub in ["user_lector", "user_editor"] {
        let (estado, _, cuerpo) = api
            .pedir("/api/v2/auth/yo", Some(&api.token(sub, false)))
            .await;
        assert_eq!(estado, StatusCode::OK, "{sub}: {cuerpo}");
    }
}

// ── R12 ─────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r12_cada_guarda_deja_pasar_solo_a_sus_roles(pool: PgPool) {
    sqlx::raw_sql(USUARIOS).execute(&pool).await.unwrap();
    let api = Api::nueva(pool).await;

    // (sub, monitoreo, administración, cliente)
    for (sub, pasa) in [
        ("user_lector", [false, false, true]),
        ("user_editor", [false, false, true]),
        ("user_monitorista", [true, false, false]),
        ("user_admin", [true, true, false]),
    ] {
        for (ruta, pasa) in [
            "/prueba/monitoreo",
            "/prueba/administracion",
            "/prueba/cliente",
        ]
        .into_iter()
        .zip(pasa)
        {
            let (estado, cuerpo) = api.como(ruta, sub).await;
            if pasa {
                assert_eq!(estado, StatusCode::OK, "{sub} {ruta}: {cuerpo}");
            } else {
                assert_eq!(estado, StatusCode::FORBIDDEN, "{sub} {ruta}");
                assert_eq!(cuerpo, SIN_PERMISO, "{sub} {ruta}");
            }
        }
        // /auth/yo no lleva guarda.
        let (estado, _) = api.como("/api/v2/auth/yo", sub).await;
        assert_eq!(estado, StatusCode::OK, "{sub}");
    }

    // Las guardas van después de la sesión: sin token, 401.
    for ruta in [
        "/prueba/monitoreo",
        "/prueba/administracion",
        "/prueba/cliente",
    ] {
        let (estado, _, cuerpo) = api.pedir(ruta, None).await;
        assert_eq!(estado, StatusCode::UNAUTHORIZED, "{ruta}");
        assert_eq!(cuerpo, SIN_SESION);
    }
}

// ── R1 ──────────────────────────────────────────────────────────────────

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_yo_devuelve_nombre_correo_rol_y_clientes_sin_cache(pool: PgPool) {
    sqlx::raw_sql(USUARIOS).execute(&pool).await.unwrap();
    let api = Api::nueva(pool).await;

    for (sub, esperado) in [
        (
            "user_lector",
            json!({"usuario": {
                "nombre": "Lector Dos Clientes",
                "correo": "lector@example.com",
                "rol": "cliente_lector",
                // Por nombre; Sierra Gorda está inactivo.
                "clientes": [
                    {"id": 2, "nombre": "Logística Bajío"},
                    {"id": 1, "nombre": "Transportes del Norte"}
                ]
            }}),
        ),
        (
            "user_editor",
            json!({"usuario": {
                "nombre": "Editor Bajío",
                "correo": "editor@example.com",
                "rol": "cliente_editor",
                "clientes": [{"id": 2, "nombre": "Logística Bajío"}]
            }}),
        ),
        (
            "user_monitorista",
            json!({"usuario": {
                "nombre": "Monitorista GEO-01",
                "correo": "monitorista@example.com",
                "rol": "monitorista",
                "clientes": []
            }}),
        ),
    ] {
        let token = api.token(sub, true);
        let (estado, cache, cuerpo) = api.pedir("/api/v2/auth/yo", Some(&token)).await;
        assert_eq!(estado, StatusCode::OK, "{sub}: {cuerpo}");
        assert_eq!(cache, "no-store", "{sub}");
        assert_eq!(
            serde_json::from_str::<Value>(&cuerpo).unwrap(),
            esperado,
            "{sub}"
        );
    }

    let (estado, _, cuerpo) = api.pedir("/api/v2/auth/yo", None).await;
    assert_eq!(estado, StatusCode::UNAUTHORIZED);
    assert_eq!(cuerpo, SIN_SESION);
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r1_yo_solo_acepta_get(pool: PgPool) {
    sqlx::raw_sql(USUARIOS).execute(&pool).await.unwrap();
    let api = Api::nueva(pool).await;
    for metodo in ["POST", "PUT", "DELETE"] {
        let respuesta = api
            .app
            .clone()
            .oneshot(
                Request::builder()
                    .method(metodo)
                    .uri("/api/v2/auth/yo")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            respuesta.status(),
            StatusCode::METHOD_NOT_ALLOWED,
            "{metodo}"
        );
    }
}

// ── R13 ─────────────────────────────────────────────────────────────────

/// Casos del escenario y en qué se aparta la app nueva del login del PHP.
/// Ningún caso de esta lista puede cambiar de resultado sin su motivo.
const DIFERENCIAS_CON_PHP: &[(&str, &str)] = &[
    (
        "editor-un-cliente",
        "el editor legacy no recibe rol sin decisión (R8, editor_legacy): en la Bitácora era \
         monitoreo y en el Planificador es el cliente que captura",
    ),
    (
        "lector-sin-clientes",
        "un lector sin clientes queda pendiente de revisión (R8, lector_sin_clientes); el PHP \
         lo deja entrar a una bitácora vacía",
    ),
    (
        "admin",
        "el admin legacy no recibe rol sin decisión (R8, admin_legacy); con la decisión admin, \
         monitoreo no se filtra por cliente: clientes []",
    ),
];

fn foto(caso: &str) -> Value {
    let ruta = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/paridad/bitacora/src/usuarios/login/POST")
        .join(format!("{caso}.json"));
    serde_json::from_str(&std::fs::read_to_string(ruta).unwrap()).unwrap()
}

#[sqlx::test(migrator = "tracker_api::db::MIGRATOR")]
async fn r13_el_escenario_importado_entra_como_dice_la_tabla(pool: PgPool) {
    escenario(&pool).await;
    // La foto es del escenario tal como se importaba: sin decisiones de rol
    // (la siembra PostgreSQL sí las trae, de `comun::lectura`). Se retiran
    // solo en esta prueba para cotejar la tabla de la foto.
    sqlx::query("DELETE FROM decisiones_rol")
        .execute(&pool)
        .await
        .unwrap();
    let api = Api::nueva(pool.clone()).await;

    let casos = [
        "lector-un-cliente",
        "usuario-inactivo",
        "editor-un-cliente",
        "lector-sin-clientes",
        "admin",
    ];
    let mut ids = Vec::new();
    for caso in casos {
        let correo = foto(caso)["solicitud"]["cuerpo"]["username"]
            .as_str()
            .unwrap()
            .to_owned();
        let id: i64 = sqlx::query_scalar("SELECT id FROM usuarios WHERE email = $1")
            .bind(&correo)
            .fetch_one(&pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) VALUES ($1, $2) \
             ON CONFLICT (usuario_id) DO NOTHING",
        )
        .bind(id)
        .bind(format!("user_escenario{id}"))
        .execute(&pool)
        .await
        .unwrap();
        ids.push((caso, id, correo));
    }

    for (caso, id, correo) in &ids {
        let php = foto(caso)["respuesta"].clone();
        let (estado, cuerpo) = api
            .como("/api/v2/auth/yo", &format!("user_escenario{id}"))
            .await;
        let motivo: Option<String> =
            sqlx::query_scalar("SELECT motivo FROM accesos_efectivos WHERE usuario_id = $1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        match *caso {
            "lector-un-cliente" => {
                assert_eq!(estado, StatusCode::OK, "{caso}: {cuerpo}");
                let usuario = &serde_json::from_str::<Value>(&cuerpo).unwrap()["usuario"];
                assert_eq!(usuario["rol"], "cliente_lector");
                assert_eq!(usuario["nombre"], php["cuerpo"]["user"]["nombre"]);
                assert_eq!(usuario["clientes"], php["cuerpo"]["user"]["clientes"]);
                assert_eq!(usuario["correo"], json!(correo));
            }
            "usuario-inactivo" => {
                assert_eq!(
                    (estado, cuerpo.as_str()),
                    (StatusCode::FORBIDDEN, SIN_ACCESO)
                );
            }
            "editor-un-cliente" => {
                assert_eq!(
                    (estado, cuerpo.as_str()),
                    (StatusCode::FORBIDDEN, SIN_ACCESO)
                );
                assert_eq!(motivo.as_deref(), Some("editor_legacy"));
            }
            "lector-sin-clientes" => {
                assert_eq!(
                    (estado, cuerpo.as_str()),
                    (StatusCode::FORBIDDEN, SIN_ACCESO)
                );
                assert_eq!(motivo.as_deref(), Some("lector_sin_clientes"));
            }
            "admin" => {
                assert_eq!(
                    (estado, cuerpo.as_str()),
                    (StatusCode::FORBIDDEN, SIN_ACCESO)
                );
                assert_eq!(motivo.as_deref(), Some("admin_legacy"));
            }
            otro => panic!("caso sin expectativa: {otro}"),
        }
        // Toda diferencia de estado con la Bitácora está en la lista, con motivo.
        let estado_php = php["estado"].as_u64().unwrap();
        if u64::from(estado.as_u16()) != estado_php {
            assert!(
                DIFERENCIAS_CON_PHP.iter().any(|(c, _)| c == caso),
                "{caso}: PHP {estado_php}, Rust {estado}, sin motivo en la lista"
            );
        }
    }

    // Con la decisión admin, el admin entra con clientes [].
    let (_, admin, correo) = ids.iter().find(|(c, _, _)| *c == "admin").unwrap();
    sqlx::query(
        "INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
         VALUES ($1, 'admin', 'admin', 'Prueba R13')",
    )
    .bind(admin)
    .execute(&pool)
    .await
    .unwrap();
    let (estado, cuerpo) = api
        .como("/api/v2/auth/yo", &format!("user_escenario{admin}"))
        .await;
    assert_eq!(estado, StatusCode::OK, "{cuerpo}");
    let usuario = &serde_json::from_str::<Value>(&cuerpo).unwrap()["usuario"];
    assert_eq!(usuario["rol"], "admin");
    assert_eq!(usuario["clientes"], json!([]));
    assert_eq!(usuario["correo"], json!(correo));
    assert_eq!(
        usuario["nombre"],
        foto("admin")["respuesta"]["cuerpo"]["user"]["nombre"]
    );
}

//! El escenario de las fotografías importado a PostgreSQL, con sus usuarios
//! listos para entrar (migracion-lectura-viajes, R22 y las pruebas de las
//! rutas de lectura).
//!
//! Clientes: 1 «Transportes del Norte» y 2 «Logística Bajío» (activos) y 3
//! «Transportes Sierra Gorda» (inactivo). Usuarios, con su vínculo de Clerk
//! `user_escenario<id>`:
//! - 1 `admin@bitacora.local`: decisión `admin`;
//! - 2 `editor@bitacora.local`: decisión `monitorista`;
//! - 3 `lector@bitacora.local`: `cliente_lector` de los clientes 1 y 2;
//! - 4 `lector.bajio@bitacora.local`: `cliente_lector` del cliente 2, sin
//!   decisión (el caso `lector-un-cliente`);
//! - 5 `editor.bajio@bitacora.local`: decisión `cliente_editor`, cliente 2;
//! - 6 `sin.clientes@bitacora.local`: lector sin clientes (sin rol efectivo);
//! - 8 `lector.norte@bitacora.local`: `cliente_lector` solo del cliente 1, sin
//!   decisión. No está en el escenario de las fotografías: lo agrega
//!   [`escenario`] para las pruebas de aislamiento (enmienda E1–E2).

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use tracker_api::importador::Modo;
use tracker_api::routes::router;

use super::clerk::{JwksLocal, RelojDePrueba, estado, llave_principal, reclamos};
use super::importador::correr_bien;
use super::maria::{self, BaseMaria};

pub const ADMIN: i64 = 1;
pub const MONITORISTA: i64 = 2;
pub const LECTOR_DOS_CLIENTES: i64 = 3;
pub const LECTOR_BAJIO: i64 = 4;
pub const EDITOR_BAJIO: i64 = 5;
pub const SIN_CLIENTES: i64 = 6;
pub const LECTOR_NORTE: i64 = 8;

/// El cliente de los usuarios de Bajío y el otro cliente activo.
pub const BAJIO: i64 = 2;
pub const NORTE: i64 = 1;

/// `sub` de Clerk del usuario `id`.
pub fn clerk_de(id: i64) -> String {
    format!("user_escenario{id}")
}

/// Carga el escenario en MariaDB con la fecha ancla, lo importa completo a
/// `pool` y prepara a los usuarios: el lector del cliente 1 (8), vínculo de
/// Clerk para los siete y las decisiones de rol de `admin`, `monitorista` y
/// `cliente_editor`.
pub async fn escenario(pool: &PgPool) {
    let base = BaseMaria::en_fecha_ancla(maria::CON_ESCENARIO).await;
    correr_bien(Modo::Completo, pool, &base).await;
    drop(base);
    sqlx::raw_sql(
        "INSERT INTO usuarios (id, email, password_hash, nombre, role) \
         SELECT 8, 'lector.norte@bitacora.local', password_hash, 'Lector Norte', 'lector' \
           FROM usuarios WHERE id = 3; \
         INSERT INTO usuario_clientes (usuario_id, cliente_id) VALUES (8, 1); \
         INSERT INTO vinculos_clerk (usuario_id, clerk_user_id) \
         SELECT id, 'user_escenario' || id FROM usuarios WHERE id BETWEEN 1 AND 8 AND id <> 7; \
         INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por) \
         SELECT id, d.rol::rol_usuario, role, 'Prueba de lectura' \
           FROM usuarios \
           JOIN (VALUES (1, 'admin'), (2, 'monitorista'), (5, 'cliente_editor')) \
                AS d (usuario, rol) ON d.usuario = usuarios.id;",
    )
    .execute(pool)
    .await
    .expect("no se pudieron preparar los usuarios del escenario");
}

/// Una respuesta de la API.
pub struct Respuesta {
    pub estado: StatusCode,
    pub cabeceras: HeaderMap,
    pub texto: String,
}

impl Respuesta {
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.texto)
            .unwrap_or_else(|e| panic!("la respuesta no es JSON ({e}): {}", self.texto))
    }

    pub fn cabecera(&self, nombre: header::HeaderName) -> String {
        self.cabeceras
            .get(nombre)
            .map(|valor| valor.to_str().unwrap().to_owned())
            .unwrap_or_default()
    }

    /// El cuerpo de error `{"error": {"code", "message"}}`: (code, message).
    pub fn error(&self) -> (String, String) {
        let cuerpo = self.json();
        (
            cuerpo["error"]["code"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
            cuerpo["error"]["message"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
        )
    }
}

/// El router de la API con un JWKS local y el reloj de la API en la fecha
/// ancla (`comun::clerk::estado`).
pub struct Api {
    pub app: Router,
    pub jwks: JwksLocal,
    pub reloj_de_tokens: Arc<RelojDePrueba>,
}

impl Api {
    pub async fn nueva(pool: PgPool) -> Self {
        super::importar::usar_el_lector();
        let jwks = JwksLocal::con_la_principal().await;
        let reloj_de_tokens = RelojDePrueba::nuevo();
        let estado = estado(pool.clone(), jwks.verificador(reloj_de_tokens.clone()));
        // El relevo NOTIFY → broadcast de las pruebas (motor-reglas, R17).
        tokio::spawn(tracker_api::routes::eventos::relevar(
            pool,
            estado.eventos.clone(),
        ));
        let app = router(estado);
        Self {
            app,
            jwks,
            reloj_de_tokens,
        }
    }

    /// Con un router ya armado (otro pool u otro JWKS).
    pub fn con_router(app: Router, jwks: JwksLocal) -> Self {
        Self {
            app,
            jwks,
            reloj_de_tokens: RelojDePrueba::nuevo(),
        }
    }

    /// Token de `usuario` (por su id del escenario) con el segundo factor
    /// verificado, o sin él.
    pub fn token_de(&self, usuario: i64, segundo_factor: bool) -> String {
        let mut reclamos = reclamos(&self.jwks.emisor, &self.reloj_de_tokens);
        reclamos["sub"] = json!(clerk_de(usuario));
        reclamos["fva"] = if segundo_factor {
            json!([3, 3])
        } else {
            json!([3, -1])
        };
        llave_principal().firmar(&reclamos)
    }

    pub async fn pedir(&self, metodo: Method, ruta: &str, token: Option<&str>) -> Respuesta {
        let mut peticion = Request::builder().method(metodo).uri(ruta);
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
        let cabeceras = respuesta.headers().clone();
        let cuerpo = to_bytes(respuesta.into_body(), 16 * 1024 * 1024)
            .await
            .unwrap();
        Respuesta {
            estado,
            cabeceras,
            texto: String::from_utf8(cuerpo.to_vec()).unwrap(),
        }
    }

    /// GET `ruta` como el usuario `usuario` del escenario, con segundo factor.
    pub async fn get(&self, ruta: &str, usuario: i64) -> Respuesta {
        let token = self.token_de(usuario, true);
        self.pedir(Method::GET, ruta, Some(&token)).await
    }

    /// Como [`Api::get`], esperando 200; devuelve el JSON.
    pub async fn ok(&self, ruta: &str, usuario: i64) -> Value {
        let respuesta = self.get(ruta, usuario).await;
        assert_eq!(
            respuesta.estado,
            StatusCode::OK,
            "{ruta} como {usuario}: {}",
            respuesta.texto
        );
        respuesta.json()
    }
}

//! INFRASTRUCTURE: Clerk, el servicio que autentica (migracion-auth-roles).
//!
//! Clerk solo dice quién es el usuario (`sub`); qué puede hacer sale de
//! PostgreSQL. `verificador` comprueba el token de sesión con las llaves
//! públicas del JWKS de la instancia; `backend` habla con la Backend API para
//! importar y sincronizar usuarios (`tracker-api clerk`), con el hash de
//! `digest`; `http` es el cliente HTTPS hacia Clerk.

pub mod backend;
pub mod digest;
pub mod http;
pub mod verificador;

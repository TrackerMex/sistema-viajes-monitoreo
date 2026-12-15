//! INFRASTRUCTURE: Clerk, el servicio que autentica (migracion-auth-roles).
//!
//! Clerk solo dice quién es el usuario (`sub`); qué puede hacer sale de
//! PostgreSQL. `verificador` comprueba el token de sesión con las llaves
//! públicas del JWKS de la instancia; `http` es el cliente HTTPS hacia Clerk.

pub mod http;
pub mod verificador;

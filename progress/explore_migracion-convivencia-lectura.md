# explore: migracion-convivencia-lectura (11)

Fecha: 2026-12-16

## 1. Puntos de enganche en el código actual (`main` y rama de la 5)

- **`api/src/error.rs`:** en `feat/migracion-lectura-viajes` (5), `AppError` dejó de ser `Copy` (usa `Cow<'static, str>`) y sumó `NoEncontrado` e `Invalido`. La 11 agrega `AppError::SoloLectura` (503 `solo_lectura`) sobre esa versión ya modificada por la 5.
- **Guarda `EscrituraNativa` y `db::fase`:** hoy no existen `api/src/routes/escritura.rs` ni `api/src/db/fase.rs`. La 11 los crea (`CLAVE_FASE`, `confirmar_escritura`, `tomar_para_comando`), y registra `pub mod escritura;` y la ruta `GET /api/v2/fase` (`routes/fase.rs` + `ApiDoc` en `routes/openapi.rs` de la 5).
- **Arranque del servidor (`api/src/main.rs`, `api/src/routes/mod.rs`):**
  - En la 5, `main.rs` sumó el subcomando `openapi` y `AppState.reloj: Arc<dyn Reloj>`. La 11 añade los subcomandos `refrescar` y `salud`, `WEB_DIR` (`routes/web.rs`), capas en `routes/mod.rs` (compresión, cabeceras/CSP, `CatchPanicLayer`, middleware de 500 → Sentry) y la tarea periódica de alerta de atraso.
- **Comandos CLI e importador (`api/src/importador/mod.rs`, `api/src/cli/clerk.rs`):**
  - En `api/src/importador/mod.rs`, `enum Codigo` solo tiene `0..=4` (falta `5`: capacidad encendida).
  - En `api/src/cli/clerk.rs`, `importar` y `sincronizar` abren conexión con `PgConnection::connect_with(&config.base)` sin bloqueo de fase.
  - La 11 engancha `db::fase::tomar_para_comando(&PgConnectOptions)` al inicio de `importar::correr`, `clerk importar` y `clerk sincronizar` (antes de tocar MariaDB o Clerk) para devolver `4` (cambio de fase en curso), `1` (fase desconocida) o `5` (capacidad encendida).
- **Pool y rol de conexión actual:** en desarrollo (`compose.dev.yml`, `.cargo/config.toml`), el pool usa el superusuario y `api/src/db/sesion.rs` ejecuta `SET LOCAL ROLE tracker_app` en `transaccion_de_usuario` y `transaccion_de_lectura` (añadida por la 5). Fuera de transacción (`tracker_acceso_por_clerk`) usa el pool tal cual. En producción, `servidor` conectará como `tracker_api` (miembro de `tracker_servicio`) y `refresco` como `tracker_owner`.

## 2. Roles de PostgreSQL y pruebas afectadas

- **Roles actuales (`db/migrations/0004_auth_roles.sql`):** solo existen `tracker_app` (`NOLOGIN`) y `tracker_importador` (`NOLOGIN`).
- **Roles que agrega la 11:** `tracker_servicio` (`NOLOGIN`, con `GRANT tracker_app TO tracker_servicio WITH INHERIT FALSE, SET TRUE`), `SELECT` en `capacidad_escritura` y `EXECUTE` en `tracker_acceso_por_clerk` y `tracker_ultimo_refresco()`; más `db/produccion/arranque.sql` (`tracker_owner`) y `db/produccion/rol-api.sql` (`tracker_api`).
- **Impacto en `api/tests/auth_rls.rs`:**
  - `r14_tracker_app_solo_lee_las_26_tablas_y_el_catalogo_de_emergencias` y `r16_ninguna_tabla_con_cliente_o_legible_por_tracker_app_queda_fuera_de_la_lista`: como `capacidad_escritura` concede `SELECT` a `tracker_app` (R11), `auth_rls.rs` fallará si `capacidad_escritura` no tiene política RLS de lectura o no se añade a la lista explícita de tablas sin RLS (como `tramos_catalogo_emergencias`).

## 3. Despliegue: qué existe vs. qué se prueba en local

- **Existe hoy:** `compose.dev.yml`, `compose.fixtures.yml`, `compose.linea-base.yml`, `.github/workflows/harness.yml`. **No existen todavía:** `Dockerfile`, `.dockerignore`, `compose.produccion.yml`, `compose.ensayo.yml`, `scripts/ensayo-convivencia`, `scripts/convivencia-verificar` ni `docs/despliegue.md`.
- **Probable en local/CI sin dominio ni Hostinger (datos pendientes del humano):**
  - Build de la imagen multi-etapa distroless (`< 100 MB`, no-root, sin secretos en imagen/`docker history`), `tracker-api salud`, servidor sirviendo `WEB_DIR` + nonce + CSP + `web/e2e/csp.spec.ts` (Playwright de la 7).
  - `scripts/ensayo-convivencia` con `compose.ensayo.yml` (Postgres + MariaDB 12.3.4 propia con TLS autofirmado `ssl-mode=required`), `SHOW GRANTS`, ciclos `incremental` → `completo` ante código 2, `clerk sincronizar` contra Clerk falso, `convivencia_rol_api.rs`, `convivencia_fase.rs` (bloqueo compartido/exclusivo) y el job `imagen` en CI.
- **Espera datos del humano antes de producción:** subdominio y DNS, IP de Dokploy, acceso remoto y `verify_identity` / cuenta solo `SELECT` en Hostinger, y `SENTRY_DSN` de producción.

## 4. Choques con la feature 5 (`feat/migracion-lectura-viajes`)

- **Archivos tocados por la 5 que la 11 también modifica:** `api/Cargo.toml`, `api/Cargo.lock`, `api/src/error.rs`, `api/src/main.rs`, `api/src/routes/mod.rs`, `api/src/routes/openapi.rs`, `db/migrations/` (la 5 ya usó `0005_lectura_viajes.sql`), `db/migrations/README.md`, `api/tests/auth_rls.rs`, `web/src/lib/api/{cliente.ts,openapi.json,tipos.ts}`.
- **Orden de unión (`progress/orden-api.md`):** esperar a que la **5** se fusione a `main` antes de implementar la **11**, y asignar a la migración de la 11 el siguiente número libre (`0006_convivencia.sql`).

## 5. Riesgos y propuestas para el implementer

1. **Fallo en `api/tests/auth_rls.rs` al crear `capacidad_escritura`:** agregar `capacidad_escritura` con RLS `FOR SELECT TO tracker_app USING (true)` (o documentarla en la lista de excepciones de `auth_rls.rs` con su motivo).
2. **Dependencias nuevas (`sentry` 0.49.6, `tower-http`, `ring`, SQLx TLS) frente a `cargo-deny`:** verificar el nombre exacto de la feature TLS con rustls + ring en SQLx `0.9.1` (sin `webpki-roots`, cuya licencia CDLA bloquea en `api/deny.toml`) y correr `cargo deny check` apenas se edite `Cargo.toml`.
3. **`CON_BORRADO_FISICO` (7 → 5) en `api/src/importador/catalogo.rs`:** localizar y actualizar los tests existentes de `api/tests/importador_*.rs` que esperen 7 tablas en esa constante.
4. **Coordinación web con la feature 6 (`sistema-de-diseno`):** la 11 añade `aviso?: ReactNode` a `MarcoApp.tsx` y crea `EstadoDatos.tsx` con tokens; confirmar que la 6 esté mergeada en `main` antes de tocar `web/src/lib/ui/`.

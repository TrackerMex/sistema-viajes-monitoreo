# Conventions — tracker

> Reglas de estilo, nombres y patrones que todo el código de este proyecto
> debe seguir. Cuando tengas duda sobre cómo hacer algo, busca aquí primero.
>
> Llenado el 2026-12-11 a partir de las convenciones del kit (`CLAUDE.md`
> original). Lo que depende de código que aún no existe se confirma en
> `migracion-preparacion`.

---

## Gestor de paquetes y dependencias

- **JS/TS: pnpm, siempre.** `pnpm install`, `pnpm add <paquete>`,
  `pnpm add -D <paquete>`, `pnpm dlx <herramienta>` (en vez de `npx`),
  `pnpm create <plantilla>`. En CI: `pnpm install --frozen-lockfile`.
- Versión de pnpm fijada en `package.json` (`"packageManager": "pnpm@X.Y.Z"`) y
  de Node en `.nvmrc` + `engines.node`.
- Un solo lockfile (`pnpm-lock.yaml`), versionado; monorepo con `pnpm-workspace.yaml`.
- Rust: cargo con `Cargo.lock` versionado (es un binario) y toolchain fijado en
  `api/rust-toolchain.toml`. Después de cambiar consultas: `cargo sqlx prepare`
  y commitear `api/.sqlx/`, para que CI compile sin base.
- Criterios para aceptar una dependencia: `.claude/skills/harness-stack-advisor/criteria.md`.
  En `api/`, además, cargo-deny (`api/deny.toml`) rechaza en el CI una
  licencia que no esté permitida y cualquier crate que no venga de crates.io.
- `bash scripts/stack-check` revisa todo lo anterior.

---

## Formato del código

- Lo pone `bash scripts/format`: oxfmt para JS/TS, JSON, CSS, HTML, YAML,
  TOML y Markdown; el formateador oficial para los demás lenguajes. El hook
  `.claude/hooks/format` lo aplica tras cada edición del agente.
- Opciones en `.oxfmtrc.json` y `.editorconfig` (o en la configuración del
  formateador de cada lenguaje), nunca como parámetros.
- Formateadores de este proyecto: rustfmt (componente de rustup) para `api/`;
  oxfmt (`pnpm add -D --save-exact oxfmt`) para `web/`, JSON, YAML y Markdown;
  shfmt para scripts. SQL a mano según `harness-code-format` §4.
  `legacy/` nunca se formatea (`FORMAT_EXCLUDE` en `init.config.sh`).

---

## Idioma y nombres

- Código e identificadores **en español cuando son del dominio** (`viaje`,
  `tramo`, `cita_carga`, `registrar_real`); infraestructura en inglés está bien
  (`config`, `error`, `router`, `pool`).
- Textos de la interfaz en español de México, con la voz de `docs/product.md` §7.
- Tablas y columnas conservan los nombres legacy (`viaje_tramos`,
  `salida_carga_real`) para que la paridad y el importador sean directos.

## Nombres de archivos

| Tipo | Patrón | Ejemplo |
|---|---|---|
| Regla de dominio (Rust) | `api/src/domain/<concepto>.rs` | `domain/horarios.rs` |
| Caso de uso (Rust) | `api/src/casos/<recurso>/<verbo>_<objeto>.rs` | `casos/viajes/registrar_real.rs` |
| Consultas (Rust) | `api/src/db/<recurso>.rs` | `db/tramos.rs` |
| Rutas HTTP (Rust) | `api/src/routes/<recurso>.rs` | `routes/incidencias.rs` |
| Prueba de integración | `api/tests/<recurso>_<aspecto>.rs` | `tests/viajes_aislamiento.rs` |
| Migración | `db/migrations/<NNNN>_<descripcion>.sql` | `0002_roles.sql` |
| Ruta web | `web/src/routes/<layout>/<ruta>.tsx` | `_monitoreo/despacho.tsx` |
| Componente | `web/src/lib/ui/<NombreEnPascal>.tsx` (propiedades en español; es lo único que importan las pantallas) | `ui/LineaAvance.tsx` |
| Componente de shadcn/ui | `web/src/lib/ui/shadcn/<nombre-del-cli>.tsx`, con el nombre y las exportaciones que escribe `pnpm exec shadcn add` (para que `add` y `--diff` sigan funcionando). Solo lo importa `lib/ui/`; sus clases semánticas (`bg-primary`…) no salen de esa carpeta | `ui/shadcn/button.tsx` |
| Prueba web | junto al archivo, `<archivo>.test.tsx` | `ui/LineaAvance.test.tsx` |
| E2E | `web/e2e/<flujo>.spec.ts` | `e2e/planificar-viaje.spec.ts` |

---

## Estilos de la web

- Usa solo los tokens de `docs/visual-direction.md`. Para agregar uno, actualiza primero
  esa tabla y después `web/src/styles/tokens.css`. La prueba `web/src/styles/tokens.test.ts`
  compara ambos. `web/src/styles/valores-sueltos.test.ts` indica archivo y línea de los
  colores, fuentes, tamaños, pesos, radios, sombras o espaciados fuera del sistema.
- Las pantallas importan los componentes de Tracker en PascalCase (`web/src/lib/ui/Boton.tsx`).
  Solo esta capa importa los de shadcn, que conservan los nombres del CLI
  (`web/src/lib/ui/shadcn/button.tsx`). `web/src/lib/ui/limites-shadcn.test.ts` detecta las
  importaciones indebidas, las clases semánticas de shadcn fuera de su carpeta y los
  cambios de registro, alias, primitivas o biblioteca de íconos en `web/components.json`.
- Desde `web/`, usa `pnpm exec shadcn add <componente>` con el registro oficial. Revisa el
  diff y adapta el código a los tokens, el foco visible y los controles de 44 × 44 px.
  Antes de actualizar, consulta `pnpm exec shadcn add <componente> --diff`. Nunca uses
  `--overwrite` sin revisar los cambios locales. Prueba las variantes en `/muestra.html`.
- Importa cada ícono de Lucide por nombre desde `lucide-react`.

---

## Resolución de dependencias

Sin contenedor de inyección. El estado compartido (`PgPool`, configuración,
canal de eventos SSE) va en un `AppState` que Axum entrega con `State<AppState>`.
El usuario de la sesión llega con el extractor `Usuario { id, rol, clientes }`. En las rutas de lectura, `SesionClerk` valida el token antes de leer los parámetros de URL y `usuario_de_la_sesion` resuelve vínculo, rol efectivo y segundo factor después de validarlos.

---

## DTOs / validación de entrada

- Rust: parámetros de URL validados a mano en `api/src/routes/parametros.rs` (sin añadir el crate `validator`; un parámetro desconocido, repetido o vacío responde `400 datos_invalidos`) y structs `serde::Deserialize` en `routes/` para cuerpos; un DTO para crear y otro para actualizar (los de actualizar con campos `Option`). Nunca se arma SQL con texto: siempre parámetros de SQLx.
- Las columnas que un rol puede escribir las decide `domain/roles.rs`. Un campo
  real enviado por un rol cliente responde **403**; no se ignora en silencio.
- Web: Zod en formularios; los tipos de la API salen de
  `web/src/lib/api/tipos.ts` (generado, no se edita a mano).

---

## Manejo de errores

Nada de `unwrap()` ni `expect()` en rutas. Todo error es un `AppError` que se
serializa como `{ "error": { "code": "<codigo_estable>", "message": "<texto para el usuario>" } }`.

| Situación | Error | Código |
|---|---|---|
| Recurso no encontrado (o de otro cliente) | `AppError::NoEncontrado` (`no_encontrado`) | 404 |
| Método HTTP no permitido en la ruta (con cabecera `Allow`) | `AppError::MetodoNoPermitido` (`metodo_no_permitido`) | 405 |
| Conflicto (empalme de unidad, estado que no permite el cambio) | `AppError::Conflicto` | 409 |
| Sin sesión o sesión vencida: token de Clerk ausente o que no pasa la verificación (el motivo va a la traza, no a la respuesta) | `AppError::SinSesion` (`sin_sesion`) | 401 |
| Sesión de Clerk válida sin vínculo, con usuario inactivo o sin rol efectivo | `AppError::SinAcceso` (`sin_acceso`) | 403 |
| `admin` o `monitorista` sin segundo factor en la sesión | `AppError::DobleFactorRequerido` (`doble_factor_requerido`) | 403 |
| Rol sin permiso (p. ej. un cliente en una ruta de monitoreo, o escribiendo reales) | `AppError::SinPermiso` (`sin_permiso`) | 403 |
| No se pueden verificar tokens: JWKS de Clerk inalcanzable y sin llaves de menos de 24 h | `AppError::AutenticacionNoDisponible` (`autenticacion_no_disponible`) | 503 |
| Datos inválidos (parámetro desconocido, repetido, fuera de rango, horarios fuera de orden o campo faltante) | `AppError::Invalido` (`datos_invalidos`) | 400 |
| Demasiados intentos | `AppError::Limite` | 429 |
| PostgreSQL no responde en 2 s o rechaza la conexión (salud) | `AppError::BaseNoDisponible` (`base_no_disponible`) | 503 |
| Error interno | `AppError::Interno` (`error_interno`; se reporta a Sentry; el mensaje no trae detalles) | 500 |

Un viaje de otro cliente responde 404, no 403, para no confirmar que existe.

---

## Fechas

- En base: `timestamptz`. Hacia el usuario: `America/Mexico_City`.
- El importador convierte los `DATETIME` legacy (guardados con
  `SET time_zone = '-06:00'`) con el desfase fijo `-06:00`.
- Fechas sin hora (`fecha_inicio`, `fecha_fin`) siguen como `date`.

---

## Tests

- Rust: `cargo test`; integración en `api/tests/` contra la base de prueba de
  `compose.dev.yml`. Web: Vitest + Testing Library; E2E con Playwright.
- El nombre del test incluye el R-id del requisito que cubre:

```rust
#[sqlx::test]
async fn r3_cliente_no_ve_viajes_de_otro_cliente(pool: PgPool) { /* … */ }
```

```ts
describe("R1: la línea de avance marca el retraso en rojo y con texto", () => { /* … */ });
```

- Toda ruta que un rol cliente puede llamar lleva su prueba de aislamiento.
- Antes de portar un endpoint se lee su versión PHP en `legacy/` y se escribe
  primero la prueba de paridad.

---

## Commits

Conventional Commits, con la descripción en español (como en los repos legacy):

```
feat(<scope>): <descripción> (R1,R2)
fix(<scope>): <descripción> (R3)
refactor(<scope>): <descripción>
```

Ejemplo: `feat(migracion-importador): convertir DATETIME legacy a timestamptz (R4)`.

El `<scope>` es el nombre de la feature o módulo. Los R-ids referencian los
requisitos de `specs/<feature>/requirements.md` que ese commit satisface.
Una feature por rama (`feat/<feature>`).

---

## Variables de entorno

Sin valores reales: van en Dokploy y, en local, en el archivo de entorno
ignorado por git (que el agente no lee). Toda variable nueva se agrega aquí y
a `.env.example` en el mismo cierre que la introduce.

En desarrollo, cargo toma los valores de `.cargo/config.toml` (apuntan a
`compose.dev.yml`); una variable del entorno real manda sobre ellos.

| Variable | Para qué | Introducida en |
|---|---|---|
| `DATABASE_URL` | Conexión a PostgreSQL de la API. Obligatoria: sin ella la API no arranca. Las pruebas `#[sqlx::test]` crean sus bases de prueba en ese mismo servidor | `migracion-preparacion` |
| `LEGACY_DATABASE_URL` | Conexión de solo lectura a la MariaDB legacy (`mysql://` o `mariadb://`): pruebas de paridad del esquema y origen de `tracker-api importar`. Obligatoria solo para el importador: el servidor no la lee. Basta una cuenta con solo `SELECT` | `migracion-preparacion` (importador: `migracion-importador`) |
| `LEGACY_ADMIN_DATABASE_URL` | Solo pruebas: cuenta root de `legacy-db` con la que cada prueba del importador crea su propia base MariaDB y un usuario con solo `SELECT`. Ni la API ni el importador la leen | `migracion-importador` |
| `CLERK_ISSUER` | URL de la Frontend API de la instancia de Clerk (desarrollo: `https://<slug>.clerk.accounts.dev`; producción: `https://clerk.<dominio>`): el `iss` esperado del token y la base del JWKS (`<CLERK_ISSUER>/.well-known/jwks.json`). Obligatoria para el servidor: sin ella no arranca. `https://` sin ruta, consulta ni fragmento (se quita una `/` final); `http://` solo hacia `127.0.0.1`, `[::1]` o `localhost` (las pruebas). No es secreta | `migracion-auth-roles` |
| `CLERK_AUTHORIZED_PARTIES` | Orígenes de la web aceptados en el `azp` del token, separados por comas, cada uno `esquema://servidor[:puerto]` sin ruta ni `/` final (desarrollo: `http://localhost:5173`, en `.cargo/config.toml`). Obligatoria para el servidor | `migracion-auth-roles` |
| `CLERK_SECRET_KEY` | **Secreta.** Secret key de la Backend API de Clerk, solo para `tracker-api clerk importar\|sincronizar` (el servidor no la lee). Debe empezar con `sk_test_` (desarrollo) o `sk_live_` (producción); los mensajes de error nunca repiten su valor. Va en el entorno de quien corre el comando, nunca en un archivo del repo | `migracion-auth-roles` |
| `CLERK_API_URL` | URL de la Backend API de Clerk para `tracker-api clerk`. Opcional: por defecto `https://api.clerk.com`. Mismas reglas que `CLERK_ISSUER` (`http://` solo hacia el equipo local: las pruebas usan un Clerk falso) | `migracion-auth-roles` |
| `VITE_CLERK_PUBLISHABLE_KEY` | Web, al construir y en `pnpm dev`: clave publicable de Clerk (`pk_test_…` / `pk_live_…`). Llega al navegador, no es secreta. Es la única variable que Vite deja pasar (`envPrefix` en `web/vite.config.ts`; una prueba de R35 lo comprueba). En local, en el entorno o en `web/.env.local` (ignorado por git). Sin ella, la web muestra que no pudo conectar con el inicio de sesión | `migracion-auth-roles` |
| `TRACKER_PRUEBA_CORREO` | Solo `scripts/clerk-prueba-real` (la prueba `#[ignore]` contra la instancia de desarrollo de Clerk): un buzón real que se le pone al usuario de prueba, porque Clerk no acepta correos `.local` | `migracion-auth-roles` |
| `API_ADDR` | Dirección IP:puerto donde escucha la API. Opcional: por defecto `127.0.0.1:8080`; en un contenedor, `0.0.0.0:8080` | `migracion-preparacion` |
| `RUST_LOG` | Nivel de las trazas de la API (`tracing`), p. ej. `info` o `tracker_api=debug`. Opcional: por defecto `info` | `migracion-preparacion` |
| `SQLX_OFFLINE` | Solo al compilar: con `true`, las consultas `query!` se verifican contra `api/.sqlx` (`cargo sqlx prepare`) sin conectarse a la base. El CI la pone en `true`; en local no hace falta | `migracion-preparacion` |
| `CARGO_AUDIT_VERSION` | Solo en el CI (`.github/workflows/harness.yml`): versión de `cargo-audit` que instala | `migracion-preparacion` |
| `CARGO_DENY_VERSION` | Solo en el CI: versión de `cargo-deny` que instala (`docs/security.md`, «Controles en el CI») | herramientas de seguridad (sin feature) |
| `ZIZMOR_VERSION` | Solo en el CI: versión de `zizmor` que corre `pipx run` | herramientas de seguridad (sin feature) |
| `GITLEAKS_VERSION`, `GITLEAKS_SHA256` | Solo en el CI: release de `gitleaks` que se baja y el sha256 de su `linux_x64.tar.gz` (de `gitleaks_<versión>_checksums.txt`). Al subir la versión se cambian las dos | herramientas de seguridad (sin feature) |

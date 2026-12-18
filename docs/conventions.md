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
- Los componentes nuevos importan `Dialogo` (`web/src/lib/ui/Dialogo.tsx`), nunca `DialogoInterno.tsx`, para mantener el diálogo fuera del paquete principal.

---

## Resolución de dependencias

Sin contenedor de inyección. El estado compartido (`PgPool`, configuración,
canal de eventos SSE) va en un `AppState` que Axum entrega con `State<AppState>`.
En la web, el flujo SSE se consume con `useEventos` (`web/src/lib/tiempo-real/`,
motor-reglas R17/R18): `fetch` con `ReadableStream` y la cabecera
`Authorization: Bearer` (nunca token en la URL), reconexión con retroceso,
recarga al (re)conectar y revalidación de sesión/rol en cada latido. Cada
evento solo invalida claves de TanStack Query (`clavesDeEvento`); la fase
nunca viaja por el SSE.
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
| Enlace público inválido, inexistente, revocado o vencido (ruta sin sesión: mismo cuerpo en los cuatro casos, sin decir cuál) | `AppError::EnlaceNoDisponible` (`no_encontrado`) | 404 |
| Conflicto (empalme de unidad, estado que no permite el cambio) | `AppError::Conflicto` | 409 |
| Empalme de unidad u operador con otro viaje activo; dice cuál y con qué folio (portal del cliente) | `AppError::Empalme` (`empalme`) | 409 |
| Dato que ya usa otro registro del cliente, sin distinguir mayúsculas ni acentos | `AppError::FolioRepetido` (`folio_repetido`), `OperadorRepetido` (`operador_repetido`), `UnidadRepetida` (`unidad_repetida`) | 409 |
| Dar de baja a un operador que tiene unidad, o quitarle el operador a una unidad con viajes activos | `AppError::OperadorAsignado` (`operador_asignado`), `OperadorRequerido` (`operador_requerido`) | 409 |
| El viaje o el tramo ya terminó o se canceló | `AppError::ViajeCerrado`, `AppError::TramoCerrado` (`estado_no_permite`) | 409 |
| Corregir un tramo sin despacho vinculado, o capturado otro día | `AppError::SinDespacho` (`sin_despacho`), `FueraDeVentana` (`fuera_de_ventana`) | 409 |
| Versión vencida o clave usada en otro envío, en el portal del cliente | `AppError::ConflictoDelPortal` (`conflicto`) | 409 |
| Sin sesión o sesión vencida: token de Clerk ausente o que no pasa la verificación (el motivo va a la traza, no a la respuesta) | `AppError::SinSesion` (`sin_sesion`) | 401 |
| Sesión de Clerk válida sin vínculo, con usuario inactivo o sin rol efectivo | `AppError::SinAcceso` (`sin_acceso`) | 403 |
| `admin` o `monitorista` sin segundo factor en la sesión | `AppError::DobleFactorRequerido` (`doble_factor_requerido`) | 403 |
| Rol sin permiso (p. ej. un cliente en una ruta de monitoreo, o escribiendo reales) | `AppError::SinPermiso` (`sin_permiso`) | 403 |
| No se pueden verificar tokens: JWKS de Clerk inalcanzable y sin llaves de menos de 24 h | `AppError::AutenticacionNoDisponible` (`autenticacion_no_disponible`) | 503 |
| Datos inválidos (parámetro desconocido, repetido, fuera de rango, horarios fuera de orden o campo faltante) | `AppError::Invalido` (`datos_invalidos`) | 400 |
| Demasiados intentos (p. ej. la ruta pública, 120/min por IP) | `AppError::Limite` (`limite`, con cabecera `Retry-After`) | 429 |
| Escritura nativa apagada o fase desconocida (capacidad de `migracion-convivencia-lectura` apagada; la guarda corre tras sesión/rol y antes del cuerpo) | `AppError::SoloLectura` (`solo_lectura`); mensaje neutro «La aplicación está en modo de solo lectura.» por omisión (la excepción de las marcas de la 12 conserva el suyo) | 503 |
| PostgreSQL no responde en 2 s o rechaza la conexión (salud) | `AppError::BaseNoDisponible` (`base_no_disponible`) | 503 |
| Error interno | `AppError::Interno` (`error_interno`; se reporta a Sentry; el mensaje no trae detalles) | 500 |

Un viaje de otro cliente responde 404, no 403, para no confirmar que existe.
Las rutas del portal dicen qué no encontraron («No encontramos esa unidad.») con
`AppError::NoEncontradoDe(Recurso::…)`, igual si es ajena, está dada de baja o no
existe.

Un 400 que nombra un tramo usa siempre su número en el viaje
(`tramos[2].cita_carga` es la cita del tramo 2), aunque el cuerpo traiga los
tramos en otro orden.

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
| `LEGACY_DATABASE_URL` | Conexión de solo lectura a la MariaDB legacy (`mysql://` o `mariadb://`): pruebas de paridad del esquema y origen de `tracker-api importar` y del `refresco` en producción. Obligatoria solo para quien lee el origen: el servidor no la lee. Basta una cuenta con solo `SELECT`. Fuera del equipo local, `migracion-convivencia-lectura` exige `ssl-mode=required`, `verify_ca` o `verify_identity` (R14) | `migracion-preparacion` (importador: `migracion-importador`); TLS: `migracion-convivencia-lectura` |
| `LEGACY_ADMIN_DATABASE_URL` | Solo pruebas: cuenta root de `legacy-db` con la que cada prueba del importador crea su propia base MariaDB y un usuario con solo `SELECT`. Ni la API ni el importador la leen | `migracion-importador` |
| `CLERK_ISSUER` | URL de la Frontend API de la instancia de Clerk (desarrollo: `https://<slug>.clerk.accounts.dev`; producción: `https://clerk.<dominio>`): el `iss` esperado del token y la base del JWKS (`<CLERK_ISSUER>/.well-known/jwks.json`). Obligatoria para el servidor: sin ella no arranca. `https://` sin ruta, consulta ni fragmento (se quita una `/` final); `http://` solo hacia `127.0.0.1`, `[::1]` o `localhost` (las pruebas). No es secreta | `migracion-auth-roles` |
| `CLERK_AUTHORIZED_PARTIES` | Orígenes de la web aceptados en el `azp` del token, separados por comas, cada uno `esquema://servidor[:puerto]` sin ruta ni `/` final (desarrollo: `http://localhost:5173`, en `.cargo/config.toml`). Obligatoria para el servidor | `migracion-auth-roles` |
| `CLERK_SECRET_KEY` | **Secreta.** Secret key de la Backend API de Clerk, solo para `tracker-api clerk` (`importar\|sincronizar` durante la convivencia; `invitar\|vincular\|reconciliar\|correo` con la escritura nativa encendida) y para el servicio `refresco` (que sincroniza dentro de su ciclo; el servidor no la lee). Debe empezar con `sk_test_` (desarrollo) o `sk_live_` (producción); los mensajes de error nunca repiten su valor. Va en el entorno de quien corre el comando o en los secretos de Dokploy del `refresco`, nunca en un archivo del repo | `migracion-auth-roles`, `migracion-administracion` |
| `CLERK_API_URL` | URL de la Backend API de Clerk para `tracker-api clerk`. Opcional: por defecto `https://api.clerk.com`. Mismas reglas que `CLERK_ISSUER` (`http://` solo hacia el equipo local: las pruebas usan un Clerk falso) | `migracion-auth-roles` |
| `VITE_CLERK_PUBLISHABLE_KEY` | Web, al construir y en `pnpm dev`: clave publicable de Clerk (`pk_test_…` / `pk_live_…`). Llega al navegador, no es secreta. Es la única variable que Vite deja pasar (`envPrefix` en `web/vite.config.ts`; una prueba de R35 lo comprueba). En local, en el entorno o en `web/.env.local` (ignorado por git). Sin ella, la web muestra que no pudo conectar con el inicio de sesión | `migracion-auth-roles` |
| `E2E_PUERTO` | Solo pruebas Playwright (`web/playwright.config.ts` y `web/e2e/vite.e2e.config.ts`): puerto local donde corre el servidor Vite de pruebas. Opcional: por omisión `4173` | `pantalla-bitacora` |
| `TRACKER_PRUEBA_CORREO` | Solo `scripts/clerk-prueba-real` (la prueba `#[ignore]` contra la instancia de desarrollo de Clerk): un buzón real que se le pone al usuario de prueba, porque Clerk no acepta correos `.local` | `migracion-auth-roles` |
| `API_ADDR` | Dirección IP:puerto donde escucha la API. Opcional: por defecto `127.0.0.1:8080`; en un contenedor, `0.0.0.0:8080` | `migracion-preparacion` |
| `GPS_PROVEEDOR` | Modo del receptor de GPS (mapa-en-vivo, R2): `apagado` (por omisión: la ingesta responde 401 siempre), `http` (webhook listo para el proveedor real) o `falso` (proveedor de pruebas; el servidor no arranca con este valor). Otro valor es error de configuración y la API no arranca. Opcional | `mapa-en-vivo` |
| `GPS_INGESTA_SECRETO` | **Secreta.** Secreto compartido que el proveedor manda en `X-Tracker-Gps-Token` (o `Authorization: Bearer`) a `POST /api/v2/gps/ingesta`. Con `GPS_PROVEEDOR=http` debe tener al menos 32 caracteres o el servidor no arranca. Sin ella o con el proveedor apagado, el receptor responde 401. Nunca va a un log ni a un mensaje de error. Va en Dokploy, nunca en el repo | `mapa-en-vivo` |
| `API_PROXIES_DE_CONFIANZA` | Redes (IP o CIDR, separadas por comas) cuyos `X-Forwarded-For` cuentan para el límite por IP de la ruta pública y del receptor GPS: solo si la conexión viene de una de estas redes se toma la dirección más a la derecha que no sea de confianza; las entradas inválidas se ignoran. Opcional: vacía por omisión (nadie es de confianza y manda la IP de la conexión) | `enlace-publico-seguimiento` |
| `RUST_LOG` | Nivel de las trazas de la API (`tracing`), p. ej. `info` o `tracker_api=debug`. Opcional: por defecto `info` | `migracion-preparacion` |
| `SQLX_OFFLINE` | Solo al compilar: con `true`, las consultas `query!` se verifican contra `api/.sqlx` (`cargo sqlx prepare`) sin conectarse a la base. El CI la pone en `true`; en local no hace falta | `migracion-preparacion` |
| `WEB_DIR` | Carpeta con el build de la web (`web/dist` en la imagen) que sirve el binario. La define la imagen (`/app/web`); si no está definida, el servidor solo atiende `/api/v2` (desarrollo, con Vite). Si está definida sin un `index.html` válido con el marcador del nonce, la API no arranca y el error nombra la variable sin su valor | `migracion-convivencia-lectura` |
| `SENTRY_DSN` | **Secreta.** DSN del proyecto de Sentry del servidor y del refresco. Opcional: sin ella, las alertas van a la traza. Si viene, debe ser una URL `https://` | `migracion-convivencia-lectura` |
| `TRACKER_VERSION` | La imagen (argumento de construcción `TRACKER_VERSION`): identifica el release en Sentry y en las alertas | `migracion-convivencia-lectura` |
| `TRACKER_IMAGEN` | `compose.produccion.yml` en Dokploy: imagen de los dos servicios (p. ej. `ghcr.io/<repo>:sha-<commit>`) | `migracion-convivencia-lectura` |
| `DOMINIO_APP` | `compose.produccion.yml` en Dokploy: subdominio de la app (`CLERK_AUTHORIZED_PARTIES=https://<dominio-app>` y `Host` de Traefik salen de aquí) | `migracion-convivencia-lectura` |
| `SERVIDOR_DATABASE_URL` | **Secreta.** Conexión PostgreSQL del servicio `servidor` (rol de la API, `tracker_api`), como su `DATABASE_URL` | `migracion-convivencia-lectura` |
| `REFRESCO_DATABASE_URL` | **Secreta.** Conexión PostgreSQL del servicio `refresco` (rol dueño, `tracker_owner`), como su `DATABASE_URL`: aplica las migraciones | `migracion-convivencia-lectura` |
| `REFRESCO_CADA_MINUTOS` | `compose.produccion.yml`: argumento `--cada` del `refresco`, entero 1–60; por omisión 5 | `migracion-convivencia-lectura` |
| `CARGO_AUDIT_VERSION` | Solo en el CI (`.github/workflows/harness.yml`): versión de `cargo-audit` que instala | `migracion-preparacion` |
| `CARGO_DENY_VERSION` | Solo en el CI: versión de `cargo-deny` que instala (`docs/security.md`, «Controles en el CI») | herramientas de seguridad (sin feature) |
| `ZIZMOR_VERSION` | Solo en el CI: versión de `zizmor` que corre `pipx run` | herramientas de seguridad (sin feature) |
| `GITLEAKS_VERSION`, `GITLEAKS_SHA256` | Solo en el CI: release de `gitleaks` que se baja y el sha256 de su `linux_x64.tar.gz` (de `gitleaks_<versión>_checksums.txt`). Al subir la versión se cambian las dos | herramientas de seguridad (sin feature) |

---

## Fase de escritura y roles de PostgreSQL

La capacidad de escritura nativa es **una sola** y vive en la base
(`migracion-convivencia-lectura`, dueña; `docs/stack.md` §6.2): se instala
apagada y solo el rol de despliegue la enciende (`migracion-corte`). No es una
variable de entorno: la API, la web y los comandos leen la misma fila, y con
ella apagada toda ruta que escribe responde `503 solo_lectura` (ver «Manejo
de errores»). Su única ruta de estado es `GET /api/v2/fase`
(`escritura_nativa` es el valor guardado, `solo_lectura` su inverso, de la
misma lectura; con la fase desconocida responde `503 base_no_disponible`,
nunca un valor supuesto). La web la consume con una sola consulta compartida
(`useFase()`); ninguna pantalla pide la fase por su cuenta.

**Bloqueo de fase.** Una clave fija de 64 bits (`CLAVE_FASE`,
`0x7472_6163_6b66_6173`, en `api/src/db/fase.rs`) ordena comandos y cambio de
fase sin pedir privilegios nuevos:

| Quién | Qué toma | Cuándo |
|---|---|---|
| Transacción de una ruta que escribe | `pg_advisory_xact_lock_shared` | Al empezar la transacción, antes de releer la capacidad (`confirmar_escritura`); si está apagada o no se puede leer, 503 sin confirmar nada |
| Tarea de fondo que escribe (detector, motor) | `pg_advisory_xact_lock_shared` | En cada pasada, igual que una ruta |
| `importar`, `clerk importar`, `clerk sincronizar` (también dentro del refresco) | `pg_try_advisory_lock_shared` en conexión propia, de sesión | Antes de tocar MariaDB, Clerk o PostgreSQL; sin bloqueo libre termina con código 4 |
| Cambio de fase (solo el rol de despliegue, vía `tracker_cambiar_fase`) | `pg_advisory_xact_lock` (exclusivo) | Espera a todos los lados compartidos; mientras espera, nadie nuevo entra |

El extractor `EscrituraNativa` corre después de la guarda de sesión/rol y
antes de leer el cuerpo; la guarda sola no basta, por eso cada transacción de
escritura vuelve a tomar el lado compartido y releer. Para los comandos de
operador la duda se resuelve no corriendo: fase desconocida → código 1,
bloqueo ocupado → 4, capacidad encendida → 5 («La aplicación nueva ya registra
los cambios: este comando no corre después del corte.»).

**Roles.** Tres identidades separadas, ninguna con contraseña en el repo (se
ponen con `\password` en `psql` y van como secretos de Dokploy):

| Rol | Login | Qué puede |
|---|---|---|
| `tracker_app` | no | Permisos de petición con sesión (lectura con RLS y lo que cada feature que escribe agregue, con sus políticas) |
| `tracker_servicio` | no | Solo ejecutar las funciones concedidas una a una (`tracker_acceso_por_clerk`, `tracker_ultimo_refresco`, las internas de 12 y 18) y leer la capacidad; **no hereda** los permisos de `tracker_app` (`GRANT … WITH INHERIT FALSE, SET TRUE`). Lo que el servidor hace fuera de una petición (vínculo de Clerk, tareas de fondo) corre como este rol, sin `SET ROLE tracker_app` |
| Rol de la API (`tracker_api`) | sí | Lo de `tracker_servicio` por herencia y `SET ROLE tracker_app` dentro de cada petición; es el login del proceso servidor en producción |

El rol dueño (`tracker_owner`, de `db/produccion/arranque.sql`) aplica las
migraciones y administra los roles que creó; quien lo opera es el servicio
`refresco`, nunca el `servidor`.

---
feature: "migracion-auth-roles"
status: approved # draft | approved
tags: [harness, spec]
---

# Diseño — [[migracion-auth-roles]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Toca las tres capas: `domain` (el rol y sus grupos), `application` (casos de
> uso de sesión, accesos y Clerk) e `infrastructure` (verificador del token,
> cliente de la Backend API, extractor y guardas, consultas, migración y web).

## Lo que dice Clerk (consultado el 2026-12-14)

| Tema | Lo que está documentado | Fuente |
| --- | --- | --- |
| Verificar el token a mano | Leerlo de la cookie `__session` en el mismo origen, o de la cabecera `Authorization` entre orígenes. Llave pública del JWKS de la Frontend API (`<FAPI>/.well-known/jwks.json`), del de la Backend API o del panel. `RS256`. Comprobar `exp` y `nbf`, y que `azp` sea uno de los orígenes conocidos (si no viene, se omite), porque no hacerlo abre la puerta a CSRF. Rechazar `sts` `pending` | [Manual JWT verification](https://clerk.com/docs/guides/sessions/manual-jwt-verification) |
| Claims del token (v2) | `azp`, `exp`, `fva` (minutos desde que se verificaron el primer y el segundo factor; `-1` si nunca), `iat`, `iss` (la URL de la Frontend API), `jti`, `nbf`, `sid`, `sub`, `sts` y `v`. Hay que ignorar las cabeceras desconocidas, como `oiat` | [Session tokens](https://clerk.com/docs/guides/sessions/session-tokens) |
| Vida y cookies | `__session`: en el dominio de la app, sin `HttpOnly` (la leen los SDK), `SameSite=Lax`, vence a los 60 s y se renueva cada 50 s. `__client`: en el dominio de la Frontend API, con `HttpOnly`. En desarrollo la Frontend API vive en `<slug>.clerk.accounts.dev`; en producción, en un subdominio propio por CNAME | [How Clerk works](https://clerk.com/docs/guides/how-clerk-works/overview) |
| Importar usuarios | `password_digest` con `password_hasher`. Valores: `argon2i`, `argon2id`, `awscognito`, `bcrypt`, `bcrypt_peppered`, `bcrypt_sha256_django`, `md5`, `md5_salted`, `pbkdf2_*`, `phpass`, `scrypt_*`, `sha256*`, `sha512_symfony`, `md5_phpass` y `ldap_ssha`. El de `bcrypt` debe tener la forma `$<versión>$<coste>$<sal y hash>`. `external_id` único por instancia. Límite: 100 peticiones cada 10 s en desarrollo y 1000 en producción | [createUser](https://clerk.com/docs/reference/backend/user/create-user) |
| Migración | La CLI de Clerk reconoce por `external_id` lo que ya creó y rechaza un bcrypt con coste mayor a 15. Una instancia de desarrollo admite 100 usuarios; una de producción, sin límite | [Migrate from a custom source](https://clerk.com/docs/guides/development/migrating/custom-source) |
| Sincronizar | `updateUser` acepta `passwordDigest` y `passwordHasher`, `primaryEmailAddressID` y `externalId`. `getUserList` filtra hasta 100 `externalId` o correos. `createEmailAddress` (`POST /email_addresses`, con `verified` y `primary`) y `deleteEmailAddress` (`DELETE /email_addresses/{id}`). `banUser` (`POST /users/{id}/ban`): «all their sessions are revoked and they are not allowed to sign in again» | [updateUser](https://clerk.com/docs/reference/backend/user/update-user), [getUserList](https://clerk.com/docs/reference/backend/user/get-user-list), [createEmailAddress](https://clerk.com/docs/reference/backend/email-addresses/create-email-address), [deleteEmailAddress](https://clerk.com/docs/reference/backend/email-addresses/delete-email-address), [banUser](https://clerk.com/docs/reference/backend/user/ban-user) |
| Webhooks | Clerk avisa a la app de sus propios eventos (`user.created`, `user.updated`…). Están en todos los planes. Van de Clerk hacia nosotros, no de MariaDB hacia Clerk | [Pricing](https://clerk.com/pricing) |
| Plan gratuito (Hobby) | 50 000 usuarios que regresan al mes. **Sin** doble factor, passkeys, baneo de usuarios ni lista de bloqueo, y la sesión dura 7 días fijos. Pro (25 USD/mes) los trae, con sesión de 5 min a 10 años. En la instancia de desarrollo se pueden probar todas las funciones de Pro | [Pricing](https://clerk.com/pricing) |
| Contraseñas | El rechazo de contraseñas filtradas está activo por omisión, y también se revisa al iniciar sesión: una contraseña importada que aparece filtrada obliga a cambiarla antes de entrar | [Password protection](https://clerk.com/docs/guides/secure/password-protection-and-rules) |
| Device Trust | Activo por omisión en las aplicaciones creadas después del 14-11-2025. Entrar con contraseña desde un navegador nuevo pide un código por correo, salvo a quien tiene doble factor | [Device Trust](https://clerk.com/docs/guides/secure/client-trust) |
| Acceso | Modos `public`, `restricted` (solo con invitación) y `waitlist` | [Restricting access](https://clerk.com/docs/guides/secure/restricting-access) |
| CSP | `script-src` con la Frontend API, `challenges.cloudflare.com` y `*.protect.clerk.com` (y `'unsafe-inline'` sin nonce), `connect-src` con la Frontend API, `img-src img.clerk.com`, `worker-src blob:` | [CSP headers](https://clerk.com/docs/guides/secure/best-practices/csp-headers) |
| SDK de React | `@clerk/clerk-react` está deprecado en npm: «Please use @clerk/react instead». `@clerk/react` 6.22.1 (MIT) admite React 19.3. `@clerk/localizations` 4.29.5 trae `es-MX` | registro de npm |

**Lo que no está documentado** (se comprueba en la prueba real o queda abierto):

- **Si `bcrypt` acepta el prefijo `$2y$`.** La documentación solo da la forma general, y los ejemplos usan `$2a$`. `$2y$` y `$2b$` son el mismo algoritmo, así que R21 envía `$2b$`. Lo confirma la prueba real con el usuario de prueba.
- **Si el modo `restricted` está en Hobby,** y si las direcciones creadas por la Backend API quedan verificadas (Device Trust necesita una verificada).
- **Si entrar con passkey llena el segundo valor de `fva`.** Si no lo llena, un admin que entra con passkey recibiría `doble_factor_requerido`. Se revisa al activar passkeys.

## Decisiones técnicas

### Qué hace Clerk y qué no

- **Clerk solo dice quién es** el usuario (`sub`). Qué puede hacer sale de PostgreSQL: el vínculo, el rol efectivo, los clientes y RLS. A Clerk solo viajan `external_id`, el correo y el hash (R20).
- **No se portan `login.php`, `session.php` ni `planificador.php?action=login`.** Clerk los reemplaza, así que no hay prueba de paridad del login. R13 compara lo que sí sigue igual: quién entra y con qué clientes.

### El token viaja en la cabecera (R2, R27)

- **La API solo acepta `Authorization: Bearer`.** La cookie `__session` llega sola en el mismo origen, pero la API la ignora: así, una petición que arma otro sitio no lleva sesión, y no hace falta un token CSRF. La web pone la cabecera en cada petición con `getToken()`.
- **`azp` se comprueba igual** (R2), como pide Clerk.
- **SSE** (`motor-reglas`) no puede poner cabeceras con `EventSource`, así que esa feature decide cómo autentica su ruta. Solo leerá datos.
- **El control de `docs/security.md`** «sesión en cookie httpOnly + SameSite=Strict + CSRF» se reemplaza por el modelo de Clerk:
  - la credencial larga (`__client`) es `HttpOnly` y vive en el dominio de Clerk;
  - el token que lee JavaScript vive 60 s;
  - la API no acepta cookies.

  Pasa a riesgo propuesto (abajo).

### Verificador del token (R2–R5)

- **`api/src/clerk/verificador.rs`** (infrastructure) vive en el `AppState`:
  - lee el token con `jsonwebtoken` 12.0.0, sin sus features por defecto (`use_pem` trae `simple_asn1`, que es ISC) y con `rust_crypto`. Usa `rsa` 0.10, ya corregido del aviso RUSTSEC-2023-0071;
  - la `Validation` fija `RS256`, `iss`, 5 s de tolerancia y `exp`, `nbf` y `sub` obligatorios. `azp`, `sid`, `sts` y `fva` se revisan después.
- **Caché del JWKS:**
  - un mapa `kid → llave` con la hora en que se pidió, detrás de un candado asíncrono: una sola petición en curso, y las demás esperan su resultado;
  - el reloj se inyecta con un trait, como prevé `docs/architecture.md` («hay traits solo donde existe un proveedor intercambiable… y el reloj»), para probar R3 y R4 sin esperar.
- **Las llaves se piden la primera vez que hacen falta,** no al arrancar: la API arranca aunque Clerk esté caído, como hace con PostgreSQL (`connect_lazy`), y responde 503 mientras no tenga llaves (R4).
- **Cliente HTTP:** `reqwest` 0.13.5 con `rustls`, el proveedor `ring` y `rustls-platform-verifier`, que usa los certificados del sistema (la imagen necesita `ca-certificates`).
  - Licencias: `rustls-webpki`, `ring` y `untrusted` son ISC (pregunta 4).
  - Sin seguir redirecciones, 3 s de límite para el JWKS y 10 s para la Backend API.
- **Trazas:** el motivo del 401 (`sin_cabecera`, `formato`, `algoritmo`, `kid_desconocido`, `firma`, `vencido`, `aun_no_valido`, `emisor`, `azp`, `sin_sub`, `sesion_pendiente`) con el `sid` si se pudo leer. Nunca el token.

### Extractor `Usuario` y guardas (R6, R7, R11, R12)

- **`routes/auth.rs`** implementa `Usuario` como extractor de Axum:
  1. verifica el token (R2–R4);
  2. busca el vínculo y el rol efectivo con una función de la base (abajo);
  3. aplica R6 y R11;
  4. entrega `Usuario { id, rol, clientes }`.
- **Las guardas son extractores que envuelven a `Usuario`:** `UsuarioMonitoreo`, `UsuarioAdmin` y `UsuarioCliente`. Una ruta de monitoreo pide `UsuarioMonitoreo` en su firma: si no lo pide, el reviewer lo ve en la firma.
- **`domain/roles.rs`:**
  - `Rol` (los cuatro valores), sus grupos (`es_monitoreo`, `es_cliente`) y `requiere_doble_factor` (monitoreo, pregunta 1);
  - sin columnas por rol todavía: la regla de oro llega con las escrituras.
- **`AppError` suma** `SinSesion` (401 `sin_sesion`), `SinAcceso` (403 `sin_acceso`), `DobleFactorRequerido` (403 `doble_factor_requerido`), `SinPermiso` (403 `sin_permiso`) y `AutenticacionNoDisponible` (503 `autenticacion_no_disponible`), con los mensajes de [[requirements]].

### Modelo de datos (migración `db/migrations/0004_auth_roles.sql`)

- **`usuarios.role` sigue siendo el rol legacy,** el enum `usuarios_role (admin, editor, lector)` que copia el importador. Si el PHP llega a escribir otro valor (en producción es `varchar(40)`), el importador termina con código 2 (`enum_invalido`). Eso es lo que se quiere: un rol legacy nuevo pide decidir su rol nuevo. La excepción de R5 de `migracion-esquema-produccion` cambia de motivo.
- **Enum nuevo `rol_usuario`:** `admin`, `monitorista`, `cliente_editor` y `cliente_lector`.
- **`vinculos_clerk`:**

  | Columna | Tipo | Para qué |
  | --- | --- | --- |
  | `usuario_id` | `bigint` PK | `usuarios.id` |
  | `clerk_user_id` | `text NOT NULL UNIQUE`, `CHECK` con `^user_[A-Za-z0-9]+$` | el `sub` del token |
  | `correo_enviado` | `varchar(190) COLLATE ci_ai` | el último correo que se mandó a Clerk |
  | `huella_clave` | `char(64)` | sha256 en hexadecimal del último hash que se mandó; no sirve para entrar |
  | `baneado` | `boolean NOT NULL DEFAULT false` | si se baneó en Clerk |
  | `sincronizado_at`, `created_at` | `timestamptz` | — |

- **`decisiones_rol`:** `usuario_id` (PK), `rol rol_usuario NOT NULL`, `rol_legacy_al_decidir usuarios_role NOT NULL`, `decidido_por varchar(100) NOT NULL`, `decidido_at timestamptz NOT NULL DEFAULT now()` y `nota varchar(500)`.
- **Fuera del catálogo del importador y sin FK hacia `usuarios`.** El modo completo hace `TRUNCATE` de `usuarios`. Con una FK hacia ella, el importador terminaría con código 2 (R7 de `migracion-importador`), y una columna nueva en `usuarios` volvería a su `DEFAULT` en cada corrida completa. Así, el vínculo y la decisión sobreviven a cualquier corrida. Un vínculo sin usuario es una baja (R20); una decisión sin usuario no hace nada. La FK llega después del corte.
- **Vista `accesos_efectivos`** (`usuario_id`, `rol_efectivo`, `origen`, `motivo`): la única implementación de R8. La usan las funciones de RLS, la búsqueda del extractor y `tracker-api accesos`.
  - Vive en SQL y no en `domain` porque RLS la necesita dentro de la base.
  - Se prueba con una tabla de casos contra PostgreSQL (`casos` ya se prueban así, `docs/architecture.md`).
- **`esquema_paridad.rs`:** las dos tablas nuevas pasan a las de PostgreSQL que el legacy no tiene (`TABLAS_DE_INFRAESTRUCTURA` o una lista hermana con su motivo).

### RLS (R14–R17)

- **Roles:** `tracker_app` y `tracker_importador`, `NOLOGIN`.
  - Se crean con un bloque que ignora `duplicate_object` y `unique_violation`: los roles son del servidor, no de la base, y las pruebas aplican las migraciones en paralelo.
  - Se conceden al rol que aplica las migraciones (`GRANT … TO CURRENT_USER`).
- **Permisos de `tracker_app`:**
  - solo `SELECT` en las tablas de R14;
  - `usuarios` por columnas, sin `password_hash`;
  - ningún privilegio por omisión. Una tabla nueva no la ve `tracker_app` hasta que su feature lo concede, y la prueba de R16 obliga a decidir su RLS.
- **Cada petición con sesión** usa `db::sesion::transaccion_de_usuario(pool, &usuario)`:
  1. `BEGIN`;
  2. `SET LOCAL ROLE tracker_app`;
  3. `SELECT set_config('tracker.usuario_id', $1, true)`.

  Las consultas de `db/` para rutas con sesión reciben esa transacción como tipo propio, no un `PgPool`, así que una consulta sin usuario no compila. El reviewer lo revisa en las firmas. Las consultas que filtran por cliente lo siguen haciendo (`docs/conventions.md`); RLS es la segunda barrera.
- **Funciones `SECURITY DEFINER`** (dueño: el rol de las migraciones; `SET search_path = pg_catalog, public`; `EXECUTE` revocado a `PUBLIC` y concedido a `tracker_app`):
  - `tracker_usuario_actual()`: el `bigint` de `tracker.usuario_id`, o NULL;
  - `tracker_es_monitoreo()`: si el rol efectivo del usuario actual es de monitoreo;
  - `tracker_clientes_del_usuario()`: un `bigint[]` con sus clientes activos;
  - `tracker_acceso_por_clerk(text)`: `usuario_id`, rol efectivo y si está activo. La usa el extractor, que todavía no tiene usuario fijado.
- **Políticas:**
  - tablas con cliente: `USING ((SELECT tracker_es_monitoreo()) OR cliente_id = ANY ((SELECT tracker_clientes_del_usuario())))`. El `SELECT` alrededor hace que la función corra una vez por consulta y no una por fila;
  - hijas: `USING (EXISTS (SELECT 1 FROM <padre> p WHERE p.id = <fk>))`. La consulta al padre pasa por su propia RLS, así que la regla vive en un solo lugar;
  - `usuarios`, `usuario_clientes` y `usuario_tabs`: monitoreo, o la fila propia.
- **Sin `FORCE ROW LEVEL SECURITY`:** el dueño de las tablas (quien migra e importa) no pasa por RLS. En desarrollo y en las pruebas es superusuario, que tampoco pasa. Por eso el importador sigue igual, sin `BYPASSRLS` ([[../migracion-importador/design|migracion-importador]], «Para las features siguientes»).
- **En producción** (`migracion-convivencia-lectura`), la API debería conectarse con un rol de login propio, miembro de `tracker_app` y sin otros privilegios. Así, si una consulta olvidara el `SET LOCAL ROLE`, RLS igual aplicaría. Aquí basta con que el rol de la conexión pueda hacer `SET ROLE tracker_app`.
- **`clientes_del_usuario` cuenta solo los clientes activos,** como el login del PHP (R13). Un cliente desactivado desaparece para sus usuarios cliente; monitoreo lo sigue viendo.

### `tracker.importando` (R18)

- **`0004` reemplaza `tocar_updated_at()`:** si `tracker.importando` es `'si'` y `pg_has_role(current_user, 'tracker_importador', 'MEMBER')` es falso, lanza `42501` con el mensaje «tracker.importando solo lo puede usar el importador»; si es verdadero, conserva `updated_at` como hoy.
- **El importador no cambia:** corre con el rol de su conexión, que es miembro de `tracker_importador` porque aplicó las migraciones (o es superusuario). No hace `SET ROLE`, porque `ALTER SEQUENCE … RESTART` necesita ser dueño de la secuencia.
- **Cualquier sesión puede seguir fijando la variable** (PostgreSQL no restringe variables propias), pero solo el importador puede usarla. Un intento ajeno falla con un error en vez de pasar en silencio.

### Rol efectivo y revisión (R8–R10)

- **Una decisión guarda el rol legacy del momento.** Si el PHP cambia ese rol, la decisión deja de valer y el usuario vuelve a la regla automática o a revisión (`rol_legacy_cambio`). Así, un ascenso hecho en el PHP, también por la falla Grave del Planificador, no se hereda en la app nueva sin que alguien lo vea.
- **`tracker-api accesos lista` y `asignar`** (casos `casos/accesos/listar_accesos.rs` y `asignar_rol.rs`):
  - usan `DATABASE_URL`, con el rol de la conexión;
  - validan los argumentos antes de leer el entorno, como el importador;
  - la lista imprime nombre y correo porque es para que una persona decida; la lee quien ya tiene acceso a la base. No imprime hashes.

### Importación y sincronización con Clerk (R19–R25)

- **Mecanismo:**
  1. el importador trae `usuarios` de MariaDB a PostgreSQL;
  2. `tracker-api clerk sincronizar` compara `usuarios` con `vinculos_clerk` y empuja las diferencias a la Backend API de Clerk.

  No lee MariaDB: le basta la copia, y así el hash no sale por otra conexión.
- **Cada cuánto:** justo después de cada `importar incremental` correcto, en el mismo job de `migracion-convivencia-lectura`, que decide el intervalo (el incremental tarda unos 10 s con el volumen sintético). Un alta o un cambio en el PHP llega a Clerk en el mismo ciclo que llega a PostgreSQL. Aquí se entregan el comando, sus pruebas y la prueba real con un usuario. El job y la instancia de producción van con el despliegue.
- **Por qué no webhooks:** van de Clerk hacia nosotros, y el origen de los usuarios hasta el corte es MariaDB. Además abrirían una ruta pública más.
- **Por qué no la CLI de migración de Clerk:** es una importación de una vez, lee un JSON con todos los hashes en disco y no sabe de bajas ni de cambios. El comando propio pasa cada hash de PostgreSQL a Clerk sin escribirlo en ningún archivo.
- **Lo que se manda:**

  | Caso | Petición |
  | --- | --- |
  | Buscar | `GET /v1/users?external_id=<id>` |
  | Crear | `POST /v1/users` con `external_id`, `email_address: [correo]`, `password_digest` y `password_hasher: "bcrypt"` |
  | Correo | `POST /v1/email_addresses` (`verified: true`, `primary: true`) y `DELETE /v1/email_addresses/<anterior>` |
  | Clave | `PATCH /v1/users/<id>` con `password_digest` y `password_hasher` |
  | Baja | `POST /v1/users/<id>/ban` |
  | Reactivación | `POST /v1/users/<id>/unban` |

- **Huella del hash:** sha256 del texto del hash de MariaDB. Sirve para saber si cambió sin guardar el hash dos veces.
- **Orden y atomicidad:**
  - se trabaja usuario por usuario, y el vínculo se guarda en cuanto Clerk responde bien;
  - si se corta a la mitad, la siguiente corrida retoma, y `external_id` evita duplicados (R22);
  - un bloqueo de PostgreSQL (`pg_try_advisory_lock` con una clave propia) impide dos corridas a la vez (R24).
- **Instancia equivocada:** el vínculo guarda ids de una instancia. Si `CLERK_SECRET_KEY` es de otra, Clerk responde 404 y R24 lo reporta sin crear duplicados.
- **Quién entra a Clerk:** todo usuario activo, también los pendientes de revisión, para que puedan entrar en cuanto se decida su rol. Mientras tanto ven «Tu cuenta no tiene acceso».
- **Diferencias de contraseña conocidas:**
  - el PHP recorta los espacios de la contraseña al entrar (`docs/api-legacy.md`) y Clerk no: quien la escribía con espacios al principio o al final ahora la escribe sin ellos;
  - si Clerk obliga a cambiar una contraseña filtrada, la nueva vive solo en Clerk. Un cambio posterior en el PHP la reemplaza (pregunta 6).
- **Plan Hobby** (pregunta 1): sin baneo, la fila «Baja» y «Reactivación» se quitan de R20. El inactivo puede iniciar sesión en Clerk, pero la API le responde 403 (R6).

### Web (R26–R35)

- **Dependencias:** `@clerk/react` 6.22.1 (pregunta 3) y `@clerk/localizations` 4.29.5 (`es-MX`). Para las pruebas de componentes, `@testing-library/react` (`docs/stack.md` §5) y un DOM de pruebas para Vitest (`jsdom` o `happy-dom`), con versiones fijas.
- **`main.tsx`:**
  - envuelve la app en `ClerkProvider` con `publishableKey` de `import.meta.env.VITE_CLERK_PUBLISHABLE_KEY`, `localization={esMX}` y `appearance.variables.colorPrimary` del acento;
  - un componente interno pasa `auth` (de `useAuth()`) al contexto del router, el patrón de TanStack Router para autenticación.
- **`web/src/lib/auth/`:**
  - el cliente de `/api/v2` que pone el token y trata 401 y 403 (R27, R30, R31). Cuando llegue `openapi-fetch`, este cliente será su middleware;
  - la consulta `sesion` (`GET /api/v2/auth/yo`) con TanStack Query;
  - las guardas de los layouts.
- **Rutas:**
  - `entrar.tsx` (`<SignIn />`);
  - `sin-acceso.tsx` y `doble-factor.tsx`;
  - `index.tsx`, que redirige según el rol (R28);
  - los layouts `_monitoreo.tsx` y `_cliente.tsx`, cuyo `beforeLoad` exige sesión de Clerk y espera `sesion`. Con el rol del otro grupo, el layout muestra el estado «Sin permiso» (R29) y no monta sus hijas;
  - una ruta de paso en cada layout, `_monitoreo/inicio.tsx` y `_cliente/mis-viajes.tsx`, con su título y «En preparación.». Las pantallas reales llegan con `pantalla-inicio` y `pantalla-mis-viajes`.
- **«Mi cuenta»** abre el perfil de Clerk (`openUserProfile`), donde el usuario cambia su contraseña y activa el doble factor. «Activar doble factor» (R31) lo abre en la sección de seguridad.
- **Pruebas sin Clerk:**
  - `vi.mock("@clerk/react")` con un `auth` falso (sin sesión, con sesión y `getToken`, cargando, con falla);
  - la API, con un `fetch` falso que responde 200, 401, 403 `sin_acceso`, 403 `doble_factor_requerido` y 503.
- **R35:** una prueba de Vitest llama a `build()` de Vite sobre `web/` hacia una carpeta temporal, con los marcadores en `process.env`, y recorre la salida. Además, una búsqueda en `web/src` de `import.meta.env.` acepta solo `VITE_CLERK_PUBLISHABLE_KEY` y las variables de Vite.
- **Orden respecto a `sistema-de-diseno`:** AGENTS.md §6 (0c) pone `sistema-de-diseno` antes de las features con interfaz, pero `docs/stack.md` §6 (aprobado) pone esta antes. Por eso esta feature solo trae pantallas de paso, sin componentes del sistema visual: textos, estados y accesibilidad (foco visible, botones de 44 px, etiquetas). `sistema-de-diseno` las reviste.

### Pruebas sin Clerk real (CI)

- **`api/tests/comun/clerk.rs`:**
  - una llave RSA de 2048 bits generada al empezar cada binario de prueba (`OnceLock`) y otra para «firma ajena». **No se versiona ninguna llave privada**: gitleaks la marcaría, y el entorno del agente no lee `*.pem` ni `*.key`;
  - un servidor JWKS local en `127.0.0.1:0` (Axum) que cuenta sus peticiones y puede fallar, tardar o cambiar de llaves a pedido;
  - un firmador de tokens con claims a elección;
  - un Clerk falso de la Backend API, también local, que guarda cada petición (método, ruta y cuerpo), responde lo que pide cada prueba (también 429 con `Retry-After`, 404 y cuerpos con un marcador) y mantiene sus usuarios en memoria.
- **Dependencias de prueba:** `rsa` (ya llega por `jsonwebtoken`) para generar llaves, y lo que haga falta para el servidor falso, que ya está (`axum`, `tokio`). El implementer anota cualquier crate nuevo y su licencia.
- **El CI no llama a Clerk.** La única prueba contra Clerk es la prueba real, a mano y con permiso.

### Variables de entorno nuevas

| Variable | Quién la lee | Obligatoria | Para qué |
| --- | --- | --- | --- |
| `CLERK_ISSUER` | servidor | sí | URL de la Frontend API de la instancia (desarrollo: `https://<slug>.clerk.accounts.dev`; producción: `https://clerk.<dominio>`). Es el `iss` esperado y la base del JWKS. No es secreta |
| `CLERK_AUTHORIZED_PARTIES` | servidor | sí | Orígenes de la web aceptados en `azp`, separados por comas (desarrollo: `http://localhost:5173`). Puede ir en `.cargo/config.toml` |
| `CLERK_SECRET_KEY` | solo `tracker-api clerk …` | ahí, sí | Clave de la Backend API. **Secreta:** solo en el entorno local del humano y en Dokploy |
| `CLERK_API_URL` | solo `tracker-api clerk …` | no (`https://api.clerk.com`) | Las pruebas apuntan al Clerk falso |
| `VITE_CLERK_PUBLISHABLE_KEY` | la web, al construir | para entrar, sí | Clave publicable (`pk_test_…` / `pk_live_…`). Va al navegador; no es secreta |

`docs/conventions.md` y `.env.example` las suman sin valores reales. En la web,
Vite la lee del entorno o de `web/.env.local`, que git ignora.

### Seguridad: entradas, controles y riesgos (para `docs/security.md`)

- **Entradas nuevas:**
  - **Cabecera `Authorization` de cada ruta con sesión:** R2. Esquema, algoritmo fijo, firma, tiempos, emisor, `azp`, `sts`. El 401 no dice el motivo.
  - **JWKS de Clerk** (respuesta de un servicio externo): HTTPS, 3 s, 64 KiB, sin redirecciones, solo llaves RSA de firma (R3, R4).
  - **`GET /api/v2/auth/yo`:** sin parámetros ni cuerpo; sesión con rol efectivo (R1).
  - **Respuestas de la Backend API:** se leen solo los campos usados; de un error, solo el estado y el `code` (R23, R24).
  - **`tracker-api accesos lista|asignar` y `tracker-api clerk importar|sincronizar`** (CLI de operador): argumentos validados antes del entorno; variables validadas sin repetir su valor; salidas sin hashes, y en `clerk`, sin correos (R9, R10, R23, R25).
- **Controles propios que cambian:**
  - sesión y CSRF, por el modelo de Clerk (arriba);
  - «argon2id y rehash de `$2y$`» ya no aplica: las contraseñas las guarda Clerk;
  - el límite de intentos de login lo da Clerk (protección de su panel);
  - sale `POST /api/v2/auth/login` de las rutas públicas.
- **Riesgo cerrado:** `tracker.importando` (R18). Se quita su fila de «Riesgos aceptados», o se marca cerrada con la fecha.
- **Riesgos propuestos** (pregunta 7; los acepta el humano, revisión el 2027-03-14):

  | Área | Motivo | Mitigación |
  | --- | --- | --- |
  | Token de Clerk legible desde JavaScript | Es el modelo de Clerk: `__session` no es `HttpOnly` | Vive 60 s; la credencial larga (`__client`) es `HttpOnly` en el dominio de Clerk; la API no acepta cookies; CSP con la lista de Clerk en `migracion-convivencia-lectura` |
  | Dependencia de Clerk | Si Clerk cae, nadie entra a la app nueva | Mientras convive, el PHP es el respaldo (`docs/stack.md` §6.2); JWKS en caché hasta 24 h (R4); el plan de contingencia del corte se decide en `migracion-corte` |
  | Usuarios creados por la escalada del Planificador | `planificador.php?action=write#tipo=usuarios` deja a cualquier sesión crear usuarios ligados a cualquier cliente, y la sincronización los sube a Clerk | Lo mismo ya pasa en el PHP; ningún `admin` ni `editor` legacy recibe rol sin decisión, y una decisión deja de valer si el rol legacy cambia (R8); se confirma la corrección con los dueños del repo |

### Cambios a specs y documentos aprobados

Los R-ids no cambian. El leader anota en cada spec, junto al requisito, que esta feature lo modifica.

- **`migracion-preparacion` R11:** el servidor también exige `CLERK_ISSUER` y `CLERK_AUTHORIZED_PARTIES` (R5).
- **`migracion-esquema-produccion` R5:** la excepción de `usuarios.role` cambia de motivo: queda como enum del rol legacy, y un valor nuevo detiene el importador.
- **`migracion-importador`, «Para las features siguientes»:** `password_hash_v2` ya no existe con Clerk, y el importador no necesita `BYPASSRLS` (es dueño de las tablas).
- **`docs/PLAN.md` Fase 1 y `docs/stack.md` §5:** ver los entregables. `docs/PROMPTS.md` queda como registro de los prompts originales.

### Pruebas aprobadas cuya expectativa cambia (lista de partida)

- **`api/tests/config.rs`:** el servidor sin las variables de Clerk ya no arranca.
- **`api/tests/salud.rs`:** el `AppState` lleva el verificador; `/salud` sigue igual.
- **`api/tests/esquema_paridad.rs`:** `vinculos_clerk` y `decisiones_rol` existen solo en PostgreSQL.
- **`api/tests/produccion_esquema.rs`:** el motivo de la excepción de `usuarios.role`.
- **Las del importador** no deberían cambiar: corren como dueño o superusuario. Si alguna cambia, se anota.
- **`web/src/routes/index.tsx`:** deja de ser la página técnica y redirige por rol.

### Para las features siguientes

- **`migracion-lectura-viajes`:** cada ruta pide su guarda, consulta con la transacción de usuario (R15), filtra por `Usuario.clientes` y lleva su prueba de aislamiento con RLS (`docs/verification.md`).
- **`migracion-convivencia-lectura`:**
  - la instancia de producción de Clerk (dominio por CNAME, claves en Dokploy, «Configuración de Clerk»);
  - `clerk sincronizar` después de cada `importar incremental`, con su alerta si termina con código 2;
  - el rol de login de la API, miembro de `tracker_app`;
  - la CSP con los dominios de Clerk;
  - `ca-certificates` en la imagen;
  - `VITE_CLERK_PUBLISHABLE_KEY` al construir la imagen.
- **`migracion-escritura-monitoreo` y `migracion-portal-cliente`:** los `GRANT` de escritura y sus políticas `WITH CHECK`, y la regla de oro por columnas en `domain/roles.rs`.
- **`migracion-administracion`:** asignar roles y clientes desde la web (reemplaza a `tracker-api accesos asignar`) y decidir qué pasa con `usuario_tabs`.
- **`motor-reglas`:** cómo autentica su ruta SSE (no puede poner `Authorization`).
- **`migracion-corte`:** desde el corte, los usuarios se crean en la app nueva y en Clerk, sin sincronización; las FK de `vinculos_clerk` y `decisiones_rol`; el plan de contingencia si Clerk cae.
- **`migracion-limpieza`:** quitar `tracker.importando`, `tracker_importador`, `usuarios.password_hash` y `tracker-api clerk sincronizar`.

## Archivos afectados

- **Migración (infrastructure):** `db/migrations/0004_auth_roles.sql` (enum, tablas, vista, funciones, roles, permisos, RLS y `tocar_updated_at()`) y `db/migrations/README.md`.
- **`api/src/` (por capa):**
  - domain: `domain/roles.rs` y `domain/mod.rs`;
  - application:
    - `casos/auth/sesion_actual.rs` (R1);
    - `casos/accesos/listar_accesos.rs` y `asignar_rol.rs` (R9, R10);
    - `casos/clerk/importar_usuario.rs` y `sincronizar_usuarios.rs` (R19–R24);
  - infrastructure:
    - `clerk/mod.rs`, `clerk/verificador.rs` (R2–R4), `clerk/backend.rs` (cliente de la Backend API) y `clerk/digest.rs` (R21, funciones puras);
    - `db/sesion.rs` (R15), `db/accesos.rs` y `db/vinculos.rs`;
    - `routes/auth.rs` (extractor, guardas y `GET /api/v2/auth/yo`) y `routes/mod.rs` (`AppState` con el verificador);
    - `config.rs` (R5, R25), `error.rs` (códigos nuevos) y `main.rs` (subcomandos `accesos` y `clerk`).
- **`api/Cargo.toml`:**
  - `jsonwebtoken` (sin features por defecto, con `rust_crypto`);
  - `reqwest` (`rustls` con `ring`, `json`), y `sha2` pasa a dependencia normal;
  - en pruebas, `rsa`.
- **`api/deny.toml`:** `ISC`, si se aprueba.
- **Pruebas:**
  - `api/tests/auth_token.rs` (R1–R5);
  - `auth_usuario.rs` (R6, R7, R11–R13);
  - `auth_rls.rs` (R14–R18);
  - `accesos_cli.rs` (R8–R10);
  - `clerk_cli.rs` (R19–R25);
  - `comun/clerk.rs`;
  - las de la lista de arriba.
- **Web:**
  - `web/package.json`;
  - `web/src/main.tsx` y `web/src/routes/__root.tsx`;
  - `web/src/routes/index.tsx`, `entrar.tsx`, `sin-acceso.tsx`, `doble-factor.tsx`, `_monitoreo.tsx`, `_monitoreo/inicio.tsx`, `_cliente.tsx` y `_cliente/mis-viajes.tsx`;
  - `web/src/lib/auth/` (cliente de la API, sesión y guardas) con sus `*.test.tsx`;
  - `web/vite.config.ts` (el entorno de pruebas con DOM).
- **Configuración:** `.env.example` y `.cargo/config.toml` (`CLERK_AUTHORIZED_PARTIES` de desarrollo).
- **Documentación:** los entregables de [[requirements]].

## Alternativas descartadas

- **Leer el token de la cookie `__session`:** obliga a proteger cada escritura contra CSRF. La cabecera no lo necesita.
- **El SDK de Clerk para Rust o `clerk-rs`:** la decisión del humano es verificar a mano con las llaves públicas. Un SDK de la comunidad sería una dependencia más sin mantenimiento oficial.
- **Guardar el rol o los clientes en los metadatos de Clerk:** sacaría de PostgreSQL lo que RLS necesita, y el rol llegaría en un token que la web lee.
- **Columnas nuevas en `usuarios`** (`clerk_user_id`, `rol`): el modo completo del importador las devolvería a su `DEFAULT` en cada corrida.
- **Tablas nuevas con FK hacia `usuarios`:** el modo completo terminaría con código 2 (R7 de `migracion-importador`).
- **Cambiar `usuarios.role` a los roles nuevos:** el importador lo pisaría con el valor de MariaDB, y el `editor` legacy no tiene traducción única.
- **Convertir `editor` según tenga o no clientes:** en la Bitácora `editor` era monitoreo, y en el Planificador es el cliente que captura. Lo decide una persona.
- **Calcular el rol efectivo en Rust:** RLS lo necesita en la base. Tenerlo en los dos lados lo duplicaría.
- **`BYPASSRLS` para el importador o `FORCE ROW LEVEL SECURITY`:** el importador ya es dueño de las tablas; `FORCE` lo obligaría a pasar por RLS, y `BYPASSRLS` solo lo puede dar un superusuario.
- **Prohibir fijar `tracker.importando`:** PostgreSQL no limita quién fija una variable propia. Se limita quién puede usarla.
- **Sincronizar con webhooks de Clerk o leyendo MariaDB directo:** ver «Importación y sincronización con Clerk».
- **La CLI de migración de Clerk (`clerk migrate import`):** ver la misma sección.
- **Enviar `$2y$` tal cual:** la documentación no lo menciona. `$2b$` es el mismo algoritmo y tiene más soporte. Si la prueba real falla, se vuelve a la spec.
- **Borrar en Clerk al usuario dado de baja:** no se puede deshacer, y la reactivación perdería su doble factor. El baneo sí se deshace.
- **Llaves de prueba versionadas en `api/tests/fixtures/`:** una llave privada en el repo la marca gitleaks, aunque sea de prueba.
- **Probar la web contra una instancia real de Clerk con `@clerk/testing`:** pediría `CLERK_SECRET_KEY` en el CI.

# Implementación — migracion-auth-roles

> Informe del `implementer` (2026-12-15), rama `feat/migracion-auth-roles`.
> Spec: `specs/migracion-auth-roles/` (aprobada por el humano el 2026-12-15, con
> sus respuestas al final de `requirements.md`). La feature sigue `in_progress`:
> falta el reviewer. Todavía no hay cuenta de Clerk: todo se probó con llaves
> generadas al correr las pruebas, un JWKS local y una Backend API falsa. Lo que
> solo se puede probar contra Clerk real quedó listo (ver «Pendiente de Clerk
> real»).

## Resumen

- **API:** la API verifica el token de sesión de Clerk (RS256) con el JWKS en
  caché. El extractor `Usuario { id, rol, clientes }` saca el rol efectivo de
  PostgreSQL (vista `accesos_efectivos`). Hay tres guardas por grupo, la regla
  del doble factor para monitoreo y `GET /api/v2/auth/yo`. Toda ruta con sesión
  usa una transacción con `SET LOCAL ROLE tracker_app` y RLS de lectura en las
  26 tablas.
- **Comandos de operador:**
  - `tracker-api accesos lista|asignar`, para la revisión humana de roles;
  - `tracker-api clerk importar|sincronizar`, que lleva usuarios, bcrypt,
    correos, bajas y cambios de contraseña a Clerk.
- **Web:** ClerkProvider (`es-MX`, acento `#5B41F2`) y `/entrar` con
  `<SignIn />`. Cliente de `/api/v2` con el token. Hay guardas de grupo,
  `/sin-acceso`, `/doble-factor`, pantallas de carga y de falla, y el nombre del
  usuario con «Mi cuenta» y «Cerrar sesión».
- Los 35 requisitos tienen pruebas y fila en `traceability.md` (sin filas
  «pendiente»). Todas las casillas de `tasks.md` están marcadas.
- `./init.sh` completo: verde. `gitleaks git` (8.30.1, como en el CI): 0
  hallazgos.

## Por requisito: prueba, rojo y commit

Comandos de los rojos:
- API: `cargo test --manifest-path api/Cargo.toml --test <archivo>` desde la
  raíz (fuera del sandbox, con las bases de desarrollo), o
  `SQLX_OFFLINE=true cargo test --test <archivo>` desde `api/` cuando el rojo
  era de compilación.
- Web: `pnpm vitest run <archivo>` desde `web/`.

### Base, roles y RLS (`api/tests/auth_rls.rs`, `api/tests/accesos_cli.rs`)

| R | Rojo antes del código | Commit |
|---|---|---|
| R14 | `--test auth_rls r14`: 3 fallan; `role "tracker_app" does not exist` (42704) y `assertion left == right failed` en roles y permisos | `288249a` |
| R15 | `--test auth_rls r15`: no compila, `error[E0432]: unresolved import tracker_api::db::sesion` y `…domain::roles` | `a1765e0` |
| R8 | `--test accesos_cli`: 2 fallan, `relation "decisiones_rol" does not exist` (42P01) | `2dfde41` |
| R16 | `--test auth_rls -- r16 r17`: `r16_las_26_tablas_tienen_rls_y_una_politica_de_lectura_para_tracker_app` falla en tests/auth_rls.rs:568 (tablas sin RLS ni política); las otras de R16 fallan con `relation "decisiones_rol" does not exist`, porque R8 aún no existía (por eso R8 se hizo antes) | `b443329` |
| R17 | mismo comando: `r17_una_consulta_sin_filtro…` falla, `assertion left == right failed: cliente_lector de A en despacho_lectores` | `b443329` |
| R18 | `--test auth_rls -- r18`: `r18_quien_no_es_importador_no_puede_usar_tracker_importando` falla (tests/auth_rls.rs:833: la sesión no importadora sí podía fijar `tracker.importando`) | `745bc3a` |
| R9 | `--test accesos_cli -- r9`: 2 fallan (tests/accesos_cli.rs:204 y :283; el subcomando no existía) | `2fb7d3e` |
| R10 | `--test accesos_cli -- r10`: 3 fallan (tests/accesos_cli.rs:351, :395, :497) | `584cff9` |

**R16 y R17 van en un commit** porque las dos salen de la misma sección de
`0004_auth_roles.sql`: las políticas de lectura son a la vez lo que R16 exige
que exista y lo que R17 comprueba que filtra. Sin políticas, ninguna de las
dos pasa. Se escribieron las dos pruebas, se vio el rojo de cada una y luego
se escribió la sección.

### Token de Clerk (`api/tests/auth_token.rs`)

| R | Rojo antes del código | Commit |
|---|---|---|
| R5 | `SQLX_OFFLINE=true cargo test --test auth_token`: no compila, `error[E0609]: no field clerk on type Config` | `f8416bd` |
| R2 | `--test auth_token`: no compila, `error[E0433]: cannot find clerk in tracker_api` (módulo `clerk` inexistente) | `6a2bd63` |
| R3 | el mismo error de compilación (las pruebas de R3 usan `tracker_api::clerk::verificador`) | `6a2bd63` |
| R4 | el mismo error de compilación | `6a2bd63` |

**Por qué R2, R3 y R4 van juntos:** los tres prueban el mismo tipo,
`Verificador`:
- R2: qué token pasa;
- R3: cuándo pide el JWKS;
- R4: qué hace si el JWKS falla.

Una ruta con el extractor no compila sin las tres piezas, así que el primer
rojo es el mismo para los tres. Para tener un rojo de comportamiento de cada
uno, ya con el código, apliqué tres mutaciones en `verificador.rs` y corrí
`cargo test --no-fail-fast --manifest-path api/Cargo.toml --test auth_token -- r2 r3 r4`:
- sin la revisión de `azp`: falla R2 (tests/auth_token.rs:404);
- pidiendo el JWKS siempre, sin el turno único: falla R3 (tests/auth_token.rs:491);
- sin pedir las llaves antes de leer el token: falla R4 (tests/auth_token.rs:647).

Resultado: 3 de 12 fallan. Restauré el archivo y verifiqué que no quedó
ninguna mutación.

### Extractor, guardas y `/auth/yo` (`api/tests/auth_usuario.rs`)

| R | Rojo antes del código | Commit |
|---|---|---|
| R1 | `SQLX_OFFLINE=true cargo test --test auth_usuario`: no compila, `error[E0277]: the trait bound {closure@tests/auth_usuario.rs:78:21}: Handler<_, _> is not satisfied` (`Usuario` aún no era extractor, `/api/v2/auth/yo` no existía) | `3b52691` |
| R6 | el mismo `E0277` (la prueba arma una ruta con el extractor `Usuario`) | `3b52691` |
| R7 | el mismo `E0277` | `3b52691` |
| R11 | el mismo `E0277` | `3b52691` |
| R12 | `error[E0432]: unresolved imports tracker_api::routes::auth::UsuarioAdmin, UsuarioCliente, UsuarioMonitoreo` | `3b52691` |
| R13 | el mismo `E0277` | `3b52691` |

**Por qué van juntos:** los seis prueban el mismo extractor:
- R6: cuándo rechaza;
- R7: qué entrega;
- R11: el doble factor dentro del extractor;
- R12: las guardas, que envuelven el extractor;
- R13: la tabla del escenario a través del extractor;
- R1: la única ruta que lo usa.

Es una sola unidad de compilación: no se puede dejar pasar una sin escribir el
extractor completo. Para el rojo de comportamiento apliqué cuatro mutaciones y
corrí `cargo test --no-fail-fast --manifest-path api/Cargo.toml --test auth_usuario`:
- doble factor apagado: falla R11;
- guarda de admin igual a la de monitoreo: falla R12;
- `Cache-Control: private` en vez de `no-store`: falla R1;
- clientes ordenados por id: falla R1.

Resultado: fallan `r1_…`, `r11_…` y `r12_…`. Restauré los archivos y lo
verifiqué. R6, R7 y R13 no tuvieron mutación propia: su rojo es el de
compilación.

### `tracker-api clerk` (`api/tests/clerk_cli.rs`)

| R | Rojo antes del código | Commit |
|---|---|---|
| R19–R25 | `--test clerk_cli`: no compila, `error[E0432]: unresolved import tracker_api::clerk::backend`, `…clerk::digest` y `error[E0433]: cannot find vinculos in db` | `119d12f` |

Rojo de comportamiento: con la biblioteca ya escrita y sin el subcomando
`clerk` en `main.rs`, 17 de 20 fallan. Las 3 que pasan (`r21_solo_acepta…`,
`r21_la_huella…`, `r24_retry_after…`) son pruebas puras de funciones; su rojo
es el de compilación. Por requisito, en esa corrida:

| R | Pruebas que fallan |
|---|---|
| R19 | ×4: crea y vincula; si ya existe, vincula sin crear otro; `--simular`; inexistente, inactivo o ya vinculado da 2 |
| R20 | ×3: solo lo que cambió; sin vínculos da 1 sin llamar a Clerk; `--simular` |
| R21 | ×1: un hash no importable no llama a Clerk y marca el usuario |
| R22 | ×2: la segunda corrida seguida no cambia nada; un usuario creado sin vínculo se vincula sin crear otro |
| R23 | ×1: ni hashes, ni correos, ni la clave, ni respuestas de Clerk en la salida |
| R24 | ×5: 429 con 3 reintentos; otro estado marca y sigue; 404 con vínculo; Clerk no responde da 1; otra corrida da 4 |
| R25 | ×1: variables y argumentos inválidos dan 1 sin conectarse |

Mutaciones después del verde (`--test clerk_cli`). Primero apliqué juntas
estas cuatro:
- cambiar siempre la contraseña;
- crear sin buscar;
- `Retry-After` sin tope de 30 s;
- ignorar el bloqueo.

Fallan 7 pruebas: `r19_si_ya_existe…`, `r20_sincronizar…`, las dos de `r22`,
`r24_retry_after…`, `r23` y `r24_otra_corrida…`. Después probé dos mutaciones
por separado:
- trazar el cuerpo de las respuestas: falla `r23` («salió «@example.com»»);
- quitar las directivas `warn` forzadas de hyper y rustls: `r23` sigue
  pasando, porque son una defensa extra.

**Por qué R19–R25 van juntos:** los siete son el mismo subcomando y
comparten el cliente de la Backend API, `vinculos` y el caso `reconciliar`:
- R19: importar uno;
- R20: sincronizar todos;
- R21: qué hash se acepta;
- R22: que repetir no duplica;
- R23: qué no se imprime;
- R24: fallas de Clerk, límites y bloqueo;
- R25: entradas inválidas.

Cada prueba corre el binario contra la Backend API falsa, así que ninguna
compila ni corre sin el subcomando completo. Después de la nota del leader,
R26–R35 volvieron a un requisito por commit con su rojo antes del código.

### Web (`web/src/lib/auth/*.test.tsx`, `web/src/variables.test.ts`)

| R | Rojo antes del código (`pnpm vitest run <archivo>`) | Commit |
|---|---|---|
| R35 | `variables.test.ts`: `expect(todo).toContain(MARCADOR_PUBLICABLE)` falla: la clave publicable no llegaba al build | `2498ec9` |
| R26 | `entrar.test.tsx`: `Failed to resolve import "../../../router"` | `4575e29` |
| R27 | `api.test.tsx`: `expected [] to include '/api/v2/auth/yo'` y el aviso del 401 no aparece | `001189d` |
| R28 | `inicio-por-rol.test.tsx`: `expected '/' to be '/inicio'` | `451e360` |
| R29 | `grupos.test.tsx`: no encuentra «Esta sección es solo para el centro de monitoreo.» | `f89dca1` |
| R30 | `sin-acceso.test.tsx`: no encuentra el encabezado «Tu cuenta no tiene acceso» | `9e93ee3` |
| R31 | `doble-factor.test.tsx`: no encuentra el encabezado «Activa el doble factor» | `f32fc0f` |
| R32 | `cargando.test.tsx`: `expected null not to be null` (sin área `aria-busy`) | `8fcd1ba` |
| R33 | `fallas.test.tsx`: 9 fallan (no encuentra el texto de Clerk caído; `expected undefined to be 10000`; no encuentra el texto de sesión que no carga) | `61dd8d2` |
| R34 | `cerrar-sesion.test.tsx`: no encuentra «Ana Pérez» | `1ef686f` |
| R27 (bis) | `api.test.tsx`, a nivel del cliente: con la mutación «sin la bandera `perdida`» da `expected [ '/api/v2/auth/yo', …(2) ] to deeply equal [ '/api/v2/auth/yo' ]` | `a6587d7` |

La prueba de pantalla de R27 no cubría «un 401 no vuelve a llamar»: lo
descubrí con una mutación y añadí las pruebas del cliente en `a6587d7`.

Mutaciones de la web, aplicadas juntas y con las pruebas de `a6587d7` ya
escritas:
- sin la cabecera `Authorization`;
- sin la bandera `perdida`;
- `esRutaPropia` siempre verdadero;
- sin `queryClient.clear()`.

Fallan 5 pruebas: dos de R27, dos de R34 y la del `redirect` de R26.

## Commits de la rama (desde `acea9b8 chore: abre migracion-auth-roles`)

```
288249a R14 · a1765e0 R15 · 2dfde41 R8 · b443329 R16,R17 · 745bc3a R18
bf7ee2c docs trazabilidad R8, R14–R18
2fb7d3e R9 · 584cff9 R10 · a277cc1 docs trazabilidad R9, R10
f8416bd R5 · 6a2bd63 R2,R3,R4 · 9d12d4c docs trazabilidad R2–R5
3b52691 R1,R6,R7,R11,R12,R13 · ee769f2 docs trazabilidad
119d12f R19–R25 · a6d4cb5 docs trazabilidad R19–R25
2498ec9 R35 · 4575e29 R26 · 001189d R27 · 451e360 R28 · f89dca1 R29
9e93ee3 R30 · f32fc0f R31 · 8fcd1ba R32 · 61dd8d2 R33 · 1ef686f R34
a6587d7 test R27 (cliente) · d28b754 docs trazabilidad R26–R35
6d0b351 docs security.md (entradas, Configuración de Clerk, riesgos)
a04877c docs architecture, stack, PLAN, mapa, api-legacy, migrations, AGENTS
028cf37 test motivo de usuarios.role · da8022a test importador_cli con Clerk
c7bc886 docs ISC en stack §5 · 570edaa fix ayuda de clerk-prueba-real
```

Sin push. Cada archivo se añadió por su nombre: no entró ningún archivo
fantasma del sandbox.

## Dependencias nuevas

Todas tienen versión exacta. `cargo deny check` da «advisories ok, bans ok,
licenses ok, sources ok»; `cargo audit` y `pnpm audit` no encuentran
vulnerabilidades; `scripts/stack-check` no da avisos.

| Paquete | Versión | Para qué |
|---|---|---|
| `jsonwebtoken` (sin features por defecto, `rust_crypto`) | 12.0.0 | verificar el token RS256 con el JWKS. Sin `use_pem` (trae `simple_asn1`); `rsa` 0.10 sin RUSTSEC-2023-0071 |
| `base64` | 0.22.1 | leer `alg` y `kid` de la cabecera antes de verificar (ya en `Cargo.lock`) |
| `url` | 2.5.9 | validar `CLERK_ISSUER`, `CLERK_AUTHORIZED_PARTIES` y `CLERK_API_URL` (ya en `Cargo.lock`) |
| `sha2` (sin features por defecto) | 0.11.3 | huella del hash enviado a Clerk; pasa de dev a normal |
| `hyper-util` (`client-legacy`, `http1`, `tokio`) | 0.1.22 | cliente HTTP hacia Clerk (ya en `Cargo.lock` por axum) |
| `hyper-rustls` (sin features por defecto; `http1`, `native-tokio`, `ring`, `tls12`) | 0.27.10 | TLS con los certificados del sistema |
| `rustls` (sin features por defecto; `ring`, `std`, `tls12`) | 0.23.48 | proveedor `ring` |
| `http-body-util` | 0.1.5 | leer el cuerpo con límite de tamaño |
| `rsa` (dev) | 0.10.0 | generar las llaves de prueba al correr (ninguna llave se versiona) |
| `@clerk/react` | 6.22.1 | respuesta 3 del humano |
| `@clerk/localizations` | 4.29.5 | textos de Clerk en `es-MX` |
| `@testing-library/react` (dev) | 16.3.3 | pruebas de componentes |
| `@testing-library/dom` (dev) | 10.4.2 | dependencia par de la anterior |
| `happy-dom` (dev) | 21.0.4 | DOM de Vitest |

`api/deny.toml` acepta **ISC**, aprobada por el humano (respuesta 4). La
traen `rustls-webpki`, `untrusted` y `ring` («Apache-2.0 AND ISC»).

Las dependencias de la web son MIT y están en su última versión. Se le ofreció
a pnpm aprobar las «skills» de `@tanstack/react-router` y
`@tanstack/router-plugin`; **no las aprobé**.

## Pendiente de Clerk real

1. **Prueba con un usuario real (R19 y entregable).** La prueba
   `api/tests/clerk_cli.rs::r19_real_importa_un_usuario_y_su_contrasena_entra`
   es `#[ignore]`. Cuando exista la instancia de desarrollo:

   ```bash
   export CLERK_SECRET_KEY=...         # Secret key de DESARROLLO (sk_test_…); nunca en el chat ni en el repo
   export TRACKER_PRUEBA_CORREO=...    # un buzón real tuyo
   docker compose -f compose.dev.yml up -d --wait db legacy-db
   bash scripts/clerk-prueba-real      # --help explica los pasos; se niega con sk_live_
   ```

   Qué hace la prueba:
   - importa el escenario de `legacy/bitacora`;
   - corre `tracker-api clerk importar --usuario 4`;
   - pregunta a Clerk (`POST /v1/users/<id>/verify_password`) si `lector123`
     entra;
   - borra el usuario de Clerk.

   La traza lo marca como pendiente, con su motivo, en la fila de R19.
2. **Entrar en la web local**, con permiso del humano:
   1. Pon `CLERK_ISSUER` en el entorno de la API y `VITE_CLERK_PUBLISHABLE_KEY`
      en el de `pnpm dev`, o en el archivo local de Vite de `web/`, que no se
      versiona.
   2. Corre `cd api && cargo run` y `cd web && pnpm dev`.
   3. Entra con la contraseña de siempre del usuario importado. Si es de
      monitoreo, activa el doble factor (R11, R31).

   La spec pide además importar producción a una PostgreSQL desechable con la
   cuenta de solo lectura. A `progress/` van solo ids, resultados y códigos.
   Si Clerk rechaza el digest o la contraseña no entra, se detiene la feature y
   se vuelve a la spec.

## Lo que el humano tiene que configurar en Clerk

También está en `docs/security.md`, «Configuración de Clerk». En la instancia
de **desarrollo**, plan **Pro**:

1. Crear la aplicación en Clerk (plan Pro) y usar su instancia de desarrollo.
2. **Restrictions → Sign-up mode: Restricted.** Nadie crea su cuenta desde el
   inicio de sesión: las cuentas salen de `tracker-api clerk`.
3. **User & authentication:**
   - identificador: correo electrónico;
   - factor: contraseña;
   - desactivar teléfono, nombre de usuario, códigos o enlaces por correo,
     passkeys y proveedores sociales.
4. **Multi-factor:** activar la app de autenticación (TOTP) y los códigos de
   respaldo. La API exige el segundo factor a `admin` y `monitorista`.
5. **Attack protection:**
   - rechazar contraseñas filtradas;
   - dejar activo el bloqueo por intentos fallidos;
   - activar **Device Trust (Client Trust)**.
6. **Sessions:** duración máxima de **12 h**. El token de sesión se queda en
   sus 60 s.
7. **Paths:** la página de inicio de sesión de la aplicación es `/entrar`.
8. **Orígenes permitidos:** `http://localhost:5173` en desarrollo. Debe
   coincidir con `CLERK_AUTHORIZED_PARTIES`.
9. **Sin webhooks ni plantillas de JWT.**
10. **API keys:**
    - Frontend API URL → `CLERK_ISSUER` (API);
    - Publishable key → `VITE_CLERK_PUBLISHABLE_KEY` (web; no es secreta);
    - Secret key → `CLERK_SECRET_KEY`: solo en el entorno de quien corre
      `tracker-api clerk`, nunca en el chat ni en el repo.
11. **Antes de producción:** los 27 correos de producción tienen que ser
    buzones reales, porque Device Trust manda un código al entrar desde un
    navegador nuevo.

## Desviaciones

- **Reescritura de la historia de la rama.**
  - Qué pasó: `gitleaks git` marcaba la URL de prueba de `pool_sin_base()`,
    con usuario `nadie` y una contraseña inventada hacia `127.0.0.1:9`, (en `api/tests/comun/clerk.rs`, entrada en el antiguo
    `93fb3a3`) con la regla `credencial-en-url-de-base`.
  - Por qué no usé una lista de permitidos: los precedentes piden aprobación
    humana.
  - Qué hice:
    1. Un commit `fixup!` que quita la contraseña de la URL
       (`postgres://nadie@127.0.0.1:9/ninguna`).
    2. `git -c core.editor=true rebase --autosquash acea9b8`, no interactivo.
  - Comprobé que el árbol final es idéntico al de antes: `git diff` contra el
    HEAD previo, guardado en el scratchpad, sale vacío.
  - Hashes que cambiaron:

    | Antes | Después |
    |---|---|
    | `93fb3a3` | `6a2bd63` |
    | `d7dfa18` | `9d12d4c` |
    | `f4c9810` | `3b52691` |
    | `eea0661` | `ee769f2` |

    `traceability.md` se actualizó en `a6d4cb5`.
  - Comprobé con `git cat-file -e` y `git merge-base --is-ancestor`: **los 22
    hashes de `traceability.md` existen y son ancestros de HEAD**. No se había
    hecho push.
- **Consultas en tiempo de ejecución** (`sqlx::query`), no las macros
  verificadas en compilación: no hay `sqlx-cli` en el entorno. Es lo mismo que
  en el importador.
- **`hyper-util` + `hyper-rustls` en vez de `reqwest`** (el diseño pedía
  `reqwest` 0.13.5): su `rustls-platform-verifier` trae `webpki-root-certs`
  (CDLA-Permissive-2.0, licencia no aprobada). El cliente propio
  (`api/src/clerk/http.rs`):
  - usa los certificados del sistema;
  - no sigue redirecciones;
  - pone 3 s y 64 KiB al JWKS, y 10 s y 1 MiB a la Backend API.
- **`#[allow(deprecated)]` en `rustls::crypto::ring::default_provider()`:**
  rustls 0.23.48 lo marca como deprecado a favor de aws-lc-rs (ver preguntas).
- **Llaves de prueba de 3072 bits**, no de 2048: es el tamaño de
  `rsa::RsaPrivateKey::generate()` en `rsa` 0.10. Para que generarlas no tarde
  decenas de segundos, `rsa`, `crypto-bigint` y `crypto-primes` se compilan
  con `opt-level = 3` en el perfil de desarrollo.
- **Espera de 30 s tras una falla del JWKS**, extra, no está en la spec: no se
  reintenta en cada petición mientras Clerk falla. La prueba es
  `r4_tras_una_falla_no_insiste_en_cada_peticion`.
- **Asignación de motivos del 401:**

  | Caso | Motivo |
  |---|---|
  | Esquema `Basic` | `sin_cabecera` |
  | Dos cabeceras `Authorization` | `formato` |
  | Sin `exp` o sin `nbf` | `formato` |
  | Sin `sid` | `sin_sub` |

  Como las llaves se piden antes de leer el token, una petición sin token
  también pide el JWKS la primera vez.
- **`Vinculado` también manda la contraseña:** si el usuario ya existía en
  Clerk, se guarda su correo principal sin huella, y `actualizar` envía el
  digest. Así la contraseña de Clerk queda igual a la de MariaDB.
- **`ErrorDeRuta`** muestra el aviso de grupo solo para `SinPermiso`. Cualquier
  otro error de un `beforeLoad` muestra `FallaDeSesion`, con «Reintentar».
- **`envPrefix: "VITE_CLERK_PUBLISHABLE_KEY"`** en `web/vite.config.ts`: al
  navegador solo llega esa variable (R35).
- **`happy-dom`** como DOM de Vitest, sin `@testing-library/user-event`: los
  clics usan `fireEvent`.
- **Pantallas de la web sin tokens de diseño:** clases neutras de Tailwind,
  sin colores fijos. `sistema-de-diseno` las vestirá.
- **Orden de trabajo:** R8 antes de R16, porque las políticas de RLS leen el
  rol efectivo. R17 lee `usuarios` con columnas explícitas (`tracker_app` no
  ve `password_hash`). `spatial_ref_sys` (PostGIS) queda fuera de la lista de
  R16.
- **`AppError::Interno`** usa el código `error_interno`, documentado en
  `docs/conventions.md`.

## Pruebas aprobadas cuya expectativa o preparación cambió

| Prueba | Cambio y motivo |
|---|---|
| `api/tests/config.rs` | las configuraciones completas llevan `CLERK_ISSUER` y `CLERK_AUTHORIZED_PARTIES`, obligatorias desde R5 |
| `api/tests/salud.rs` | el `AppState` lleva un `Verificador` que `/salud` no usa; el binario recibe las dos variables de Clerk. `/salud` sigue igual |
| `api/tests/esquema_paridad.rs` (vía `api/tests/comun/mod.rs`) | `vinculos_clerk` y `decisiones_rol` existen solo en PostgreSQL (`TABLAS_SOLO_DE_POSTGRES`, con su motivo) |
| `api/tests/produccion_esquema.rs` | motivo de la excepción de `usuarios.role`: el enum `usuarios_role` queda como rol legacy; el rol nuevo vive en `accesos_efectivos`, y un valor fuera del enum da `enum_invalido` (código 2) en el importador |
| `api/tests/importador_cli.rs` (`r2_el_servidor_sin_subcomando_no_pide_legacy_database_url`) | **no la anticipaba el diseño** («las del importador no deberían cambiar»). Limpia el entorno y arrancaba el servidor sin las variables de Clerk: el binario salía con «falta la variable de entorno obligatoria CLERK_ISSUER». Ahora recibe las dos; la expectativa (no pide `LEGACY_DATABASE_URL`) no cambia. Lo encontró el `./init.sh` final (`da8022a`) |
| `web/src/routes/index.tsx` | deja de ser la página técnica y redirige por rol (R28) |

## Documentación actualizada

- `docs/security.md`:
  - las entradas externas nuevas; ya no está la fila de
    `POST /api/v2/auth/login`;
  - los controles con el modelo de Clerk;
  - «Configuración de Clerk»;
  - el riesgo de `tracker.importando`, cerrado;
  - los tres riesgos aceptados (`revisar: 2027-03-14`).
- `docs/conventions.md`:
  - las variables `CLERK_ISSUER`, `CLERK_AUTHORIZED_PARTIES`,
    `CLERK_SECRET_KEY`, `CLERK_API_URL`, `VITE_CLERK_PUBLISHABLE_KEY` y
    `TRACKER_PRUEBA_CORREO`;
  - los códigos de error `sin_sesion`, `sin_acceso`,
    `doble_factor_requerido`, `sin_permiso`, `autenticacion_no_disponible` y
    `error_interno`.
  - `.env.example` tiene las variables sin valores reales.
- `docs/stack.md` §5: Clerk, las dependencias, la desviación de
  `hyper-rustls` y la licencia ISC.
- `docs/architecture.md`: `api/src/clerk/`, `cli/`, `db/sesion.rs`, las
  guardas, las rutas web (`entrar`, `sin-acceso`, `doble-factor`, en lugar de
  `login.tsx`) y `web/src/lib/auth/`.
- `docs/PLAN.md` Fase 1.
- `docs/maps/secuencia-login.md`: la cabecera, `vinculos_clerk`, el 403 por
  doble factor y `/auth/yo`.
- `docs/api-legacy.md`: nota de «no se porta» en los dos logins y en
  `session.php`, con el 400 que pasa a 401. `legacy_inventario` sigue verde.
- `db/migrations/README.md`: la sección `0004`.
- `AGENTS.md`:
  - §9.2, la fila de Seguridad;
  - §9.3, la estructura;
  - §9.4, `accesos`, `clerk`, `clerk-prueba-real` y que `cargo run` pide
    `CLERK_ISSUER` (`CLERK_AUTHORIZED_PARTIES` viene de `.cargo/config.toml`).

## Verificación final

Antes de la corrida recreé las bases de desarrollo:
`docker compose -f compose.dev.yml down -v` y
`up -d --wait db legacy-db`. Las dos quedaron healthy en `127.0.0.1:5433` y
`127.0.0.1:3307`, sin contenedores huérfanos.

**`./init.sh` completo: exit 0, «Todo verde».**

- **API:** 26 binarios de prueba con 256 pruebas que pasan, 0 que fallan y 5
  ignoradas (`#[ignore]` previas y la de Clerk real). clippy
  `-D warnings`, `cargo fmt --check`, formato y stack-check, limpios.
- **Web:** `tsc` y `oxlint --deny-warnings` limpios; Vitest con 11 archivos y
  41 pruebas que pasan; `vite build` correcto.
- **Auditoría:** `cargo audit` y `pnpm audit` sin vulnerabilidades.
- **Avisos que no bloquean:**
  1. «Feature en progreso: migracion-auth-roles».
  2. «Mapas: grafo: 85 archivo(s) de código cambiaron después del grafo» →
     `bash scripts/project-maps graph` al cerrar la feature.
  3. «Sin variables de entorno requeridas configuradas en init.config.sh».
  4. Vite: el chunk principal pesa 505 kB (150 kB en gzip), sobre todo por
     Clerk y sus traducciones; ver preguntas.

**gitleaks**
(`gitleaks git --no-banner --config .gitleaks.toml --redact --exit-code 1 .`,
8.30.1): 177 commits revisados (también los de después de `./init.sh`, este informe incluido), «no leaks found», exit 0. Las llaves de
prueba se generan al correr y los secretos de prueba se arman en tiempo de
ejecución.

**Limpieza:**
- no quedan marcas `MUTACION` en `api/` ni en `web/`;
- no hay archivos temporales en el repo;
- `git status` solo lista los archivos fantasma del sandbox, que no se
  añadieron.

## Preguntas para el humano

1. **`ring` o `aws-lc-rs`.** rustls marca `ring` como deprecado; aws-lc-rs
   trae intercambio de llaves poscuántico, pero pide un compilador de C y
   CMake en la imagen. ¿Seguimos con `ring` (con el `allow`) hasta que haga
   falta, o cambiamos ya?
2. **CDLA-Permissive-2.0.** Aprobarla permitiría usar `reqwest`, que era el
   plan del diseño, en vez del cliente propio sobre hyper. ¿Se queda el
   cliente propio, que es pequeño, está probado y no suma licencias?
3. **Buzones reales.** ¿Quién confirma que los 27 correos de producción son
   buzones reales antes de activar Device Trust en producción?
4. **Escalada del Planificador.** El riesgo aceptado vence el 2027-03-14:
   cualquier sesión del Planificador puede crear o cambiar usuarios, y
   `clerk sincronizar` los llevaría a Clerk. ¿Se abre una feature para cerrar
   esa falla en el PHP, o se espera al corte?
5. **Tamaño del bundle.** ¿Partir Clerk en un chunk aparte (`import()`) ahora,
   o dejarlo para `sistema-de-diseno` o el rendimiento de la Fase 2?

## Corrección tras la revisión 1

Veredicto: `progress/review_migracion-auth-roles.md` (commit `e1079b1`), que
rechazó la feature por tres correcciones del implementer. La cuarta, el
formato de `requirements.md`, la resolvió el leader en `ce784c4`; no toqué la
spec.

| # | Corrección | Commit |
|---|---|---|
| 1 | **C10:** los tres literales de `COMMENT ON` de `db/migrations/0004_auth_roles.sql` (líneas 122, 138 y 182: 105, 108 y 108 caracteres) se parten en dos constantes contiguas, que PostgreSQL une. Ninguna migración tiene ya líneas de más de 100. Recreé las bases de desarrollo (`down -v` y `up -d --wait db legacy-db`; quedan arriba en `127.0.0.1:5433` y `:3307`). `obj_description` de `vinculos_clerk`, `decisiones_rol` y `accesos_efectivos` da exactamente el texto anterior (`t\|t\|t`). `api/.sqlx/` no existe (consultas en tiempo de ejecución): no hay nada que regenerar | `b535f31` |
| 2 | **C11:** los `h1` usaban `text-2xl font-semibold`, un título grande en negrita prohibido por §9. Ahora usan `text-titulo-pagina font-normal`: el «Título de página» de `docs/visual-direction.md` §3 (40px, peso 400, tracking −0.02em). El token vive en `web/src/styles/tokens.css`, el archivo que nombra §3, importado desde `web/src/styles.css`. El build genera `.text-titulo-pagina{font-size:var(--text-titulo-pagina);letter-spacing:…}` con `2.5rem` y `-.02em`. Ninguna prueba dependía de esas clases | `5ce373d` |
| 3 | **C8:** `docs/security.md` línea 33: `sts`, si viene, debe ser `active` (cualquier otro valor da 401), como R2 y `verificador.rs`; también `azp` «si viene». Línea 87: la lista de licencias de cargo-deny incluye ISC, con quién la trae y la aceptación del 2026-12-15. No hay otra lista de licencias desactualizada en `docs/` | `c595402` |

**Además de lo que pidió el reviewer:**

- **C11 en dos pantallas más.** `web/src/routes/_monitoreo/inicio.tsx` y
  `web/src/routes/_cliente/mis-viajes.tsx` tenían el mismo `h1` en negrita y
  también se corrigieron.
- **Ambigüedad anotada:** `web/src/styles/tokens.css` nace con un solo token.
  El resto del sistema lo completa `sistema-de-diseno`: color, Inter,
  espaciado, radios, movimiento y el reinicio de los valores por defecto de
  Tailwind.

**Verificación**

- **Grep de C11 del reviewer** sobre el diff de `web/src`, sin el archivo de
  tokens: ninguna coincidencia.
- **Web:** `pnpm typecheck` y `pnpm lint` limpios; `pnpm test` pasa 41 pruebas
  en 11 archivos.
- **`./init.sh` completo** (con las bases recreadas): exit 0, «Todo verde».
  - API: 26 binarios con 256 pruebas que pasan, 0 que fallan y 5 ignoradas.
  - Web: 41 pruebas en 11 archivos.
  - `cargo audit` y `pnpm audit` sin vulnerabilidades.
  - Mismos avisos que no bloquean: feature en progreso; grafo de mapas
    desactualizado (87 archivos; `bash scripts/project-maps graph` al cerrar);
    sin variables requeridas en `init.config.sh`; chunk de más de 500 kB.
- **`cargo deny check`:** advisories, bans, licenses y sources OK.
- **gitleaks**
  (`gitleaks git --no-banner --config .gitleaks.toml --redact --exit-code 1 .`,
  8.30.1): 182 commits revisados, «no leaks found», exit 0.

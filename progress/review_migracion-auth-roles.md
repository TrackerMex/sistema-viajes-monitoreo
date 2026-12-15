veredicto: aprobado

# review: migracion-auth-roles

Fecha: 2026-12-15 10:03 -0600 (revisión 2, en `a8d429f`). La revisión 1 fue a las 09:55, en
`c29a558`.
Veredicto: APROBADO (revisión 2). La revisión 1 rechazó.

## Revisión 2

Revisé los commits que llegaron después de `e1079b1`:

- `ce784c4`, del leader: formato de la spec;
- `b535f31`: C10;
- `5ce373d`: C11;
- `c595402`: `docs/security.md`;
- `a8d429f`: el informe del implementer.

Solo cambian 10 archivos, todos dentro de la feature. Las cuatro correcciones están
resueltas, y no hay regresiones.

### Corrección 1 (C10, `0004_auth_roles.sql`): resuelta

- **Cambio:** los tres `COMMENT ON` se partieron en dos constantes contiguas, separadas por
  un salto de línea; PostgreSQL las une. Ya ninguna línea de la `0004` pasa de 100
  caracteres.
- **Mismo texto, comprobado en la base de desarrollo recreada:** `obj_description` de
  `vinculos_clerk`, `decisiones_rol` y `accesos_efectivos` es igual, carácter por carácter,
  al literal de antes (`t|t|t`).
- **El resto del archivo no cambia:** comparé las dos versiones sin las líneas de comentario
  y son idénticas.
- **La base usa la versión nueva:** el checksum de la versión 4 en `_sqlx_migrations`
  (`b1937189…`) es el sha384 del archivo nuevo. Las bases siguen arriba.

### Corrección 2 (C11, títulos en negrita): resuelta

- **Cambio:** los `h1` de `/sin-acceso` y `/doble-factor`, y también los de `/inicio` y
  `/mis-viajes`, que nacieron en esta feature, usan `text-titulo-pagina font-normal`.
- **El token coincide con la dirección visual:**
  - `--text-titulo-pagina: 2.5rem` (40px) y `--text-titulo-pagina--letter-spacing: -0.02em`,
    con peso 400 (`font-normal`);
  - es exactamente el «Título de página» de `docs/visual-direction.md` §3 y de
    `docs/DISENO.md` («Inter · 400 · 40px, tracking −0.02em»);
  - el nombre sigue la regla de §3: el nombre de DISENO.md con el prefijo de Tailwind
    (`--text-`).
- **Lugar canónico:** el token vive en `web/src/styles/tokens.css`, dentro de `@theme`. Es
  el archivo que nombra §3, importado desde `web/src/styles.css`.
  - No hay otro `@theme` ni otra definición de tipografía en `web/src`, así que no duplica
    ni contradice nada.
  - El build genera `.text-titulo-pagina{font-size:var(--text-titulo-pagina);letter-spacing:…}`
    con `2.5rem` y `-.02em`.
- **El grep de C11** sobre el diff de `web/src`, sin `tokens.css`, no encuentra nada. El
  único `font-semibold` que queda es el del botón «Activar doble factor», que no es un
  título.
- **Observación para `sistema-de-diseno`, no bloquea:**
  - `COLOR_ACENTO = "#5B41F2"` en `web/src/lib/auth/aplicacion.tsx`, que R26 pide para la
    apariencia de Clerk, será una segunda fuente del acento cuando `tokens.css` tenga
    `--color-acento`. Conviene derivarlo de ahí o anotarlo junto al token.
  - El token no fija la altura de línea: hereda 1.5. §3 no la pide.

### Corrección 3 (C8, `docs/security.md`): resuelta

- **Línea 33:** ahora dice que `azp`, si viene, va en `CLERK_AUTHORIZED_PARTIES`; que `sub`
  y `sid` están presentes y no vacíos; y que `sts`, si viene, es igual a `active`. Es lo que
  hace `verificador.rs` y lo que pide R2.
- **Línea 87:** la fila de cargo-deny lista ISC, con las crates que la traen y la
  aceptación del 2026-12-15, igual que `api/deny.toml`.

### Corrección 4 (C5, el gate de cierre): resuelta por el leader

- **Cambio en `ce784c4`:** en R8, R11, R20 y R31, la marca `**(pregunta N)**` pasa detrás
  de los dos puntos.
- **Solo es formato:** si se normaliza la versión anterior moviendo la marca, el archivo
  queda idéntico al actual. El texto de los requisitos, el `status: approved` y la casilla
  del humano no cambian (C6).
- **`bash scripts/validate-feature-gates migracion-auth-roles done`:** exit 0.

### Verificación independiente (revisión 2)

- **`./init.sh` completo** fuera del sandbox, con las bases arriba: **exit 0, «Todo verde.
  Listo para trabajar.»**
  - **API:** 256 pruebas pasan, 0 fallan y 5 ignoradas (Clerk real y las 4 de siempre de
    `legacy_inventario`).
  - **Web:** Vitest con 41 pruebas en 11 archivos.
  - **Formato:** «OK formato al día» (oxfmt 249, rustfmt 75).
  - **Auditoría y gates:** `cargo audit` sin vulnerabilidades en 247 crates; nada sobre el
    umbral; los gates de las 5 features en orden; STATUS sincronizado; stack sin avisos.
  - **Los mismos avisos que no bloquean:** feature en progreso, mapas desactualizados, SQL y
    Dockerfile sin formateador, y el chunk de más de 500 kB.
- **Sin regresiones en R1–R35:** el mismo total que en la revisión 1 (256 de Rust y 41 web),
  sin fallos. Ninguna prueba cambió en estos commits.
- **gitleaks** 8.30.1, el mismo binario: su tarball tiene sha256 `551f6fc8…f2470eb`, igual a
  `GITLEAKS_SHA256` del workflow.
  - `gitleaks git --no-banner --config .gitleaks.toml --redact --exit-code 1 .`: «183
    commits scanned», «no leaks found», exit 0.
  - `.gitleaks.toml` y `.github/` no cambian.
- **`git status`:** sin cambios rastreados tras la revisión.

### Checklists tras la revisión 2

- **C5:** [x] `validate-feature-gates … done` pasa.
- **C10:** [x] Ninguna línea de más de 100 en la `0004`; `format --check` al día.
- **C11:** [x] Títulos en peso 400 con el token de §3, sin patrones de §9.
- **C2, C3, C4, C6, C7, C8 y C9:** igual que en la revisión 1, todos en orden.
- **C8:** `docs/security.md` ya dice lo que hace el código.

Las observaciones de la revisión 1 siguen como estaban; ninguna bloquea. Para el humano
queda la verificación manual de foco y teclado en `/entrar`, `/sin-acceso` y
`/doble-factor`. **Al cerrar:** `scripts/project-maps` y decidir los «packages awaiting
approval» de pnpm.

## Revisión 1: resumen

La implementación es sólida: `./init.sh` está en verde, gitleaks no encuentra fugas, los 35
requisitos tienen pruebas que piden lo que dice la spec, y las 15 mutaciones que apliqué
(firma, `iss`, `azp`, `exp`, guardas, 2FA, `fva`, RLS, `SET LOCAL ROLE`, `tracker.importando`,
rol automático, invalidación de decisiones, trazas de la Backend API, digest y guarda web)
mueren todas.

La rechazo por tres fallas concretas y baratas del implementer (C10, C11 y dos datos falsos
en `docs/security.md`) y por una cuarta que impide cerrar la feature: con `status: done`,
`./init.sh` fallaría en el gate de trazabilidad. Esa cuarta la arregla el leader. La lista
exacta está al final, en «Correcciones».

## Output de ./init.sh

`./init.sh` completo, fuera del sandbox, con las bases de `compose.dev.yml` arriba
(`db` en 127.0.0.1:5433 y `legacy-db` en 127.0.0.1:3307, sanas): **exit 0, «Todo verde»**.

- **Gates:**
  - `migracion-auth-roles` supera los gates para `in_progress`;
  - STATUS sincronizado;
  - ningún riesgo vencido;
  - stack-check sin avisos.
- **Rust:**
  - 25 binarios de prueba;
  - **256 pasan, 0 fallan, 5 ignoradas**: 1 en `clerk_cli`, la prueba con Clerk real, y 4 en
    `legacy_inventario`, como antes.
  - clippy `-D warnings` limpio; `cargo fmt --check` limpio.
- **Web:**
  - tsc limpio; oxlint limpio;
  - Vitest con 11 archivos y **41 pruebas que pasan**.
- **Formato:** «OK formato al día» (oxfmt 247, rustfmt 75, shfmt 2).
- **Auditoría:**
  - `cargo audit`: «No known vulnerabilities found» en 247 crates;
  - `pnpm audit`: sin vulnerabilidades.
- **Avisos, que no fallan:**
  - feature en progreso;
  - mapas del grafo desactualizados (85 archivos);
  - pnpm con «packages awaiting approval»;
  - SQL (12) y Dockerfile (1) sin formateador;
  - el chunk de Vite `index-*.js` pesa 505.32 kB (149.83 kB gzip), más de 500 kB. El leader
    difirió partirlo a `sistema-de-diseno`.

Tras restaurar las mutaciones volví a correr:

- `cargo test --test auth_token --test auth_usuario --test auth_rls --test accesos_cli --test clerk_cli`:
  17 + 7 + 14 + 9 + 20 pasan y 1 ignorada;
- `pnpm exec vitest run`: 41/41;
- `git status` sin cambios rastreados.

### gitleaks

- **Binario:** `gitleaks_8.30.1_linux_x64.tar.gz`, el de `.github/workflows/harness.yml`.
  - sha256 `551f6fc8…f2470eb`, igual a `GITLEAKS_SHA256` del workflow.
- **Comando:** `gitleaks git --no-banner --config .gitleaks.toml --redact --exit-code 1 .`
  - resultado: «177 commits scanned», «no leaks found», exit 0.
  - `.gitleaks.toml` no cambia en la rama.
- **Otras comprobaciones:**
  - no hay `BEGIN … PRIVATE KEY` en HEAD fuera de `legacy/`;
  - no se versiona ningún `.pem`, `.key`, `.p12`, `.pfx` ni `.jwk`;
  - el único `pk_test_` del diff es el valor de prueba `pk_test_marcadorvalor`.

## R-id → prueba → ¿suficiente?

Las 22 referencias de commit de `traceability.md` existen y son ancestros de HEAD. Cada
prueba nombrada existe: las de Rust como `fn`, y las web, también las parametrizadas, con
su `R<n>:`. Ninguna fila dice «pendiente». La nota «Pendiente de Clerk real» de R19 es una
prueba adicional `#[ignore]`; R19 ya tiene cuatro pruebas que sí corren.

| R | Prueba (resumen) | ¿Suficiente? |
|---|---|---|
| R1 | `auth_usuario::r1_yo_devuelve_…_sin_cache`, `r1_yo_solo_acepta_get` | Sí: cuerpo exacto, `Cache-Control: no-store` y 405 en otros métodos |
| R2 | `auth_token::r2_todo_token_que_no_cumple…`, `r2_un_token_valido_pasa…`, `r2_el_verificador_entrega…` | Sí: la matriz de la spec completa, y la traza sin partes del token. Mataron M1–M4 y M7 |
| R3 | `auth_token::r3_cincuenta_peticiones…`, `r3_cien_kid_desconocidos…`, `r3_si_clerk_rota…` | Sí: concurrencia (1 petición), reloj inyectado a 61 min y rotación |
| R4 | `auth_token::r4_sin_llaves…503`, `r4_…3_segundos`, `r4_…24_horas`, `r4_tras_una_falla…` | Sí: 503 y nunca 401; redirecciones no seguidas; tiempo de espera; `/salud` independiente |
| R5 | `auth_token::r5_sin_las_variables…`, `r5_un_valor_que_no_sirve…`, `r5_clerk_issuer_acepta_https…` | Sí: el mensaje nombra la variable sin repetir el valor |
| R6 | `auth_usuario::r6_sin_vinculo_sin_usuario_inactivo_o_sin_rol…` | Sí. Mató M12 |
| R7 | `auth_usuario::r7_el_extractor_entrega_id_rol_efectivo_y_clientes_activos` | Sí |
| R8 | `accesos_cli::r8_el_rol_efectivo_sigue_las_tres_reglas_en_orden`, `r8_rls_y_la_busqueda…` | Sí: tabla de 13 filas. Mataron M12 y M13 |
| R9 | `accesos_cli::r9_lista…`, `r9_con_pendientes…`, `r9_argumentos_invalidos…` | Sí |
| R10 | `accesos_cli::r10_asignar_guarda…`, `r10_asignar_reemplaza…`, `r10_argumentos…`, `r10_usuario_inexistente…` | Sí |
| R11 | `auth_usuario::r11_monitoreo_sin_segundo_factor_recibe_403…` | Sí. Mataron M6 y M7 |
| R12 | `auth_usuario::r12_cada_guarda_deja_pasar_solo_a_sus_roles` | Sí: matriz rol × guarda. Mató M5 (`cliente_lector` en monitoreo) |
| R13 | `auth_usuario::r13_el_escenario_importado_entra_como_dice_la_tabla` | Sí: contra la tabla de la spec, con las diferencias con el PHP listadas |
| R14 | `auth_rls::r14_…sin_login…`, `r14_…solo_lee_las_26_tablas…`, `r14_el_rol_que_migra…`, `r14_migrar_va…` | Sí. En la base de desarrollo: `tracker_app` y `tracker_importador` sin login, sin superusuario ni BYPASSRLS, y sin INSERT, UPDATE, DELETE ni TRUNCATE en ninguna tabla |
| R15 | `auth_rls::r15_la_transaccion_de_usuario_usa_tracker_app…`, `r15_al_revertir_o_soltar…` | Sí. Mató M10 |
| R16 | `auth_rls::r16_las_26_tablas…`, `r16_ninguna_tabla…fuera_de_la_lista`, `r16_sin_usuario…`, `r16_una_fila_sin_cliente…` | Sí: cobertura de tablas, y sin usuario no ve nada. Mataron M8–M10 |
| R17 | `auth_rls::r17_una_consulta_sin_filtro_solo_devuelve…` | Sí: conjuntos exactos contra el cálculo del superusuario, con A, B, A+B, monitorista y cliente inactivo. Mataron M8, M9 y M13 |
| R18 | `auth_rls::r18_quien_no_es_importador…`, `r18_el_importador_conserva…`, `r18_…rls_activado` | Sí. Mató M11 |
| R19 | `clerk_cli::r19_importar_crea…`, `r19_si_ya_existe…`, `r19_con_simular…`, `r19_usuario_inexistente…` | Sí con el Clerk falso. La prueba real es `#[ignore]` (`scripts/clerk-prueba-real`), como dice la spec |
| R20 | `clerk_cli::r20_sincronizar_hace…solo_lo_que_cambio`, `r20_sin_vinculos…`, `r20_con_simular…` | Sí |
| R21 | `clerk_cli::r21_solo_acepta_bcrypt…`, `r21_la_huella…`, `r21_un_hash_no_importable…` | Sí. Mató M14 (`$2x$`) |
| R22 | `clerk_cli::r22_la_segunda_corrida…`, `r22_un_usuario_creado_sin_vinculo…` | Sí: idempotencia; busca por `external_id` antes de crear |
| R23 | `clerk_cli::r23_ni_hashes_ni_correos_ni_la_clave…`, más los campos de r19 y r20 | Sí: busca hashes, `@example.com`, la clave y el marcador de respuesta en stdout, stderr y DEBUG. Mató M14 |
| R24 | `clerk_cli::r24_retry_after…30`, `r24_con_429…3_veces`, `r24_otro_estado…`, `r24_un_404…` | Sí |
| R25 | `clerk_cli::r25_variables_y_argumentos_invalidos…` | Sí |
| R26 | `entrar.test.tsx` (4 pruebas R26) | Sí: redirect a `/entrar` con la ruta pedida; es-MX y `#5B41F2`; un redirect externo se ignora; vuelve a la ruta tras entrar |
| R27 | `api.test.tsx` (4 pruebas R27) | Sí: Bearer en cada petición; tras un 401, un solo `signOut`, caché vacía y ningún reintento |
| R28 | `inicio-por-rol.test.tsx` (4 roles) | Sí |
| R29 | `grupos.test.tsx` (2 pruebas) | Sí: «no pide sus datos» comprobado con las rutas pedidas. Mató M15 |
| R30 | `sin-acceso.test.tsx` (`/`, `/inicio`, `/mis-viajes`) | Sí |
| R31 | `doble-factor.test.tsx` (`/` e `/inicio`) | Sí |
| R32 | `cargando.test.tsx` | Sí |
| R33 | `fallas.test.tsx` (sin clave, 10 s, script caído, red y 5xx) | Sí |
| R34 | `cerrar-sesion.test.tsx` (admin y cliente_lector, incluye volver atrás) | Sí |
| R35 | `variables.test.ts` (build y lectura de `import.meta.env`) | Sí. Además hice un build propio con `CLERK_SECRET_KEY`, `DATABASE_URL` y `VITE_OTRA_COSA` marcadas: solo la clave publicable llegó a `dist/` |

## TDD y mutaciones

- **Commits agrupados:**
  - `6a2bd63` (R2–R4), `3b52691` (R1, R6, R7, R11–R13), `b443329` (R16 y R17) y `119d12f`
    (R19–R25, unas 2 566 líneas) juntan prueba y código de varios requisitos.
  - El informe del implementer documenta el rojo de compilación de cada grupo y un rojo de
    comportamiento por mutación tras el verde.
  - Es el mismo criterio que se aceptó en revisiones anteriores. Por eso hice las mutaciones
    de abajo.
  - R26–R35 van en un commit por requisito.
- **Historia reescrita antes del push:**
  - `93fb3a3`→`6a2bd63`, `f4c9810`→`3b52691`, `f6393ac`+fixup→`119d12f` (en el reflog);
  - los hashes de `traceability.md` son los de la historia final.
- **Commits intermedios en rojo:**
  - `importador_cli::r2_el_servidor_sin_subcomando_no_pide_legacy_database_url` falló desde
    `f8416bd` (R5 hizo obligatorias las variables de Clerk) hasta `da8022a`;
  - solo lo detectó el `./init.sh` final;
  - la corrección no debilita la prueba: sigue sin pedir `LEGACY_DATABASE_URL`, solo le pasa
    las dos variables de Clerk;
  - lo anoto como observación: correr la suite entera entre commits lo habría visto antes.
- **Pruebas aprobadas que cambian:**
  - `config.rs` y `importador_cli.rs` solo añaden las variables de Clerk;
  - `produccion_esquema.rs` solo actualiza el motivo de la excepción de `usuarios.role`;
  - `comun/mod.rs` añade `vinculos_clerk` y `decisiones_rol` como tablas solo de Postgres, con
    su motivo;
  - ninguna expectativa se debilitó.

Las mutaciones se aplicaron una por una con `cargo test --test … --no-fail-fast` y se
restauraron con `git checkout HEAD -- <archivo>`:

1. **Firma (M1):** `decode` → `dangerous::insecure_decode`. FALLA
   `r2_todo_token…` («otra llave con el mismo kid» 200≠401). Restaurado.
2. **iss (M2):** sin comprobar. FALLA r2 («iss de otra instancia»). Restaurado.
3. **azp (M3):** sin comprobar. FALLA r2 («azp de otro origen»). Restaurado.
4. **exp (M4):** tolerancia +10 s. FALLA r2 («vencido hace 6 s»). Restaurado.
5. **Guarda (M5):** `UsuarioMonitoreo` también deja pasar a `ClienteLector`. FALLA
   `r12_cada_guarda…` («user_lector /prueba/monitoreo» 200≠403). Restaurado.
6. **2FA (M6):** solo `Admin` lo exige. FALLA `r11` («user_monitorista» 200≠403). Restaurado.
7. **fva (M7):** `fva.get(1)` → `fva.first()`. FALLAN `r2_el_verificador_entrega…` y `r11`.
   Restaurado.
8. **RLS de las tablas con cliente (M8):** política con `OR cliente_id IS NOT NULL`. FALLAN
   `r16_sin_usuario…` (contactos 2≠0) y `r17`. Restaurado.
9. **RLS de las tablas hijas (M9):** `<fk> IS NOT NULL OR EXISTS…`. FALLAN `r16_sin_usuario…`
   (despacho_lectores 3≠0) y `r17`. Restaurado.
10. **Sin `SET LOCAL ROLE` (M10):** FALLAN los dos `r15`, `r16_una_fila_sin_cliente`,
    `r16_sin_usuario` y `r17`. Confirma que la conexión de desarrollo es superusuario y que RLS
    depende del `SET LOCAL ROLE`. Restaurado.
11. **tracker.importando (M11):** `IF false AND NOT pg_has_role…`. FALLA
    `r18_quien_no_es_importador…`. Restaurado.
12. **Rol automático (M12):** `role IN ('lector','editor') AND tiene_clientes`. FALLAN
    `accesos_cli::r8` (fila 13), `auth_usuario::r6` y `r13`. Restaurado.
13. **Decisión que no se invalida, y clientes inactivos que cuentan (M13):** FALLAN `r8`
    (filas 9, 10 y 13) y `r17` («cliente_lector con su único cliente inactivo»). Restaurado.
14. **Cuerpo de la petición en la traza de `backend.pedir`, y digest que acepta `$2x` (M14):**
    FALLAN `r23` (hash y correo en DEBUG) y `r21_solo_acepta…`. Restaurado.
15. **Web, `exigirGrupo` que solo bloquea a monitoreo (M15):** FALLA la prueba R29 (un cliente
    en `/inicio` vio «Inicio»). Restaurado.

## Seguridad, punto por punto

- **Regla de oro:**
  - esta feature solo lee: `tracker_app` tiene solo `SELECT`, comprobado en la base, y R14 lo
    prueba;
  - la separación por cliente la dan RLS y `tracker_clientes_del_usuario`, que solo cuenta
    clientes activos;
  - la escritura de columnas `*_real` llega con `migracion-escritura-monitoreo`.
- **RLS:**
  - `ENABLE` sin `FORCE`, como dice el design: el dueño es `tracker`, superusuario en
    desarrollo;
  - en la base, 26 tablas con `relrowsecurity` y 0 con `relforcerowsecurity`;
  - aplica porque cada transacción de usuario hace `SET LOCAL ROLE tracker_app` y
    `set_config('tracker.usuario_id', …, true)` (`api/src/db/sesion.rs`), y los módulos
    `db::usuarios` y `db::clientes` solo aceptan `TransaccionDeUsuario`, así que el tipo lo
    impone;
  - M10 demuestra que sin el `SET ROLE` el superusuario se salta RLS. El rol de login de
    producción, miembro de `tracker_app`, llega en `migracion-convivencia-lectura`, según el
    design;
  - las funciones `SECURITY DEFINER` fijan `search_path = pg_catalog, public` y solo
    `tracker_app` puede ejecutarlas;
  - `tracker_app` no tiene permisos en `accesos_efectivos`, `vinculos_clerk` ni
    `decisiones_rol`;
  - `numeros_emergencia_estado` tiene SELECT sin RLS: es la excepción que nombra R16, un
    catálogo sin cliente.
- **Token:**
  - solo RS256, con `alg` fijo y no leído del token;
  - `kid` obligatorio; firma, `iss` exacto, `azp` en la lista, `exp` y `nbf` con 5 s y reloj
    inyectado;
  - `sub` y `sid` obligatorios; `sts` `active` si viene;
  - la cookie `__session` se ignora;
  - con el JWKS caído y sin llaves, 503; nunca 401.
- **Cliente HTTP (hyper):**
  - rustls con el proveedor ring y las raíces del sistema
    (`with_provider_and_native_roots`), y TLS 1.2+;
  - ninguna ruta acepta certificados inválidos: `grep` de
    `danger|NoVerif|ServerCertVerifier|accept_invalid` en `api/src` no da nada;
  - `https_or_http` solo sirve porque `url_de_clerk` acepta `http` únicamente para
    `localhost`, `127.0.0.1` y `[::1]`;
  - tiempos de espera: 3 s para el JWKS y 10 s para la Backend API (`tokio::time::timeout`);
  - límites de cuerpo: 64 KiB y 1 MiB (`Limited`);
  - hyper no sigue redirecciones: R4 prueba que una redirección hacia un JWKS bueno no se
    sigue (0 peticiones a ese destino);
  - el texto de error es la cadena de errores, sin URL ni cabeceras;
  - `ClienteClerk` no tiene `Debug`;
  - `ConfigClerkCli` tiene un `Debug` manual que oculta la clave y la base.
- **CLI `clerk` y `accesos`:**
  - la salida es `usuario <id> <clerk_id>: …` más el resumen, sin hashes, correos completos
    ni la clave (R23 lo prueba, también en DEBUG);
  - `hyper`, `rustls`, `sqlx` y `h2` quedan en `warn`;
  - son idempotentes (R22) y usan un candado consultivo;
  - `accesos` valida `--por` (100 caracteres) y `--nota` (500) y bloquea la fila con
    `FOR UPDATE`.
- **Llaves de prueba:**
  - RSA generadas en cada prueba con `PrivateKey::generate()`;
  - la clave falsa se arma con `["sk","test",…].join("_")`;
  - nada se versiona.
- **web/dist:**
  - en el build de `init.sh` no aparecen `sk_test_`, `sk_live_`, `CLERK_SECRET_KEY`,
    `DATABASE_URL` ni `LEGACY_`;
  - `envPrefix` es exactamente `VITE_CLERK_PUBLISHABLE_KEY`;
  - mi build con marcadores lo confirma (R35).
- **Variables:**
  - las 6 nuevas (`CLERK_ISSUER`, `CLERK_AUTHORIZED_PARTIES`, `CLERK_SECRET_KEY`,
    `CLERK_API_URL`, `VITE_CLERK_PUBLISHABLE_KEY` y `TRACKER_PRUEBA_CORREO`) están en la tabla
    de `docs/conventions.md` y en `.env.example`, sin valores reales;
  - `.cargo/config.toml` solo añade `CLERK_AUTHORIZED_PARTIES=http://localhost:5173`.
- **docs/security.md:**
  - tiene las entradas nuevas (cabecera `Authorization`, JWKS, `/auth/yo`, respuestas de la
    Backend API, CLIs, `redirect` de `/entrar`, clave publicable);
  - tiene la tabla «Configuración de Clerk» y los 3 riesgos aceptados con
    `revisar: 2027-03-14`;
  - el riesgo de `tracker.importando` está cerrado;
  - **hay dos datos falsos** (corrección 3).
- **Secretos:** ninguno en el diff ni en el historial (gitleaks).

## Dependencias (C9)

- **`cargo deny --manifest-path api/Cargo.toml --locked check`:** «advisories ok, bans ok,
  licenses ok, sources ok».
  - Avisos de duplicados: base64 0.22/0.23 (0.23 por jsonwebtoken), getrandom 0.2 y
    windows-sys 0.52 (por ring). Son nuevos y transitivos.
  - Los de hashbrown y syn ya estaban.
  - `deny.toml` los deja como aviso.
- **Licencias:**
  - ISC añadida a `api/deny.toml`, con motivo y la aceptación del humano del 2026-12-15;
  - en web hay una licencia nueva, BSD-2-Clause, de `glob-to-regexp` vía `@clerk/shared`.
    Es permisiva; `isbot` (Unlicense) ya estaba.
- **Versiones:**
  - todas exactas (`=x.y.z` en Cargo y sin `^` en `package.json`);
  - lockfiles en sus commits;
  - pnpm en web;
  - el reemplazo de `reqwest` por hyper está justificado (CDLA) y aceptado por el leader;
  - `ring` se queda, por decisión del leader.
- **`cargo audit`, `pnpm audit --audit-level high` y `bash scripts/stack-check`:** sin
  hallazgos ni avisos.
- **`docs/stack.md` §5:** actualizado con Clerk, las crates nuevas y las dependencias de
  prueba de web.

## Checklist C2 — Estado coherente
- [x] Solo 1 feature `in_progress` (`migracion-auth-roles`)
- [x] `progress/current.md` describe la sesión activa

## Checklist C3 — Arquitectura
- [x] `api/src/domain/roles.rs` solo importa `std` (`fmt`, `FromStr`)
- [x] Las reglas de rol (`es_monitoreo`, `es_cliente`, `requiere_doble_factor`) viven en el dominio
- [x] Los casos de uso (`casos/auth`, `casos/accesos`, `casos/clerk`) usan `db::*` y `clerk::*`
- [x] El SQL vive en `db/`; las rutas solo extraen y responden

## Checklist C4 — TDD
- [x] Cada R1–R35 tiene al menos una prueba que lo nombra
- [x] Historial: prueba y código van juntos. Hay rojos documentados en el informe y 4 commits
      agrupados, compensados con mutaciones (ver «TDD y mutaciones»)

## Checklist C5 — Trazabilidad
- [x] `traceability.md` sin filas «pendiente»; los 22 hashes existen en la rama
- [x] Commits con `feat(migracion-auth-roles): … (R…)`
- [ ] **`bash scripts/validate-feature-gates migracion-auth-roles done` falla** (corrección 4)

## Checklist C6 — Spec aprobada
- [x] `status: approved` y «Aprobado por humano (fecha: 2026-12-15)»

## Checklist C7 — Sin código huérfano
- [x] La página técnica de `web/src/routes/index.tsx` (de `migracion-preparacion`) se
      reemplazó por la redirección de R28, sin restos
- [x] El control «cookie httpOnly + CSRF propios» de `docs/security.md` está marcado como
      reemplazado; `docs/api-legacy.md` anota que el login y la sesión no se portan

## Checklist C8 — Seguridad
- [x] audit-deps limpio
- [x] Sin secretos en el diff (gitleaks y búsquedas propias)
- [x] Entradas nuevas validadas, con pruebas de rechazo, y anotadas en `docs/security.md`
      (con los dos datos falsos de la corrección 3)
- [x] Operaciones nuevas con autorización y pruebas de acceso denegado (R6, R11, R12, R17, R29)
- [x] Ningún control desactivado

## Checklist C9 — Stack y dependencias
- [x] Conforme a `docs/stack.md`; Clerk y las crates nuevas aprobadas
- [x] Añadidas con el gestor del proyecto; lockfile en el mismo commit
- [x] Estables, mantenidas, con licencias permitidas
- [x] Duplicados solo transitivos y como aviso (ver arriba)
- [x] stack-check sin avisos nuevos
- [x] Fase de migración: en verde, sin trabajo de otras fases

## Checklist C10 — Formato del código
- [x] `bash scripts/format --check` sobre los archivos de la feature (38 con oxfmt, 43 con
      rustfmt): «OK formato al día»
- [ ] **Lenguajes sin formateador:** `db/migrations/0004_auth_roles.sql` tiene 3 líneas de más
      de 100 caracteres (corrección 1). `api/tests/fixtures/auth/filas_extra.sql`,
      `scripts/clerk-prueba-real` y `.env.example` están bien.
- [x] Sin formateo masivo ajeno a la feature

## Checklist C11 — Producto y diseño propios
- [x] `docs/product.md` approved; la feature no está exenta; vocabulario y textos en es-MX
      («Tu cuenta no tiene acceso», «Activa el doble factor», «Reintentar»)
- [x] Sin valores sueltos: el grep de C11 sobre `web/src` solo encuentra `#5B41F2`, el
      `--color-acento` que nombra R26, en `aplicacion.tsx` y en su prueba. El design aprobado
      deja estas pantallas «de paso», sin componentes del sistema visual, porque todavía no
      existe `web/src/styles/tokens.css`
- [x] Estados con texto: el de carga con `aria-busy` y «Cargando tu sesión…»; los errores con
      `role="alert"` y cómo seguir; sin permiso con su aviso y un enlace
- [x] Piso de accesibilidad: botones de 44 px (`min-h-11`), sin `outline-none`, `h1` en cada
      pantalla y `/entrar` con un `h1` solo para lectores de pantalla
- [ ] **Patrón prohibido de §9, «Títulos grandes en negrita»** (corrección 2)

Resultado de la skill `web-design-guidelines` sobre `entrar.tsx`, `sin-acceso.tsx`,
`doble-factor.tsx`, `pantallas.tsx`, `marco.tsx` y `guardas.tsx`. Ninguno bloquea; los
resuelve `sistema-de-diseno`:

- `marco.tsx:22`: el nombre del usuario no maneja textos largos (`truncate` o `break-words`);
- los botones no tienen estado `hover:` ni un anillo de foco propio: usan el del navegador;
- los títulos no usan `text-wrap: balance`.

**Para el humano:** foco y teclado en `/entrar`, `/sin-acceso` y `/doble-factor` quedan como
verificación manual, porque todavía no hay e2e.

## Observaciones (no bloquean)

- **`Cache-Control: no-store`:** solo va en el 200 de `/auth/yo`. Los 401 y 403 no llevan
  datos del usuario.
- **Cambio de correo a medias en `casos/clerk/reconciliar.rs`:** si se agrega el correo nuevo
  y falla el borrado del viejo, el vínculo no se actualiza y la siguiente corrida puede
  repetir `form_identifier_exists` para ese usuario. Lo marca con error y sigue; no filtra
  datos.
- **La traza del verificador registra el `sid`:** el design lo permite, y nunca registra el
  token.
- **Inyección SQL y `RESET ROLE`:** una inyección dentro de una transacción de usuario podría
  hacer `RESET ROLE` y saltarse RLS mientras la conexión sea superusuario. Es inherente al
  diseño de hoy; el rol de login sin privilegios de `migracion-convivencia-lectura` lo
  cierra.
- **Al cerrar:**
  - actualizar los mapas (`scripts/project-maps`, 85 archivos desactualizados);
  - aprobar o rechazar los «packages awaiting approval» de pnpm.

## Correcciones

**Del implementer:**

1. **C10 — `db/migrations/0004_auth_roles.sql`:** las líneas 122, 138 y 182 miden 105, 108
   y 108 caracteres. Son los literales de `COMMENT ON TABLE vinculos_clerk`,
   `COMMENT ON TABLE decisiones_rol` y `COMMENT ON VIEW accesos_efectivos`.
   - `harness-code-format` §4 pide 100 como máximo, y las migraciones 0001–0003 no tienen
     ninguna línea más larga.
   - `COMMENT ON … IS` solo admite una constante, no una expresión con `||`.
   - Como cambia la `0004` (no está en `main`), hay que recrear la base de desarrollo
     (`docker compose -f compose.dev.yml down -v` y luego
     `docker compose -f compose.dev.yml up -d --wait db legacy-db`, que queden arriba) y
     volver a correr `./init.sh`.
2. **C11 — `web/src/routes/sin-acceso.tsx:12` y `web/src/routes/doble-factor.tsx:14`:**
   `<h1 className="text-2xl font-semibold">` es un título grande en negrita, prohibido por
   `docs/visual-direction.md` §9. La tabla de tipografía de §3 pone los títulos en peso 400.
   `font-semibold` en el botón «Activar doble factor» no es un título y no cuenta.
3. **C8, datos falsos en `docs/security.md`:**
   - **Línea 87, fila de `cargo-deny`:** dice «Licencias: solo Apache-2.0, BSD-3-Clause, MIT,
     Unicode-3.0 y Zlib», pero `api/deny.toml` ya permite también ISC.
   - **Línea 33:** dice «`sts` distinto de `pending`», pero R2 y
     `api/src/clerk/verificador.rs:267` exigen `sts` igual a `active` si viene. El código es
     más estricto que el texto; el texto debe decir lo que hace el código.

**Del leader, antes de marcar `done`:**

4. **C5, el gate de cierre:** `bash scripts/validate-feature-gates migracion-auth-roles done`
   termina con «specs/migracion-auth-roles/traceability.md debe tener exactamente una fila
   por cada requisito».
   - **Causa:** en `specs/migracion-auth-roles/requirements.md`, las líneas 88 (R8), 104
     (R11), 165 (R20) y 200 (R31) tienen `**(pregunta N)**` entre el R-id y los dos puntos
     (`- **R8** **(pregunta 2)**:`).
   - El `sed` del validador solo reconoce `- **R<n>**:`, así que no ve esos 4 requisitos.
     `traceability.md` sí los tiene.
   - **Consecuencia:** con `status: done` en `feature_list.json`, `./init.sh` fallaría.
   - **Arreglo:** es solo de formato. Mover la marca detrás de los dos puntos sin cambiar el
     texto del requisito. El leader puede editar `specs/`. Decide si se lo avisa al humano
     (C6: no cambia ningún requisito).
   - **Comprobar:** volver a correr el validador con `done` antes de cerrar.

Con 1–3 corregidos y 4 hecho, la re-revisión puede limitarse a esos archivos, a `./init.sh`
completo y al validador con `done`.

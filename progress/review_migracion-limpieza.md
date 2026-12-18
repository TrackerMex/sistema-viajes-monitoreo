# Revisión independiente — migracion-limpieza (21)

Revisor: tracker-oc3 (solo lectura y corridas; sin editar código de la app).
Versión revisada: `486538e` (rama `feat/migracion-limpieza`), tras el cierre de
tracker-oc4 (árbol limpio y agente idle confirmados antes de lanzar la corrida
pesada). Base: `tracker_dev_21` en el PostgreSQL de 5433, recreada vacía y
migrada con el migrador del árbol (incluida la `0024`) antes del init.

**Veredicto: CAMBIOS** — un solo hallazgo bloqueante, en una prueba adaptada
en esta misma feature (`auth_usuario` r13). Todo lo demás verificado quedó en
verde; el init se detuvo en ese fallo, así que las suites posteriores a
`auth_usuario` en el orden de `cargo test` no se ejecutaron en esta corrida
(salvo las focalizadas de paridad que corrí aparte, abajo).

---

## Tercera corrida — cierre (sobre `1c6b7e0`)

Fecha: 2026-12-18
Versión revisada: `1c6b7e0` (rama `feat/migracion-limpieza`), tras el arreglo de
tracker-oc4 a la sonda de roles (`1c6b7e0`: exceptúa `capacidad_escritura`,
legible por diseño según `rol-api.sql:60`).
Base: `tracker_dev_21` en el PostgreSQL de 5433 · Playwright: `E2E_PUERTO=4191`.

**VEREDICTO FINAL: APROBADO**

### Evidencia de la tercera corrida

- **`./init.sh` completo sobre `1c6b7e0`** (`DATABASE_URL=…5433/tracker_dev_21
  CARGO_BUILD_JOBS=4 E2E_PUERTO=4191`, desacoplado con log fuera del repo):
  **VERDE, exit `0`** — build, `cargo test` completo (etapa «Tests pasados»
  en 584 s, con `auth_usuario`, `convivencia_estado` y `convivencia_rol_api`
  en verde: los dos bloqueantes de las corridas anteriores cerrados),
  Vitest completo (**1301 passed**), lint, formato, typecheck y auditoría de
  dependencias (0 vulnerabilidades sobre el umbral). El init no incluye
  Playwright en sus etapas, así que este se corrió aparte, abajo.
- **Playwright completo** (`E2E_PUERTO=4191 pnpm --dir web test:e2e`, 13.3 min):
  **591 passed, 0 failed, 77 skipped** (exit `0`). Las capturas regeneradas se
  restauraron con `git restore 'progress/**/*.png'` (el árbol quedó limpio
  salvo este archivo).
- Lo demás de la verificación sigue como en la primera corrida: árbol sin las
  piezas del stack viejo (`legacy/` y `.gitmodules` fuera, sin importador ni
  sincronización, sin referencias vivas a `LEGACY_*` en los archivos de R7),
  `stack-check` sin avisos, paridad focalizada 57/57, 0 skills que
  desinstalar (`skills-lock verify` en verde, `stack-profile` en
  `mode: normal`), métrica del detalle documentada con aceptación en la
  checklist de producción, y los criterios de producción (PHP apagado,
  MariaDB archivada) registrados como checklist del humano, sin bloquear
  este veredicto local.

No quedan hallazgos abiertos de esta revisión.

---

## Segunda corrida (sobre `fa74df8` + arreglo de `e8636bc`)

Fecha: 2026-12-18
Versión revisada: `e8636bc` (rama `feat/migracion-limpieza`), tras el arreglo de
tracker-oc4 al bloqueante de la primera corrida (`fa74df8`, vínculos
idempotentes).
Base: `tracker_dev_21` en el PostgreSQL de 5433 (recreada y migrada con la
`0024` antes de la primera corrida; la misma plantilla sirvió para esta).

**VEREDICTO FINAL: CAMBIOS** — el bloqueante anterior quedó corregido y
verificado, pero esta corrida encontró otro fallo real, también en una prueba
adaptada por la limpieza.

### Evidencia de la segunda corrida

- **`auth_usuario` ya pasa**: en esta corrida la suite fue **7/7** (incluida
  `r13_el_escenario_importado_entra_como_dice_la_tabla`), gracias al
  `ON CONFLICT (usuario_id) DO NOTHING` de `fa74df8`. El hallazgo de la
  primera corrida está cerrado.
- **`./init.sh` completo sobre `e8636bc`** (`DATABASE_URL=…5433/tracker_dev_21
  CARGO_BUILD_JOBS=4 E2E_PUERTO=4191`, desacoplado con log fuera del repo):
  **FALLÓ con exit `101`** en la etapa de tests, en `convivencia_rol_api`
  (abajo). Antes de detenerse: entorno, dependencias, coherencia y build en
  verde, y 17 suites de `cargo test` en verde. Vitest, el gate de formato,
  Playwright y la auditoría no se alcanzaron en esta corrida; el arreglo de
  formato de oc4 (`e8636bc` es solo la prueba de `convivencia_estado`; el
  formato de `domain/corte.rs` viene de `9c4ad65` de la 17 y aquí no se
  re-verificó por el gate) no se juzga con esta corrida. El árbol quedó limpio.

### Nuevo hallazgo bloqueante

1. **`api/tests/convivencia_rol_api.rs::r25_r11_dos_aplicaciones_router_real_y_permisos_con_y_sin_sesion`**
   falla en `sin_permiso` (`convivencia_rol_api.rs:329`): alguna sentencia de
   la sonda **sí se concedió** (`rows_affected: 0`) donde la prueba exige `42501`.
   - **Causa:** la adaptación de la limpieza (`1e025ac`) reemplazó el catálogo
     cerrado `TABLAS` del importador por **todas** las tablas de `pg_tables`
     (`convivencia_rol_api.rs:385`), y entre ellas está `capacidad_escritura`,
     que el rol limitado sí puede leer por diseño: hereda `tracker_servicio`
     (`db/produccion/rol-api.sql:11`) y la `0006` concede `SELECT` sobre
     `capacidad_escritura` a `tracker_servicio` (`0006_convivencia.sql:32`);
     el propio `rol-api.sql:60` exceptúa esa tabla («Fuera de una sesión solo
     se lee la capacidad»). El `SELECT … LIMIT 0` de la sonda tiene éxito con
     0 filas y `expect_err` se cae. Determinista: se reprodujo corriendo la
     prueba sola (1 passed, 1 failed, dos veces).
   - **Arreglo sugerido (no aplicado: esta revisión no edita código):** excluir
     `capacidad_escritura` de la lista de `pg_tables` de la sonda en
     `comprobar_permisos` (como ya se excluyen `_sqlx_migrations` y
     `spatial_ref_sys` en `:386`), que es la misma excepción que declara
     `rol-api.sql:60`; y repetir `./init.sh` completo hasta el final.

El resto del veredicto de la primera corrida sigue vigente (criterios §6.6 en
local, paridad 57/57 en focalizadas, `stack-check` y `skills-lock` en verde,
producción en la checklist del humano); lo único que cambia es este fallo,
real y de esta corrida.

## Hallazgo bloqueante

1. **`api/tests/auth_usuario.rs::r13_el_escenario_importado_entra_como_dice_la_tabla`
   falla siempre contra la siembra actual**: en `auth_usuario.rs:418` inserta
   en `vinculos_clerk` los vínculos de los cinco casos, pero
   `escenario()` ya los siembra desde el fixture
   `api/tests/fixtures/paridad/escenario_postgres.sql:305-311` (el volcado en
   PostgreSQL trae la tabla completa), así que el segundo INSERT choca:
   `23505 duplicate key value violates unique constraint
   "vinculos_clerk_pkey" (Key (usuario_id)=(4) already exists)`, en la corrida
   del init de esta revisión.
   - **Arreglo sugerido (no aplicado: esta revisión no edita código):** que el
     INSERT de r13 sea idempotente (`ON CONFLICT (usuario_id) DO NOTHING`) o
     que no inserte los vínculos que la siembra ya trae; lo segundo toca el
     fixture compartido y puede romper a las demás suites que se autentican
     con `user_escenario<id>` (`comun/lectura.rs:45`). Después, repetir
     `./init.sh` completo hasta el final.

## Segunda corrida — cierre (sobre `fa74df8`)

Fecha: 2026-12-18
Versión revisada: `fa74df8` (rama `feat/migracion-limpieza`), tras el arreglo de
tracker-oc4 al único bloqueante de la primera corrida.
Base: `tracker_dev_17`·`tracker_dev_21` en el PostgreSQL de 5433 (la de la 21,
recreada y migrada con la `0024` antes de la primera corrida) · Playwright no alcanzado.

**VEREDICTO FINAL: CAMBIOS** — el bloqueante anterior quedó corregido y
verificado, pero esta corrida encontró otro fallo real en una prueba que la
limpieza no adaptó.

### Evidencia de la segunda corrida

- **`./init.sh` completo sobre `fa74df8`** (`DATABASE_URL=…5433/tracker_dev_21
  CARGO_BUILD_JOBS=4 E2E_PUERTO=4191`, desacoplado con log fuera del repo):
  **FALLÓ con exit `101`** en la etapa de tests, en
  `convivencia_estado` (abajo). Antes de detenerse: entorno, dependencias,
  coherencia y build en verde, y 17 suites de `cargo test` en verde
  (incluidas `auth_usuario` **7/7**, con `r13_el_escenario_importado…` ya en
  verde gracias al `ON CONFLICT` de `fa74df8`). Vitest, Playwright y auditoría
  no se alcanzaron en esta corrida. El árbol quedó limpio (sin cambios de
  código; el init no dejó archivos modificados).

### Nuevo hallazgo bloqueante

1. **`api/tests/convivencia_estado.rs::r20_fase_pide_sesion_no_se_cachea_y_distingue_copia_atrasada_y_desconocida`
   usa `importador_corridas`, que la `0024` retira**:
   - Evidencia: `42P01 relation "importador_corridas" does not exist` al
     ejecutar `DELETE FROM importador_corridas` (`convivencia_estado.rs:75`;
     también `:89` y `:101`), porque `db/migrations/0024_limpieza.sql:15`
     hace `DROP TABLE IF EXISTS importador_corridas`.
   - La prueba es de la época de convivencia (distingue copia atrasada y
     desconocida manipulando la tabla de corridas), pero tras la limpieza
     `GET /api/v2/fase` siempre devuelve `ultimo_refresco` nulo y `atrasado`
     falso, y ese comportamiento ya lo cubre la prueba adaptada
     `convivencia_fase.rs::r20_r25_tras_la_limpieza_el_ultimo_refresco_es_siempre_nulo`
     (`convivencia_fase.rs:208`, que incluso afirma que la tabla ya no está).
   - **Arreglo sugerido (no aplicado: esta revisión no edita código):** adaptar
     `r20_…` de `convivencia_estado` a la limpieza — conservar sus primeras
     aserciones (método, sesión, rol y `no-store` sin caché) y quitar la
     manipulación de `importador_corridas` y las expectativas de
     atrasada/desconocida, o retirar la prueba si `convivencia_fase` ya cubre
     lo que queda — y repetir `./init.sh` completo hasta el final.

El resto de la verificación de la primera corrida sigue vigente (árbol sin
piezas del stack viejo, `stack-check` y `skills-lock verify` en verde,
paridad focalizada 57/57, criterios de producción en la checklist del
humano); lo único que cambia el veredicto es este fallo real de esta corrida.

---

## Evidencia de esta corrida

- **`./init.sh` completo** (`DATABASE_URL=…5433/tracker_dev_21 CARGO_BUILD_JOBS=4
  E2E_PUERTO=4191`, sin recrear contenedores; lanzado desacoplado con log fuera
  del repo): **FALLÓ con exit `101`** en la etapa de tests, en
  `auth_usuario` (hallazgo arriba). Antes de detenerse: entorno, dependencias,
  coherencia del harness y build en verde, y las suites de `cargo test`
  anteriores a `auth_usuario` en verde. Vitest, Playwright y auditoría no se
  alcanzaron en esta corrida.
- **Paridad focalizada corrida aparte, en verde** (57 pruebas, sobre
  `tracker_dev_21`): `lectura_paridad` 3, `notificaciones_paridad` 1,
  `monitoreo_paridad` 4, `monitoreo_escrituras_php` 12,
  `administracion_paridad` 2, `portal_cliente_paridad` 27,
  `importaciones_paridad` 3, `informes_paridad` 2 y `entorno_dev` 3.
- **`bash scripts/stack-check`: sin avisos** (pnpm fijado, Node fijado,
  imágenes con versión, higiene del stack).
- **Skills:** `bash scripts/skills-lock verify` en verde y, como asienta el
  prep-inventario de la preparación, **0 bajas requeridas**: no hay ninguna
  skill temporal ni del origen instalada (las 13 externas son del stack
  destino, todas `Temporal: no`); `.claude/stack-profile.md` ya está en
  `mode: normal`. Nada que desinstalar: el punto de skills no es hallazgo.

## Criterios de `docs/stack.md` §6.6, uno por uno

| Criterio | Verificación local |
|---|---|
| Sin piezas del stack viejo (`legacy/` y `.gitmodules` fuera, sin sincronización ni importador) | **Cumplido en el árbol**: `git ls-files` sin `legacy/` ni `.gitmodules` (quedaba solo el directorio vacío en disco, ya retirado); no existen `api/src/importador/`, `cli/refrescar.rs`, `compose.linea-base/fixtures/ensayo.yml` ni los scripts de la convivencia; `sqlx` sin la feature `mysql` y sin `regex-automata` en `api/Cargo.toml`; `tracker-api refrescar/importar/clerk importar/clerk sincronizar` fuera del despacho de `main.rs`. |
| Sin referencias vivas a la base heredada en modo normal | **Cumplido en los archivos vivos que lista R7** (grep sin resultados en `api/Cargo.toml`, `.env.example`, `.cargo/config.toml`, CI, `.gitleaks.toml`, `docs/{conventions,security,verification,despliegue}.md`, `README.md`, `STATUS.md`, `CLAUDE.md`, `AGENTS.md`, `.claude/stack-profile.md`); la historia se conserva en `docs/api-legacy.md`, `docs/PLAN.md`, `docs/PROMPTS.md`, `progress/` y `specs/`. `GET /api/v2/fase` conserva su forma con `ultimo_refresco` nulo (migración `0024`; su prueba vive en `convivencia_fase.rs`, no alcanzada por el init de esta corrida). |
| `bash scripts/stack-check` sin avisos | **Cumplido**: corrido en esta revisión, sin avisos. |
| Tests de paridad en verde (regresión) | **Cumplido**: las 9 suites focalizadas de arriba, 57/57, sin MariaDB (la siembra va directa en PostgreSQL desde `escenario_postgres.sql`). |
| Métricas iguales o mejores que la línea base (o diferencia aceptada) | **Cumplido en local con una diferencia documentada**: listado p95 56.39 ms < 122 ms de la línea base; **detalle p95 7.21 ms > 4 ms de la línea base del PHP**, diferencia documentada en `docs/stack.md` §6.3 (nota 5) y en la fila de la métrica, cuya aceptación queda en la checklist de producción (§6.6); peso de carga fría de `/inicio` 388.1 KB < 1 030 KB de la Bitácora; memoria en reposo ~37 MiB de pico del binario (contra 24.5/17.7 MiB de PHP+Apache: es el proceso completo de la app nueva, no solo el servidor de lecturas). La aceptación escrita de la diferencia del detalle es de la checklist del humano, abajo. |
| Skills temporales y del stack viejo desinstaladas; mapas regenerados | **Cumplido**: 0 bajas que desinstalar (`skills-lock verify` en verde, ninguna temporal del origen instalada según el prep-inventario), `stack-profile` en `mode: normal` y grafo regenerado en `8c037d5`. |

## Solo para producción (checklist del humano; no bloquean este veredicto)

- **PHP apagado y MariaDB archivada**: las 14 días de estabilidad tras el
  corte, el volcado completo de la MariaDB de producción con SHA-256 y
  restauración aislada verificada, el archivo cifrado por 1 año fuera del
  servidor, el aviso a clientes con 7 días y la redirección temporal de 30
  días. En local solo quedó el ensayo sintético (`respaldo-local.json`,
  28 tablas restauradas), que no sustituye al respaldo real.
- **La aceptación escrita de la diferencia del detalle** (7.21 ms contra
  4 ms de línea base, §6.3 nota 5) por el responsable, antes de cerrar la 21.
- El resto de la checklist de producción de `docs/corte-decisiones.md`
  (ventana, congelación y cierre efectivos en Hostinger/Dokploy, cese en
  Apps Script/Make y firmas).

# review: motor-reglas

## Cierre (sobre `1e60207`)

Fecha: 2026-12-18
Versión revisada: `1e60207` (rama `feat/motor-reglas`, worktree `motor-18`)
Base de prueba: `postgres://tracker:tracker@127.0.0.1:5433/tracker_dev_18` · Playwright: `E2E_PUERTO=4183`

**VEREDICTO FINAL: APROBADO**

### Evidencia completa

- **`./init.sh` completo sobre `3a592ba`** (corrida de agy): **VERDE** (código de salida `0`), con contrato OpenAPI regenerado y `specs/motor-reglas/traceability.md` cerrado en `approved` (R1–R26).
- **Focalizadas verificadas por el líder**: `convivencia_escritura` **2/2**, `importaciones_paridad` **3/3**, `lectura_openapi` **8/8**, `DialogoAvisoOperador.test.tsx` **11/11** y `scripts/format --check` **OK**.
- **La corrección de oc4** (`1e60207`): las expectativas e2e heredadas de `inicio.spec.ts`, `despacho.spec.ts` y `viajes.spec.ts` ahora esperan el panel del motor (R20), el 6.º KPI «En riesgo» y el filtro «En riesgo» (R16); su Playwright completo dio **544 passed, 0 failed**.
- **Playwright completo de esta verificación independiente** (`E2E_PUERTO=4183 pnpm --dir web test:e2e`, sobre `1e60207`): **VERDE** (exit `0`, 12.2 min: **544 passed, 0 failed, 72 skipped**), el mismo conteo que la corrida de oc4. Las capturas regeneradas se restauraron con `git restore 'progress/**/*.png'`.
- La revisión de la API de la parte 1 quedó asentada en `progress/motor-reglas/review-motor-api.md`: **aprobada**, con observaciones menores no bloqueantes (alertas de reglas desactivadas, normalización de lugar en `citas_empalmadas`, `NULL` silencioso de `tracker_publicar_aviso_de_accion` para la parte 2, trazabilidad que venía en pendiente, `GRANT UPDATE` amplio a `tracker_app`).

El único hallazgo bloqueante de la cuarta corrida (expectativas e2e heredadas) quedó corregido en `1e60207` y confirmado verde por dos corridas completas e independientes. No quedan hallazgos abiertos de esta revisión.

---

## Cuarta corrida (sobre `3a592ba`, reescrita con evidencia de esta corrida)

Fecha: 2026-12-18
Versión revisada: `3a592ba` (rama `feat/motor-reglas`, worktree `motor-18`; esta sección se reescribió sobre la corrida ejecutada aquí, no sobre la copia anterior)
Base de prueba: `postgres://tracker:tracker@127.0.0.1:5433/tracker_dev_18` · Playwright: `E2E_PUERTO=4183`

**Veredicto: CAMBIOS**

El init completo sobre `3a592ba` terminó en verde (corrida de agy) y las focalizadas que verificó el líder en shell normal también, pero **el Playwright completo de esta corrida falló en 21 pruebas** de `inicio.spec.ts`, `despacho.spec.ts` y `viajes.spec.ts`: esas pruebas e2e heredadas siguen esperando los textos y conteos anteriores al panel del motor (R20), al 6.º KPI «En riesgo» y al filtro «En riesgo» (R16).

### Evidencia de esta cuarta corrida

- **`./init.sh` completo sobre `3a592ba`** (corrida de agy): **VERDE** (código de salida `0`), con el contrato OpenAPI regenerado y `specs/motor-reglas/traceability.md` cerrado en `approved`.
- **Focalizadas verificadas por el líder en shell normal**: `convivencia_escritura` **2/2**, `importaciones_paridad` **3/3**, `lectura_openapi` **8/8**, `DialogoAvisoOperador.test.tsx` **11/11** y `scripts/format --check` **OK**.
- **Playwright completo de esta corrida** (`E2E_PUERTO=4183 pnpm --dir web test:e2e`, 16.7 min): **FALLÓ** (exit `1`: **523 passed, 21 failed, 72 skipped**). Los 21 fallos, con nombre:
  - `web/e2e/despacho.spec.ts:152` (4 anchos: `1440`, `1024`, `768`, `390`; «R3 R4 R5 R6 R14 R15: cola, resumen, turno y acciones en cada ancho, contraste AA»): espera el texto provisional `"No hay acciones propuestas todavía. Las sugerencias automáticas llegarán con el motor de reglas."`, reemplazado por `PanelReglas` (R20).
  - `web/e2e/despacho.spec.ts:278` (4 anchos; «R4: filtros de la cola conservan cliente, fechas y búsqueda del enlace») y `web/e2e/viajes.spec.ts:101` (4 anchos; «R7: los siete filtros…»): esperan 7 filtros en `button[aria-pressed]` y reciben 8 al añadirse `"En riesgo"` (R16).
  - `web/e2e/inicio.spec.ts:24` (4 anchos; «R20: estructura del Inicio») y `:111` (solo `390` px; «R18: responsive»): esperan la región `"Resumen de hoy"`, reemplazada por `PanelReglas` (R20).
  - `web/e2e/inicio.spec.ts:148` (4 anchos; «R19: teclado y objetivos»): espera `5` botones en `Indicadores de hoy` y recibe `6` por el KPI `"En riesgo"` (R16).
  - Capturas regeneradas por la corrida restauradas después con `git restore 'progress/**/*.png'` (el árbol quedó limpio salvo este archivo).

### Único hallazgo bloqueante pendiente

1. **Pruebas e2e existentes desactualizadas tras el cambio de UI (`despacho.spec.ts`, `inicio.spec.ts`, `viajes.spec.ts`):**
   - Actualizar sus expectativas al panel del motor (R20), al 6.º KPI «En riesgo» (R16) y al filtro «En riesgo» (R16), documentando el motivo de cada cambio de expectativa en `progress/impl_motor-reglas.md` como pide `specs/motor-reglas/requirements.md` §Entregables, y volver a correr `pnpm --dir web test:e2e` hasta obtener `0 failed`.

---

## Tercera corrida (sobre `bc1d5de` / `cf52315`)

Fecha: 2026-12-18
Versión revisada: `bc1d5de` (confirmado también sobre `cf52315`, rama `feat/motor-reglas`, worktree `motor-18`)
Base de prueba: `postgres://tracker:tracker@127.0.0.1:5433/tracker_dev_18` · Playwright: `E2E_PUERTO=4183`

**Veredicto: CAMBIOS**

Quedaron resueltos todos los hallazgos de la primera y segunda corrida (`Parte 2` completa en `casos/reglas/`, rutas definitivas, `en_riesgo`, SSE real y R19 en `9033bb9`+`eac388d`, `convivencia_escritura` 2/2, `esquema_paridad` 23/23, `DialogoAvisoOperador.test.tsx` 11/11, formato en `db/migrations/README.md`, `docs/architecture.md` y trazabilidad R1–R26 en `3ff911d`), pero `./init.sh` completo falló en el contrato OpenAPI porque tras `9033bb9` no se regeneró `web/src/lib/api/openapi.json` ni `web/src/lib/api/tipos.ts` (`pnpm generar:api` en `web/`).

### Evidencia de esta tercera corrida

- **`./init.sh` completo** (`DATABASE_URL="postgres://tracker:tracker@127.0.0.1:5433/tracker_dev_18" CARGO_BUILD_JOBS=4 ./init.sh`, salida de `3441`): **FALLÓ** (exit `101`, 36m26s):
  - `cargo build` + `vite build`: verde.
  - `auth_rls`: **16 passed, 0 failed**.
  - `convivencia_escritura`: **2 passed, 0 failed** (reconfirmado sobre `cf52315`).
  - `entorno_dev`: **7 passed, 0 failed**.
  - `esquema_paridad`: **23 passed, 0 failed**.
  - `importaciones_paridad`: **2 passed, 1 failed** (`r41_contrato_coincide_con_lo_publicado`: el esquema OpenAPI emitido por la API difiere de `web/src/lib/api/openapi.json`).
- **Confirmación focalizada sobre `cf52315` (`HEAD`)**:
  - `cargo test --test convivencia_escritura --test lectura_openapi`: `convivencia_escritura` **2 passed, 0 failed**; `lectura_openapi` **7 passed, 1 failed** (`r27_el_contrato_de_la_web_esta_al_dia`: `ejecuta pnpm generar:api en web/`).
  - `pnpm --dir web test DialogoAvisoOperador.test.tsx`: **11 passed, 0 failed** (y suite completa Vitest: **114 passed, 0 failed**, **1231 passed, 0 failed** en 58.25s).
  - `bash scripts/format --check`: verde (`OK formato al día`; `oxfmt` 648, `rustfmt` 358, `shfmt` 2).
- **Suites de la feature (`reglas_*`)**: **28 passed, 0 failed** (`reglas_acciones`: 6, `reglas_aislamiento`: 6, `reglas_evaluacion`: 6, `reglas_rutas`: 6, `reglas_sse`: 4).
- **Playwright focalizado (`E2E_PUERTO=4183 pnpm --dir web test:e2e e2e/motor-reglas.spec.ts`)**: **8 passed, 0 failed** (17.0s). Capturas restauradas con `git restore`.
- **Lint / Typecheck / Stack / Auditoría**: `cargo clippy --all-targets -- -D warnings`, `oxlint --deny-warnings` (`0 warnings, 0 errors` en 350 archivos), `tsc --noEmit`, `bash scripts/stack-check` y `bash scripts/audit-deps` (`0` vulnerabilidades sobre `high`) en verde.

### Único hallazgo bloqueante pendiente

1. **Contrato OpenAPI/TS desactualizado (`C9`, `R1`–`R3`, `R9`–`R17`):**
   - `9033bb9` actualizó rutas y parámetros en Rust (incluido `en_riesgo` en `GET /api/v2/viajes`) sin ejecutar `pnpm generar:api` en `web/`, por lo que fallan `importaciones_paridad::r41_contrato_coincide_con_lo_publicado` y `lectura_openapi::r27_el_contrato_de_la_web_esta_al_dia`.
   - Acción requerida: ejecutar `pnpm --dir web generar:api`, verificar `tsc --noEmit` + `./init.sh` completo en verde (incluyendo todas las suites posteriores a `importaciones_paridad`) y revisar que `specs/motor-reglas/traceability.md` pase de `status: draft` a `status: approved` si corresponde al cierre.

---

## Segunda corrida (sobre `ec68e2e`)

Fecha: 2026-12-18
Versión revisada: `ec68e2e` (`feat/motor-reglas`, worktree `motor-18`)
Base de prueba: `postgres://tracker:tracker@127.0.0.1:5433/tracker_dev_18` · Playwright: `E2E_PUERTO=4183`

**Veredicto: CAMBIOS**

El arreglo de `ec68e2e` (`EscrituraNativa` antes del cuerpo en `acciones.rs` y `reglas.rs`) sí resolvió `convivencia_escritura`, pero `./init.sh` volvió a fallar más adelante en `esquema_paridad`, y siguen pendientes los bloqueantes del resto de la feature (Parte 2 de la API, Vitest `DialogoAvisoOperador.test.tsx`, formato en `db/migrations/README.md`, `traceability.md` y `docs/architecture.md`).

### Evidencia de esta segunda corrida

- **`./init.sh` completo** (`DATABASE_URL="postgres://tracker:tracker@127.0.0.1:5433/tracker_dev_18" CARGO_BUILD_JOBS=4 ./init.sh`): **FALLÓ** (exit `101`, 28m16s):
  - `convivencia_escritura`: **2 passed, 0 failed** (`r12_todas_las_escrituras_de_openapi_rechazan_sin_tocar_filas` ahora en verde).
  - `esquema_paridad`: **17 passed, 6 failed** (`r1_las_migraciones_crean_las_mismas_tablas_que_01_schema`, `r1_cada_tabla_tiene_las_mismas_columnas`, `r1_las_mismas_claves_primarias`, `r1_las_mismas_claves_foraneas_con_su_on_delete`, `r1_las_mismas_claves_unicas_e_indices_con_su_nombre`, `r7_las_columnas_unicas_o_buscadas_por_texto_usan_ci_ai`): `0019_motor_reglas.sql` agregó `reglas`, `alertas` y `acciones_propuestas` sin registrarlas como tablas nativas en `api/tests/esquema_paridad.rs` (ni resolver `alertas.alcance` / `reglas.clave` en `r7`).
- **Siguen abiertos respecto a `bc09cf1`** (`ec68e2e` solo tocó `api/src/routes/acciones.rs` y `api/src/routes/reglas.rs`):
  1. Parte 2 de la API sin implementar (manejadores provisionales con `AppError::Interno`, sin `casos/reglas/`, sin `en_riesgo` en `GET /api/v2/viajes`, sin SSE real ni R19, sin `reglas_rutas.rs`/`reglas_acciones.rs`/`reglas_sse.rs`).
  2. Vitest (`DialogoAvisoOperador.test.tsx`: 3 fallos en `R11: DialogoAvisoOperador`).
  3. `bash scripts/format --check`: `db/migrations/README.md` sin formato en `oxfmt`.
  4. `specs/motor-reglas/traceability.md` sigue en `draft` con `R1`–`R26` en `pendiente` (C5).
  5. `docs/architecture.md` sin actualizar.

---

## Primera corrida (sobre `bc09cf1`)

Fecha: 2026-12-18
Versión revisada: `bc09cf1` (`feat/motor-reglas`, worktree `motor-18`)
Base de prueba: `postgres://tracker:tracker@127.0.0.1:5433/tracker_dev_18` · Playwright: `E2E_PUERTO=4183`
Plan seguido: `progress/motor-reglas/review-plan.md` y `progress/motor-reglas/bloqueos-resueltos.md`

**Veredicto: CAMBIOS**

La Parte 1 de la API (`0019_motor_reglas.sql`, `domain/reglas/`, job `evaluar_reglas`, aislamiento RLS) y la interfaz web (Partes 3 y 4) avanzaron y pasan sus pruebas focalizadas, pero la feature **no está completa ni pasa `./init.sh`**: falta implementar la Parte 2 de la API (rutas definitivas, `casos/reglas/`, `en_riesgo` en viajes, SSE real y R19), Vitest falla en 3 pruebas de `DialogoAvisoOperador.test.tsx`, `./init.sh` falla en `convivencia_escritura`, `scripts/format --check` falla en `db/migrations/README.md` y `specs/motor-reglas/traceability.md` sigue en `pendiente`.

---

## Evidencia ejecutada

- **`./init.sh` completo** (`DATABASE_URL="postgres://tracker:tracker@127.0.0.1:5433/tracker_dev_18" CARGO_BUILD_JOBS=4 ./init.sh`): **FALLÓ** (exit `101`, 38m21s):
  - `cargo build` + `vite build`: verde.
  - `cargo test`: abortó en `convivencia_escritura::r12_todas_las_escrituras_de_openapi_rechazan_sin_tocar_filas` (`PATCH /api/v2/acciones/1, usuario 1`: devolvió `(422, Null)` en lugar de `(503, solo_lectura)`).
- **Suites Rust focalizadas** (`cargo test --test reglas_evaluacion --test reglas_aislamiento --test entorno_dev`): **19 passed, 0 failed** (`entorno_dev`: 7/7, `reglas_aislamiento`: 6/6, `reglas_evaluacion`: 6/6).
- **Vitest completo (`pnpm --dir web test`)**: **FALLÓ** (exit `1`, 69.13s): **113 passed, 1 failed (114 files)**; **1228 passed, 3 failed (1231 tests)**. Las 3 fallas están en `web/src/lib/ui/DialogoAvisoOperador.test.tsx` (`Unable to find a label with the text of: Mensaje para el operador`).
- **Playwright focalizado (`E2E_PUERTO=4183 pnpm --dir web test:e2e e2e/motor-reglas.spec.ts`)**: **8 passed, 0 failed** (25.7s). Capturas restauradas tras la corrida con `git restore`.
- **Lint / Typecheck / Stack / Auditoría / Formato**:
  - `cargo clippy --all-targets -- -D warnings`: verde.
  - `oxlint --deny-warnings`: `0 warnings, 0 errors` (350 archivos).
  - `tsc --noEmit`: verde.
  - `bash scripts/stack-check`: verde (`OK higiene del stack sin avisos`).
  - `bash scripts/audit-deps`: verde (`0` vulnerabilidades sobre `high` en `Cargo.lock` y `pnpm-lock.yaml`; `composer` no instalado).
  - `bash scripts/format --check`: **FALLÓ** (`oxfmt`: `db/migrations/README.md` sin formato; `rustfmt` 347 archivos y `shfmt` 2 archivos OK).

---

## Hallazgos bloqueantes (impiden aprobar)

1. **Parte 2 de la API sin implementar (`R1`–`R3`, `R9`–`R17`, `R19`):**
   - `api/src/routes/{reglas,alertas,acciones,eventos}.rs` siguen siendo los manejadores provisionales de la Parte 1 que devuelven `Err(AppError::Interno)` (como también anota `progress/impl_motor-reglas.md`).
   - En `api/src/casos/reglas/` solo existe `evaluar_reglas.rs`; faltan `listar_acciones`, `listar_alertas`, `resumen_alertas`, `aprobar_accion`, `editar_accion`, `descartar_accion` y `actualizar_regla`.
   - Falta el parámetro aditivo `en_riesgo` en `api/src/domain/viajes.rs` y `api/src/routes/viajes.rs` (`GET /api/v2/viajes?en_riesgo=true/false`, R11/R16).
   - Falta el flujo SSE real en `GET /api/v2/eventos` (R17: latido cada 15 s, revalidación de sesión/rol, rechazo de credenciales en URL con 400) y la emisión de `planificacion` tras el commit del detector de notificaciones (R19).
   - Faltan las suites `api/tests/reglas_rutas.rs`, `reglas_acciones.rs` y `reglas_sse.rs`.
2. **Falla de `./init.sh` en `convivencia_escritura` (`R3`, `R25`):**
   - `r12_todas_las_escrituras_de_openapi_rechazan_sin_tocar_filas` falló sobre `bc09cf1` porque las rutas provisionales de `acciones.rs` y `reglas.rs` no tenían `EscrituraNativa` antes del cuerpo (`PATCH /api/v2/acciones/1` respondió `422` en lugar de `503 solo_lectura`). *(Nota: durante la revisión aparecieron cambios sin commitear en `api/src/routes/acciones.rs` y `api/src/routes/reglas.rs` añadiendo `_escritura: EscrituraNativa`, que no forman parte de `bc09cf1`).*
3. **Falla en Vitest (`web/src/lib/ui/DialogoAvisoOperador.test.tsx`):**
   - 3 pruebas del bloque `R11: DialogoAvisoOperador` fallan al no encontrar la etiqueta `"Mensaje para el operador"`. Debe quedar `0 failed` en la suite completa de Vitest.
4. **Trazabilidad incompleta (C5):**
   - `specs/motor-reglas/traceability.md` tiene `status: draft` y todas las filas `R1`–`R26` en `pendiente`.
5. **Formato (C10) y entregables documentales:**
   - `bash scripts/format --check` falla en `db/migrations/README.md` (`oxfmt`).
   - `docs/architecture.md` aún no documenta `domain/reglas/`, `casos/reglas/`, `routes/{reglas,alertas,acciones,eventos}.rs`, `db/reglas.rs`, `crate::db::alertas`, el job en `main.rs` ni el canal SSE en `AppState`.

---

## Checklist C1–C11 (resumen)

- [x] **C1** Estructura base del arnés presente; [ ] `./init.sh` verde (falló).
- [x] **C2** Estado coherente (`motor-reglas` en `in_progress`).
- [ ] **C3** Arquitectura: Parte 1 cumple (`domain/reglas/` puro, `crate::db::alertas`, `0019_motor_reglas.sql`), falta `casos/reglas/` y rutas definitivas de Parte 2.
- [ ] **C4/C5** TDD y trazabilidad: `R4`–`R8`, `R26` (API) y `R8`, `R16`, `R18`, `R20`–`R24` (web) tienen pruebas; faltan pruebas de Parte 2 y llenar `specs/motor-reglas/traceability.md`.
- [x] **C6** `specs/motor-reglas/requirements.md` aprobado (`2026-12-16`).
- [x] **C7** `PanelOperativo` reemplazado y sondeo 30 s de planificaciones retirado en `notificaciones.ts` sin tocar mensajes de 23.
- [ ] **C8** Seguridad: `audit-deps`, `0019` (`tracker_servicio` + `tracker_publicar_aviso_de_accion` + RLS) y `docs/security.md` bien en Parte 1; falta cierre de extractores/SSE/aprobar de Parte 2.
- [ ] **C9** `stack-check` verde y `Cargo.toml` con `tokio`/`tokio-stream` (`sync`); falta `docs/architecture.md` y `en_riesgo` en API.
- [ ] **C10** `oxfmt` falla en `db/migrations/README.md`.
- [x] **C11** Playwright `motor-reglas.spec.ts` (8/8) verifica estructura, 44 px, axe y capturas `motor-1440.png` / `motor-390.png` (el puente con `mapa-en-vivo` (20) queda pendiente de fusión con la 20).

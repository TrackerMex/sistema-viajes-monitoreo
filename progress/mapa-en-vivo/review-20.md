# Revisión de código y `./init.sh` — `mapa-en-vivo` (commits `8879ad0`, `653c3bd`, `109878f` y `aedcca0`)

Fecha: 2026-12-17  
Alcance: revisión estática de código (`8879ad0`, `653c3bd`), verificación focal de `convivencia_escritura` (`109878f`) y corridas de `./init.sh` en el worktree `mapa-20` (última sobre `aedcca0`) contra `specs/mapa-en-vivo/`. No se modificó ni commiteó código.

**Veredicto final: APROBADO** (`./init.sh` completo sobre `aedcca0` con `PATH` normal terminó con salida `0` en `39m31s`: dependencias, build, `cargo test`, Vitest `110/110` (`1133/1133`), `clippy` + `oxlint`, formato, `tsc --noEmit` y auditoría de dependencias en verde; quedan las 2 notas menores informativas que no bloquean).

---

## Qué se verificó

### 1. Migración `db/migrations/0022_gps_equipos.sql` (R2)
- **Tabla `gps_equipos`:** clave primaria `identificador` normalizada (`lower(btrim(identificador))`, 1–100 caracteres), `confirmado_por` acotado (1–100), `confirmado_at` con `now()`, y sin FK a `unidades` para permitir que `tracker-api gps lista` reporte `unidad inexistente` si la unidad se borra después.
- **Aislamiento y RLS:** `ALTER TABLE gps_equipos ENABLE ROW LEVEL SECURITY` y `REVOKE ALL ON gps_equipos FROM PUBLIC, tracker_app, tracker_servicio`. Ningún rol de sesión ni el receptor HTTP pueden leer o escribir la tabla directamente.
- **`tracker_registrar_posicion`:** `SECURITY DEFINER` con `SET search_path = pg_catalog, public, pg_temp`. Aplica la precedencia esperada:
  1. Equipo confirmado en `gps_equipos`, solo para `p_ts >= date_trunc('second', equipo.confirmado_at)` y siempre que unidad y cliente sigan activos.
  2. Si no está confirmado, verifica si aparece declarado en `unidades.equipos` (separado por `[,;/|\n]`) y devuelve `'sin_unidad'` sin caer a `economico` (impide que un cliente declare el equipo de otro como propio).
  3. Solo si no está confirmado ni declarado empareja por `economico COLLATE ci_ai` entre unidades y clientes activos, devolviendo `'ambigua'` si hay más de una coincidencia.
- **Auditoría:** `ck_bitacora_eventos_gps_equipo` restringe `entidad = 'gps_equipo'` a `gps_equipo_vinculado` / `gps_equipo_desvinculado`, exige `cliente_id`, `viaje_id`, `folio`, `tramo_numero`, `motivo` y `regla_proponente` en `NULL`, limita `antes`/`despues` a `{"equipo", "economico"}` y garantiza presencia exclusiva según la acción. Sin política de `INSERT` para `tracker_app`.

### 2. CLI `tracker-api gps` (`api/src/cli/gps.rs`, `api/src/cli/mod.rs`, `api/src/main.rs`)
- **Validación previa de argumentos:** `leer_argumentos` valida subcomandos (`lista`, `vincular`, `desvincular`), opciones obligatorias sin duplicados, longitudes (1–100), ausencia de caracteres de control y `unidad_id > 0` antes de leer el entorno o abrir conexión (código `1` sin filtrar `DATABASE_URL`).
- **Fase y concurrencia:** `vincular` y `desvincular` toman `pg_try_advisory_xact_lock_shared(CLAVE_FASE)` (código `4` si hay cambio de fase en curso), exigen `capacidad_escritura.encendida` (código `5` en solo lectura) y serializan por equipo con `pg_advisory_xact_lock(hashtextextended('gps_equipo:' || $1, 0))`.
- **Reglas de negocio:** `vincular` exige unidad y cliente activos (`unidad_vista`), es idempotente si el equipo ya pertenece a la misma unidad (sin duplicar evento) y rechaza moverlo si pertenece a otra unidad sin desvincularlo antes (código `2`). Inserta en `gps_equipos` y `bitacora_eventos` dentro de la misma transacción. `lista` reporta `activa`, `unidad dada de baja`, `cliente inactivo` y `unidad inexistente`.

### 3. Dominio, pruebas y trazabilidad
- **`api/src/domain/gps.rs`:** `ReporteGps::validar` rechaza `(0.0, 0.0)` (y `(-0.0, 0.0)`) devolviendo `ErrorReporteGps::Latitud`, manteniendo válidos el ecuador y el meridiano por separado.
- **Pruebas (`api/tests/gps_equipos.rs`, `api/tests/mapa_gps.rs`, `api/tests/mapa_funciones.rs`):** cubren normalización, idempotencia, bloqueo de traslado sin desvincular, concurrencia de dos operadores, unidades/clientes inactivos o inexistentes, fase apagada y bloqueo en curso, argumentos inválidos, RLS/permisos denegados a `tracker_app` y `tracker_servicio`, restricciones de `bitacora_eventos`, precedencia frente a `unidades.equipos`, ventana temporal desde `confirmado_at` y rechazo de `(0, 0)`.
- **Documentación y trazabilidad (`653c3bd`):** `specs/mapa-en-vivo/design.md`, `db/migrations/README.md` y `specs/mapa-en-vivo/traceability.md` reflejan los cambios y pruebas de `8879ad0`.

---

## Hallazgo bloqueante (`./init.sh`)

**1. Bloqueante · `api/tests/convivencia_escritura.rs:249`.** `r12_todas_las_escrituras_de_openapi_rechazan_sin_tocar_filas` falla con `POST /api/v2/gps/ingesta`.

- **Evidencia:** corrida de `DATABASE_URL=postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20 CARGO_BUILD_JOBS=4 E2E_PUERTO=4188 ./init.sh` (duración `1h8m43s`, salida `101`):
  ```text
  thread 'r12_todas_las_escrituras_de_openapi_rechazan_sin_tocar_filas' panicked at tests/convivencia_escritura.rs:249:21:
  assertion `left == right` failed: POST /api/v2/gps/ingesta, usuario 1
    left: (401, Object {"error": Object {"code": String("gps_no_autorizado"), "message": String("El secreto del receptor de GPS falta o no es correcto.")}})
   right: (503, Object {"error": Object {"code": String("solo_lectura"), "message": String("La aplicación está en modo de solo lectura.")}})
  ```
- **Causa:** `r12_todas_las_escrituras_de_openapi_rechazan_sin_tocar_filas` recorre todas las rutas de escritura de `/api/v2/openapi.json` esperando `403 sin_permiso` o `503 solo_lectura`. Sin embargo, `POST /api/v2/gps/ingesta` (R2 de `mapa-en-vivo`) corre siempre sin `EscrituraNativa` y exige el secreto del proveedor (`401 gps_no_autorizado`).
- **Corrección sugerida:** contemplar `POST /api/v2/gps/ingesta` en `convivencia_escritura.rs` (como excepción esperada con `401 gps_no_autorizado` y sin filas modificadas).
- **Verificación focal tras `109878f` (corregido):** `DATABASE_URL=postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20 CARGO_BUILD_JOBS=4 cargo test --locked --manifest-path api/Cargo.toml --test convivencia_escritura` terminó con salida `0` en `4.61 s` (`2 passed; 0 failed`):
  - `r12_sesion_rol_fase_json_y_relectura_antes_de_escribir ... ok`
  - `r12_todas_las_escrituras_de_openapi_rechazan_sin_tocar_filas ... ok`
  Queda pendiente repetir `./init.sh` completo para emitir la aprobación final.

## Resultado de `./init.sh`

Comando: `DATABASE_URL=postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20 CARGO_BUILD_JOBS=4 E2E_PUERTO=4188 ./init.sh` (sin recrear contenedores de `compose.dev.yml`).

| Paso | Resultado | Detalle |
|---|---|---|
| Dependencias y gates del harness | Pasa | `pnpm install --frozen-lockfile`, coherencia del harness, stack y formato de spec |
| Build (`cargo build` + `pnpm --dir web build`) | Pasa | Exitoso en 41 s |
| `cargo test` | **Falla (101)** | Pasaron `administracion_*`, `auth_*`, `bitacora_*`, `clerk_*`, `config` y `convivencia_comandos`; falló `convivencia_escritura.rs::r12_todas_las_escrituras_de_openapi_rechazan_sin_tocar_filas` (1/2) y detuvo la corrida |
| `pnpm --dir web test`, lint, typecheck, formato y auditoría | No ejecutados | Detenidos por el fallo previo de `cargo test` |

### Segunda corrida de `./init.sh` (sobre `109878f`)

Comando: `DATABASE_URL=postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20 CARGO_BUILD_JOBS=4 E2E_PUERTO=4188 ./init.sh` (duración `2m22s`, salida `101`, sin recrear contenedores).

- **Qué pasó:** dependencias, coherencia del harness, build y las suites de `cargo test` previas a `entorno_dev` (`120` unitarias de `lib`, `accesos_cli`, `administracion_*`, `auth_*`, `bitacora_*`, `clerk_*`, `config`, `convivencia_*`, etc.) pasaron.
- **Fallo en `tests/entorno_dev.rs` (`6 passed; 1 failed`):**
  ```text
  failures:
      r8_postgres_es_18_con_postgis_3_7_y_las_migraciones_de_db_migrations
  ```
  `tracker_dev_20` en `127.0.0.1:5437` tiene aplicadas en `_sqlx_migrations` las migraciones `1..16` y `21`, pero falta la `22` (`0022_gps_equipos.sql`) que sí está en `db/migrations/`.
- **Resto de `./init.sh` (`pnpm --dir web test`, lint, typecheck, formato y auditoría):** no se ejecutaron por la salida `101` de `cargo test`.
- **Cómo destrabarlo:** aplicar `0022_gps_equipos.sql` en `tracker_dev_20` (`127.0.0.1:5437`) y repetir `./init.sh`.

### Tercera corrida de `./init.sh` (tras aplicar `0022_gps_equipos.sql` en `tracker_dev_20`)

1. Se aplicó `db/migrations/0022_gps_equipos.sql` y su registro en `_sqlx_migrations` (versión `22`) en `tracker_dev_20` (`127.0.0.1:5437`) sin tocar contenedores.
2. Se corrió `DATABASE_URL=postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20 CARGO_BUILD_JOBS=4 E2E_PUERTO=4188 ./init.sh` (duración `3m17s`, salida `101`):
   - Pasaron dependencias, coherencia del harness, build, las suites previas de `cargo test` (incluyendo `enlaces_fase`, `enlaces_limite`, `enlaces_publico`, `enlaces_validacion`) y `entorno_dev::r8_postgres_es_18_con_postgis_3_7_y_las_migraciones_de_db_migrations`.
   - **Fallo en `tests/entorno_dev.rs:121` (`6 passed; 1 failed`):**
     ```text
     thread 'r8_compose_reporta_sanas_db_y_legacy_db' panicked at tests/entorno_dev.rs:121:9:
     db no está sano según su healthcheck. docker compose ps:
     db unhealthy
     legacy-db healthy
     ```
   - `pnpm --dir web test`, lint, typecheck, formato y auditoría no se ejecutaron por la salida `101` de `cargo test`.
   - **Causa:** el contenedor `db` del proyecto `compose.dev.yml` está `unhealthy` (sin `0022` aplicada en ese contenedor, que no se tocó por la restricción de no modificar contenedores).

### Cuarta corrida de `./init.sh` (sobre `109878f`, con `tracker_dev_20` y `tracker-db-1` al día)

Comando: `DATABASE_URL=postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20 CARGO_BUILD_JOBS=4 E2E_PUERTO=4188 ./init.sh` (duración `5m53s`, salida `101`, sin recrear contenedores).

- **Qué pasó:** dependencias, coherencia del harness, build, las suites previas de `cargo test` (incluyendo `convivencia_escritura`, `enlaces_*` y las `7/7` de `entorno_dev`) pasaron.
- **Fallo en `tests/esquema_paridad.rs` (`18 passed; 5 failed`):**
  ```text
  failures:
      r1_cada_tabla_tiene_las_mismas_columnas
      r1_las_migraciones_crean_las_mismas_tablas_que_01_schema
      r1_las_mismas_claves_primarias
      r3_cada_updated_at_con_on_update_en_mariadb_tiene_su_trigger
      r7_las_columnas_unicas_o_buscadas_por_texto_usan_ci_ai
  ```
- **Causas exactas:**
  1. `api/tests/comun/mod.rs` (L55–63) excluye `ubicaciones` y `posiciones_gps`, pero no incluye `gps_equipos` (de `0022_gps_equipos.sql`), provocando las 4 fallas de `r1_*` y `r7_*`.
  2. `api/tests/esquema_paridad.rs:677–682` (`r3_cada_updated_at_con_on_update_en_mariadb_tiene_su_trigger`) no filtra tablas nativas en `tablas_con_tocar_updated_at(&pool)`, reportando `ubicaciones` (de `0021_mapa_en_vivo.sql`).
- **Resto de `./init.sh` (`pnpm --dir web test`, lint, typecheck, formato y auditoría):** no se ejecutaron por la salida `101` de `cargo test`.

### Quinta corrida de `./init.sh` (sobre `aedcca0`)

Comando: `DATABASE_URL=postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20 CARGO_BUILD_JOBS=4 E2E_PUERTO=4188 ./init.sh` (duración `18m22s`, salida `101`, sin recrear contenedores).

- **Qué pasó:** dependencias, coherencia del harness, build y las suites de `cargo test` previas a `entorno_dev` (incluyendo `convivencia_escritura` y `enlaces_*`) y `entorno_dev::r8_postgres_es_18_con_postgis_3_7_y_las_migraciones_de_db_migrations` pasaron.
- **Fallo en `tests/entorno_dev.rs:121` (`6 passed; 1 failed`):**
  ```text
  thread 'r8_compose_reporta_sanas_db_y_legacy_db' panicked at tests/entorno_dev.rs:121:9:
  db no está sano según su healthcheck. docker compose ps:
  db unhealthy
  legacy-db healthy
  ```
- **Nota:** `docker compose ps` desde el worktree `mapa-20` consulta el contenedor `db` del proyecto compose del worktree (`tracker-local-5f4a5957091b61dbaeef-db-1`, que sigue `unhealthy`), distinto de `tracker-db-1`.
- **Resto de `./init.sh` (`esquema_paridad`, `pnpm --dir web test`, lint, typecheck, formato y auditoría):** no se ejecutaron por la salida `101` en `entorno_dev`.

### Sexta corrida de `./init.sh` (sobre `aedcca0`, con `tracker-db-1` healthy)

Comando: `DATABASE_URL=postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20 CARGO_BUILD_JOBS=4 E2E_PUERTO=4188 ./init.sh` (duración `2m34s`, salida `101`).

- **Qué pasó:** dependencias, coherencia del harness, build y las suites `lib`, `accesos_cli`, `administracion_*`, `auth_*` y `bitacora_global` pasaron.
- **Fallo en `tests/calidad.rs:506` (`25 passed; 1 failed`):**
  ```text
  thread 'ci_cargo_deny_bloquea_si_encuentra_algo' (916108) panicked at tests/calidad.rs:506:5:
  assertion failed: falsos.llamadas().contains("cargo deny --manifest-path api/Cargo.toml")
  ```
- **Resto de `./init.sh` (suites posteriores a `calidad.rs`, `pnpm --dir web test`, lint, typecheck, formato y auditoría):** no se ejecutaron por la salida `101` de `cargo test`.

### Séptima corrida de `./init.sh` (sobre `aedcca0`, con `PATH` de shell normal)

Comando: `bash -lc 'export PATH="$HOME/.local/share/pnpm/bin:$HOME/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin" && which cargo && which pnpm && cd "/home/pakotako/Escritorio/bitacora y planificador/.claude/worktrees/mapa-20" && DATABASE_URL=postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20 CARGO_BUILD_JOBS=4 E2E_PUERTO=4188 ./init.sh'` (duración `39m31s`, **salida `0`**).

| Paso | Resultado | Detalle |
|---|---|---|
| Dependencias y gates del harness | Pasa (16 s) | `pnpm install --frozen-lockfile`, coherencia del harness, stack y `STATUS.md` |
| Build (`cargo build` + `vite build`) | Pasa | Sin errores |
| `cargo test` + Vitest | Pasa (2233 s) | Todas las suites de `cargo test` (incluidas `calidad`, `entorno_dev`, `esquema_paridad`, `gps_equipos`, `convivencia_escritura`, `mapa_*`, `enlaces_*`) y Vitest `110` archivos / `1133` pruebas |
| Lint (`clippy` + `oxlint`) | Pasa | `0 warnings and 0 errors` |
| Formato (`scripts/format --check`) | Pasa | `oxfmt` (621), `rustfmt` (285), `shfmt` (2) |
| Typecheck (`tsc --noEmit`) | Pasa | Sin errores |
| Auditoría (`cargo audit` + `pnpm audit`) | Pasa | Sin vulnerabilidades sobre el umbral |

---

## Notas menores (no bloquean)

1. **Defensa en profundidad para `(0, 0)` en SQL (`db/migrations/0022_gps_equipos.sql` L60):** `ReporteGps::validar` ya rechaza `(0.0, 0.0)` en el dominio antes de llegar a la base, pero `tracker_registrar_posicion` solo valida `abs(p_lat) > 90 OR abs(p_lng) > 180`. Si se quisiera la misma guarda ante llamadas SQL directas, bastaría añadir `OR (p_lat = 0 AND p_lng = 0)`.
2. **Consulta fuera de `tx` en `vincular` (`api/src/cli/gps.rs` L343–355):** tras hacer `tx.rollback().await`, consulta `cliente_actual` sobre `pool`. Funciona correctamente al haber cerrado `tx`, aunque leerlo sobre `&mut *tx` antes del rollback evitaría una segunda adquisición del pool.

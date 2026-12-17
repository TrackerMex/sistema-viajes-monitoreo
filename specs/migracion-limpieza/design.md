---
feature: "migracion-limpieza"
status: draft        # draft | approved
tags: [harness, spec]
---

# Diseño — [[migracion-limpieza]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Sigue `docs/stack.md` §6.5–§6.6 y `.claude/skills/harness-stack-skills/SKILL.md`.

## Decisiones técnicas

- **Respaldo verificado antes de cualquier borrado (R2):**
  - El procedimiento de limpieza exige: (1) `mysqldump` / `mariadb-dump --single-transaction --routines --triggers` sobre MariaDB congelada, (2) cálculo de SHA-256, (3) carga de prueba en un contenedor temporal de MariaDB comprobando conteos por tabla contra `migracion-corte`, y (4) etiqueta git anotada (`git tag -a pre-limpieza-legacy -m "..."`) antes de ejecutar `git rm` sobre `legacy/`.
- **Desacoplamiento de los tests de paridad (R5):** (enmienda técnica del leader, 2026-12-16)
  - Es la primera tarea de la feature y se hace en local, antes del corte. La siembra vive en `api/tests/comun/lectura.rs::escenario`: hoy carga el escenario en MariaDB (`BaseMaria`) y lo importa (`tracker_api::importador`); pasa a insertar los mismos datos con SQL directo en PostgreSQL. El escenario PostgreSQL vive en `api/tests/fixtures/paridad/`, junto a los JSON congelados.
  - Mientras existan las dos siembras, una prueba carga el escenario por las dos vías en dos bases y compara las tablas y filas que usan las pruebas de paridad: falla si difieren.
  - `api/tests/comun/mod.rs` deja de declarar `maria`, `importador` y `legacy`: hasta el corte los declara solo cada prueba que los usa, y después se retiran con ellas `comun/maria.rs`, `comun/importador.rs`, `comun/legacy.rs` y sus ayudantes. `comun/inventario.rs` se conserva: solo lee `docs/api-legacy.md`.
  - Se conservan `lectura_paridad.rs`, `notificaciones_paridad.rs`, `monitoreo_paridad.rs` y `monitoreo_escrituras_php.rs`: las cuatro usan el mismo escenario.
- **Limpieza de `Cargo.toml` y configuración (R4, R7):** (enmienda técnica del leader, 2026-12-16)
  - Se retira la feature `"mysql"` de `sqlx` en `api/Cargo.toml` (dejando solo `"postgres"`, `"runtime-tokio"`, `"macros"`, `"migrate"`), el módulo `api/src/importador/`, los subcomandos `importar`, `clerk importar` y `clerk sincronizar` de `api/src/cli/` y `main.rs` (se conservan `clerk invitar`, `vincular`, `reconciliar` y `correo` de la 14), el subcomando `refrescar` (`cli/refrescar.rs`, `casos/refrescar.rs`, `db/refresco.rs`), el vigía de refresco de `alertas.rs`, y `LEGACY_DATABASE_URL`/`LEGACY_ADMIN_DATABASE_URL` de `config.rs`, `.env.example`, `.cargo/config.toml`, `docs/conventions.md`, `docs/security.md` y `.github/workflows/harness.yml`.
  - `regex-automata` sale de `Cargo.toml` con `comun/legacy.rs`; `scripts/clerk-prueba-real` se retira con `clerk importar`.
  - `GET /api/v2/fase` conserva su forma: `ultimo_refresco` nulo y `atrasado` falso. En la migración nueva `0022_limpieza.sql` se sueltan las tablas del importador que ya nadie usa (`migration_map` solo la usa el importador; `importador_corridas`, el importador, `db/refresco.rs` y `tracker_ultimo_refresco()`), se redefine `tracker_ultimo_refresco()` para devolver nulo y se conserva `tocar_updated_at()` porque la usan los triggers de muchas tablas vivas de `0001_base.sql`. `0002_importador.sql` no se edita.
- **Volumen sintético para métricas finales (R6):**
  - Las métricas finales de `docs/stack.md` §6.3 («Al terminar») se miden en PostgreSQL antes de retirar `medir_lectura.rs` (y dejando `medir_lectura.rs` si se desea conservar un benchmark de PostgreSQL, o midiendo con él en el cierre).
  - El volumen sintético se genera en PostgreSQL antes de retirar el importador: hoy `db/dev/volumen/generar.sql` es una plantilla de MariaDB que ejecuta `scripts/volumen-sintetico`. Se prepara su equivalente PostgreSQL (o se importa el volumen existente con el importador antes de retirarlo) y el comando queda registrado en `docs/stack.md` §6.3 (enmienda técnica del leader, 2026-12-16).
- **Cierre de modo migración (R8):**
  - Actualiza `.claude/stack-profile.md` (`mode: normal`), verifica `scripts/skills-lock verify` y regenera `graphify-out/` y `docs/maps/` con `bash scripts/project-maps`.

## Huecos de API detectados

No aplica (feature de retiro y limpieza; no agrega ni consume nuevos endpoints de negocio).

## Archivos afectados

- **Eliminados:** `legacy/`, `.gitmodules`, `api/src/importador/`, `api/src/casos/refrescar.rs`, `api/src/cli/refrescar.rs`, `api/src/db/refresco.rs`, `api/src/casos/clerk/sincronizar_usuarios.rs`, `api/src/casos/clerk/importar_usuario.rs`, `compose.linea-base.yml`, `compose.fixtures.yml`, `compose.ensayo.yml`, `db/dev/produccion/`, `db/dev/volumen/` (si no se reescribe como generador PostgreSQL de R6), `scripts/{grabar-fixtures,grabar-fixtures.mjs,grabar-fixtures.test.mjs,linea-base-php,volumen-sintetico,estructura-produccion,ensayo-convivencia,clerk-prueba-real}`, `api/tests/{importador_*,esquema_paridad,produccion_esquema,produccion_volcado,legacy_inventario,legacy_grabacion,legacy_fotografias,convivencia_refresco}.rs`, `api/examples/medir_importador.rs`, `api/tests/comun/{maria,importador,legacy}.rs`, `api/tests/fixtures/{importador,produccion}/` (enmienda técnica del leader, 2026-12-16).
- **Creados:** `db/migrations/0022_limpieza.sql` (enmienda técnica del leader, 2026-12-16).
- **Modificados:** `api/Cargo.toml`, `api/Cargo.lock`, `api/src/{main,config,lib,alertas}.rs`, `api/src/cli/{mod,clerk}.rs`, `api/src/db/{mod,vinculos}.rs`, `api/src/domain/{mod,ciclo}.rs`, `api/src/casos/{mod,clerk/mod}.rs`, `compose.dev.yml`, `compose.local.yml`, `compose.produccion.yml`, `.cargo/config.toml`, `.env.example`, `.github/workflows/harness.yml`, `.gitleaks.toml`, `init.config.sh`, `api/tests/{lectura_paridad,notificaciones_paridad,monitoreo_paridad,monitoreo_escrituras_php,convivencia_comandos,entorno_dev,calidad,auth_rls,auth_usuario,clerk_cli}.rs`, `api/tests/comun/{mod,lectura}.rs`, `scripts/{tracker-local,prueba-imagen}`, `db/migrations/README.md`, `docs/{stack,conventions,security,architecture,verification,despliegue}.md`, `AGENTS.md` (§9.4 y §2), `README.md`, `STATUS.md`, `CLAUDE.md`, `.claude/stack-profile.md`, `docs/maps/` (enmienda técnica del leader, 2026-12-16).

## Alternativas descartadas

- **Eliminar los fixtures y tests de paridad junto con `legacy/`:** descartado explícitamente por `docs/stack.md` §6.6 («Tests de paridad en verde (se quedan como regresión)»).
- **Dejar `api/src/importador/` compilado como código muerto:** descartado porque mantiene la dependencia `sqlx/mysql` y aumenta la superficie de auditoría y mantenimiento.
- **Borrar `legacy/` sin etiqueta git ni respaldo verificado de MariaDB:** descartado por `docs/stack.md` §6.5 (rollback de fase 21).

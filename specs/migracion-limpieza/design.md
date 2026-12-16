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
- **Desacoplamiento de los tests de paridad (R5):**
  - Los tests de paridad que leían `BaseMaria` para cargar el escenario (`api/tests/lectura_paridad.rs`, `notificaciones_paridad.rs`, etc.) pasan a sembrar los datos equivalentes directamente en PostgreSQL (mediante SQL de escenario o fixture SQL para Postgres) y siguen comparando las respuestas de `/api/v2` contra los JSON congelados de `api/tests/fixtures/paridad/`. Así no dependen de MariaDB ni del importador y permanecen como suite de regresión permanente.
- **Limpieza de `Cargo.toml` y configuración (R4, R7):**
  - Se retira la feature `"mysql"` de `sqlx` en `api/Cargo.toml` (dejando solo `"postgres"`, `"runtime-tokio"`, `"macros"`, `"migrate"`), el módulo `api/src/importador/`, las ramas `importar` y `clerk sincronizar` de `api/src/cli/` y `main.rs`, y `LEGACY_DATABASE_URL` de `config.rs`, `.env.example`, `docs/conventions.md` y `.github/workflows/harness.yml`.
- **Volumen sintético para métricas finales (R6):**
  - Las métricas finales de `docs/stack.md` §6.3 («Al terminar») se miden en PostgreSQL antes de retirar `medir_lectura.rs` (y dejando `medir_lectura.rs` si se desea conservar un benchmark de PostgreSQL, o midiendo con él en el cierre).
- **Cierre de modo migración (R8):**
  - Actualiza `.claude/stack-profile.md` (`mode: normal`), verifica `scripts/skills-lock verify` y regenera `graphify-out/` y `docs/maps/` con `bash scripts/project-maps`.

## Huecos de API detectados

No aplica (feature de retiro y limpieza; no agrega ni consume nuevos endpoints de negocio).

## Archivos afectados

- **Eliminados:** `legacy/`, `.gitmodules`, `api/src/importador/`, `compose.linea-base.yml`, `compose.fixtures.yml`, `db/dev/produccion/`, `scripts/{grabar-fixtures,grabar-fixtures.mjs,linea-base-php,volumen-sintetico,estructura-produccion}`, `api/tests/{importador_*,esquema_paridad,produccion_esquema,produccion_volcado,legacy_inventario,legacy_grabacion}.rs`, `api/examples/medir_importador.rs`.
- **Modificados:** `api/Cargo.toml`, `api/Cargo.lock`, `api/src/{main,config}.rs`, `api/src/cli/`, `compose.dev.yml`, `.env.example`, `.github/workflows/harness.yml`, `api/tests/{lectura_paridad,notificaciones_paridad}.rs`, `docs/{stack,conventions,security,architecture}.md`, `AGENTS.md` §9.4, `.claude/stack-profile.md`, `docs/maps/`.

## Alternativas descartadas

- **Eliminar los fixtures y tests de paridad junto con `legacy/`:** descartado explícitamente por `docs/stack.md` §6.6 («Tests de paridad en verde (se quedan como regresión)»).
- **Dejar `api/src/importador/` compilado como código muerto:** descartado porque mantiene la dependencia `sqlx/mysql` y aumenta la superficie de auditoría y mantenimiento.
- **Borrar `legacy/` sin etiqueta git ni respaldo verificado de MariaDB:** descartado por `docs/stack.md` §6.5 (rollback de fase 21).

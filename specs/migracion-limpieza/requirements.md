---
feature: "migracion-limpieza"
status: approved        # draft | approved
tags: [harness, spec]
---

# Requisitos — [[migracion-limpieza]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa [[../../docs/stack|stack]] (§6.5 y §6.6 «Criterios de terminado»),
> [[../../docs/PLAN|PLAN]] §4, [[../../docs/api-legacy|api-legacy]] y
> `.claude/skills/harness-stack-skills/SKILL.md`.

Esta feature no tiene interfaz de usuario. Ejecuta el cierre definitivo de la
migración tras `migracion-corte` (id 17) y un periodo de estabilidad: respalda y
archiva MariaDB, apaga las aplicaciones PHP, retira la sincronización, `legacy/`,
el importador y los artefactos exclusivos de MariaDB, conserva los tests de
paridad como regresión sobre PostgreSQL, registra las métricas finales y devuelve
el proyecto a `mode: normal`.

## Requisitos funcionales

### Precondiciones, respaldo verificado y etiqueta git

- **R1**: WHEN se inicia `migracion-limpieza` THE SYSTEM SHALL verificar que `migracion-corte` (id 17) está `done`, que transcurrieron 14 días de estabilidad tras el corte sin incidentes críticos de datos ni reversa, y que cada endpoint de `docs/api-legacy.md` tiene equivalente en `/api/v2` o decisión de retiro aprobada.
- **R2**: WHEN se prepara el retiro de MariaDB y `legacy/` THE SYSTEM SHALL:
  - generar un volcado completo de MariaDB de producción y **verificar su integridad** (suma de verificación + prueba de restauración en entorno aislado) antes de apagar o borrar nada;
  - archivar dicho respaldo durante 1 año en almacenamiento de respaldos fuera del servidor de producción, cifrado y con acceso restringido;
  - crear una etiqueta git anotada sobre el último commit que conserva `legacy/` (`docs/stack.md` §6.5).
  IF la verificación del respaldo falla THEN THE SYSTEM SHALL detener la limpieza sin apagar MariaDB ni eliminar `legacy/`.

### Apagado de PHP y retiro de sincronización, `legacy/` e importador

- **R3**: WHEN el respaldo está verificado, se avisó a los clientes con 7 días de anticipación y se configuró la redirección temporal de 30 días hacia la app nueva THE SYSTEM SHALL apagar los servicios PHP (`legacy/bitacora` y `legacy/planificador`) y retirar la sincronización periódica (`migracion-convivencia-lectura`), el subcomando `tracker-api clerk sincronizar` (cuando Clerk ya sea fuente única), el subcomando `tracker-api importar` y la variable `LEGACY_DATABASE_URL`.
- **R4**: WHEN se limpia el repositorio THE SYSTEM SHALL retirar:
  - los submódulos `legacy/bitacora` y `legacy/planificador` (y `.gitmodules`);
  - `api/src/importador/`, la feature `mysql` de `sqlx` en `api/Cargo.toml` y la dependencia `regex-automata` si ya no tiene uso;
  - `compose.linea-base.yml`, `compose.fixtures.yml`, el servicio `legacy-db` de `compose.dev.yml` y `db/dev/produccion/`;
  - los scripts `scripts/grabar-fixtures`, `scripts/grabar-fixtures.mjs`, `scripts/linea-base-php`, `scripts/volumen-sintetico` y `scripts/estructura-produccion`;
  - las pruebas y ejemplos exclusivos de MariaDB/importador (`importador_*.rs`, `esquema_paridad.rs`, `produccion_esquema.rs`, `produccion_volcado.rs`, `legacy_inventario.rs`, `legacy_grabacion.rs`, `medir_importador.rs`).

### Regresión de paridad, métricas, higiene y modo normal

- **R5**: WHILE MariaDB y `legacy/` ya fueron retirados THE SYSTEM SHALL mantener en verde los tests de paridad contra los fixtures JSON congelados (`api/tests/fixtures/paridad/`, `lectura_paridad.rs`, `notificaciones_paridad.rs`) ejecutándolos exclusivamente sobre PostgreSQL sin requerir MariaDB ni `legacy/`.
- **R6**: WHEN se miden las métricas finales sobre el volumen sintético en PostgreSQL y el build de `web/` THE SYSTEM SHALL completar la columna «Al terminar» de `docs/stack.md` §6.3 (latencia p50/p95 de listado y detalle, peso comprimido del frontend y memoria en reposo) confirmando valores iguales o mejores que la línea base del PHP (o diferencia documentada y aceptada).
- **R7**: WHEN finaliza la limpieza THE SYSTEM SHALL pasar `bash scripts/stack-check`, `cargo deny check`, `./init.sh` y el CI completo sin referencias a `LEGACY_DATABASE_URL` ni dependencias de MySQL/MariaDB en `api/Cargo.toml`, `.env.example`, `docs/conventions.md` y `docs/security.md`.
- **R8**: WHEN se cierra `migracion-limpieza` THE SYSTEM SHALL actualizar `.claude/stack-profile.md` a `mode: normal`, desinstalar cualquier skill temporal de migración mediante `scripts/skills-lock` (si hubiera alguna marcada temporal), actualizar `docs/stack.md` (`status: completed` o equivalente) y regenerar los mapas del proyecto con `bash scripts/project-maps`.

## Fuera de alcance

- Modificar o migrar datos nuevos después de `migracion-corte` (los datos ya están en PostgreSQL).
- Borrar `api/tests/fixtures/paridad/` o los tests de paridad en PostgreSQL (se conservan como regresión).
- Borrar los documentos históricos de `progress/` o `specs/` (quedan como bitácora del proyecto).

## Decisiones (2026-12-16)

1. **Decidido el 2026-12-16** (recomendación aceptada, `progress/preguntas-negocio.md` N55): periodo de estabilidad de **14 días** tras `migracion-corte` antes de iniciar la limpieza.
2. **Decidido el 2026-12-16** (recomendación aceptada, `progress/preguntas-negocio.md` N56): respaldo final de MariaDB archivado **1 año** fuera del servidor de producción, cifrado y con acceso restringido.
3. **Decidido el 2026-12-16** (recomendación aceptada, `progress/preguntas-negocio.md` N57): aviso previo a clientes con **7 días** de anticipación y redirección temporal de **30 días** hacia la app nueva al apagar las URLs viejas de PHP.

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-16) — aprobada por el leader con la aprobación general del humano del 2026-12-16 (AGENTS.md §3): las preguntas quedaron decididas con la recomendación de `progress/preguntas-negocio.md`

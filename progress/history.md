# Historial de sesiones

> Bitácora append-only. Cada sesión cerrada agrega una entrada al final.
> No se editan entradas anteriores.

## Convención de archivos en progress/

Cada tipo de artefacto de sesión tiene su propio prefijo (observado y
consolidado a partir de proyectos reales que usan este harness):

| Archivo | Quién lo escribe | Contenido |
|---|---|---|
| `explore_<feature>.md` | `explorer` | Investigación previa a implementar una feature ambigua |
| `impl_<feature>.md` | `implementer` | Qué se creó/modificó, decisiones, output de build/tests |
| `review_<feature>.md` | `reviewer` | Veredicto (aprobado/rechazado) contra CHECKPOINTS.md |
| `qa_<feature>.md` | quien haga QA manual (opcional) | Resultados de verificación manual/exploratoria |

Formato de cada entrada de `history.md` (una por sesión cerrada):

```
## Sesión <fecha> — <feature> (id: <id>)

- **Feature:** <resumen>
- **Spec:** [[specs/<feature>/requirements|spec]]
- **Acciones:** <qué se hizo>
- **Resultado:** <build/tests, aprobado/rechazado>
- **Commits:** <hash(es) + mensaje(s)>
- **Estado final:** <in_progress|done>
```

---

## Sesión 2026-12-11 — migracion-preparacion (id: 1)

- **Feature:** monorepo `api/` + `web/`, esquema de la Bitácora traducido a PostgreSQL 18 + PostGIS con las 12 diferencias del Planificador (`operadores`, `unidades.operador_id`, …), `compose.dev.yml` con Postgres y MariaDB, `GET /api/v2/salud`, CI y comandos de `init.sh`.
- **Spec:** [[specs/migracion-preparacion/requirements|spec]] (aprobada por el humano en el chat el 2026-12-11)
- **Acciones:** explorer → `progress/explore_migracion-preparacion.md`; implementer (TDD R1–R14) → `progress/impl_migracion-preparacion.md`; reviewer → `progress/review_migracion-preparacion.md` (revisión 1 rechazada: auditoría de `legacy/` rompía el CI y faltaba registrar la ruta de salud en `docs/security.md`; revisión 2 aprobada). Skills: perfil en `.claude/stack-profile.md`, 12 skills y 6 herramientas aprobadas.
- **Decisiones del leader:** no se añaden restricciones ausentes en `01_schema.sql` que podrían rechazar datos de producción (UNIQUE `uq_viaje_tramo`, `legacy_key`, FK `fk_viajes_created_by`, nombre único de operador) hasta tener el volcado de estructura; `viaje_tramos.ruta` se ensancha a 500; FK de `operadores` (CASCADE) y de `unidades.operador_id` (SET NULL).
- **Decisiones del humano:** auditoría de `legacy/` avisa sin bloquear; latencia p95 y memoria del PHP se miden en `migracion-importador`; bases de desarrollo solo en 127.0.0.1.
- **Resultado:** `./init.sh` completo en verde (53 pruebas de Rust, 5 de Vitest, clippy, oxlint, tsc, formato, cargo audit y pnpm audit). Reviewer: APROBADO (revisión 2, sobre `058f95d`). Pendiente: primer run del CI en GitHub (no hay remoto).
- **Commits:** `f3c7c61` (R8), `1c1e2d5` (R11), `33b3e4a` (R9,R10), `23728d2` (R1,R2), `61be079` (R3), `33d2f51` (R4,R5), `7ed5b9b` (R6), `8749b62` (R7), `1e89c32` (R12), `87b8a0b` (R13), `a2d7614` (R14); correcciones `3b537f7`, `16052b9`, `d77b9d5`, `2d4f3be`.
- **Estado final:** done

# Reparto del enlace público (19)

Worktree: `.claude/worktrees/enlace-19`. Base: `DATABASE_URL=postgres://tracker:tracker@localhost:5437/tracker`, en un PostgreSQL propio de este worktree (contenedor `tracker-pruebas-19`). No uses la de 5433: `sqlx::test` nombra sus bases por la ruta de la prueba y dos worktrees se las borrarían entre sí. Manda la [spec](../../specs/enlace-publico-seguimiento/requirements.md); las rutas y piezas existentes están en `comprobacion.md`.

| Parte | Requisitos | Archivos |
|---|---|---|
| **1 · Enlace con sesión** | R1 a R6 y R19 | `db/migrations/0016_enlaces.sql` y su README, `db/produccion/arranque.sql` si hace falta, `api/src/domain/enlaces.rs`, `api/src/db/enlaces.rs`, `api/src/casos/enlaces/`, `api/src/casos/papelera.rs`, `api/src/routes/enlaces.rs`, los `mod.rs`, `api/src/routes/openapi.rs`, `api/src/error.rs`, `api/tests/enlaces_{acceso,validacion,fase}.rs`, `api/tests/auth_rls.rs`, `web/src/lib/api/{openapi.json,tipos.ts}`, `docs/{api-v2,security}.md` |
| **2 · Enlace público en la API** | R7 a R10 | `api/src/routes/seguimiento_publico.rs`, `api/src/casos/seguimiento_publico/`, `api/src/db/seguimiento_publico.rs`, `api/src/limite.rs`, `api/tests/enlaces_{publico,limite}.rs`, la fila de `API_PROXIES_DE_CONFIANZA` en `docs/conventions.md` y en el archivo de ejemplo de variables |
| **3 · Diálogo** | R11 a R14, R15 y R16 del diálogo | `web/src/lib/ui/{Interruptor,DialogoCompartir}.tsx` con sus pruebas, `web/src/lib/api/enlaces.ts`, los botones en `web/src/routes/_monitoreo/viajes.$viajeId.tsx` y `web/src/routes/_cliente/mis-viajes.tsx`, `web/e2e/enlace-dialogo.spec.ts` |
| **4 · Vista pública** | R15 a R18 de la vista pública, y la parte web de R10 | `web/src/routes/s.$token.tsx`, `web/src/lib/api/publico.ts`, `web/src/routes/__root.tsx`, `web/src/lib/ui/TablaProgramadoVsReal.tsx` (tipo mínimo), `web/e2e/enlace-publico.spec.ts` |

Playwright: la parte 3 usa `E2E_PUERTO=4179` y la 4, `E2E_PUERTO=4180`. Cada una instala sus respuestas simuladas en su propia prueba, sin tocar `web/e2e/api-sintetica.ts`.

## Orden

1. La parte 1 publica primero el contrato completo de las cinco rutas, también la pública de la parte 2, con manejadores provisionales, y la migración entera con la función `SECURITY DEFINER`. Hace commit y escribe `contrato-listo.md`.
2. Las partes 3 y 4 empiezan ya con un tipo local que copia R1 y R7, y lo cambian por el generado cuando exista el contrato.
3. La parte 2 escribe el límite y sus pruebas mientras llega el contrato.

Las partes 1 y 2 hacen commit de sus archivos por nombre, nunca `git add -A`. La 3 y la 4 no hacen commit.

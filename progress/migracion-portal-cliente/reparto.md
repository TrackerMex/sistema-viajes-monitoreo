# Reparto del portal del cliente (15)

Worktree: `.claude/worktrees/portal-15`. Base: `postgres://tracker:tracker@localhost:5433/tracker_dev_15`. Playwright: `E2E_PUERTO=4176`.
Manda la [spec](../../specs/migracion-portal-cliente/requirements.md). Lee «Piezas que la 13 no entregó» en su diseño.

| Parte | Requisitos | Archivos |
|---|---|---|
| **A · Programación** (Claude) | R1 a R27, R43, R48 y R49 | `db/migrations/0015_portal_cliente.sql` y su README, `api/src/error.rs`, `api/src/routes/auth.rs`, `api/src/domain/`, `api/src/casos/viajes/`, `api/src/db/{programacion,viajes}.rs`, `api/src/routes/{viajes,escritura,respuestas,mod,openapi}.rs`, `api/tests/portal_cliente_{programar,tramos,permisos,concurrencia}.rs`, `api/tests/fixtures/programacion/casos.json`, `web/src/lib/api/{openapi.json,tipos.ts}` |
| **B · Catálogos, lecturas y paridad** (Claude) | R28 a R41, R44 a R47 | `api/src/casos/catalogos/`, `api/src/db/{operadores,unidades,contactos,rutas}.rs`, `api/src/routes/{unidades,operadores,contactos,rutas_frecuentes,empalmes,numeros_emergencia,parametros}.rs`, `api/tests/portal_cliente_{catalogos,lecturas,aislamiento,paridad}.rs`, fotografías en `api/tests/fixtures/`, `scripts/grabar-fixtures*`, `docs/{api-v2,api-legacy,security}.md` |
| **C · Planificar** | R42, R50 a R64 | `web/src/routes/_cliente/planificar.tsx`, `web/src/routes/_cliente/-planificar/`, `web/src/lib/dominio/{programacion,fechas}.ts`, `web/package.json`, `web/src/lib/ui/Campo.tsx` (multilínea), `web/src/lib/navegacion.ts`, `web/src/routes/_cliente/mis-viajes.tsx`, `web/e2e/planificar.spec.ts` |
| **D · Unidades y Contactos** | R42, R59, R65 a R67 | `web/src/routes/_cliente/{unidades,contactos}.tsx`, `web/src/lib/ui/portal/`, `web/src/lib/api/portal.tsx` (envío con `Idempotency-Key` e `If-Match`), `web/e2e/portal-catalogos.spec.ts` |

## Orden

1. **A publica el contrato completo de las dos partes de la API** (rutas, cuerpos, respuestas y errores, con manejadores que aún no hacen nada) y la migración entera, con los permisos de los catálogos que usa B. Lo confirma con commit y escribe `contrato-listo.md`. Es lo primero, porque B, C y D dependen de eso.
2. A, B, C y D siguen a la vez. `api/src/routes/{mod,openapi}.rs` y la migración quedan de A: si B necesita un cambio ahí, se lo pide.
3. Solo B regraba fotografías del PHP (puertos 8083 y 8084).

A y B hacen commit de sus archivos por nombre, nunca `git add -A`. C y D no hacen commit.

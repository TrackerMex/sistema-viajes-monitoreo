# Reparto de mapa-en-vivo (20)

Worktree: `.claude/worktrees/mapa-20` (a crear cuando se implemente, tras la 18 y la 19). Base: `postgres://tracker:tracker@localhost:5433/tracker_dev_20`. Manda la [spec](../../specs/mapa-en-vivo/requirements.md); la comprobación previa contra el código está en [17-y-20.md](../preparacion/17-y-20.md) y sus enmiendas en [enmiendas-17-20.md](../preparacion/enmiendas-17-20.md).

| Parte | Requisitos | Archivos |
|---|---|---|
| **1 · PostGIS, GPS y cálculo ETA** | R1 a R4 | `db/migrations/0021_mapa_en_vivo.sql`, `db/migrations/README.md`, `db/produccion/arranque.sql` (si hace falta), `api/src/lib.rs` (declara `pub mod gps;`), `api/src/domain/{gps,eta,mod}.rs`, `api/src/gps/{mod,falso}.rs`, `api/src/db/{ubicaciones,posiciones_gps,mod}.rs`, `api/src/casos/gps/{mod,ingesta,purga}.rs`, `api/src/casos/mod.rs` (declara `pub mod gps;`), `api/src/main.rs` (spawn de purga y consulta periódica si el receptor la necesita), `docs/conventions.md` y `.env.example` (variable del secreto del proveedor GPS), `api/tests/mapa_en_vivo_datos.rs`, `api/tests/auth_rls.rs` |
| **2 · Rutas y contrato OpenAPI** | R5 y R6 | `api/src/casos/mapa/{mod,seguimiento_vivo,viaje_mapa,ubicaciones}.rs`, `api/src/casos/mod.rs` (añade `pub mod mapa;` tras el commit de la parte 1), `api/src/routes/{mapa,ubicaciones,seguimiento_publico,mod,openapi}.rs`, `api/tests/mapa_en_vivo_rutas.rs`, `web/src/lib/api/{openapi.json,tipos.ts}`, `docs/{api-v2,security}.md` |
| **3 · `MapaTracker`, `FichaUnidad` y `/seguimiento`** | R8 a R11, y R13 de `/seguimiento` | `web/package.json` (`maplibre-gl@6.22.0`), `web/src/lib/api/mapa.ts` (sondeo base 30 s), `web/src/lib/ui/{MapaTracker,FichaUnidad,TablaUnidades}.tsx` con sus `.test.tsx`, `web/src/lib/navegacion.ts`, `web/src/routes/_monitoreo/seguimiento.tsx`, `web/src/routeTree.gen.ts`, `web/e2e/seguimiento.spec.ts` |
| **4 · Vistas existentes, `/s/$token` y SSE** | R7, R12, y R13 de vistas integradas | `web/src/lib/api/sseMapa.ts`, `web/src/routes/_monitoreo/{inicio,despacho,viajes.index,viajes.$viajeId}.tsx`, `web/src/routes/_cliente/mis-viajes.tsx`, `web/src/routes/s.$token.tsx`, `web/e2e/seguimiento_integracion.spec.ts` |

Playwright: la parte 3 usa `E2E_PUERTO=4180` y la 4, `E2E_PUERTO=4181`. Cada una instala sus respuestas simuladas en su propia prueba, sin tocar `web/e2e/api-sintetica.ts`.

## Qué partes NO dependen de la 18 y pueden empezar antes

- **Parte 1 (R1–R4): 100 % independiente de la 18.** Solo usa PostGIS (`0001_base.sql:27`), `tracker_es_monitoreo()` (`0004_auth_roles.sql:238`) y `usuario_clientes` (`0001_base.sql:122`). Puede empezar desde el día 1.
- **Parte 2 (R5–R6): 100 % independiente de la 18.** Solo depende de los tipos/consultas de la parte 1 y, para completar `seguimiento_publico.rs`, de que la 19 esté en la rama (sin la 19 puede publicar las 4 rutas nuevas primero y dejar la extensión de `/s/{token}` al integrar la 19).
- **Parte 3 (R8–R11, R13 de `/seguimiento`): 100 % independiente de la 18.** Según la enmienda `20-C1` (`requirements.md` R7, `design.md` línea 38), la base de actualización en vivo es el **sondeo cada 30 s** en TanStack Query (`web/src/lib/api/mapa.ts`), por lo que `/seguimiento`, `MapaTracker`, `FichaUnidad` y `TablaUnidades` funcionan completos sin la 18.
- **Parte 4 (R7 y R12): R12 tampoco depende de la 18** (solo depende de las partes 2 y 3, y de `s.$token.tsx` de la 19). **Únicamente la aceleración por SSE de R7 (`web/src/lib/api/sseMapa.ts`)** espera a que la 18 (`motor-reglas`) esté en `main` para suscribirse a su hook `useEventos` (`fetch` + Bearer) y al evento `posicion` (solo ids de unidad, máximo uno por lote); entretanto opera con el sondeo de 30 s, que basta para cerrar la 20.

## Orden

1. **Parte 1** publica primero `db/migrations/0021_mapa_en_vivo.sql`, `api/src/lib.rs`, `api/src/casos/mod.rs` (`pub mod gps;`), `api/src/domain/{gps,eta}.rs`, `api/src/db/{ubicaciones,posiciones_gps}.rs` y `api/src/main.rs`, y hace commit por nombre de archivo.
2. **Parte 2** empieza en paralelo sobre las firmas de `domain` y agrega `pub mod mapa;` a `api/src/casos/mod.rs` tras el commit de la parte 1; publica el contrato (`openapi.json` y `tipos.ts`) de las rutas nuevas (`GET /api/v2/seguimiento-vivo`, `GET /api/v2/viajes/{id}/mapa`, `GET`/`PATCH /api/v2/ubicaciones`).
3. **Parte 3** empieza en paralelo con un tipo local provisional y sondeo de 30 s mientras llega el contrato de la parte 2.
4. **Parte 4** integra `MapaTracker` y los campos de ETA en Inicio, Despacho, Viajes, Detalle, Mis viajes y `/s/$token` en cuanto estén el contrato (parte 2) y los componentes (parte 3); conecta el canal SSE de R7 cuando la 18 esté presente.

Las partes 1 y 2 hacen commit de sus archivos por nombre, nunca `git add -A`. Las partes 3 y 4 no hacen commit.

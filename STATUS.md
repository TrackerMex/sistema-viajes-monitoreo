# tracker — Status

**Última actualización**: 2026-12-11
**Features completadas**: 2/22 (`feature_list.json`)
**Pendientes**: spec de `migracion-inventario-legacy` (feature 3)
**En producción**: no

---

## Qué es este proyecto

Una sola app para el centro de monitoreo y los clientes de TRACKER MEXICO GPS
que reemplaza a la Bitácora y al Planificador de Flotas (PHP). El cliente
captura lo programado y monitoreo registra lo real, sobre el mismo viaje, con
seguimiento en vivo y acciones propuestas por reglas.

---

## Cómo arrancar

```bash
git submodule update --init      # legacy/bitacora y legacy/planificador (solo lectura)
./init.sh --harness-only         # estado del harness
```

Los comandos de la app (`docker compose -f compose.dev.yml up -d db legacy-db`,
`cargo run`, `pnpm dev`) existen a partir de `migracion-preparacion`
(ver `AGENTS.md` §9.4).

---

## Estado actual

- Monorepo creado (solo local, sin remoto) con los dos repos viejos como
  submódulos y el harness SDD aplicado (`AlexisSM377/harness-ssd-template` @ `fc0e258`).
- `docs/product.md` y `docs/visual-direction.md` aprobados; `docs/stack.md`
  aprobado y en `migrating` (aprobación dada en el chat el 2026-12-11).
- 21 features en `feature_list.json`; `migracion-preparacion` **done** (2026-12-11) y
  `migracion-importador` **done** (2026-12-14).
- Importador `tracker-api importar completo|incremental`: copia MariaDB → PostgreSQL
  en una transacción, con huellas por tabla, reversión total si algo no cuadra,
  reporte sin datos personales y registro en `importador_corridas`. Con el volumen
  sintético (73 154 viajes): completo ~22 s, incremental sin cambios ~10.5 s.
- Línea base del PHP medida (`docs/stack.md` §6.3): listado del día p95 122 ms,
  detalle p95 4 ms; memoria en reposo 24.5 MiB (Bitácora) y 17.7 MiB (Planificador).
- `./init.sh` completo en verde (122 pruebas de Rust, 5 de Vitest).
- Hay `api/` (Rust, Axum 0.8, SQLx 0.9) con `GET /api/v2/salud`, `web/` (React 19,
  Vite 8, TanStack) mínima, `db/migrations/0001_base.sql` (esquema de la Bitácora
  traducido a PostgreSQL + 12 diferencias del Planificador, con paridad probada
  contra MariaDB) y `compose.dev.yml` con las dos bases. `./init.sh` completo en
  verde (53 pruebas de Rust, 5 de Vitest). El CI no ha corrido aún: no hay remoto.
- Decisiones del 2026-12-11: web en React + Vite + TanStack (en vez de
  SvelteKit); PostgreSQL + PostGIS (en vez de la MariaDB compartida);
  convivencia de solo lectura y un corte único de escrituras.

Pendientes fuera de este repo:
- PHP 8.2 deja de recibir parches de seguridad el 31-12-2026. Subir los legacy a 8.2.36 y planear 8.3/8.4.
- **Avisar hoy (2026-12-14) a los dueños de los repos legacy** de tres fallas en producción (detalle en `docs/security.md` §«Fallas encontradas en el PHP de producción»): cualquier sesión del Planificador puede hacerse admin (`planificador.php?action=write&tipo=usuarios`); los informes de la Bitácora se ven sin sesión; `test.php` expone configuración.
- Cerrar el CORS `*` de la Bitácora.
- Confirmar que `api/test.php` del Planificador ya no está expuesto en producción (el arreglo está en `dev`, no en `main`).
- Pedir al proveedor GPS acceso a las posiciones.
- Conseguir un volcado solo de estructura de la base de producción y su tamaño.
- gitleaks encontró una clave con forma de API key de Google (la misma, 9 veces) en la documentación de `legacy/bitacora` (`PRODUCCION.md`, `SETUP_RAPIDO.md`, `AGENTS.md`, …). Verificar en Google Cloud si es real y está restringida por referrer; si no, rotarla en TrackerMex/Bitacora. Revisar también los ejemplos de `X-API-Key` en la documentación del Planificador.

---

## Última sesión

**2026-12-14** — `migracion-importador` cerrada. Spec aprobada por el humano con
las 4 recomendaciones; el implementer entregó R1–R25 y la línea base del PHP;
el reviewer rechazó la primera entrega (`setval` no se deshacía con el rollback
en R18; R13 en incremental daba código 1) y aprobó la segunda. Decisiones del
humano: desviación de TDD aceptada; `tracker.importando` como riesgo aceptado
hasta `migracion-auth-roles`; despachos y unidades siguen en recarga completa.
Antes, el 2026-12-13: 12 skills instaladas, dependabot, cargo-deny, gitleaks y
zizmor en el CI; archify pospuesto. Siguiente: spec de `migracion-inventario-legacy`.
Pendiente del humano: correr `db/dev/volumen/conteos-produccion.sql` en producción
(solo agregados) y, más adelante, el importador contra producción hacia un
PostgreSQL local.

**2026-12-11** — `migracion-preparacion` cerrada. El humano aprobó en el chat
producto, stack, dirección visual y la spec; el explorer inventarió 12
tablas y columnas del Planificador que faltaban en `01_schema.sql`; el
implementer entregó R1–R14 con TDD; el reviewer rechazó la primera entrega
(auditoría de `legacy/` en CI, `GET /api/v2/salud` sin registrar) y aprobó la
segunda. Decisiones: auditoría de `legacy/` avisa sin bloquear; latencia y
memoria del PHP se miden en `migracion-importador`. Skills: 12 aprobadas.
Siguiente: `spec_author` para `migracion-importador`; el humano pasará el
volcado de estructura de producción.

**2026-12-11** — Arranque. Se analizaron los dos repos y el kit, se creó el
monorepo, se aplicó el harness, se instaló Rust 1.100.1 (rustup de Debian), se
llenaron los documentos del harness con el kit (ajustados a React y
PostgreSQL), se armó `feature_list.json` y la spec de `migracion-preparacion`.
Resultado: `./init.sh --harness-only` en verde con los avisos esperados.
Siguiente: que un humano revise y marque las aprobaciones; después,
`harness-stack-skills` y la implementación de `migracion-preparacion`.

---

## Stack

Migración de PHP 8.2 + MariaDB 12.3 a Rust (Axum 0.8, SQLx 0.9) + React 19
(Vite 8, TanStack Router y Query) + PostgreSQL 18 con PostGIS 3.7, desplegado
en Dokploy. Detalle y versiones en `docs/stack.md` (estado: `migrating`).

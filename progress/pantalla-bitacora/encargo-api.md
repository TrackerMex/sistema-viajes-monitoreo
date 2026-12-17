# Encargo: API de la Bitácora general (24)

Worktree: `.claude/worktrees/bitacora-24`. Lee antes `encargo-comun.md` (misma carpeta) y `specs/pantalla-bitacora/`.
Requisitos: R1–R4 y R14.

- **Primero** deja el DTO, la ruta con utoipa y `web/src/lib/api/{openapi.json,tipos.ts}` regenerados con `pnpm generar:api` desde `web/`: `tracker-agy` los espera para la pantalla. Después completa la consulta.
- Migración `db/migrations/0013_bitacora_global.sql` (la `0012` es de Administración, en otra rama). Solo índices. Justifícalos con `EXPLAIN` sobre volumen sintético en `db/migrations/README.md`.
- Archivos tuyos: la migración y su README, `api/src/casos/bitacora/`, `api/src/db/eventos.rs`, `api/src/routes/{bitacora,mod,openapi}.rs`, `api/tests/bitacora_global.rs`, `docs/api-v2.md`, `docs/security.md`.
- Los eventos administrativos no tienen `viaje_id` ni `folio`: la prueba los incluye. Si una prueba vieja fija la lista de migraciones, de rutas o de tablas, actualízala.
- Base: `DATABASE_URL=postgres://tracker:tracker@localhost:5433/tracker_dev_24` en cada comando de cargo. No apliques nada a la base `tracker`.
- Facetas: cliente y usuario con `id` y `nombre`, y tipo como texto. Máximo 500 por faceta.
- Sé breve: tu cuota semanal es corta. Si tu sandbox no deja llegar a PostgreSQL, escribe código y pruebas, y di en el informe qué no pudiste correr. No cambies tus permisos.
- Verifica con `cargo test --test bitacora_global`, las pruebas de OpenAPI y de migraciones afectadas, `cargo clippy --all-targets -- -D warnings` y formato.

Informe: `progress/pantalla-bitacora/informe-api.md`.

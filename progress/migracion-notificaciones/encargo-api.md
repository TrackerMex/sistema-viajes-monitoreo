# Encargo: API de notificaciones (12)

Worktree: `.claude/worktrees/notificaciones-12`. Reglas: `encargo-comun.md`. Requisitos: **R1 a R12**.
Base: `DATABASE_URL=postgres://tracker:tracker@localhost:5433/tracker_dev_12`. Si tu sandbox no deja conectar, termina sin esas pruebas y dilo: las corro yo.

## Tus archivos

`db/migrations/0014_notificaciones.sql` y su sección en `db/migrations/README.md`, `api/src/domain/notificaciones.rs`, `api/src/casos/notificaciones/`, `api/src/db/notificaciones.rs`, `api/src/routes/notificaciones.rs`, los registros en `mod.rs` y `openapi.rs`, `api/src/main.rs` (la tarea periódica), `api/tests/notificaciones_{planificaciones,paridad}.rs`, `web/src/lib/api/{openapi.json,tipos.ts}`, `docs/api-v2.md` y `docs/security.md`.

## Orden

1. **Primero el contrato**: rutas, esquemas y `pnpm --dir web generar:api`. La web lo espera. Esquemas: `ListaPlanificaciones { notificaciones, no_leidas, solo_lectura }` y `LotePlanificacion` con los campos de R4. Cuando esté, escribe `progress/migracion-notificaciones/contrato-listo.md` con una línea.
2. Después la migración, el detector, el listado, las marcas y la paridad.

## Lo que ya existe

- `EscrituraDeNotificaciones` en `api/src/routes/escritura.rs` y `AppError::SoloLecturaNotificaciones`, con el mensaje de R9.
- `db::fase::confirmar_escritura`, `UsuarioMonitoreo`, `tracker_servicio` y `tracker_app`.
- Las cuatro fotografías de R12 en `api/tests/fixtures/paridad/bitacora/src/notificaciones/planificaciones/GET/`.
- `api/src/main.rs` ya lanza una tarea con `tokio::spawn` (`alertas::vigilar`): sigue ese patrón.
- Números 0012 y 0013 son de otras ramas. Tu migración es la 0014 y no depende de ellas.

Cuida la concurrencia de R2, que el `GET` no escriba nunca (R3) y que `tracker_servicio` no pueda hacer el DML directo (R11).

Informe: `progress/migracion-notificaciones/informe-api.md`.

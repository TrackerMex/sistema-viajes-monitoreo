# Encargo: pantalla Bitácora (24)

Worktree: `.claude/worktrees/bitacora-24`. Lee antes `encargo-comun.md` (misma carpeta) y `specs/pantalla-bitacora/`.
Requisitos: R5–R13 y R15. Referencia de estructura: `docs/referencia/capturas/11-bitacora.webp`.

1. `web/src/lib/dominio/bitacora.ts`: función pura que convierte `antes`, `despues` y `motivo` en texto legible en español («Descarga real: — → 12:30»), y `accion` en etiqueta. Una acción desconocida se muestra legible, nunca rompe. Acciones de hoy: `nota_agregada`, `seguimiento`, `gps`, `estado_viaje`, `estado_tramo`, `uso_ruta`, `reapertura`, `registrar_incidencia`, `estado_incidencia`, `anular_incidencia`, `enviar_papelera`, `solicitud_creada`, `programacion_corregida`, `folio_corregido`; busca las demás en `db/migrations/` y `api/src/casos/`. Administración agrega `cliente_creado`, `cliente_renombrado`, `cliente_desactivado`, `cliente_reactivado`, `usuario_creado`, `usuario_renombrado`, `rol_cambiado`, `clientes_asignados`, `usuario_desactivado`, `usuario_reactivado`, `usuario_vinculado` y `correo_cambiado`.
2. `web/src/routes/_monitoreo/bitacora.tsx` (ruta delgada con `validateSearch`) y su compuesto en `web/src/lib/ui/BitacoraGeneral.tsx`. Reusa `Tabla`, `Filtros`, `Campo`, `Esqueleto`, `Vacio`, `ErrorDeConsulta`, `Avatar`, `EncabezadoPagina` y lo que ya resuelve `BitacoraViaje.tsx`; no dupliques sus etiquetas.
3. `web/src/lib/navegacion.ts`: destino «Bitácora» (`BookOpen`) para monitoreo, nunca para clientes.
4. `web/e2e/bitacora.spec.ts` con `api-sintetica.ts`: 1440, 1024, 768 y 390 px, teclado, axe AA, 44 × 44 px, sin desborde horizontal de página y capturas en `progress/pantalla-bitacora/`. El puerto 4173 se comparte con otro worktree: si está ocupado, espera; no mates el proceso.

Arranca con los campos de R4 en un tipo local. Cuando `tracker-codex` regenere `web/src/lib/api/tipos.ts` con `/api/v2/bitacora`, usa `components["schemas"]` y `api.GET`.
Verifica con vitest de tus archivos, `pnpm --dir web typecheck`, `pnpm --dir web lint` y tu spec de Playwright.
Informe: `progress/pantalla-bitacora/informe-web.md`.

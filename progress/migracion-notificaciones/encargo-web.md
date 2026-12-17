# Encargo: campana y panel de notificaciones (12)

Worktree: `.claude/worktrees/notificaciones-12`. Reglas: `encargo-comun.md`. Requisitos: **R13 a R16**.

## Tus archivos

`web/src/lib/api/notificaciones.ts`, `web/src/lib/ui/CampanaNotificaciones.tsx`, `web/src/lib/ui/MarcoApp.tsx` (solo el espacio para la campana), `web/src/lib/auth/marco.tsx`, `web/src/routes/_monitoreo.tsx`, `web/e2e/notificaciones.spec.ts`, la parte de notificaciones de `web/e2e/api-sintetica.ts` y sus pruebas.

## Puntos que hay que cuidar

- El contrato lo genera otro agente en `web/src/lib/api/tipos.ts`. Cuando exista `progress/migracion-notificaciones/contrato-listo.md`, úsalo. Mientras, avanza con un tipo local igual a R4 y cámbialo antes de entregar.
- `Confirmaciones` (los avisos) hoy solo envuelve al `Outlet`. La campana vive en el marco, así que tiene que envolverlo también.
- La campana solo existe para monitoreo. Con un rol de cliente no hay botón ni peticiones (R13).
- `/despacho` acepta `cliente_id`, `desde` y `hasta` (`validarCola` en `web/src/lib/dominio/filtrosViajes.ts`).
- R16: la primera carga no dispara avisos, porque todo parecería nuevo. El permiso de avisos de escritorio se pide solo al pulsar la opción del pie, nunca solo. Con la pestaña oculta, el sondeo sigue únicamente si el permiso está concedido.
- Si falla el marcado, conserva los lotes y el contador anteriores.
- En celular el panel no puede desbordar ni quedar debajo de la barra inferior.
- Foco al abrir, Escape y clic fuera devuelven el foco al botón. Objetivos de 44 × 44 px.

Pruebas: vitest con reloj simulado para R16, y Playwright con `E2E_PUERTO=4175` a 1440, 1024, 768 y 390 px con axe completo y el panel abierto. Capturas 1440 y 390 en `progress/migracion-notificaciones/`.

Informe: `progress/migracion-notificaciones/informe-web.md`.

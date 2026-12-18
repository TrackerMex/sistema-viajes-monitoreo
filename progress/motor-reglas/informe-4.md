# Informe 4 — SSE web, campana, admin y Playwright (18, parte 4)

| R-id | Prueba |
|---|---|
| R18 | `useEventos.test.tsx` (6/6): invalidación por tipo según web-sse-plan §1, `["fase"]` nunca, ping sin efecto, 401 una sola vez, cierre al dejar de ser monitoreo; `notificaciones.test.tsx` ajustado: sin intervalo de sondeo para planificaciones (el refresco llega por foco/SSE) |
| R22 | `ReglasAdmin.test.tsx`: tabla con umbral por fila, rango junto al campo, Toast «Regla guardada.», solo lectura deshabilita; ruta `/admin/reglas` + pestaña «Reglas» (el layout de la 14 niega al monitorista sin montar la vista) |
| R23 | `web/e2e/motor-reglas.spec.ts` (puerto 4183): panel y diálogo en Inicio, admin al admin y negado al monitorista; axe, sin desbordamiento y 44 × 44 en el diálogo |
| R24 (admin) | `ReglasAdmin.test.tsx::R24: si el guardado falla, conserva lo capturado y ofrece Reintentar` |

Motivos de los cambios a pruebas aprobadas y diferencias con las capturas
de referencia: `progress/impl_motor-reglas.md`. La nota del hook SSE quedó
en `docs/conventions.md`.

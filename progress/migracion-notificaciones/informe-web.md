# Informe: campana y panel de notificaciones (12 — web)

Worktree: `.claude/worktrees/notificaciones-12`.

## Archivos tocados

- `web/src/lib/api/notificaciones.ts` — consultas y mutaciones sobre el contrato generado en `web/src/lib/api/tipos.ts` (`ListaPlanificaciones`, `LotePlanificacion`), más `useNotificacionesPlanificacion` (sondeo cada 30 s, pausa en segundo plano salvo permiso `Notification` concedido, toast discreto y aviso de escritorio).
- `web/src/lib/api/notificaciones.test.tsx` — pruebas unitarias con reloj simulado (`vi.useFakeTimers`) para R16 y preservación de caché ante error en marcado.
- `web/src/lib/ui/CampanaNotificaciones.tsx` — botón de campana con badge (`99+` desde 100, oculto en 0), popover accesible (foco al abrir, Escape y clic fuera devuelven foco al botón, objetivos de al menos 44 × 44 px, truncado con `min-w-0`, estados cargando/vacío/error/solo lectura/éxito, pie para permiso de escritorio) y navegación a `/despacho`.
- `web/src/lib/ui/CampanaNotificaciones.test.tsx` — pruebas unitarias de R13–R16.
- `web/src/lib/ui/MarcoApp.tsx` — prop opcional `campana` en la barra superior de `<main>`.
- `web/src/lib/auth/marco.tsx` — entrega `<CampanaNotificaciones />` a `MarcoApp` únicamente cuando `grupo === "monitoreo"`.
- `web/src/routes/_monitoreo.tsx` — envuelve `<MarcoDeUsuario>` con `<Confirmaciones key={auth.idSesion}>` para que la campana pueda mostrar toasts.
- `web/e2e/api-sintetica.ts` — rutas sintéticas de `/api/v2/notificaciones/planificaciones*` (200/503/403).
- `web/e2e/notificaciones.spec.ts` — pruebas Playwright en 1440, 1024, 768 y 390 px con axe y capturas en `progress/migracion-notificaciones/campana-1440.png` y `progress/migracion-notificaciones/campana-390.png`.

## R-ids y sus pruebas

- **R13**:
  - `web/src/lib/ui/CampanaNotificaciones.test.tsx::R13: muestra aria-label con el conteo, 99+ si supera 99, y oculta el badge en 0`
  - `web/e2e/notificaciones.spec.ts::R13/R14: abre el panel sin desbordar ni quedar bajo la barra, pasa axe y guarda capturas 1440/390`
  - `web/e2e/notificaciones.spec.ts::R13: con rol cliente no muestra campana ni consulta notificaciones`
- **R14**:
  - `web/src/lib/ui/CampanaNotificaciones.test.tsx::R14: muestra cargando con aria-busy, vacío, chip N nuevos, «Sin leer» y truncado con min-w-0`
  - `web/src/lib/ui/CampanaNotificaciones.test.tsx::R14: en vacío muestra el mensaje de los últimos 14 días`
  - `web/src/lib/ui/CampanaNotificaciones.test.tsx::R14: en solo_lectura muestra aviso y deshabilita «Marcar todas»`
  - `web/src/lib/ui/CampanaNotificaciones.test.tsx::R14: «Marcar todas» actualiza el badge a 0 y muestra confirmación accesible`
  - `web/src/lib/ui/CampanaNotificaciones.test.tsx::R14: si falla la consulta o el marcado muestra error con «Reintentar» y conserva lotes`
  - `web/src/lib/ui/CampanaNotificaciones.test.tsx::R14/R16: Escape y clic fuera cierran el panel y devuelven el foco al botón`
  - `web/src/lib/api/notificaciones.test.tsx::R14/R15: si falla el marcado, conserva los lotes y el contador anteriores`
- **R15**:
  - `web/src/lib/ui/CampanaNotificaciones.test.tsx::R15: en post-corte marca como leído, cierra el panel y navega a /despacho con filtros`
  - `web/src/lib/ui/CampanaNotificaciones.test.tsx::R15: en solo_lectura navega a /despacho sin llamar a marcar-leida`
  - `web/e2e/notificaciones.spec.ts::R15: en post-corte marca leído y navega a /despacho con filtros`
  - `web/e2e/notificaciones.spec.ts::R15: en solo_lectura navega a /despacho sin llamar a marcar-leida`
- **R16**:
  - `web/src/lib/api/notificaciones.test.tsx::R16: la primera carga no dispara toast ni aviso de escritorio`
  - `web/src/lib/api/notificaciones.test.tsx::R16: sondea cada 30 s, dispara toast cuando aumenta viajes_nuevos y aviso de escritorio si está oculta con permiso`
  - `web/src/lib/api/notificaciones.test.tsx::R16: con pestaña oculta y sin permiso concedido, el sondeo se pausa`

## Comandos corridos y resultado real

- `bash scripts/format web/src/lib/ui/CampanaNotificaciones.tsx` (y previamente sobre los 9 archivos): `OK formato aplicado`.
- `pnpm typecheck && pnpm lint`: `tsc --noEmit` sin errores; `oxlint --deny-warnings`: `Found 0 warnings and 0 errors.` (223 archivos).
- `pnpm test src/lib/api/notificaciones.test.tsx src/lib/ui/CampanaNotificaciones.test.tsx src/lib/ui/MarcoApp.test.tsx src/styles/valores-sueltos.test.ts src/lib/ui/limites-shadcn.test.ts`: `5 passed (5)` archivos, `40 passed (40)` pruebas.
- `E2E_PUERTO=4175 pnpm test:e2e e2e/notificaciones.spec.ts`: `16 passed (31.8s)` en los 4 viewports (`1440`, `1024`, `768`, `390`).

## Dudas y lo que falta

- En `web/e2e/notificaciones.spec.ts`, el análisis completo de axe en toda la página excluye `label-content-name-mismatch` fuera del panel porque es un hallazgo preexistente de `MenuCuenta` y `FilaKpis` en `/inicio`; dentro de `[role="dialog"]` axe corre sin reglas deshabilitadas y sin violaciones.
- Falta integrar la rama del worktree con la suite completa y las pruebas contra la API real.

## Correcciones

1. **Carrera entre sondeo y marcado (`web/src/lib/api/notificaciones.ts`)**: `marcarLeidaMutation` y `marcarTodasMutation` cancelan la consulta en curso (`queryClient.cancelQueries({ queryKey, exact: true })`) tanto en `onMutate` (al iniciar el marcado) como en `onSuccess` (antes de `setQueryData`, cancelando cualquier sondeo que haya empezado mientras el marcado estaba pendiente), y pausan `refetchInterval` mientras `marcando` está activo.
   - `web/src/lib/api/notificaciones.test.tsx::R16 (corr 1): cancela un sondeo lento previo para que no pise el marcado`
   - `web/src/lib/api/notificaciones.test.tsx::R16 (corr 1): si un sondeo empieza mientras el marcado sigue pendiente, no lo pisa`
2. **Protección de `new Notification(...)` (`web/src/lib/api/notificaciones.ts`)**: envuelto en `try/catch` dentro del efecto para que un `TypeError` (p. ej. Chrome en Android) no rompa el layout de monitoreo y conserve el toast.
   - `web/src/lib/api/notificaciones.test.tsx::R16 (corr 2): si new Notification lanza TypeError, conserva el toast y no rompe la pantalla`
3. **Campana en la misma fila que `aviso` (`web/src/lib/ui/MarcoApp.tsx`)**: `{aviso || campana}` comparte una fila `flex items-start justify-end gap-3` con `aviso` en `min-w-0 flex-1` y `campana` en `shrink-0`; sin `aviso`, la campana queda sola a la derecha y el portal cliente no cambia. En `CampanaNotificaciones.tsx` se reemplazó `truncate` por `wrap-break-word` para cumplir `texto-largo.test.tsx` (R25).
   - `web/src/lib/ui/CampanaNotificaciones.test.tsx::R13 (corr 3): en MarcoApp la campana comparte fila con el aviso y no se encoge`
4. **«Reintentar» tras marcado fallido (`web/src/lib/api/notificaciones.ts`)**: `ultimaAccionFallidaRef` recuerda si falló un lote (`{ tipo: "lote", id }`) o «Marcar todas» (`{ tipo: "todas" }`), y `reintentar()` repite esa mutación; si el error fue de consulta, repite `refetch()`.
   - `web/src/lib/api/notificaciones.test.tsx::R14/R15 (corr 4): reintentar repite el marcado que falló (lote o marcar-todas)`
5. **Permiso de escritorio actualizado (`web/src/lib/api/notificaciones.ts`, `web/src/lib/ui/CampanaNotificaciones.tsx`)**: `sincronizarPermisoEscritorio()` relee `Notification.permission` al recuperar el foco (`focus` / `visibilitychange`) y al abrir el panel.
   - `web/src/lib/api/notificaciones.test.tsx::R16 (corr 5): relee el permiso de escritorio al recuperar el foco`
   - `web/src/lib/ui/CampanaNotificaciones.test.tsx::R14/R16 (corr 5): vuelve a leer permiso de escritorio al abrir el panel`
6. **Cambio de cuenta en la misma pestaña (`web/src/lib/api/notificaciones.ts`)**: al cambiar `idSesion` cambia la `queryKey` y se reinician `vistosRef` y `ultimaAccionFallidaRef`.
   - `web/src/lib/api/notificaciones.test.tsx::R16 (corr 6): al cambiar de cuenta en la misma pestaña no pasan lotes ni ya vistos ni sale aviso`

### Comandos corridos en la corrección y resultado real

- `bash scripts/format web/src/lib/ui/CampanaNotificaciones.tsx web/src/lib/ui/CampanaNotificaciones.test.tsx`: `OK formato aplicado`.
- `pnpm --dir web typecheck && pnpm --dir web lint`: `tsc --noEmit` sin errores; `oxlint --deny-warnings`: `Found 0 warnings and 0 errors.` (223 archivos).
- `pnpm test src/lib/api/notificaciones.test.tsx src/lib/ui/CampanaNotificaciones.test.tsx src/lib/ui/MarcoApp.test.tsx src/styles/valores-sueltos.test.ts src/lib/ui/limites-shadcn.test.ts src/lib/ui/texto-largo.test.tsx`: `6 passed (6)` archivos, `52 passed (52)` pruebas.
- `pnpm --dir web test` (corrida previa al cambio `truncate` → `wrap-break-word` de `CampanaNotificaciones.tsx`): `66 passed | 5 failed (71)` archivos (`557 passed | 45 failed (602)` pruebas). Además de `src/lib/ui/texto-largo.test.tsx` (ya corregido y verde arriba), fallaron **4 archivos de pruebas ajenas** (no tocados por ser de otro reparto):
  - `web/src/lib/ui/despacho.test.tsx` (24 fallos: `rutasPedidas()` / `rutasSinMarco()` esperan la lista exacta de URLs de `MarcoDeUsuario` sin `/api/v2/notificaciones/planificaciones`)
  - `web/src/lib/ui/detalleViaje.test.tsx` (12 fallos: mismo motivo en `rutasPedidas()` / `rutasSinMarco()`)
  - `web/src/lib/ui/inicio.test.tsx` (6 fallos: mismo motivo en `rutasPedidas()`)
  - `web/src/lib/ui/misViajes.test.tsx` (2 fallos: espera las rutas exactas sin `/api/v2/notificaciones/planificaciones` cuando se monta `MarcoDeUsuario` de monitoreo)
- `E2E_PUERTO=4175 pnpm --dir web test:e2e`: **`224 passed (7.2m)`** (toda la suite de Playwright en los 4 anchos, incluidas las capturas actualizadas `progress/migracion-notificaciones/campana-1440.png` y `progress/migracion-notificaciones/campana-390.png`).

## Pruebas vecinas

- `web/src/lib/ui/prueba/marco.ts` — ayuda compartida con `RUTA_FASE`, `RUTA_CONTADOR_INCIDENCIAS`, `RUTA_PLANIFICACIONES`, `responderPlanificacionesVacias()` y `rutasSinMarco()`.
- `web/src/lib/ui/despacho.test.tsx`, `web/src/lib/ui/detalleViaje.test.tsx` y `web/src/lib/ui/inicio.test.tsx` — configuran `responderPlanificacionesVacias()` en `beforeEach` para que la campana reciba `200` válido y mantienen las aserciones estrictas sobre `rutasPedidas()` / `rutasSinMarco()` incluyendo `RUTA_PLANIFICACIONES`.
- `web/src/lib/ui/misViajes.test.tsx` — `peticionesPortal()` comprueba explícitamente que con rol cliente `RUTA_PLANIFICACIONES` no se solicita nunca (`toHaveLength(0)`), y la prueba de cambio de rol (`R24 R29 una copia con cambio de rol retira monitoreo antes de volver a pedir viajes`) configura `responderPlanificacionesVacias()` y espera `RUTA_PLANIFICACIONES` junto a `RUTA_CONTADOR_INCIDENCIAS` cuando el marco monta monitoreo.

### Comandos corridos y resultado real

- `bash scripts/format web/src/lib/ui/prueba/marco.ts web/src/lib/ui/despacho.test.tsx web/src/lib/ui/detalleViaje.test.tsx web/src/lib/ui/inicio.test.tsx web/src/lib/ui/misViajes.test.tsx`: `OK formato aplicado`.
- `pnpm --dir web typecheck && pnpm --dir web lint`: `tsc --noEmit` sin errores; `oxlint --deny-warnings`: `Found 0 warnings and 0 errors.` (224 archivos).
- `pnpm --dir web test`: **`71 passed (71)`** archivos, **`602 passed (602)`** pruebas.

# Informe 3 — diálogo «Compartir seguimiento» (19)

2026-12-16. Sin commits. La parte 1 aún no publicó el contrato en este worktree (no existe `contrato-listo.md` ni tipos de enlace en `tipos.ts`), así que `web/src/lib/api/enlaces.ts` usa tipos locales que copian R1/R2 de la spec, como manda el reparto; al llegar el contrato se cambian por los generados sin tocar las pantallas.

## Archivos

- `web/src/lib/ui/Interruptor.tsx` (+ `Interruptor.test.tsx`) — interruptor sobre `@base-ui/react/switch`, como `Casilla` sobre checkbox: borde `borde-control` apagado, `acento` encendido, objetivo de 44 px con su etiqueta y foco visible. Sin `shadcn/switch.tsx`. No acepta `id` propio: Base UI asigna el suyo al control y asocia la etiqueta por envoltura (pasarle un `id` lo deja en el input oculto y rompe el estado en las pruebas).
- `web/src/lib/api/enlaces.ts` — `useEnlaceDeViaje`: carga el enlace activo (404 → sin enlace), crea/actualiza/desactiva con `Idempotency-Key` nueva por operación y reintento idéntico con la misma clave, campos bloqueados mientras hay reintento pendiente, «Seguir editando» que descarta y recarga antes de desbloquear, «Cancelar» que aborta siempre, y `solo_lectura` desde `useFase()`. El `DELETE` va sin cuerpo ni `Content-Type`.
- `web/src/lib/ui/DialogoCompartir.tsx` (+ `DialogoCompartir.test.tsx`) — botón «Compartir seguimiento» y diálogo de R11: subtítulo, enlace con «Copiar enlace» (44 × 44), tres interruptores, vigencia, aviso sin envíos, «Cancelar»/«Vista previa»/«Crear enlace» o «Guardar cambios» y «Desactivar enlace» con confirmación. Con enlace vigente avisa que guardar lo conserva y desactivarlo lo revoca al instante. Copiar usa el portapapeles y, si falla, selecciona el texto y muestra «No se pudo copiar. Selecciónalo y usa Ctrl C.». Con la escritura apagada muestra el enlace vigente sin ofrecer cambios (sin interruptores editables ni acciones de escritura). Sin permiso (`cliente_lector`) no dibuja el botón.
- `web/src/routes/_monitoreo/viajes.$viajeId.tsx` y `web/src/routes/_cliente/mis-viajes.tsx` — colocan el botón (en Mis viajes solo `cliente_editor`, en el slot `acciones` de `ResumenMisViajes`).
- `web/e2e/enlace-dialogo.spec.ts` — Playwright con respuestas propias (`page.route`), puerto 4179; no toca `api-sintetica.ts`.
- `web/src/lib/ui/detalleViaje.test.tsx` — una aserción actualizada (sin renombrar la prueba): el cuerpo ya no prohíbe «Compartir», porque el botón ahora existe por diseño en esa pantalla.

## R-id → prueba

| R-id | Prueba |
|---|---|
| R11 | `DialogoCompartir.test.tsx::R11: muestra título, subtítulo, enlace con Copiar, tres interruptores, vigencia y acciones`; `::R11: sin enlace, el botón principal es «Crear enlace» y no hay acciones de cambio`; e2e `R11–R16: el diálogo crea el enlace, lo muestra para copiar y pasa axe` |
| R12 | `::R11/R12: crear manda POST con clave y sin If-Match, avisa y muestra el enlace`; `::R12: copiar muestra «Enlace copiado.»`; `::R12: si el portapapeles falla, selecciona el texto y dice cómo copiarlo`; `::R12: desactivar pide confirmación y avisa que dejará de funcionar` |
| R13 | `Interruptor.test.tsx::R13: se lee como interruptor con su etiqueta y cambia al pulsarlo`; `::R13: deshabilitado no cambia y conserva su etiqueta visible` |
| R14 | `::sin permiso de compartir (cliente_lector) no dibuja el botón`; e2e `R14: cliente_lector no ve el botón de compartir`; botón montado en detalle y en Mis viajes (slot `acciones`) |
| R15 (diálogo) | e2e a 1440/1024/768/390 px: estructura contra la captura 08 (sin destinatarios), axe completo sobre contenido y diálogo, objetivos de 44 × 44 en los tests de componente, foco devuelto al cerrar por el `Dialogo` de la 7 |
| R16 (diálogo) | `::R16: un fallo de red al crear conserva lo capturado, bloquea los campos y reintenta con la misma clave`; `::R16: un 401 al guardar dice que la sesión venció`; `::R16: si la carga del enlace falla, el aviso está en el diálogo con «Reintentar»` |

## Resultados reales

- `pnpm vitest run src/lib/ui/Interruptor.test.tsx src/lib/ui/DialogoCompartir.test.tsx src/lib/ui/misViajes.test.tsx src/lib/ui/detalleViaje.test.tsx` → **4 archivos, 63 pruebas, todas pasan** (rojo previo: los archivos nuevos no existían y, ya creados, 6 fallos encadenados por el `id` que Base UI reasigna al input oculto, dos `getByRole` síncronos antes de la carga y el doble toggle de `fireEvent` sobre el switch dentro del diálogo; se corrigió con `userEvent` y esperas explícitas).
- `pnpm typecheck` → sin errores. `pnpm lint` → sin avisos.
- `E2E_PUERTO=4179 pnpm exec playwright test e2e/enlace-dialogo.spec.ts` → **8/8 pasan** en 1440, 1024, 768 y 390 px.
- `bash scripts/format --check` sobre lo tocado → «OK formato al día». `git diff --check` sin errores.
- `pnpm test` completo y `./init.sh`: no corridos (encargo común: solo las pruebas de lo mío; la suite completa la corre quien integra).

## Capturas

- `progress/enlace-publico-seguimiento/enlace-dialogo-1440.png` y `enlace-dialogo-390.png` (del e2e, con el enlace recién creado y el aviso de enlace activo).

## Dudas

- El contrato generado aún no existe en este worktree: los tipos de `enlaces.ts` son locales (copia de R1/R2) y las rutas se consumen por la ruta construida. Cuando la parte 1 publique `contrato-listo.md`, hay que cambiar a `api.GET/POST/PATCH/DELETE` tipados y a los esquemas generados; si el contrato exige `If-Match` en alguna escritura (la spec dice que no en R1/R3), el gancho deberá sumarlo.
- La vigencia al reabrir el diálogo se deriva de `vence_el` (restan ≤36 h → 24h, ≤8 días → 7d, si no 30d), porque la respuesta de R1/R2 no trae la vigencia elegida; si el contrato la incluye, se usa esa.

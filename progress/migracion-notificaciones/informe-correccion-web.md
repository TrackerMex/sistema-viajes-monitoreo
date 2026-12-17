# Informe — Correcciones web de la revisión (12)

Fecha: 2026-12-16. Worktree: `.claude/worktrees/notificaciones-12`. Solo se tocó `web/` y este
informe (la API la corrige otra persona en paralelo; sus archivos modificados no son de este
encargo). Hallazgos según `progress/review_migracion-notificaciones.md`; cada punto con su
prueba roja primero. Las pruebas existentes conservan su nombre.

## Cambios por hallazgo

- **B1 (R16).** Lo ya visto dejó de vivir en el componente: ahora vive en un `WeakMap` por
  `QueryClient` con la sesión activa (`entradaVistos` en `web/src/lib/api/notificaciones.ts`),
  así sobrevive al remontaje de la campana cuando el marco revisa la sesión por una copia nueva
  (y la caché de lotes se vacía), y se reinicia al cambiar de cuenta o cerrar sesión (la entrada
  guarda un solo `idSesion`; si cambia, se descarta). Pruebas: de hook
  `R16/B1: al remontar el hook con el mismo QueryClient y sesión, lo ya visto se conserva y el lote nuevo avisa una vez`
  (desmonta y remonta con la misma sesión vaciando la caché de lotes, como el marco), y con el
  marco real `R16/B1: si la fase responde antes que los lotes, sale un solo aviso` y
  `R16/B1: si los lotes llegan antes que la fase, sale un solo aviso y no se repite al remontar`
  (app completa en `/inicio` con `ultimo_refresco` cambiando; en el segundo caso el aviso se
  cierra a mano antes de la copia nueva para comprobar que no reaparece).
- **B2 (R16).** La extracción de avisos quedó en `avisarDeNuevas`: en el `onSuccess` de marcar un
  lote se comparan los lotes de la respuesta contra lo ya visto **antes** de guardarlos, se
  excluye el lote recién marcado y se avisa solo por los que llegan por primera vez con
  `viajes_nuevos` mayor; «Marcar todas» sigue sin repetir avisos de nuevas (solo su confirmación
  de éxito). Prueba: `R16/B2: un lote que llega en la respuesta de una marca avisa una vez y marcar todas no repite`.
- **B3 (R16).** La prueba `R16 (corr 1): si un sondeo empieza mientras el marcado sigue pendiente, no lo pisa` (mismo nombre) ahora dispara `visibilitychange` (con burbuja hasta `window`, que es donde escucha TanStack Query, y `document.hasFocus()` simulado porque happy-dom no tiene el foco), **exige el segundo GET** (`llamadaGet` en 2) y se quitó el `if` que saltaba la comprobación: la respuesta lenta del sondeo se resuelve siempre y se afirma que no pisa la marca.
- **B4 (R16).** El hook escucha `focus` de ventana como `fase.ts:135-145`: `refetchQueries(..., { cancelRefetch: false })` sobre su clave, sin desactivar el `refetchOnWindowFocus` de TanStack (que cubre `visibilitychange`); al compartir la petición en curso, un regreso produce una sola consulta. Prueba: `R16/B4: volver desde otra ventana sin ocultar la pestaña refresca una sola vez` (foco solo → +1 GET; foco + visibilidad a la vez → +1 GET, no dos).
- **B5 (R15).** En `CampanaNotificaciones.tsx`, `alAbrirLote` captura sesión y panel al pulsar y solo navega si al responder el panel sigue abierto y la sesión es la misma; en el hook, los `onSuccess` de las marcas no escriben caché ni vistos si la entrada ya es de otra sesión. Pruebas: `R15/B5: si la persona cierra el panel con la marca pendiente, al responder no navega` (campana, con `Escape` de por medio) y `R15/B5 (hook): si la cuenta cambia con la marca pendiente, su respuesta no pisa la caché ni avisa`.
- **N3.** El error de una marca deja de mostrarse cuando un sondeo **posterior** al fallo sale bien (marcas de tiempo de éxito/error; el éxito que ya había no lo borra al aparecer). Prueba: `R14/N3: el aviso de error se quita cuando un sondeo posterior sale bien`.
- **N4.** «Avisos de escritorio activados» ya no usa `text-ok` (verde reservado a estados de la operación, `docs/visual-direction.md` §9); el ícono hereda el tono tenue del pie. Prueba: `R14/N4: «Avisos de escritorio activados» no usa el verde de estado`.
- **N5.** El aviso de lotes nuevos ya no usa el ícono de éxito: `Toast.tsx` admite un segundo argumento (`esAviso`) y pinta `BellRing` en vez de `CircleCheck` (la confirmación de «marcadas como leídas» conserva el ícono de éxito); el chip «N nuevos» de la campana ahora lleva ícono (`BellRing`). Pruebas: `R14/N5: el chip de nuevos lleva ícono y el aviso de lote nuevo no usa el de éxito` (chip con `svg` y Toast con `lucide-bell-ring`, sin `lucide-circle-check`).
- **N6.** El aviso de escritorio lleva `tag: "planificaciones"` (con dos pestañas no se duplica). Prueba: `R16/N6+N8: el aviso de escritorio lleva tag y no sale con la pestaña visible; sondear lo mismo no repite el aviso` (también cubre N8: visible no sale y sondear lo mismo no reavisa).
- **N7.** Los tres esqueletos ya no anuncian tres veces: solo el primero lleva la etiqueta «Cargando planificaciones» y los demás van sin texto. Prueba: `R14/N7: la carga se anuncia una sola vez`.
- **N8.** Pruebas nuevas que fallarían si se rompe lo citado: repetir el aviso de un lote ya visto y el aviso de escritorio con la pestaña visible (`R16/N6+N8…`, arriba), navegar aunque falle la marca (`R15/N8: si la marca falla no navega y el panel conserva el lote con el aviso`, en `CampanaNotificaciones.test.tsx`) y `99` mostrado como «99+» (`R13/N8: 99 sin leer se muestra como «99», no «99+»`).

Actualizaciones de expectativas por B4 (sin renombrar ninguna prueba): al recuperar el foco ahora
sale también la consulta de planificaciones, así que suman una petición a la lista exacta que
comparan `R22 R24 R9 una copia nueva actualiza el detalle una vez y mantiene el tramo elegido`
(`detalleViaje.test.tsx`) y `R24 R29 una copia con cambio de rol retira monitoreo antes de volver a pedir viajes` (`misViajes.test.tsx`).

## Mutaciones comprobadas (roto a propósito, restaurado después)

- **Sin `cancelQueries` en los dos `onSuccess`:** la prueba de B3 cae (`expected 1 to be 0`: el sondeo lento pisa la marca). Restaurado.
- **Sin el aviso de error del panel** (bloque del `Aviso` sustituido por `{null}`): caen `R14: si la primera consulta falla…` y `R14: si falla una recarga con lotes en pantalla…`. Restaurado; el `git diff` de `CampanaNotificaciones.tsx` no muestra ese bloque.

## Resultados reales

- TDD: la tanda nueva falló en rojo antes de los cambios (B1 con caché vaciada al remontar, B2, B4, N3, N6, creador/avisos según el punto) y quedó en verde tras ellos.
- `pnpm --dir web test src/lib/api/notificaciones.test.tsx src/lib/ui/CampanaNotificaciones.test.tsx` → **38 passed** (16 + 22).
- `pnpm --dir web test` (suite completa) → **71 archivos, 619 passed**. Una primera corrida bajo carga paralela tuvo 2 fallos en las pruebas de copia nueva de `detalleViaje`/`misViajes` (las listas exactas de peticiones, actualizadas por B4 ya); repetidas solas pasaron y la corrida completa posterior quedó en 619 sin fallos.
- `pnpm --dir web typecheck` → sin errores. `pnpm --dir web lint` → limpio. `bash scripts/format` sobre lo tocado y `--check` posterior → «OK formato al día».
- `E2E_PUERTO=4175 pnpm --dir web test:e2e e2e/notificaciones.spec.ts` → **16 passed** (cuatro anchos). Playwright reescribió `campana-1440.png` y `campana-390.png`: **no se restauraron**, porque la pantalla sí cambió a la vista —el chip «2 nuevos» ahora lleva el ícono de campana—, como pide el encargo que se diga aquí.

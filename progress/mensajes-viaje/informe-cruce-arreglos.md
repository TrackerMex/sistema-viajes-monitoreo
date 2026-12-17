# Informe — correcciones de la revisión cruzada web de la 23

Fuente: `cruce-web.md` (H1–H6, mutaciones M1–M10) y las enmiendas de R2/R10
del 2026-12-16. Sin commits. Solo este worktree. Pruebas rojas primero: los
13 casos nuevos de H1–H6 fallaron contra el código anterior antes de tocarlo
(70 pasaban, 13 rojas en las suites tocadas).

## H1 — Cambiar de viaje o sesión arrastraba borrador, error y clave

- **Causa:** `ConversacionViaje` y `DialogoAvisoOperador` conservaban su
  estado al cambiar `viajeId` (misma instancia en Mis viajes) y una
  continuación tardía podía pintar sobre la vista nueva.
- **Arreglo (en la causa, la identidad):** el componente exportado lee la
  sesión de `SesionActiva` y monta la interna con
  `key={viajeId:sesion}`; al cambiar, la instancia anterior se desmonta
  entera. Además cada envío lleva su `AbortController` (abortado al
  desmontar) y una guarda de «vivo» antes de Toast, `window.open` e
  invalidaciones: una respuesta tardía no toca la vista nueva.
- **Pruebas:** `ConversacionViaje.test.tsx::R10/H1: al cambiar de viaje se
  descartan borrador, error y envío pendiente`,
  `::R10/H1: una respuesta tardía del viaje anterior no toca el nuevo`,
  `::R10/H1/H6: al cambiar de sesión se descartan el borrador y se vuelve a
  pedir la conversación`; `DialogoAvisoOperador.test.tsx::R11/H1: al cambiar
  de viaje se descartan borrador, error y envío pendiente`,
  `::R11/H1: al cambiar de sesión el diálogo vuelve a empezar`.

## H2 — La clave de idempotencia se reutilizaba con otro cuerpo

- **Causa:** `claveRef` guardaba solo la clave y nunca se limpiaba tras una
  respuesta clara (400/409/solo_lectura) ni al cancelar a medio envío.
- **Arreglo:** la clave queda ligada a su cuerpo
  (`{clave, cuerpo}`): si el cuerpo cambia, nace clave nueva; solo se
  conserva para reintentar el mismo texto tras un resultado incierto. Con
  respuesta clara del servidor la clave se descarta. En el aviso, cancelar a
  medio envío aborta la petición y deja el pendiente marcado como incierto:
  al reabrir, el diálogo muestra «El aviso pudo haberse registrado» con
  «Reintentar» idéntico (mismo cuerpo y clave) o «Empezar otro» (descarta
  clave y cuerpo, el campo queda bloqueado hasta elegir).
- **Pruebas:** `ConversacionViaje.test.tsx::R10/H2: si el cuerpo cambia tras
  un 400, la clave de idempotencia es otra`;
  `DialogoAvisoOperador.test.tsx::R11/H2: si el cuerpo cambia tras un 400,
  la clave de idempotencia es otra`,
  `::R11/H2/M4: cancelar a medio envío aborta la petición; al reabrir se
  avisa de la incertidumbre y «Reintentar» repite cuerpo y clave`,
  `::R11/H2: tras cancelar a medio envío, «Empezar otro» descarta la clave y
  el cuerpo inciertos`.

## H3 — Historial largo: contrato nuevo de R2 (`limite`, `antes_de`, `hay_anteriores`)

- **Causa:** se pedía `limite=100` desde el mensaje más antiguo; con más de
  100 mensajes los recientes quedaban ocultos.
- **Arreglo:** la consulta abre con los 50 más recientes
  (`?limite=50`); si `hay_anteriores`, el botón «Ver mensajes anteriores»
  pide `?limite=50&antes_de=<id más antiguo visible>` y agrega el lote
  arriba, sin duplicar (dedup por id) y sin mover lo que se lee. Los lotes
  cargados viven en estado propio, así que el sondeo de la página reciente
  no los borra. Suites huésped (`detalleViaje`, `misViajes`,
  `seleccionCliente`) y el fake del e2e quedaron en el contrato nuevo
  (`limite=50`, `hay_anteriores`, `antes_de`).
- **Prueba:** `ConversacionViaje.test.tsx::R10/R2: abre en los más recientes
  y «Ver mensajes anteriores» agrega arriba sin duplicar ni perderlos con
  el sondeo` (120 mensajes: abre en 71–120, baja a 1–20 y el sondeo con el
  121 no pierde ni duplica).

## H4 — Las campanas consultaban sin sesión

- **Causa:** `CampanaMensajes` y `CampanaNotificaciones` pasaban
  `habilitado: true` sin mirar `idSesion`.
- **Arreglo:** `habilitado: idSesion !== null` en la campana de mensajes del
  cliente y en las dos secciones de la de monitoreo.
- **Pruebas:** `CampanaMensajes.test.tsx::R12/H4: sin sesión la campana no
  consulta las notificaciones de mensajes`;
  `CampanaNotificaciones.test.tsx::R12/H4: sin sesión ninguna de las dos
  secciones consulta` (contadores de peticiones en cero).

## H5 — Error prematuro al salir del campo y mensajes nuevos sin anunciar

- **Causa:** el `onBlur` validaba aunque nadie hubiera tocado el campo; el
  sondeo traía mensajes sin anunciarlos.
- **Arreglo:** se quitó la validación en `onBlur` de la conversación y del
  diálogo de aviso (la validación vive en el envío y en la revalidación tras
  mostrar error). Un único `<output className="sr-only" aria-live="polite">`
  fuera de la lista anuncia solo el resumen («1 mensaje nuevo»); la `<ul>`
  no tiene región viva. Lo que la propia persona acaba de enviar se marca
  como visto y no se anuncia a sí misma.
- **Prueba:** `ConversacionViaje.test.tsx::R13/H5: salir de un campo intacto
  no marca error y el sondeo anuncia solo el resumen` (un solo `<output>`,
  `aria-live` en la lista ausente).

## H6 — La clave de la consulta no llevaba la sesión

- **Arreglo:** `queryKey: ["viaje-mensajes", idSesion, viajeId]` (la sesión
  sale de `SesionActiva`, la misma identidad que desmonta la interna).
- **Prueba:** la de H1/H6 arriba (al cambiar de sesión se vuelve a pedir la
  conversación y el borrador se descarta).

## Pruebas que faltaban (M1, M3, M4, M8, M9, M10) y mutaciones

Cada mutación se aplicó, se corrió su prueba en rojo y se revirtió editando
(sin `git checkout`); se verificó que no quedara resto «MUTACIÓN» en el
árbol.

| Mutación | Prueba nueva | Resultado al mutar |
|---|---|---|
| M1 quitar `refetchInterval` | `ConversacionViaje.test.tsx::R10/M1: el sondeo vuelve a pedir la conversación a los 30 s` | Roja; revertida |
| M3 quitar el límite >2000 | `::R10/M3: un cuerpo de más de 2000 caracteres no se envía y el error queda asociado` | Roja; revertida |
| M4 quitar el `abort()` al cancelar | `DialogoAvisoOperador.test.tsx::R11/H2/M4:...` (afirma `señal.aborted`) | Roja; revertida |
| M8 quitar `noLeidos === 0` del `disabled` | `CampanaNotificaciones.test.tsx::R12/M8: «Marcar mensajes» va deshabilitado sin mensajes sin leer y habilitado con ellos` | Roja; revertida |
| M9 quitar `cancelQueries` del `onError` de marcarLeida | `notificaciones-mensajes.test.tsx::R12/N16:...` (ahora también afirma `señal.aborted`) y variante nueva de marcarTodas `::R12/N16/M9` | Roja; revertida |
| M10 pasar `idSesion={null}` en el marco | `marco-fase.test.tsx::R12/M10: el marco del cliente pide la campana de mensajes con su sesión` | Roja; revertida |

Extra en la misma línea: `DialogoAvisoOperador.test.tsx::R11: más de 1000
caracteres no se envía y el error queda asociado`.

## Comandos y resultados reales

- Suites tocadas (rojo primero): 13 fallas nuevas contra el código anterior,
  como se esperaba.
- `pnpm vitest run` de las 9 suites tocadas: verde (137 pruebas en la
  pasada conjunta previa a las mutaciones).
- `pnpm lint`: 0. `pnpm typecheck`: 0.
- `pnpm test` completo: **1026/1026** en 98 archivos (dos corridas).
- `E2E_PUERTO=4181 pnpm exec playwright test e2e/mensajes-viaje.spec.ts
  e2e/mensajes-campana.spec.ts`: **20 pasadas, 8 omitidas** (por ancho). El
  fake del e2e de la conversación ya responde el contrato nuevo.
- `bash scripts/format` sobre lo tocado: aplicado.

## Tipos generados: pendiente

Al terminar no existe `progress/mensajes-viaje/contrato-listo.md` ni cambios
en `api/` o `tipos.ts` (revisado al llegar al final). Los tipos locales
siguen copiando R2/R3 —ya con el contrato nuevo de R2—; el cambio a los
generados queda para cuando la parte 1 publique el contrato, acotado a los
tipos locales y a las llamadas de `ConversacionViaje.tsx` y
`DialogoAvisoOperador.tsx`, sin tocar la pantalla.

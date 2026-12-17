# Informe — parte 2 de mensajes-viaje (23): conversación y aviso al operador

Sin commits, como mandan las reglas comunes. Trabajado solo en este
worktree. Al cerrar esta parte **no existía**
`progress/mensajes-viaje/contrato-listo.md` (la parte 1 sigue en paralelo),
así que los tipos siguen siendo los locales que copian R2/R3/R6; el cambio
a los generados queda pendiente de ese archivo y no debe tocar la pantalla.

## Archivos

- `web/src/lib/ui/ConversacionViaje.tsx` (nuevo): panel de la conversación
  (R10). Lista con `Avatar` decorativo, `autor_nombre`, etiqueta de origen
  («Monitoreo» / «Cliente» / «Aviso de monitoreo»), hora CDMX con
  `formatearFechaHora` y cuerpo como texto literal (`whitespace-pre-wrap` +
  `wrap-break-word`, sin `dangerouslySetInnerHTML`). Formulario con área
  propia de 1–2000 caracteres (etiqueta visible, conteo `n/2000`, error
  asociado con `aria-describedby`/`aria-invalid`), botón principal
  «Enviar mensaje», `Toast` «Mensaje enviado.» al confirmar y `Aviso` junto
  al formulario si falla. Sondeo con `refetchInterval` de 30 000 ms (patrón
  de la 12). Con `solo_lectura` (de `useFase`) el envío va deshabilitado con
  su aviso y el historial sigue visible; el formulario nunca se gatea por
  rol, así que `cliente_lector` sí puede enviar. Ante un fallo sin respuesta
  clara (red o 5xx), «Reintentar» repite el mismo cuerpo con la **misma**
  `Idempotency-Key` y los campos quedan bloqueados; «Seguir editando»
  desbloquea. Un error en la primera carga no desmonta el formulario: el
  texto tecleado durante la espera sobrevive (probado).
- `web/src/lib/ui/DialogoAvisoOperador.tsx` (nuevo): botón «Avisar al
  operador por WhatsApp» y diálogo (R11) con área de 1–1000 caracteres,
  conteo y error asociado. Llama `POST /avisos-operador` con
  `Idempotency-Key`; **solo tras el 201** abre la `wa.me` devuelta con
  `window.open(url, "_blank", "noopener,noreferrer")` y muestra el `Toast`
  «Aviso registrado en la bitácora». Con 400 / 503 `solo_lectura` no se abre
  pestaña, el texto se conserva y el diálogo sigue abierto. «Cancelar»
  aborta incluso a medio envío y lo capturado no se pierde. El teléfono
  nunca se muestra en la interfaz.
- `web/src/lib/ui/shadcn/textarea.tsx` (nuevo): creado con
  `pnpm exec shadcn add textarea` (solo registro oficial) y adaptado a los
  tokens del proyecto como el `input` (min-h-11, `borde-control`, foco
  `foco`, error `retraso`). La dependencia temporal `cn` que trajo el CLI se
  quitó (`pnpm remove cn`); `web/package.json` y `web/pnpm-lock.yaml`
  quedaron sin cambios netos. No se tocó `Campo.tsx`.
- `web/src/routes/_monitoreo/viajes.$viajeId.tsx`: +4 líneas (imports,
  `DialogoAvisoOperador` junto a «Compartir seguimiento» y
  `ConversacionViaje` en la columna principal, tras la tabla de horarios).
  Sin exports nuevos (solo `Route`).
- `web/src/routes/_cliente/mis-viajes.tsx`: +2 líneas (import y
  `ConversacionViaje` tras `ResumenMisViajes`, fuera de su slot
  `acciones`). Sin botón de WhatsApp.
- `web/e2e/mensajes-viaje.spec.ts` (nuevo): respuestas propias con
  `page.route` tras `instalarApiSintetica` (fase encendida y rutas
  `.../mensajes` y `.../avisos-operador` con almacén en memoria). No se tocó
  `web/e2e/api-sintetica.ts`.
- Capturas: `progress/mensajes-viaje/mensajes-1440.png` y
  `mensajes-390.png` (panel a ambos anchos, con el HTML literal, la palabra
  larga partida, el conteo y el `Toast`).

Bug encontrado por las pruebas y corregido en esta parte: el primer código
leía `error.mensaje`, pero `ErrorDeApi` no expone esa propiedad (el texto va
en `error.message`, como en el resto de la web); el aviso de error no se
veía. Además, el 503 `solo_lectura` quedaba atrapado en la rama genérica de
reintento: ahora esa respuesta clara se enseña tal cual, sin bloquear el
texto.

## R-id → prueba

| R-id | Prueba |
|---|---|
| R10 | `web/src/lib/ui/ConversacionViaje.test.tsx::R10: muestra los tres orígenes con su etiqueta, autor y hora de Ciudad de México` |
| R10 | `::R10: enviar un mensaje válido muestra el Toast y el mensaje aparece en la lista` |
| R10 | `::R10: un fallo al enviar conserva el texto y muestra el Aviso junto al formulario` |
| R10 | `::R10: tras una pérdida de respuesta, «Reintentar» repite cuerpo y clave con los campos bloqueados` |
| R10 | `::R10: con solo_lectura el envío va deshabilitado con su aviso y el historial sigue visible` |
| R10 | `::R10: un cuerpo con HTML se ve como texto literal, sin crear nodos` |
| R10 | `::R10: cliente_lector puede enviar (el formulario no se gatea por rol editor)` |
| R10 | `::R10: el formulario muestra el conteo sobre el máximo de 2000` |
| R11 | `web/src/lib/ui/DialogoAvisoOperador.test.tsx::R11: al confirmar con 201 abre wa.me en pestaña nueva con noopener,noreferrer y muestra el Toast, sin enseñar el teléfono` |
| R11 | `::R11: con 400 no se abre ninguna pestaña y el texto se conserva en el diálogo` |
| R11 | `::R11: con 503 solo_lectura no se abre pestaña y el texto se conserva` |
| R11 | `::R11: sin escritura nativa el envío va deshabilitado con su aviso` |
| R11 | `::R11: la validación de 1 a 1000 caracteres va asociada al área y no llama a la API` |
| R13 | `ConversacionViaje.test.tsx::R13: cargando muestra el esqueleto solo en la lista y el formulario ya está` (se teclea durante la espera y el texto sobrevive) |
| R13 | `::R13: vacío con su mensaje` («Aún no hay mensajes en este viaje.») |
| R13 | `::R13: error en la primera carga muestra «Reintentar» y conserva el formulario` |
| R13 | `::R13: una palabra larguísima se parte sin truncar` (400 caracteres sin espacios) |
| R13 | `::R13: el error de campo va asociado al área con aria-describedby y aria-invalid` |
| R10/R13 | `web/e2e/mensajes-viaje.spec.ts::R10 R13: conversación en el detalle a 1440 y 390, envío, 44 px, axe y captura` |
| R11 | `web/e2e/mensajes-viaje.spec.ts::R11: el aviso abre wa.me solo tras el 201, con noopener,noreferrer y sin enseñar el teléfono` (incluye el 400 previo sin pestaña) |
| R10/R11 | `web/e2e/mensajes-viaje.spec.ts::R10: en Mis viajes el panel existe, el cliente envía y nunca aparece el botón de WhatsApp` |

Mutación verificada: al añadir «cerrar el diálogo al fallar» en
`DialogoAvisoOperador`, la prueba `R11: con 400...` pasa a rojo; revertido
después (sin `git checkout`).

## Comandos corridos y resultado real

- `pnpm vitest run src/lib/ui/ConversacionViaje.test.tsx src/lib/ui/DialogoAvisoOperador.test.tsx`:
  **18/18**.
- `pnpm vitest run src/salida-del-build.test.ts` (junto a las dos anteriores):
  **27/27** — el paquete principal sigue dentro del presupuesto de
  500 000 bytes; nada nuevo entra al arranque.
- `E2E_PUERTO=4181 pnpm exec playwright test e2e/mensajes-viaje.spec.ts --project=1440 --project=390`:
  **4 pasadas, 2 omitidas** (las de flujo completo, solo a 1440). Incluye axe
  completo (con la única exclusión preexistente del menú de cuenta que ya
  documenta `planificar.spec.ts`), controles ≥ 44 × 44 (botones, enlaces,
  `input`, `select` y `textarea`) y cero desbordamiento horizontal a 1440 y
  390.
- Suites huésped: `E2E_PUERTO=4181 pnpm exec playwright test e2e/detalle-viaje.spec.ts e2e/mis-viajes.spec.ts --project=1440`:
  **12/12** (los textos nuevos no rompieron selectores ajenos).
- `pnpm lint`: limpio (exit 0). `pnpm typecheck`: sin errores en los
  archivos de esta parte; quedan **2 errores ajenos en curso** de la parte 3
  (`src/lib/api/notificaciones-mensajes.ts:76,87` `Cannot find name
  'clienteDeMarcado'`), que no toqué.
- `bash scripts/format` sobre los 8 archivos tocados: aplicado.

## Dudas y lo que falta

- **Pendiente el contrato**: cuando la parte 1 publique
  `contrato-listo.md`, hay que cambiar los tipos locales de
  `ConversacionViaje.tsx` (`MensajeDeViaje`, respuesta de la lista) y
  `DialogoAvisoOperador.tsx` (`RespuestaAviso`) por los generados y pasar
  las llamadas al cliente tipado, sin cambiar la pantalla. Si la lista de
  campos difiere de R2 (p. ej. nombres), las pruebas unitarias con API
  simulada se ajustan en el mismo cambio.
- La parte 3 está escribiendo en este mismo worktree
  (`CampanaNotificaciones.tsx`, `marco.tsx`, `notificaciones-mensajes.ts`…);
  no se tocó ninguno de esos archivos.
- No se corrió la suite web completa ni Playwright entero, como mandan las
  reglas comunes («corre solo las pruebas de lo tuyo»): lo corren quien
  integra y el revisor.

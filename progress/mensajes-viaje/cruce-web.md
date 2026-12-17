# Revisión cruzada web — `mensajes-viaje` (23)

Revisión realizada en el worktree `mensajes-23` sin modificar código fuente. Todas las reproducciones y mutaciones se ejecutaron en una copia temporal aislada con su propio `node_modules` (`pnpm install --frozen-lockfile --offline`).

## 1. Qué se ejecutó vs. qué solo se leyó

### Ejecutado en el worktree (solo lectura)
- `pnpm --dir web exec vitest run src/lib/ui/ConversacionViaje.test.tsx src/lib/ui/DialogoAvisoOperador.test.tsx src/lib/ui/CampanaMensajes.test.tsx src/lib/ui/CampanaNotificaciones.test.tsx src/lib/api/notificaciones-mensajes.test.tsx`: **5 archivos, 60 pruebas pasadas**.
- `E2E_PUERTO=4183 pnpm --dir web test:e2e e2e/mensajes-viaje.spec.ts e2e/mensajes-campana.spec.ts`: **20 pasadas, 8 omitidas** (proyectos de ancho distinto), **0 fallidas**.

### Ejecutado en copia temporal aislada
- Suite de reproducción (`reproduccion-cruce.test.tsx`, 5 casos): **5/5 confirmaron los fallos descritos en §2**.
- Mutaciones sobre los 5 archivos de prueba de la 23 (60 pruebas): **10 mutaciones ejecutadas** (§4).

### Solo leído (no reproducido con prueba dedicada)
- Verificación visual/contraste de tokens en `docs/visual-direction.md`, comportamiento de `MarcoDeUsuario` al cambiar de cuenta con `MarcoApp` completo y apertura real en navegador de una conversación con >100 mensajes.

---

## 2. Hallazgos comprobados

### H1. Cambiar de `viajeId` en `ConversacionViaje` conserva borrador, error y envía la `Idempotency-Key` del viaje anterior al nuevo
- **Gravedad:** `bloquea`
- **Archivo y línea:** `web/src/lib/ui/ConversacionViaje.tsx:59-70` (y falta de `useEffect` / `key={viajeId}` al montar en `mis-viajes.tsx`).
- **Cómo se reproduce (ejecutado):**
  1. Montar `<ConversacionViaje api={api} viajeId={102} />`, escribir `"Borrador del 102"`, enviar y devolver `500`.
  2. Cambiar la prop a `viajeId={103}` (`rerender`) sin desmontar el componente (como ocurre al seleccionar otro viaje en `/mis-viajes`).
  3. El `<textarea>` sigue mostrando `"Borrador del 102"`, el aviso con «Reintentar» sigue visible y al pulsar «Reintentar» dispara `POST /api/v2/viajes/103/mensajes` con el texto y la `Idempotency-Key` del viaje `102`.
- **Arreglo sugerido:** añadir un `useEffect` sobre `[viajeId]` en `ConversacionViaje` (o pasar `key={viajeId}`) que reinicie `texto`, `errorCampo`, `fallo`, `pendiente` y `claveRef.current = null` (y lo mismo en `DialogoAvisoOperador.tsx` si cambia `viajeId`).

### H2. Reutilización de `Idempotency-Key` con texto distinto tras `400`/`409`/`solo_lectura` o tras cancelar a medio envío
- **Gravedad:** `bloquea`
- **Archivo y línea:**
  - `web/src/lib/ui/ConversacionViaje.tsx:109-125` y `135-136`
  - `web/src/lib/ui/DialogoAvisoOperador.tsx:80-93`, `104-105` y `108-114`
- **Cómo se reproduce (ejecutado):**
  1. **En `ConversacionViaje`:** enviar `"Primer texto"` y devolver `400 datos_invalidos` (o `503 solo_lectura`). `claveRef.current` no se limpia en el `catch`. Editar a `"Segundo texto"` y pulsar «Enviar mensaje»: `claveRef.current ??= claveNueva()` reutiliza la clave del envío fallido con cuerpo nuevo, lo que en el servidor real dispara `409 conflicto` (R3).
  2. **En `DialogoAvisoOperador`:** enviar `"Aviso uno"`, pulsar «Cancelar» mientras la petición está en curso (`controladorRef.current?.abort()`), reabrir el diálogo, cambiar el texto a `"Aviso dos"` y confirmar: el segundo `POST` envía la misma `Idempotency-Key` que el envío abortado.
- **Arreglo sugerido:** limpiar `claveRef.current = null` siempre que falle con respuesta clara del servidor (`400`, `409`, `solo_lectura`) y cuando se aborte en `alCerrar()` de `DialogoAvisoOperador`. Conservarla únicamente cuando se pasa a estado `pendiente` (red o `5xx`).

### H3. Conversación larga (>100 mensajes): trunca el historial en los 100 más antiguos y no muestra los nuevos
- **Gravedad:** `bloquea`
- **Archivo y línea:** `web/src/lib/ui/ConversacionViaje.tsx:78-80` y `169-195`
- **Cómo se reproduce (ejecutado):**
  1. Responder a `GET /api/v2/viajes/102/mensajes?limite=100` con `{ mensajes: [1..100], total: 120, pagina: 1, limite: 100 }`.
  2. `ConversacionViaje` muestra `Mensaje 1`..`Mensaje 100`, no pide ninguna otra página y los mensajes `101..120` (los más recientes, porque R2 ordena `created_at ASC`) quedan ocultos sin botón de cargar más ni paginación.
- **Arreglo sugerido:** usar `total` y `limite` de `RespuestaMensajes` para ofrecer paginación o cargar la última página por defecto (con botón «Cargar mensajes anteriores» arriba), y desplazar la vista al último mensaje al abrir o enviar cuando corresponda.

### H4. `CampanaMensajes` y `CampanaNotificaciones` consultan con `idSesion === null`
- **Gravedad:** `medio`
- **Archivo y línea:** `web/src/lib/ui/CampanaMensajes.tsx:146` y `web/src/lib/ui/CampanaNotificaciones.tsx:90,95`
- **Cómo se reproduce (ejecutado):**
  1. Montar `<CampanaMensajes api={api} idSesion={null} />` (p. ej. si se renderiza durante una transición sin sesión).
  2. Como ambos componentes pasan `habilitado: true` sin comprobar `idSesion !== null`, `useNotificacionesMensajes` y `useNotificacionesPlanificacion` disparan inmediatamente `GET /api/v2/notificaciones/mensajes` (y planificaciones).
- **Arreglo sugerido:** pasar `habilitado: idSesion !== null` en `CampanaMensajes.tsx:146` y `CampanaNotificaciones.tsx:90,95`.

### H5. Accesibilidad de `ConversacionViaje`: error prematuro en `onBlur` y sin anuncio de mensajes nuevos
- **Gravedad:** `medio`
- **Archivo y línea:** `web/src/lib/ui/ConversacionViaje.tsx:169-195` y `255`
- **Cómo se reproduce (leído y verificado en código):**
  1. `onBlur={() => setErrorCampo(validar(texto))}` (línea 255): si el usuario entra al `<textarea>` y sale con `Tab` sin haber intentado enviar ni escrito nada, el campo queda marcado con `aria-invalid="true"` y `"Escribe un mensaje."`.
  2. Ni la lista ni un `<output className="sr-only">` aparte anuncian cuándo el sondeo de 30 s trae mensajes nuevos; si se pusiera `aria-live` sobre `<ul>`, leería toda la lista.
- **Arreglo sugerido:** validar vacío en `onBlur` solo si el usuario ya intentó enviar o ya escribió antes; añadir un `<output className="sr-only">` fuera de `<ul>` que anuncie únicamente el conteo o llegada de mensajes nuevos (p. ej. «1 mensaje nuevo»).

### H6. Lectura de `ConversacionViaje` sin `idSesion` en `queryKey`
- **Gravedad:** `bajo`
- **Archivo y línea:** `web/src/lib/ui/ConversacionViaje.tsx:72`
- **Cómo se observa (leído):** `claveConsulta = ["viaje-mensajes", viajeId]`; a diferencia de la campana (`["notificaciones", "mensajes", idSesion]`), no incluye `idSesion`. Si la transición de cambio de cuenta no limpia antes el `QueryClient`, podría reutilizar caché del viaje de la sesión anterior brevemente.
- **Arreglo sugerido:** incluir `idSesion` en la `queryKey` de `ConversacionViaje` o confirmar que el cierre/cambio de cuenta siempre limpia `queryClient` antes de montar rutas.

---

## 3. Verificaciones directas sin hallazgos bloqueantes

- **Privacidad en cliente (leído en `mis-viajes.tsx`, `ConversacionViaje.tsx` y ejecutado en `e2e/mensajes-viaje.spec.ts` / `e2e/mensajes-campana.spec.ts`):** `DialogoAvisoOperador` solo se monta en `viajes.$viajeId.tsx` (monitoreo), nunca en `mis-viajes.tsx`, y el teléfono del operador nunca aparece en `DialogoAvisoOperador.tsx` ni en `ConversacionViaje.tsx`. `CampanaMensajes` no pide `/notificaciones/planificaciones`.
- **Campana bajo sondeo concurrente y errores por sección (leído en `notificaciones-mensajes.ts:205-268` y `CampanaNotificaciones.tsx:337-390`, ejecutado en `notificaciones-mensajes.test.tsx` y `CampanaNotificaciones.test.tsx`):** `cancelQueries` en `onMutate`/`onSuccess`/`onError` y `refetchInterval: marcando ? false : 30_000` protegen el conteo al marcar; un error en «Mensajes» no tapa «Planificaciones».
- **44 × 44 px y 390 px (ejecutado en `e2e/mensajes-viaje.spec.ts` y `e2e/mensajes-campana.spec.ts`):** pasan `axe` y medidas mínimas de 44 px sin desbordamiento horizontal a 1440 y 390 px.

---

## 4. Punto 7 — Mutaciones sobre la copia temporal (10 puntos)

Ejecutado contra `ConversacionViaje.test.tsx`, `DialogoAvisoOperador.test.tsx`, `CampanaMensajes.test.tsx`, `CampanaNotificaciones.test.tsx` y `notificaciones-mensajes.test.tsx` (60 pruebas en total):

| # | Mutación | Resultado | Qué prueba falló / nota |
|---|---|---|---|
| M1 | `ConversacionViaje.tsx`: comentar `refetchInterval: INTERVALO_SONDEO_MS` | **NO DETECTADA** | Pasan 60/60; ninguna prueba verifica el sondeo de 30 s en `ConversacionViaje` |
| M2 | `ConversacionViaje.tsx`: cambiar `type="submit"` a `type="button"` en «Enviar mensaje» | Detectada | `ConversacionViaje.test.tsx` (3 fallos en `R10`) |
| M3 | `ConversacionViaje.tsx`: quitar validación superior `> 2000` en `validar()` | **NO DETECTADA** | Pasan 60/60; no hay prueba que intente enviar >2000 caracteres |
| M4 | `DialogoAvisoOperador.tsx`: quitar `controladorRef.current?.abort()` en `alCerrar()` | **NO DETECTADA** | Pasan 60/60; no hay prueba que verifique el `AbortSignal` al cancelar a medio envío |
| M5 | `DialogoAvisoOperador.tsx`: quitar `setEnlaceWa(respuesta.wa_me_url)` tras 201 | Detectada | `DialogoAvisoOperador.test.tsx` (`R11: al confirmar con 201...`) |
| M6 | `CampanaMensajes.tsx`: fijar `aria-label="Mensajes"` sin `noLeidos` | Detectada | `CampanaMensajes.test.tsx` (3 fallos en `R12`) |
| M7 | `CampanaNotificaciones.tsx`: pasar `0` en lugar de `mensajes.noLeidos` a `etiquetaCampana` | Detectada | `CampanaNotificaciones.test.tsx` (`R12: el panel muestra Planificaciones y Mensajes...`) |
| M8 | `CampanaNotificaciones.tsx`: quitar `mensajes.noLeidos === 0` del `disabled` de «Marcar mensajes» | **NO DETECTADA** | Pasan 60/60; ninguna prueba verifica que «Marcar mensajes» quede deshabilitado cuando no hay mensajes |
| M9 | `notificaciones-mensajes.ts`: quitar `cancelQueries` en `onError` de `marcarLeidaMutation` | **NO DETECTADA** | Pasan 60/60; `notificaciones-mensajes.test.tsx` solo prueba el `onError` de `marcarTodas`, no el de `marcarLeida` |
| M10 | `marco.tsx`: pasar `idSesion={null}` a `<CampanaMensajes />` | **NO DETECTADA** | Pasan 60/60 (aunque `marco.tsx` no se prueba en estas 5 suites, tampoco falló ninguna) |

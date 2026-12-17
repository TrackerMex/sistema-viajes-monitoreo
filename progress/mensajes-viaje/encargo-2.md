# Encargo: conversación y aviso al operador (23, parte 2)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Captura de referencia: `docs/referencia/capturas/` (detalle del viaje y Mis viajes). Informe: `informe-2.md`, con capturas a 1440 y 390 px y la tabla R-id → prueba.

Empiezas con tipos locales que copian las formas de R2 (mensaje) y R6 (aviso) de la spec y una API simulada en tus pruebas; cuando la parte 1 publique `contrato-listo.md`, cambias a los tipos generados sin cambiar la pantalla. Playwright con `E2E_PUERTO=4181`, instalando tus respuestas con `page.route` en tu propia prueba, sin tocar `web/e2e/api-sintetica.ts`.

## Qué construyes

- `ConversacionViaje`: lista (Avatar de iniciales, `autor_nombre`, etiqueta de origen «Monitoreo» / «Cliente» / «Aviso de monitoreo», hora CDMX, cuerpo como **texto literal**) y formulario con área de texto de 1 a 2000 caracteres con etiqueta visible y conteo, botón principal «Enviar mensaje», `Toast` al confirmar y `Aviso` junto al formulario si falla; con `solo_lectura` el envío va deshabilitado y se dice por qué, sin ocultar el panel (R10).
- `DialogoAvisoOperador`: solo en la vista de monitoreo del detalle; redacta 1–1000 caracteres, al confirmar llama a `POST .../avisos-operador` y abre la `wa.me` devuelta en pestaña nueva con `noopener,noreferrer` (R11).
- Monta el panel en `web/src/routes/_monitoreo/viajes.$viajeId.tsx` (feature 9) y en `web/src/routes/_cliente/mis-viajes.tsx` (feature 10), y el botón «Avisar al operador por WhatsApp» únicamente en la primera. Son tus únicos archivos de ruta: no agregues exports a esos archivos (solo `Route`), para no romper el code-splitting del paquete principal.

## Piezas que se reusan (ruta y rama)

- `Dialogo` (`main:web/src/lib/ui/Dialogo.tsx`, de la 7), `Toast`/`useConfirmacion` (`main:web/src/lib/ui/Toast.tsx`, de la 13), `Avatar` (`main:web/src/lib/ui/Avatar.tsx`, sobre el de shadcn; con `decorativo` cuando el nombre ya va escrito al lado, que es el caso de la lista de mensajes), `Boton`, `Aviso`, `Esqueleto`, `Vacio`, `Tarjeta` (`main:web/src/lib/ui/`). Nada de importar shadcn directo desde la pantalla.
- Área de texto: **no tocas `Campo.tsx`**, exista o no la variante `multilinea` de la 15 en tu base (enmienda técnica del leader, 2026-12-16). Creas `web/src/lib/ui/shadcn/textarea.tsx` vía `pnpm exec shadcn` (solo registro oficial, como manda `docs/stack.md`) y un componente de área propio dentro de `ConversacionViaje.tsx`, con su error asociado (`aria-describedby` al id del error, nunca un `<p>` suelto).
- Sondeo/refresco: TanStack Query sobre la query de mensajes con `refetchInterval` en primer plano, siguiendo el patrón de la 12 (`INTERVALO_SONDEO_MS = 30_000` en `feat/migracion-notificaciones:web/src/lib/api/notificaciones.ts:14`).

## Trampas

- El cuerpo se renderiza como texto: nada de `dangerouslySetInnerHTML`. Un mensaje con `<script>` o `<img onerror>` debe verse como texto y no crear nodos.
- `cliente_lector` **sí** envía mensajes (R3): no gates el formulario por rol editor. Lo que no ve nunca es el botón de WhatsApp: va solo en `/viajes/$viajeId` de monitoreo, no en Mis viajes ni en el portal.
- Con un envío sin respuesta, «Reintentar» repite el mismo cuerpo con la **misma** `Idempotency-Key` y los campos quedan bloqueados mientras tanto (patrón de la 14 y la 15); «Cancelar» siempre funciona y lo capturado no se pierde con un error (solo_lectura incluido: se conserva el texto y se deshabilita el envío).
- La URL `wa.me` se abre solo tras un `201` confirmado; con `503 solo_lectura` o error de validación no se abre ninguna pestaña y el texto redactado se conserva en el diálogo.
- `window.open` con `noopener,noreferrer`: en pruebas se mockea `window.open` y se afirma la URL exacta y el tercer argumento.
- Un error en la primera carga no desmonta el formulario: el texto capturado y el foco sobreviven al refetch tras el error, y el esqueleto completo va solo en la primera carga (lección B3 de la revisión de la 24); pruébalo tecleando durante la espera.
- La prueba de texto largo usa una sola palabra sin espacios de ~400 caracteres y falla si se quitan los `wrap-*` (lección B4 de la revisión de la 24); el e2e de 44 × 44 mide también `input`, `select` y `textarea`, no solo botones y enlaces.
- Espera a que la respuesta se procese antes de afirmar que el diálogo conserva lo capturado, y muta «cerrar al fallar» para ver el rojo (lecciones B8 de la 12 y O2 de la 14).
- Tras montar el panel, corre también las suites de las pantallas huésped (detalle y Mis viajes): un texto nuevo en pantalla rompe selectores por fragmento ajenos si no son exactos (lección B6 de la revisión de la 12, por la unión con la 24).
- Corre `src/salida-del-build.test.ts` en tu entrega: el paquete principal tiene presupuesto de 500 000 bytes y no caben exports extra en los archivos de ruta.

## Requisitos y su prueba

- **R10** (`ConversacionViaje.test.tsx`): la lista muestra los tres orígenes con su etiqueta y la hora CDMX; enviar válido muestra el `Toast` y el mensaje aparece; un fallo conserva el texto y muestra el `Aviso`; con `solo_lectura` el botón va deshabilitado con el aviso y el historial sigue visible; un cuerpo con HTML se ve como texto literal (ningún elemento inyectado en el DOM); `cliente_lector` puede enviar. Si se rompe: el HTML se interpreta, el lector no puede responder, o un error borra lo capturado.
- **R11** (`DialogoAvisoOperador.test.tsx` y e2e): el botón solo existe en el detalle de monitoreo; al confirmar con `201` se abre `wa.me` en pestaña nueva con `noopener,noreferrer`, sale el `Toast` «Aviso registrado en la bitácora» y el teléfono nunca se muestra en la interfaz; con `400`/`503` no se abre pestaña y el texto se conserva. Si se rompe: la pestaña se abre sin confirmación del servidor o el número queda visible en pantalla.
- **R13 (tu parte)** (`ConversacionViaje.test.tsx`, `DialogoAvisoOperador.test.tsx`, `web/e2e/mensajes-viaje.spec.ts` a 1440 y 390): cargando con `Esqueleto` sin saltos, vacío «Aún no hay mensajes en este viaje.», error con «Reintentar», textos largos partidos sin truncar, controles ≥ 44 × 44, foco visible y axe completo a 1440/390, sin desbordamiento horizontal. Si se rompe: un estado salta el layout, un control baja de 44 px o axe reporta una violación nueva en tus componentes.

## No tocar

- `web/src/lib/ui/CampanaNotificaciones.tsx`, `web/src/lib/auth/marco.tsx`, layouts `_cliente.tsx`/`_monitoreo.tsx` (son de la parte 3), la API y el contrato generado (lo publica la parte 1), `web/e2e/api-sintetica.ts`.
- Las rutas de la 9 y la 10 fuera de montar panel y botón: si una prueba existente de esas pantallas afirma que no hay conversación, actualízala solo en lo que tu montaje cambia y deja el motivo en tu informe.

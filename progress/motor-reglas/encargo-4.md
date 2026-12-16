# Encargo: SSE web, campana, admin y Playwright (18, parte 4)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Sin commit. Informe: `informe-4.md`, con la tabla R-id → prueba, las capturas y el motivo de cada prueba aprobada cuya expectativa cambió (quedan en `progress/impl_motor-reglas.md`, que escribes tú).

Playwright con `E2E_PUERTO=4183`, con tus respuestas simuladas en tu propia prueba (`page.route`), sin tocar `web/e2e/api-sintetica.ts`. Empiezas el hook contra un servidor SSE de prueba local/stub; cuando la parte 1 publique `contrato-listo.md`, cambias a los tipos generados. El admin depende de la 14 y del `Interruptor` de la 19 ya fusionados en la base: si falta alguno, entrega el hook y la campana, deja el admin anotado en tu informe y **no crees** el `Interruptor` ni el layout de admin (son de la 19 y la 14).

## Piezas que se reusan (ruta y rama)

- Campana actual de la 12: `web/src/lib/ui/CampanaNotificaciones.tsx` (rama `feat/migracion-notificaciones`, con su prueba gemela) y su hook `web/src/lib/api/notificaciones.ts` (`INTERVALO_SONDEO_MS = 30_000` en `:14`, `refetchInterval` en `:170`). Es el archivo que extiendes: las planificaciones dejan el sondeo y pasan a invalidarse por SSE (R18); los mensajes de la 23 conservan su sondeo.
- `useFase()` de la 11 (`main:web/src/lib/api/fase.ts`): única consulta de fase; el admin deshabilita umbral e `activa` con ella, sin pedir la fase por su cuenta. El SSE no publica la fase.
- Layout y guardas del admin de la 14: `web/src/routes/_monitoreo/admin/` existe en `feat/migracion-administracion` (con `clientes.tsx`, `usuarios.tsx`, `index.tsx`); tu ruta cuelga de ese layout y un `monitorista` recibe el aviso sin permiso de Administración sin montar consultas (R22). La pestaña se agrega en `PESTANAS` de `web/src/routes/_monitoreo/admin.tsx` (también de la 14: hoy solo `Resumen`, `Usuarios`, `Clientes`), y regeneras `web/src/routeTree.gen.ts` al crear la ruta.
- `Interruptor` de la 19 (su reparto, parte 3): en la rama `feat/enlace-publico-seguimiento` todavía no está como archivo al momento de este reparto; al integrar debe venir de la 19 ya fusionada. No lo declares aquí.
- Primitivas de tabla: `web/src/lib/ui/shadcn/table.tsx` (las que usa la `Tabla` de la 8). `Campo` no cambia: el umbral es `Campo` de texto con `inputMode="numeric"` y su unidad, con validación de rango por fila en la pantalla.
- Configuración de Playwright y axe: `main:web/playwright.config.ts` y el patrón de `web/e2e/inicio.spec.ts`.

## Trampas del código

- `useEventos` no usa `EventSource` (no admite cabeceras): `fetch` con `ReadableStream` y `Authorization: Bearer` del `obtenerToken`, reconexión con retroceso, recarga de la query al (re)conectar y revalidación de sesión y rol en cada reconexión; 401 cierra sesión una sola vez. Nada de token en la URL.
- Ante `alerta`/`accion` se invalidan alertas, acciones, resumen, viajes y KPIs; ante `planificacion`, las de notificaciones. El evento solo invalida: el contenido lo trae la query recargada (no hay reenvío ni `Last-Event-ID`).
- Al quitar el sondeo de planificaciones no rompas el marcado de la 12 ni la sección «Mensajes» de la 23: sus pruebas siguen en verde; si una aserción contaba el intervalo, ajústala solo en eso y deja el motivo.
- El admin valida por fila («Guardar» por fila): el error va junto al campo de esa fila, conserva lo capturado en las demás y confirma con `Toast` «Regla guardada.». Monitorista no monta consultas de reglas.

## Requisitos y su prueba

Escribe primero la prueba roja de cada requisito; estos son los casos que la demuestran y cómo se nota si el requisito se rompe:

- **R18** — `useEventos` (`useEventos.test.ts`): ante `alerta`/`accion` invalida las claves de alertas, acciones, resumen, viajes y KPIs; ante `planificacion`, las de notificaciones; al (re)conectar recarga la query que corresponda y revalida sesión/rol (si el rol ya no es monitoreo, el flujo se cierra); 401 cierra sesión una sola vez. La campana de planificaciones deja de sondear cada 30 s (con timers falsos se afirma que ya no hay intervalo para planificaciones) y aun así actualiza al llegar el evento SSE; los mensajes de la 23 siguen sondeando. Si se rompe: llega un evento y el panel no se entera, o la campana sigue gastando sondeo.
- **R22** — Admin con sección «Reglas»: tabla (primitivas de `shadcn/table`) de regla, condición, umbral (`Campo` de texto `inputMode="numeric"` + unidad, rango por regla: U1 5–240, U2 15–480, U3 5–120, U4 5–200) y `activa` (`Interruptor`), alcanzable desde la pestaña «Reglas» de Administración; «Guardar» por fila con error junto al campo y `Toast` «Regla guardada.»; en solo lectura (`useFase()`), umbral e `activa` deshabilitados. Si se rompe: un monitorista ve la tabla y sus consultas, un umbral fuera de rango se guarda, o la ruta existe pero ninguna pestaña lleva a ella.
- **Entregable de docs (conventions)**: anota en `docs/conventions.md` el hook SSE en `web/src/lib/tiempo-real/` (sin códigos nuevos: se reusan `datos_invalidos`, `conflicto`, `solo_lectura`, `sin_permiso`).
- **R23** — Playwright a 1440 y 390 px (`web/e2e/motor-reglas.spec.ts`, puerto 4183): estructura contra la captura 03 (diálogo), el panel de la 01 y las acciones de la 02, sin comparación por píxeles; regiones, axe AA, sin desbordamiento horizontal y objetivos de 44 × 44; las capturas quedan como artefacto.
- **R24 (tu parte)** — En el admin: cargando sin saltos y, si falla la consulta o el guardado, el error junto a la fila con «Reintentar», conservando lo capturado de las demás filas.

## No tocar

- El servidor SSE y las rutas de la API (partes 1 y 2), el panel y el diálogo (parte 3), `web/src/lib/api/notificaciones.ts` más allá de quitar el sondeo de planificaciones, el comportamiento de mensajes de la 23, `web/e2e/api-sintetica.ts`.

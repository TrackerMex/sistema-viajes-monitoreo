---
feature: "pantalla-detalle-viaje"
status: approved        # draft | approved
tags: [harness, spec]
---

# Requisitos — [[pantalla-detalle-viaje]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§5 y §6, con las
> decisiones del 2026-12-15) y respeta su fuera de alcance (§9).
> Si la feature tiene interfaz, añade un requisito por cada estado de
> [[../../docs/visual-direction|visual-direction]] §6 que le aplique, con el
> texto que verá el usuario. Si un requisito se apoya en un **supuesto** de
> product, márcalo `(supuesto)`.
>
> Contexto: `feature_list.json` (id 9), `docs/referencia/capturas/07-detalle-viaje.webp`
> y `17-movil-detalle-viaje.webp` (referencia de estructura; si chocan con
> visual-direction, manda visual-direction), `docs/referencia/prototipo/web/operacion.js`
> (`detail()`, `schedule()`) y `panel.js` (`vehicle()`), `docs/DISENO.md` (tarjeta de
> viaje destacado, línea de avance, programado vs. real, bitácora del viaje),
> `docs/product.md` §4 (T2) y §6, el endpoint de detalle de
> [[../migracion-lectura-viajes/requirements|migracion-lectura-viajes]] R13
> (`GET /api/v2/viajes/{id}`, con tramos e incidencias), y el reparto de piezas de
> `progress/pantallas-componentes.md` (decisión del leader del 2026-12-16, orden
> 7 → 8 → 9 → 10).
>
> Esta feature es **de solo lectura**: registrar reales, notas, incidencias o cambios
> de estado es de `migracion-escritura-monitoreo` (13), compartir el enlace es de
> `enlace-publico-seguimiento` (19) y la conversación es de `mensajes-viaje` (23).
> Esta pantalla no muestra esos botones; [[design]] dice cómo queda sin ellos y cómo
> se agregan después sin rehacerla.
>
> Reparto: esta feature **reusa** de `pantalla-inicio` (7) `estados.ts`, `viajes.ts`,
> las funciones nuevas de `fechas.ts`, `Esqueleto`, `Vacio`, la configuración de
> Playwright (con axe), `LineaAvance` y la tarjeta de viaje destacado, y de
> `pantalla-despacho` (8) `Tabla`; **crea** `Segmentado` (`tabs`), el compuesto
> «Programado vs. real» y la bitácora del viaje en solo lectura, que reusa
> `pantalla-mis-viajes` (10).
>
> Las decisiones del 2026-12-16 están en la sección «Decisiones (2026-12-16)» (al
> final), con las recomendaciones aceptadas de `progress/preguntas-negocio.md` y
> de `docs/product.md` §6. Esta spec es de solo lectura; los datos que solo tiene
> el proveedor GPS (posiciones) llegan con `mapa-en-vivo` (20) y no bloquean esta
> pantalla (ver R7 y R19).

## Términos

- **Detalle:** la vista de un viaje (la bitácora del viaje): cabecera, tarjeta del
  viaje, programado contra real por tramo y bitácora en solo lectura.
- **Tramo visible en esta pantalla:** cada tramo que trae el detalle (R13 de
  `migracion-lectura-viajes`): todos los fuera de la papelera, incluidos los
  `cancelado`, ordenados por `tramo_numero`.
- **Hito:** cada fila de la tabla de programado contra real: salida de patio,
  llegada a carga (cita de carga), salida de carga, descarga y, si el tramo lo
  requiere, regreso a origen, con su lugar (patio, lugar de carga, destino, origen).
- **Diferencia:** la resta entre la hora real y la programada de un hito, en
  minutos, con signo y texto (`+52 min`, `−3 min`, `Pendiente`); la calcula
  `diferenciaEnMinutos` de `web/src/lib/dominio/viajes.ts` (`pantalla-inicio`).
- **Segmentado de tramos:** el control que elige qué tramo se muestra en la tabla
  (Tramo 1, Tramo 2…), sincronizado con la URL (`?tramo=n`); lo crea esta feature
  sobre `tabs` de shadcn.
- **Compuesto «Programado vs. real»** (`TablaProgramadoVsReal` en
  `web/src/lib/ui/`): la hoja con el segmentado, la `Tabla` (de 8), las
  diferencias y el aviso de instrucciones; lo crea esta feature y lo reusa
  `pantalla-mis-viajes` dentro de `/mis-viajes?viaje=<id>`.
- **Bitácora del viaje (solo lectura)** (`BitacoraViaje` en `web/src/lib/ui/`):
  filas hora · título · nota con las incidencias que trae el detalle; el historial
  completo (actor, antes, después, regla que lo propuso) llega con la feature 13.
- **Slot reservado:** una zona del layout con nombre y lugar fijo que esta feature
  deja prevista (herramientas del encabezado, columna lateral) para que las
  features 13, 18, 19 y 23 agreguen sin mover lo que ya existe.
- **Monitoreo:** los roles efectivos `admin` y `monitorista`. **Roles cliente:**
  `cliente_editor` y `cliente_lector`.
- **Hora mostrada:** instante en `America/Mexico_City`, con `HH:MM` y cifras
  tabulares; la fecha del viaje donde haga falta para no confundir días.

## Requisitos funcionales

### Carga y datos (solo lectura)

- **R1**: WHEN un usuario con sesión abre el detalle de un viaje THE SYSTEM SHALL
  pedir `GET /api/v2/viajes/{id}` al cliente tipado de `web/src/lib/api/`
  (openapi-fetch con los tipos de `migracion-lectura-viajes`, el mismo que usan
  7 y 8), con el token de Clerk en `Authorization: Bearer`, y no pedir ningún
  otro endpoint ni hacer ninguna escritura.
- **R2**: IF la sesión falta, venció o pide doble factor THEN THE SYSTEM SHALL
  comportarse como las pantallas que ya existen (ir a `/entrar` o a
  `/doble-factor`, o avisar la falla de sesión), sin pedir el detalle.
- **R3**: WHILE el detalle carga THE SYSTEM SHALL mostrar `Esqueleto` (reusado
  de `pantalla-inicio`) con el mismo lugar de la cabecera, la tarjeta y la
  tabla, sin saltos de layout y sin pedir nada más.
- **R4**: IF la petición del detalle falla (red o 5xx) THEN THE SYSTEM SHALL
  mostrar junto a donde ocurrió qué pasó y cómo seguir («No se pudo cargar el
  viaje. Revisa tu conexión y vuelve a intentarlo.») con el botón «Reintentar»
  (principal), que repite solo esa petición y conserva el foco.
- **R5**: WHEN la API responde 404 (`no_encontrado`: no existe, está en la
  papelera, no es visible o es de otro cliente) THE SYSTEM SHALL mostrar
  «No encontramos ese viaje.» con el botón «Volver a Viajes», sin decir cuál de
  los casos fue ni mostrar ningún dato del viaje.

### Cabecera y tarjeta del viaje

- **R6**: WHEN el detalle responde 200 THE SYSTEM SHALL mostrar el
  `EncabezadoPagina` con el botón «Volver a Viajes», la miga
  `VIAJES / <cliente>` y el título `Viaje <folio>` en `titulo-pagina`. El `id`
  interno no se muestra en ningún texto; solo viaja en la URL y en la petición.
  El portal del cliente no tiene ruta de detalle aparte: `pantalla-mis-viajes`
  muestra el compuesto dentro de `/mis-viajes?viaje=<id>`.
- **R7**: WHEN el detalle responde 200 THE SYSTEM SHALL mostrar la tarjeta de
  viaje destacado (reusada de `pantalla-inicio`, con su `LineaAvance` y el folio
  como texto en vez de enlace) con el `ChipEstado` del viaje (texto + ícono de
  `estados.ts` de `pantalla-inicio`, nunca solo color), la ruta
  `<origen> → <destino>`, `<cliente> · Tramo <n> de <N>`, la unidad (económico y
  placas) y el operador con `Avatar` de iniciales, y la cita de descarga
  programada («Cita», dicha así). La imagen del tracto (`tracto.webp`) es
  ilustrativa con `alt=""`; si está dentro de un botón, el nombre va en el botón.
- **R8**: WHILE muestra la tarjeta para un rol cliente THE SYSTEM
  SHALL ocultar el `operador_monitoreo` (GEO-0x) y mostrar el resto igual que a
  monitoreo (reales, incidencias y operador de la unidad). El compuesto recibe
  el rol (o una bandera `ocultarMonitorista`) para aplicarlo; `pantalla-mis-viajes`
  lo usa con rol cliente. Monitoreo lo ve todo.

### Programado contra real por tramo

- **R9**: WHEN el detalle responde 200 THE SYSTEM SHALL mostrar el compuesto
  «Programado vs. real» con el segmentado de tramos (un segmento por tramo
  visible, `Tramo <n>`, inicializado en el tramo activo de `viajes.ts`), la ruta
  del tramo y su vía, y la `Tabla` (reusada de `pantalla-despacho`) Hito ·
  Programado · Real · Diferencia con los hitos del tramo y su lugar debajo del
  hito. El tramo elegido sale de `?tramo=n` (por omisión el activo); un `tramo`
  inválido muestra el activo. Cambiar de tramo no recarga la página ni pierde el
  foco del segmentado.
- **R10**: WHILE dibuja cada fila de la tabla THE SYSTEM SHALL distinguir
  programado y real sin depender del color: las columnas se llaman
  «Programado» y «Real», la hora real que falta se muestra como `—` y la
  diferencia dice `+52 min` (en `retraso`), `−3 min` u `0 min` (en `ok`) o
  `Pendiente` (en `texto-tenue`). Ninguna celda queda vacía y ningún significado
  sale solo del color. Debajo de la tabla, un `Aviso` informativo muestra las
  `instrucciones` del tramo cuando no están vacías.
- **R11**: WHILE muestra un tramo `cancelado` THE SYSTEM SHALL marcarlo con el
  chip «Cancelado» (tono `neutro`) y seguir mostrando sus horas; no lo esconde
  ni lo mezcla con los pendientes.

### Bitácora del viaje (solo lectura)

- **R12**: WHEN el detalle trae incidencias THE SYSTEM SHALL
  mostrar la bitácora del viaje en solo lectura (hoja, `BitacoraViaje`) con una
  fila por incidencia: hora, tipo, severidad, fecha, dirección y notas, marcada
  o agrupada por tramo. Son de solo lectura: sin «Registrar incidencia», sin
  «Dar seguimiento», sin cambiar estados y sin «Añadir nota». Los estados de
  incidencia (abierta / en seguimiento / resuelta) y el historial completo
  (actor, antes, después, regla) llegan con `migracion-escritura-monitoreo`;
  mientras tanto la bitácora no muestra ningún estado.
- **R13**: WHILE no hay incidencias THE SYSTEM SHALL mostrar `Vacio` (reusado
  de `pantalla-inicio`) con «No hay incidencias registradas en este viaje.» sin
  ícono de éxito y sin pedir nada más.

### Alcance de solo lectura (lo que esta pantalla NO trae)

- **R14**: WHILE esta feature está implementada THE SYSTEM SHALL NO mostrar
  «Ver en mapa», «Registrar incidencia», «Compartir seguimiento»,
  «Compartir ETA», «Revisar propuesta», «Avisar al cliente», «Añadir nota»,
  «Registrar horario real» ni la conversación del viaje. La barra de
  herramientas del encabezado queda reservada (slot) para que las features 13,
  18, 19 y 23 agreguen ahí sus botones con el mismo `EncabezadoPagina`, y la
  columna lateral queda reservada para el panel del motor de reglas, el
  historial completo y la conversación, sin mover la tarjeta, la tabla ni la
  bitácora (ver [[design]]).

### Roles y aislamiento

- **R15**: WHILE atiende a un rol cliente THE SYSTEM SHALL mostrar solo viajes
  de sus clientes: el filtro y RLS ya lo impone la API (R19–R21 de
  `migracion-lectura-viajes`); si el viaje es de otro cliente, la API responde
  404 y la pantalla muestra R5, sin confirmar que existe. Monitoreo ve viajes
  de todos los clientes.
- **R16**: WHILE un rol cliente abre una URL del grupo de monitoreo
  (`/.../viajes/...`) THE SYSTEM SHALL mostrar el aviso de sin permiso que ya
  existe (con el camino de vuelta), sin pedir el detalle.

### Estados de pantalla, responsive y accesibilidad

- **R17**: WHILE la pantalla mide 1440 px o 390 px THE SYSTEM SHALL apilar las
  secciones en una columna debajo de 1024 px (tarjeta, programado vs. real,
  bitácora), con los márgenes y rellenos de visual-direction §3, sin
  desbordamiento horizontal de página ni truncar con «…»; la tabla hace scroll
  horizontal dentro de su hoja. El segmentado y cada control mantienen 44 px de
  objetivo también en celular. El foco visible es de 2 px en `acento` y el
  recorrido por teclado sigue el orden del documento (volver, segmentado,
  enlaces), sin trampas ni `tabindex` positivo; el segmentado usa `aria-pressed`
  y la tabla marca sus `th` con `scope`. Se respeta `prefers-reduced-motion`.
- **R18**: WHILE un texto es largo (ruta, lugares, instrucciones, notas,
  cliente) THE SYSTEM SHALL partirlo en líneas dentro de su contenedor, sin
  truncarlo ni tapar otros elementos.
- **R19**: WHERE falta el dato GPS o aún no hay hora real THE SYSTEM SHALL
  mostrar «—» o «Pendiente» en `texto-tenue`/`neutro`, nunca un hueco: sin
  último reporte dice «Sin GPS» (tono `neutro`, ícono `WifiOff`).
- **R20**: WHEN se ejecuta `web/e2e/detalle-viaje.spec.ts` (Playwright, con la
  configuración y el helper de axe de `pantalla-inicio`) a 1440 y 390 px THE
  SYSTEM SHALL comprobar estructura, no píxeles (el prototipo trae datos de
  ejemplo): existen las regiones (encabezado con miga y título, tarjeta,
  programado vs. real con segmentado y tabla, bitácora), el contraste es AA con
  axe, no hay desbordamiento horizontal de página y cada control interactivo
  mide 44 × 44 px como mínimo. Las capturas quedan como artefacto para el
  reviewer (C11).

## Entregables sin requisito EARS (los revisa el reviewer)

- **Comparación con la referencia:** R20 a 1440 px y 390 px contra
  `docs/referencia/capturas/07-detalle-viaje.webp` y
  `17-movil-detalle-viaje.webp` (estructura, no píxeles): cabecera con miga y
  título, tarjeta del viaje, programado vs. real por tramo y bitácora. Las
  diferencias por alcance (sin herramientas de escritura, sin panel de reglas,
  sin historial completo, sin mapa) quedan anotadas con su feature dueña en
  `progress/impl_pantalla-detalle-viaje.md`. La configuración de Playwright y
  el helper de axe se reusan de `pantalla-inicio`; esta feature solo agrega su
  spec.
- **`docs/architecture.md`:** la ruta del detalle y los compuestos nuevos (ver
  [[design]]), si cambian el mapa de rutas.
- **`docs/conventions.md`:** nada nuevo previsto (sin variables de entorno).
- **`docs/security.md`:** sin entradas externas nuevas (solo `{id}` numérico y
  `?tramo=n` validados en el cliente; la autorización la impone la API).

## Fuera de alcance

- Registrar reales, cambios de estado, reaperturas, papelera, GPS e incidencias
  (crear, seguir, resolver), y las notas manuales de monitoreo:
  `migracion-escritura-monitoreo` (13). La decisión sobre notas manuales
  (product §6, decisión del humano del 2026-12-15) también es de esa feature.
- Compartir el seguimiento (diálogo, token, vencimiento, revocación) y la vista
  pública: `enlace-publico-seguimiento` (19), capturas `08` y `15`.
- La conversación del viaje y el aviso al operador por WhatsApp:
  `mensajes-viaje` (23).
- El panel del motor de reglas y las acciones propuestas (con o sin «desvío
  sugerido»): `motor-reglas` (18). El «desvío sugerido» está descartado por el
  humano (product §9) y no vuelve con otro nombre.
- El mapa en vivo, posiciones GPS, velocidad, restante y ETA calculada:
  `mapa-en-vivo` (20). La ETA de la captura es dato simulado del prototipo.
- La bitácora global con filtros (`pantalla-bitacora`, 24) y el historial
  completo de eventos del viaje (quién, cuándo, antes, después, regla que lo
  propuso): lo expone la feature dueña de `bitacora_eventos` (13); esta feature
  crea la bitácora en solo lectura con las incidencias del detalle (hueco H1
  de [[design]]).
- La ruta y la cola del portal del cliente: `pantalla-mis-viajes` (10) muestra
  el compuesto dentro de `/mis-viajes?viaje=<id>`, sin ruta de detalle aparte.
- Crear, duplicar o validar viajes, unidades, operadores y contactos:
  `migracion-portal-cliente` (15). Monitoreo no crea viajes.
- KPIs, informes y comparaciones contra días anteriores: `pantalla-inicio` y
  `migracion-importar-informes`. Nada de «vs. 197 el martes pasado» sin
  histórico real (visual-direction §7).
- Notificaciones y campana: `migracion-notificaciones` (12).

## Decisiones (2026-12-16)

1. **Decidido el 2026-12-16** (recomendación aceptada): el cliente ve lo mismo que
   monitoreo en el detalle, salvo el monitorista asignado (R8). El cliente ve
   reales e incidencias de sus viajes (solo lectura) y el `operador_monitoreo`
   (GEO-0x) se oculta al cliente (es reparto interno del centro de monitoreo).
   Aplica al compuesto mediante el rol (o la bandera `ocultarMonitorista`), que
   `pantalla-mis-viajes` usa con rol cliente. Coincide con `docs/product.md` §6
   «Qué ve el cliente».
2. **Decidido el 2026-12-16** (recomendación aceptada): la bitácora completa del
   viaje (hora · título · actor · nota, con quién cambió qué) espera a la feature
   dueña de `bitacora_eventos` (R12–R14, hueco H1). Esta feature crea la bitácora
   en solo lectura con las incidencias que ya trae el detalle; `migracion-escritura-monitoreo`
   expone el historial con actor y regla y esta pantalla lo suma después sin
   moverse nada.
3. **Decidido el 2026-12-16** (recomendación aceptada): en esta pantalla se muestra
   solo la cita programada, el último reporte con su antigüedad («hace 42 min»,
   en neutro) o «Sin GPS», y nada de velocidad, restante ni ETA calculada (ni a
   monitoreo ni al cliente) (R7, huecos H2–H3). La API no da velocidad, restante
   ni ETA calculada (solo `gps_estado` y `gps_timestamp` por tramo); las
   posiciones llegan con `mapa-en-vivo`, y el proveedor GPS es un **dato
   pendiente antes del despliegue** de esa feature, que no bloquea esta pantalla.
4. **Decidido el 2026-12-16** (recomendación aceptada): la URL del detalle de
   monitoreo usa el `id` interno (R6): `/viajes/$viajeId` en monitoreo, con el
   título solo en folio; el cliente lo ve embebido en
   `/mis-viajes?viaje=<id>` (`pantalla-mis-viajes`), sin ruta aparte. El folio no
   es único; la búsqueda por folio queda en el listado (`q`).

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-16) — aprobada por el leader con la aprobación general del humano del 2026-12-16 (AGENTS.md §3): las preguntas quedaron decididas con la recomendación de `progress/preguntas-negocio.md`

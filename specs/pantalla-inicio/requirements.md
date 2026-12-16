---
feature: "pantalla-inicio"
status: approved        # draft | approved
tags: [harness, spec]
---

# Requisitos — [[pantalla-inicio]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§5 y §6, con las decisiones
> del 2026-12-15) y los tokens, componentes, estados y prohibiciones de
> [[../../docs/visual-direction|visual-direction]] (§3 a §9) con el detalle de
> [[../../docs/DISENO|DISENO]]. Referencia de estructura (no código para copiar):
> `docs/referencia/capturas/01-inicio.webp` y `16-movil-inicio.webp`, y el panel
> `dashboard()` de `docs/referencia/prototipo/web/panel.js` con `datos.js`, `operacion.js`
> y `mapa.js`. Si el prototipo y `visual-direction` no coinciden, manda `visual-direction`.
> Contexto: `feature_list.json` (id 7), `docs/product.md` §4 T1 (detectar viajes en riesgo),
> [[../sistema-de-diseno/requirements|sistema-de-diseno]] (MarcoApp, riel, barra inferior,
> EncabezadoPagina, buscador con Ctrl K) y [[../migracion-lectura-viajes/requirements|migracion-lectura-viajes]]
> (GET de viajes y KPIs del día, paginación y filtros; se implementa en paralelo).
> Orden y dueño de las piezas compartidas con las pantallas 8–10:
> `progress/pantallas-componentes.md` (orden 7 → 8 → 9 → 10; esta feature crea
> `estados.ts`, `viajes.ts`, `Esqueleto`, `Vacio`, `Dialogo` y la infraestructura
> Playwright, y las demás los reusan).
> Esta feature es **solo web**: no toca `api/`, `db/`, Docker ni `web/src/lib/api/`.

Esta pantalla es el Inicio del centro de monitoreo (roles `admin` y `monitorista`).
Responde a T1: ver de un vistazo qué viajes de hoy necesitan atención, con datos reales
de `GET /api/v2/kpis/hoy` y `GET /api/v2/viajes`. Los KPI que no salen de esa API,
el mapa en vivo (feature 20, `mapa-en-vivo`) y las alertas del motor de reglas
(feature 18, `motor-reglas`) **no entran**: [[design]] dice qué muestra la pantalla
mientras esas features no existen, sin datos de mentira.

## Términos

- **Inicio:** la ruta `web/src/routes/_monitoreo/inicio.tsx`, destino «Inicio»
  con ícono `LayoutGrid` en el grupo de monitoreo.
- **Monitoreo:** los roles efectivos `admin` y `monitorista`. **Roles cliente:**
  `cliente_editor` y `cliente_lector`.
- **Hoy:** la fecha de «ahora» en `America/Mexico_City`, en formato `AAAA-MM-DD`.
- **Reloj de la pantalla:** el reloj del navegador para la hora visible y el saludo;
  los conteos de retraso los calcula la API con su propio reloj
  ([[../migracion-lectura-viajes/requirements|migracion-lectura-viajes]] R10).
- **Viaje destacado:** el viaje que la tarjeta grande muestra, elegido con la regla de R6.
- **Cita:** la `descarga_programada` del tramo en curso, dicha así («Cita»).
- **Sin dato real:** un valor que la API de lectura no da (ETA, velocidad, km restantes,
  causas del motor, variaciones contra histórico). La pantalla no lo inventa: lo omite
  y [[design]] lo anota como «hueco de API».
- **Filtros de Viajes:** los parámetros de `GET /api/v2/viajes`
  (`desde`, `hasta`, `estado`, `solo_activos`, `con_retraso`, `con_incidencias`,
  `orden`, `limite`, `con_tramos`) que la lista de `pantalla-despacho` entiende.
- **Estados (viaje y tramo):** el mapa de estado a texto, tono e ícono de
  `visual-direction` §6, en `web/src/lib/dominio/estados.ts` (lo crea esta feature;
  lo reusan las pantallas 8–10). Cubre también «Sin GPS» y «En patio» para el viaje
  (los usa `pantalla-mis-viajes` R10): el umbral de «Sin GPS» es un parámetro y su
  valor lo fija `mapa-en-vivo` (20).
- **Tramo en curso y diferencia en minutos:** el tramo en curso de un viaje y la
  diferencia programado–real en minutos de cada hito ya registrado, en
  `web/src/lib/dominio/viajes.ts` (lo crea esta feature; lo reusan las pantallas
  8–10). Tramo en curso, definición única: el primer tramo visible `en_curso`; si
  no hay ninguno, el primero `pendiente`; si todos están `completado` o
  `cancelado`, el último por `tramo_numero`. Solo hitos con hora real: la ETA futura
  llega con `mapa-en-vivo`.
- **Esqueleto y Vacio:** los componentes de `web/src/lib/ui/` sobre `skeleton` y
  `empty` de shadcn (los crea esta feature; los reusan las pantallas 8–10).
- **Dialogo:** el diálogo reutilizable de `web/src/lib/ui/` sobre el `dialog` de
  Base UI, con el velo que esta feature agrega a `visual-direction` (lo reusan
  `motor-reglas` y `enlace-publico-seguimiento`).
- **Comparación de estructura:** la prueba de Playwright revisa regiones presentes,
  contraste AA con axe, sin desbordamiento horizontal y objetivos de 44 × 44; no
  compara píxeles (el prototipo tiene datos de ejemplo). Las capturas de 1440 y
  390 px quedan como artefacto para el reviewer (C11).

## Requisitos funcionales

### Acceso y marco

- **R1**: WHILE un usuario con rol cliente (`cliente_editor` o `cliente_lector`) abre el Inicio o llama a sus consultas THE SYSTEM SHALL responder 403 `sin_permiso` en la API y mostrar el aviso «Sin permiso» con el camino de vuelta a su espacio («Ir a Mis viajes»), sin mostrar el destino «Inicio» de monitoreo en su menú.
- **R2**: WHEN un usuario de monitoreo (`admin` o `monitorista`) abre el Inicio THE SYSTEM SHALL mostrarlo dentro de `MarcoApp` con el destino «Inicio» marcado (`aria-current="page"`), y un `EncabezadoPagina` con el saludo personalizado («Buenos días, <nombre>», «Buenas tardes, <nombre>» o «Buenas noches, <nombre>» según la hora en `America/Mexico_City`, con el nombre de `GET /api/v2/auth/yo`), la fecha en `etiqueta` mayúsculas («MARTES, 15 DE DICIEMBRE · 11:58 H · CDMX») y las herramientas de la pantalla a la derecha (buscador y campana). El «hoy» y la hora salen de funciones que esta feature agrega a `web/src/lib/dominio/fechas.ts` (ya existe por `migracion-preparacion` R12; no se crea otro archivo). La pantalla no muestra ningún botón «Nuevo viaje» ni «Planificar viaje»: monitoreo no crea viajes (decisión del humano del 2026-12-15).
- **R3**: WHEN el usuario pulsa el buscador («Buscar viaje, unidad…», con `Ctrl K` / `⌘K`) o pulsa `Ctrl K` / `⌘K` THE SYSTEM SHALL abrir el diálogo de búsqueda sobre el `Dialogo` reutilizable de `web/src/lib/ui/`: un campo de búsqueda con la lupa dentro, resultados con folio, unidad, ruta y `ChipEstado`, como mucho 10, pedidos a `GET /api/v2/viajes?q=<texto>&limite=10&con_tramos=true`. IF no hay resultados THEN THE SYSTEM SHALL mostrar el `Vacio` con «No se encontraron viajes.» sin ícono de éxito. Cada resultado es un enlace al detalle del viaje; `Esc` cierra y devuelve el foco al buscador.

### Fila de KPIs (solo datos de `GET /api/v2/kpis/hoy`)

- **R4**: WHEN el Inicio carga con la respuesta de `GET /api/v2/kpis/hoy` THE SYSTEM SHALL mostrar la fila de KPIs con exactamente estos cinco botones, cada uno con su etiqueta, su número en `kpi` y una línea de contexto, sin variaciones ni comparativas históricas (prohibidas sin histórico real en `visual-direction` §7):
  - «Viajes activos»: `viajes.activos`, contexto «en seguimiento hoy»;
  - «En ruta»: `viajes.en_curso`, contexto «<tramos_en_curso> tramos en curso»;
  - «Completados»: `viajes.completados`, contexto «entregas de hoy»;
  - «Con retraso»: `viajes.en_curso_con_retraso`, contexto «en curso hoy»;
  - «Incidencias»: `incidencias.total`, contexto «<alta> altas» cuando `alta` es mayor que 0 y «de hoy» cuando es 0.
- **R5**: WHEN el usuario activa un KPI THE SYSTEM SHALL navegar a la lista de `pantalla-despacho` (`/despacho`) con los filtros que reproducen el conteo, siempre con `desde=<hoy>&hasta=<hoy>`:
  - «Viajes activos» con `solo_activos=true`;
  - «En ruta» con `estado=en_curso`;
  - «Completados» con `estado=completado`;
  - «Con retraso» con `con_retraso=true`;
  - «Incidencias» con `con_incidencias=true`.
- **R6**: WHILE el Inicio elige el viaje destacado THE SYSTEM SHALL pedir `GET /api/v2/viajes?desde=<hoy>&hasta=<hoy>&con_retraso=true&orden=salida_asc&limite=1&con_tramos=true` y, si trae un viaje, destacarlo; si viene vacío, pedir `GET /api/v2/viajes?desde=<hoy>&hasta=<hoy>&solo_activos=true&orden=salida_asc&limite=1&con_tramos=true` y destacar el primero; si también viene vacío, no mostrar tarjeta sino el vacío de R12. Es la urgencia más simple con la API actual: el primer con retraso en `salida_asc`, y si no el primer activo en `salida_asc`; usa solo filtros y orden de la API aprobada.

### Tarjeta de viaje destacado (sin ETA ni mapa)

- **R7**: WHEN el Inicio muestra el viaje destacado THE SYSTEM SHALL mostrar su tarjeta (`Tarjeta` normal) con datos reales del viaje y de su tramo en curso (el de `viajes.ts`), y nada más:
  - arriba el folio (enlace «<folio> · Ver viaje» cuando la prop `folioComoEnlace` es verdadera; texto cuando es falsa, lo que usa `pantalla-detalle-viaje`) y su `ChipEstado` con el estado del viaje de `estados.ts` (texto, tono e ícono de `visual-direction` §6 según `estado` y `con_retraso`: «Con retraso», «En tiempo», «Programado», «Completado», «Cancelado», «Sin GPS» o «En patio»);
  - la ruta «Origen → Destino» en `titulo-tarjeta` y «<cliente_nombre> · Tramo <n> de <total_tramos>» en `cuerpo-chico`;
  - la Cita (`descarga_programada` del tramo en curso, dicha «Cita») en `hora`, sin ETA actual: la ETA llega con `mapa-en-vivo` (hueco H3 en [[design]]);
  - el operador de la unidad (nombre con avatar de iniciales, sin foto) y el último GPS real (`gps_estado` y `gps_timestamp` con su antigüedad, «hace <n> min», en `neutro` cuando no hay señal);
  - la imagen del tractocamión (`tracto.webp`) como ilustración con `alt=""` dentro del botón «Ver ficha de la unidad <económico>», sin sombras ni zoom por CSS;
  - la línea de avance de R8, con la diferencia programado–real en minutos de `viajes.ts` solo en hitos ya registrados (p. ej. «+52 min» junto a «Salida de patio · real 09:52»);
  - sin chip de «Desvío sugerido» (prohibido en `product.md` §9), sin velocidad, sin km restantes (distancia, prohibida en `product.md` §9) y sin causas del motor.
- **R8**: WHILE dibuja la línea de avance del viaje destacado THE SYSTEM SHALL marcar el recorrido real en `texto`, lo que falta del programado punteado en `acento`, el tramo con retraso en `retraso` siempre con su texto (el de `estados.ts`), la unidad como círculo `negro` con su ícono en `blanco` y la meta con aro `acento`. Cada parada dice si su hora es real o programada («Salida de patio · real 06:12», «Descarga · programada 12:30») y, cuando la hora real existe, su diferencia en minutos de `viajes.ts` («+52 min» en `retraso`, «−3 min» en `ok`, «a tiempo» cuando es 0); los nombres se parten en líneas, no se truncan con «…».

### Panel operativo provisional y cronograma (sin motor ni mapa)

- **R9**: WHEN el Inicio muestra el panel operativo (tarjeta `acento`) THE SYSTEM SHALL titularlo «Resumen de hoy» con la hora de la respuesta de KPIs («Motor de reglas · pendiente» no aparece), mostrar los conteos reales de R4 («<n> viajes con retraso en curso», «<n> incidencias (<m> altas)», «<n> tramos en curso») y, debajo, el aviso informativo «Las acciones propuestas llegan con el motor de reglas.» con un solo botón «Abrir despacho» (principal). La pantalla no muestra causas («Salidas de carga tardías», «Unidades sin señal») ni propuestas («Desviar por el libramiento») inventadas.
- **R10**: WHEN el Inicio muestra el cronograma de viajes THE SYSTEM SHALL mostrar el `CronogramaOperadores` (título y enlace configurables; aquí título «Cronograma de viajes» y enlace «Abrir despacho» hacia `/despacho`; `pantalla-despacho` lo reusa como «Turno de operadores» con «Ver viajes» hacia `/viajes`) con los tres viajes de `GET /api/v2/viajes?desde=<hoy>&hasta=<hoy>&orden=salida_asc&limite=3&con_tramos=true` (o los que haya) en el eje 06:00–18:00 con la marca «ahora» en píldora `acento`: por viaje, el operador con avatar de iniciales, el económico, la barra real en `control` con borde `borde-control` y la barra de estado en el tono oscuro de su estado con el folio en `blanco` y la etiqueta de estado en texto («Con retraso», «En tiempo», «Programado», sin minutos ni «Detenido»: llegan con `mapa-en-vivo`). IF no hay viajes hoy THEN THE SYSTEM SHALL mostrar el vacío de R12 en su lugar.
- **R11**: WHILE `mapa-en-vivo` no existe THE SYSTEM SHALL no mostrar el mapa «Red en vivo» ni sus marcadores en el Inicio: el nivel bajo es solo el cronograma a ancho completo (debajo del destacado y del panel). Ningún texto promete un mapa ni una ETA.

### Estados de la pantalla

- **R12**: WHILE no hay viajes hoy (`total` 0 en el listado de `desde=<hoy>&hasta=<hoy>`) THE SYSTEM SHALL mostrar el `Vacio` con «No hay viajes programados para hoy. Cuando un cliente registre uno, aparecerá aquí.» y la acción «Abrir despacho».
- **R13**: WHILE cargan los KPIs o los viajes THE SYSTEM SHALL mostrar el `Esqueleto` con el espacio reservado (fila de KPIs, tarjeta y cronograma), sin saltos de layout y sin texto operativo inventado.
- **R14**: IF una consulta del Inicio falla (la base no responde, la sesión vence, la red falla) THEN THE SYSTEM SHALL mostrar qué pasó y cómo seguir junto a donde ocurrió («No se pudieron cargar los viajes de hoy. Vuelve a intentarlo.» con el botón «Reintentar» que repite la consulta), con `role="alert"` en el error de la tarjeta o del cronograma; un error de formulario nunca va solo en un toast (aquí no hay formularios).
- **R15**: IF la sesión vence o el rol no tiene permiso (401 `sin_sesion`, 403 `sin_permiso`) THEN THE SYSTEM SHALL cerrar la sesión una sola vez (como el cliente de `migracion-lectura-viajes` R28) y mostrar el aviso «Sin permiso» con el camino de vuelta («Ir a Mis viajes» para roles cliente, «Volver a entrar» sin sesión).
- **R16**: WHILE un texto no cabe (rutas largas, nombres de clientes o de operadores, folios) THE SYSTEM SHALL partirlo en líneas dentro de su contenedor, sin desbordarlo, truncarlo con «…» ni tapar otros elementos.
- **R17**: WHILE un tramo no tiene GPS o su dato está desactualizado THE SYSTEM SHALL mostrar el último reporte con su antigüedad («hace 42 min») en `neutro`, nunca un hueco vacío ni «00:00».

### Responsive y accesibilidad

- **R18**: WHEN la pantalla mide 1440 px de ancho THE SYSTEM SHALL mostrar el riel lateral con «Inicio» activo, la fila de KPIs en cinco columnas, el destacado junto al panel y el cronograma a ancho completo; WHEN mide 390 px THE SYSTEM SHALL mostrar la barra inferior con «Inicio» activo, los KPIs en 3 + 2, y las tarjetas apiladas en una columna sin que la barra tape el contenido y respetando el área segura del teléfono.
- **R19**: WHILE se usa el Inicio con teclado, lector de pantalla o `prefers-reduced-motion` THE SYSTEM SHALL: llevar el foco visible de 2 px en `acento` por cada control en el orden del documento (incluidos los KPIs, el buscador y el cronograma); exigir 44 × 44 px como mínimo en botones, enlaces, KPIs y marcadores; anunciar cada estado con texto e ícono de Lucide (nunca solo con color); y quitar transiciones y dejar fijo el indicador de carga con `prefers-reduced-motion`.
- **R20**: WHEN corre la prueba de Playwright con `web/playwright.config.ts` (estrenada por esta feature para las cuatro pantallas, con axe) THE SYSTEM SHALL comprobar la estructura contra `docs/referencia/capturas/01-inicio.webp` y `16-movil-inicio.webp` sin comparar píxeles: existen las regiones (encabezado con saludo y fecha, fila de KPIs, tarjeta de destacado, panel, cronograma), con las diferencias intencionales de esta spec (sin «Nuevo viaje», sin ETA, sin velocidad ni restantes, sin «Desvío sugerido», sin causas del motor, sin mapa); el contraste es AA con axe, no hay desbordamiento horizontal y cada objetivo mide 44 × 44. Las capturas de 1440 y 390 px quedan como artefacto para el reviewer (C11) y el resultado con cada diferencia queda en `progress/impl_pantalla-inicio.md`.
- **R21**: WHILE el Inicio llama a `/api/v2` THE SYSTEM SHALL usar el cliente `openapi-fetch` tipado de `migracion-lectura-viajes` (`web/src/lib/api/cliente.ts` con `tipos.ts`), que pone el token de Clerk en `Authorization: Bearer` y ante un 401 cierra la sesión una sola vez; ninguna pantalla hace `fetch` a mano.

## Fuera de alcance

- El mapa en vivo, sus marcadores, la ETA, la velocidad y los km restantes (`mapa-en-vivo`, feature 20).
- Las alertas, causas y acciones propuestas del motor de reglas (`motor-reglas`, feature 18): el panel de R9 es provisional.
- Las variaciones e históricas de los KPIs («vs. 197 el martes pasado», «+8.6 %», «+6 desde las 09:00»): prohibidas sin histórico real (`visual-direction` §7).
- «Nuevo viaje» o «Planificar viaje» en monitoreo: monitoreo no crea viajes (decisión del humano del 2026-12-15).
- La campana de notificaciones (`migracion-notificaciones`), el diálogo de compartir y el enlace público (`enlace-publico-seguimiento`), los mensajes (`mensajes-viaje`), las incidencias como pantalla (`migracion-escritura-monitoreo`), la bitácora general (`pantalla-bitacora`) y los informes (`migracion-importar-informes`).
- Toda escritura, la papelera, las reaperturas y las solicitudes de edición (`migracion-escritura-monitoreo`).
- Tiempo real (SSE): llega con `motor-reglas`; el Inicio recarga con TanStack Query.
- Cambiar la API de lectura: los huecos de [[design]] se proponen a otra feature, no se resuelven aquí.
- Las piezas de `progress/pantallas-componentes.md` asignadas a otras pantallas (`Filtros`, `Tabla` y `ColaViajes` de la 8; `Segmentado`, «Programado vs. real» y bitácora de la 9): se reusan, no se crean aquí.

## Decisiones (2026-12-16)

1. **Decidido el 2026-12-16** (recomendación aceptada): cinco KPIs sin «En riesgo» hasta que exista el motor (R4). El prototipo trae seis; «En riesgo» lo calcula el motor (feature 18) y la API no lo da. Cinco KPIs (activos, en ruta, completados, con retraso, incidencias) y «En riesgo» se agrega con `motor-reglas`, sin tarjeta deshabilitada ni número inventado.
2. **Decidido el 2026-12-16** (recomendación aceptada): el destacado es el primer con retraso y si no el primer activo (R6). Es la urgencia más simple con la API actual (`con_retraso=true` en `salida_asc`, si no `solo_activos=true` en `salida_asc`).
3. **Decidido el 2026-12-16** (recomendación aceptada): la tarjeta muestra Cita sin ETA y oculta velocidad y restantes (R7). La ETA, la velocidad y los km los da el mapa (features 20); la distancia además está fuera de alcance en `product.md` §9 y el «Desvío sugerido» también. Cita + chip + operador + último GPS, sin ETA, sin «+55 min», sin velocidad, sin restantes y sin desvío, con el hueco H3 propuesto a `mapa-en-vivo`.
4. **Decidido el 2026-12-16** (recomendación aceptada): el panel dice «Resumen de hoy» con conteos reales y avisa que las propuestas llegan con el motor (R9). Se muestra con conteos + aviso + «Abrir despacho»: el Inicio no queda con un hueco lila vacío y no inventa causas.
5. **Decidido el 2026-12-16** (recomendación aceptada): el nivel bajo es solo el cronograma hasta que exista el mapa (R10, R11), a ancho completo, sin promesas de mapa en la pantalla.
6. **Decidido el 2026-12-16** (recomendación aceptada): los KPIs y el cronograma navegan a `/despacho` con los filtros de R5 (R5, R10). `/despacho?desde=<hoy>&hasta=<hoy>&…` (y «Abrir despacho» sin filtros para el cronograma).
7. **Decidido el 2026-12-16** (recomendación aceptada): el saludo usa el nombre de la sesión (R2), «Buenos días/tardes/noches, <nombre>» con el nombre de `GET /api/v2/auth/yo` y la fecha en `America/Mexico_City`.

### Precisión aprobada el 2026-12-16 tras integrar la lectura de viajes

Aprobada por el leader con la aprobación general del humano del 2026-12-16.
Estas precisiones prevalecen sobre la redacción anterior, el diseño y las tareas.

- R1 y R15. La guarda web impide montar Inicio para clientes. Las consultas compartidas siguen devolviendo sus datos autorizados. Un 403 conserva la sesión y muestra el aviso de permiso con regreso. Solo un 401 cierra la sesión una vez.
- R3. El buscador usa `con_tramos=true`, límite diez. Se muestra la ruta del tramo en curso. Probar dos tramos diferentes.
- R4 y R5. «Con retraso» combina `estado=en_curso` y `con_retraso=true`. «Incidencias» abre los viajes afectados. Dos incidencias en un solo viaje se cuentan como dos y abren un viaje. Preservar cliente y fechas. La 8 debe aceptar los cuatro filtros en la URL.
- R7 y R17. N40 fija «Sin GPS» desde los 30 minutos sin señal del proveedor. Probar 29:59, 30:00 y 30:01. Sin reporte se omite la antigüedad. Una validación manual no equivale a una posición. No simular señales ni edades.
- R6 y R12. Precisión aprobada por el leader con la aprobación general del humano del 2026-12-16. Cuando solo hay viajes completados sin retraso, se conserva el cronograma y el destacado dice «No hay viajes activos para destacar.». El mensaje «No hay viajes programados para hoy» requiere que el listado del día tenga total cero.

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-16) — aprobada por el leader con la aprobación general del humano del 2026-12-16 (AGENTS.md §3): las preguntas quedaron decididas con la recomendación de `progress/preguntas-negocio.md`

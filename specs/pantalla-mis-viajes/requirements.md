---
feature: "pantalla-mis-viajes"
status: draft        # draft | approved
tags: [harness, spec]
---

# Requisitos — [[pantalla-mis-viajes]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§4 T3–T4, §5, §6 y §7),
> los tokens, estados y accesibilidad de [[../../docs/visual-direction|visual-direction]] (§3–§9),
> los compuestos de [[../../docs/DISENO|DISENO]], el reparto de piezas de
> `progress/pantallas-componentes.md` (orden 7 → 8 → 9 → 10), y los endpoints de
> [[../migracion-lectura-viajes/requirements|migracion-lectura-viajes]].
> Referencia visual: `docs/referencia/capturas/13-cliente-mis-viajes.webp` y
> `docs/referencia/capturas/18-movil-cliente.webp`.

Esta feature implementa la pantalla **Mis viajes** (`/_cliente/mis-viajes`) del
portal del cliente (`cliente_editor` y `cliente_lector`) en **solo lectura**,
incluyendo el detalle del viaje dentro de la misma pantalla (`?viaje=<id>`, sin
ruta de detalle aparte para el cliente). Reusa los componentes base de
`sistema-de-diseno` (6), `estados.ts`, `viajes.ts`, `fechas.ts`, `Esqueleto`,
`Vacio`, `LineaAvance` y Playwright con axe de `pantalla-inicio` (7), `Filtros`,
`Tabla`, la lista paginada y `ColaViajes` de `pantalla-despacho` (8), y
`Segmentado` y el compuesto «Programado vs. real» de `pantalla-detalle-viaje` (9).
Planificar o duplicar viajes pertenece a `migracion-portal-cliente` (id 15),
compartir el enlace público pertenece a `enlace-publico-seguimiento` (id 19),
escribir a monitoreo pertenece a `mensajes-viaje` (id 23) y el mapa en vivo con
ETA pertenece a `mapa-en-vivo` (id 20).

Los requisitos marcados **(pregunta N)** dependen de la respuesta del humano a
esa pregunta (al final). Están redactados según la recomendación; si la respuesta
es otra, se ajustan antes de aprobar.

## Términos

- **Usuario cliente:** usuario autenticado cuyo rol efectivo en PostgreSQL es `cliente_editor` o `cliente_lector` (`migracion-auth-roles`).
- **Viajes visibles del usuario:** los devueltos por `GET /api/v2/viajes` para la sesión actual (filtrados por `Usuario.clientes` y RLS, fuera de la papelera, de cliente activo y unidad activa, según `migracion-lectura-viajes`).
- **Tramo activo del viaje:** el primer tramo visible en estado `en_curso`; si no hay ninguno `en_curso`, el primero en estado `pendiente`; si todos están `completado` o `cancelado`, el último tramo visible por `tramo_numero`.
- **Hora programada vs. real:** todo horario mostrado al usuario indica explícitamente si corresponde a lo programado («Cita HH:MM», «Programado») o a lo registrado por monitoreo («Real HH:MM», «Real»), en zona horaria `America/Mexico_City`.

## Requisitos funcionales

### Acceso, datos y aislamiento

- **R1**: WHEN un usuario cliente navega a `/mis-viajes` THE SYSTEM SHALL mantener la guarda de grupo `cliente` (`cliente_editor` o `cliente_lector`) dentro de `MarcoApp` y consultar sus viajes mediante `GET /api/v2/viajes` con el cliente tipado de `web/src/lib/api/cliente.ts` (y nunca con `fetch` manual).
- **R2**: WHILE la pantalla muestra viajes en `/mis-viajes` THE SYSTEM SHALL presentar únicamente los viajes devueltos por `GET /api/v2/viajes` para los clientes del usuario, sin mostrar el `id` interno del viaje como texto visible al usuario (el identificador visible es siempre el `folio`; la URL puede usar `?viaje=<id>` para conservar la selección dentro de `/mis-viajes`).

### Encabezado

- **R3**: WHEN se renderiza `/mis-viajes` THE SYSTEM SHALL mostrar `EncabezadoPagina` con título `h1` «Mis viajes» y miga en `etiqueta` con el nombre del cliente cuando el usuario tiene un único cliente asignado o «PORTAL DEL CLIENTE» cuando tiene más de uno **(pregunta 3)**, sin incluir el selector de rol «Vista cliente» ni controles de cambio de vista del prototipo (`visual-direction` §9).

### Cola de viajes, filtros y paginación

- **R4**: WHEN se renderiza la cola de viajes (`ColaViajes`, reusada de `pantalla-despacho`, con título «Viajes de la empresa» junto al `total` devuelto por la API) THE SYSTEM SHALL mostrar:
  - el grupo de filtros (`Filtros`, reusado de `pantalla-despacho`, con `aria-pressed`) con las opciones «Todos», «Hoy» (`desde=<hoy>&hasta=<hoy>` en `America/Mexico_City`) y «Próximos» (`desde=<mañana>` en `America/Mexico_City`);
  - un `Campo` de búsqueda (`q`, con etiqueta accesible «Buscar por folio, unidad, operador o ruta»);
  - el filtro activo, la búsqueda y la selección (`?viaje=<id>`) sincronizados con los parámetros de la URL (`filtro`, `q`, `viaje`).
- **R5**: WHEN el usuario cambia el filtro o la búsqueda THE SYSTEM SHALL consultar `GET /api/v2/viajes` con `limite=50` y los parámetros correspondientes, y dibujar cada tarjeta de la cola con: `folio`, `ChipEstado` del viaje (R10), `cliente_nombre` y `fecha_inicio` formateada en `America/Mexico_City`, ruta del tramo activo (`origen → destino`), hora del tramo etiquetada explícitamente («Cita HH:MM» o «Real HH:MM»), y `Avatar` de iniciales con `operador` y `economico` de la unidad.
- **R6**: WHEN el usuario selecciona una tarjeta de la cola THE SYSTEM SHALL marcarla como seleccionada con fondo `fondo`, borde de 2 px en `acento` y `aria-current="true"`, y actualizar la vista de detalle con ese viaje (por defecto, el primer viaje de la cola).
- **R7**: WHEN `total` es mayor que la cantidad de viajes cargados en la cola THE SYSTEM SHALL mostrar un `Boton` (variante `borde`) «Mostrar más» que solicita la página siguiente (`pagina + 1`) de `GET /api/v2/viajes` y agrega los nuevos viajes a la cola sin duplicarlos.

### Resumen del viaje seleccionado y línea de avance

- **R8**: WHEN hay un viaje seleccionado THE SYSTEM SHALL mostrar una `Tarjeta` normal con:
  - miga `<folio> · <economico>` y título `<origen> → <destino>` del tramo activo;
  - `ChipEstado` del viaje (R10);
  - `Avatar` de iniciales y nombre del `operador`;
  - hora de descarga programada del tramo activo etiquetada explícitamente como «Cita HH:MM» en `America/Mexico_City`, sin mostrar valores de ETA ni porcentajes de avance ficticios mientras no provengan de la API (`visual-direction` §7);
  - la línea de avance por hitos del tramo activo (Salida de patio, Cita de carga, Salida de carga, Descarga y, si `requiere_regreso_origen` es verdadero, Regreso a origen), mostrando los hitos con hora real en `texto`, los hitos pendientes punteados en `acento`, los hitos con retraso en `retraso` acompañados de su diferencia («+N min»), e indicando en texto si cada hito es programado o real.

### Tabla «Programado vs. real» por tramo

- **R9**: WHEN hay un viaje seleccionado THE SYSTEM SHALL mostrar el compuesto «Programado vs. real» (reusado de `pantalla-detalle-viaje`, sobre `Tarjeta` hoja, `Segmentado` por tramo y `Tabla` de `pantalla-despacho`) con:
  - `Segmentado` (`Tramo 1`, `Tramo 2`, …) inicializado en el tramo activo, y subtítulo con `<origen> → <destino>` (y `ruta` si existe);
  - `Tabla` con columnas «Hito», «Programado», «Real» y «Diferencia», y filas para Salida de patio (`origen`), Cita de carga (`lugar_carga`), Salida de carga (`lugar_carga`), Descarga (`destino`) y, cuando `requiere_regreso_origen` es verdadero, Regreso a origen (`origen`);
  - horas formateadas en `America/Mexico_City` (`HH:MM`) con `tabular-nums`, «—» cuando falta un dato, y en «Diferencia» el desfase con signo y unidad (`+N min` en `retraso` si `real > programado`, `−N min` o `0 min` en `ok` si `real <= programado`, o `Pendiente` en `texto-tenue` si falta el dato real);
  - un `Aviso` informativo debajo de la tabla cuando `instrucciones` del tramo seleccionado no está vacío.

### Estados visibles al cliente

- **R10**: WHILE se representa el estado de un viaje o tramo en `ChipEstado` **(pregunta 1)** THE SYSTEM SHALL mapear los campos de `GET /api/v2/viajes` a los estados de `visual-direction` §6 con ícono de Lucide y texto:
  - `estado === "cancelado"` → «Cancelado» (`neutro`, `Ban`);
  - `estado === "completado"` → «Completado» (`ok`, `CircleCheck`);
  - `estado === "planificado"` → «Programado» (`programado`, `CalendarDays`);
  - `estado === "en_curso"` y `con_retraso === true` → «Con retraso» (`retraso`, `Clock3`);
  - `estado === "en_curso"`, `con_retraso === false` y sin señal GPS (`gps_timestamp` nulo o `gps_estado` nulo/sin reporte) → «Sin GPS» (`neutro`, `WifiOff`);
  - `estado === "en_curso"`, `con_retraso === false`, con GPS y `salida_patio_real` nulo → «En patio» (`neutro`, `Warehouse`);
  - `estado === "en_curso"`, `con_retraso === false`, con GPS y `salida_patio_real` presente → «En tiempo» (`ok`, `Check`).
- **R11**: WHILE el tramo seleccionado tiene `incidencias` registradas **(pregunta 2)** THE SYSTEM SHALL mostrar un `Aviso` informativo de solo lectura con el resumen de incidencias del tramo (tipo, severidad y fecha), sin controles para crear, editar ni cambiar su estado.

### Estados de pantalla, texto largo y responsive

- **R12**: WHILE la consulta inicial de `GET /api/v2/viajes` está en curso THE SYSTEM SHALL mostrar un `Esqueleto` de carga que reserva el espacio de la cola y del detalle sin saltos de layout.
- **R13**: WHILE la lista de viajes del usuario está vacía sin filtros activos THE SYSTEM SHALL mostrar el componente `Vacio` con el texto «No tienes viajes programados todavía. Cuando se registre uno para tu empresa, aparecerá aquí.» sin ícono de éxito; y WHILE la búsqueda o el filtro activo («Hoy», «Próximos» o `q`) no devuelve viajes THE SYSTEM SHALL mostrar «No hay viajes que coincidan con este filtro.» junto a un `Boton` (variante `borde`) «Limpiar filtros» que restablece «Todos» y vacía la búsqueda.
- **R14**: IF `GET /api/v2/viajes` falla por error de red o respuesta distinta de 401 THE SYSTEM SHALL mostrar un `Aviso` de error (`role="alert"`) con el texto «No pudimos cargar tus viajes. Revisa tu conexión o vuelve a intentarlo.» y un `Boton` «Reintentar» que vuelve a ejecutar la consulta.
- **R15**: WHILE un texto de ruta, cliente, operador o instrucciones excede el ancho de su contenedor THE SYSTEM SHALL partirlo en líneas sin truncarlo con «…» ni desbordar horizontalmente (`visual-direction` §6 y §8); la tabla «Programado vs. real» usará desplazamiento horizontal interno en pantallas angostas.
- **R16**: WHILE el ancho de pantalla es menor a 768 px (`390 px` de referencia) THE SYSTEM SHALL apilar la cola encima del detalle, mostrar la cola como carrusel horizontal cuyo desplazamiento respete `prefers-reduced-motion` (`docs/DISENO.md`), y mantener todos los controles interactivos con tamaño mínimo de 44 × 44 px y foco visible de 2 px en `acento`.
- **R17**: WHEN se verifican las vistas de `/mis-viajes` a 1440 px y 390 px con Playwright (reusado de `pantalla-inicio`) THE SYSTEM SHALL comprobar la equivalencia estructural (sin comparación por píxeles) con `docs/referencia/capturas/13-cliente-mis-viajes.webp` y `18-movil-cliente.webp`: regiones presentes (encabezado, cola, resumen del viaje y «Programado vs. real»), contraste AA con axe, ausencia de desbordamiento horizontal de página, objetivos interactivos de 44 × 44 px y uso exclusivo de tokens y componentes de `web/src/lib/ui/` (validado por la prueba de valores sueltos de `sistema-de-diseno`), dejando las capturas de 1440 y 390 px como artefacto para el reviewer (C11).

## Fuera de alcance

- Crear, editar o duplicar viajes y mostrar el botón o destino «Planificar viaje» (`migracion-portal-cliente`, id 15).
- Botón «Compartir con mi equipo» / «Compartir seguimiento» y generación de enlaces públicos (`enlace-publico-seguimiento`, id 19).
- Botón «Escribir a monitoreo» y mensajería en tiempo real (`mensajes-viaje`, id 23).
- Mapa del trayecto con posiciones GPS y cálculo de ETA (`mapa-en-vivo`, id 20).
- Estado «En riesgo» propuesto por reglas (`motor-reglas`, id 18).
- Campos `carretera` y `distancia` en tramos (`docs/product.md` §9).
- Selector de rol «Vista cliente» / «Ir a monitoreo» y enlaces de Ayuda/Ajustes sin destino (`docs/visual-direction.md` §4 y §9).

## Preguntas para el humano

1. **Textos de estado que ve el cliente (R10):** `GET /api/v2/viajes` entrega `estado`, `con_retraso`, `gps_estado`/`gps_timestamp` y `salida_patio_real`. ¿Confirmas que el cliente vea los mismos textos de `docs/visual-direction.md` §6 («Programado», «En patio», «En tiempo», «Sin GPS», «Con retraso», «Completado», «Cancelado») o prefieres textos específicos para el portal del cliente? **Recomiendo usar los mismos textos de `visual-direction.md` §6** para mantener consistencia entre monitoreo y cliente.
2. **Incidencias en «Mis viajes» (R11):** `GET /api/v2/viajes` ya devuelve `incidencias` por tramo (`tipo`, `severidad`, `fecha`, `direccion`, `notas`) para roles cliente, y `docs/product.md` §6 solo prohíbe que el cliente las escriba. ¿El cliente debe ver en «Mis viajes» un resumen de solo lectura con las incidencias del tramo (tipo, severidad y fecha), o prefieres ocultarlas en esta pantalla? **Recomiendo mostrarlas en solo lectura** (tipo, severidad y fecha, sin notas internas).
3. **Miga del encabezado cuando el usuario tiene varios clientes (R3):** En `13-cliente-mis-viajes.webp` la miga muestra el nombre de la empresa (`TRANSPORTES DEL NORTE`). Si un usuario tiene más de un cliente en `usuario_clientes`, ¿qué texto debe mostrarse en la miga? **Recomiendo mostrar el nombre del cliente cuando tiene uno solo, y «PORTAL DEL CLIENTE» cuando tiene dos o más.**

## Aprobación

- [ ] Aprobado por humano (fecha: ____-__-__) ← usar YYYY-MM-DD; gate obligatorio antes de implementar

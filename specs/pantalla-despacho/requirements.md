---
feature: "pantalla-despacho"
status: draft        # draft | approved
tags: [harness, spec]
---

# Requisitos — [[pantalla-despacho]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§4 T1, §5, §6 y §7),
> los tokens, estados y accesibilidad de [[../../docs/visual-direction|visual-direction]] (§3–§9),
> los compuestos de [[../../docs/DISENO|DISENO]], el reparto de piezas de
> `progress/pantallas-componentes.md`, y los endpoints de
> [[../migracion-lectura-viajes/requirements|migracion-lectura-viajes]].
> Referencia visual: `docs/referencia/capturas/02-despacho.webp`, `06-viajes.webp` y
> `03-propuesta-motor-reglas.webp` (solo referencia; aprobar propuestas es de `motor-reglas`).

Esta feature implementa las vistas de monitoreo en **solo lectura**:
**Despacho** (`/_monitoreo/despacho`) y el listado completo **Viajes** (`/_monitoreo/viajes`),
además de los componentes compartidos `Filtros`, `Tabla`, lista paginada de viajes y
`ColaViajes` en `web/src/lib/ui/` (reutilizando `estados.ts`, `viajes.ts`, `fechas.ts`,
`Esqueleto`, `Vacio`, buscador ⌘K / Ctrl K, `CronogramaOperadores` y Playwright de
`pantalla-inicio`). Monitoreo no crea viajes (`docs/product` §6).

Los requisitos marcados **(pregunta N)** dependen de la respuesta del humano a
esa pregunta (al final). Están redactados según la recomendación; si la respuesta
es otra, se ajustan antes de aprobar.

## Términos

- **Usuario de monitoreo:** usuario autenticado cuyo rol efectivo en PostgreSQL es `admin` o `monitorista` (`migracion-auth-roles`).
- **Tramo activo del viaje:** se reusa la definición única de `web/src/lib/dominio/viajes.ts` (`progress/pantallas-componentes.md`).
- **Viaje seleccionado:** el viaje elegido en la cola de `/despacho` (por defecto el primero de la lista).

## Requisitos funcionales

### Acceso, navegación y encabezados

- **R1**: WHEN un usuario de monitoreo entra a `/despacho` o `/viajes` THE SYSTEM SHALL mantener la guarda de grupo `monitoreo` (`admin` o `monitorista`) dentro de `MarcoApp`, registrar los destinos «Viajes» (ícono `Package`) y «Despacho» (ícono `Send`) en la navegación principal del grupo, y consultar los datos mediante `GET /api/v2/viajes` usando el cliente tipado `web/src/lib/api/cliente.ts` (nunca `fetch` manual).
- **R2**: WHEN se renderiza `/despacho` o `/viajes` THE SYSTEM SHALL mostrar `EncabezadoPagina` con:
  - en `/despacho`: miga «OPERACIÓN / DESPACHO» y título `h1` «Despacho»;
  - en `/viajes`: miga «OPERACIÓN / VIAJES» y título `h1` «Viajes»;
  - el buscador global con ⌘K / Ctrl K (reusado de `pantalla-inicio`), sin incluir el botón «Nuevo viaje» (`docs/product` §6), el selector «Monitoreo / Vista cliente» (`visual-direction` §9) ni el contador de campana hasta `migracion-notificaciones`.

### Cola de viajes y vista Despacho (`/despacho`)

- **R3**: WHEN se renderiza `/despacho` THE SYSTEM SHALL mostrar la estructura de tres columnas desde 1280 px (dos columnas entre 1024 y 1279 px; una columna apilada debajo de 1024 px):
  - columna izquierda: `ColaViajes` («Cola de viajes» junto al `total` de la API);
  - columna central: resumen del viaje seleccionado (arriba) con espacio reservado para el mapa de despacho, y `CronogramaOperadores` («Turno de operadores», reusado de `pantalla-inicio`, con enlace «Ver viajes» hacia `/viajes`) abajo;
  - columna derecha: `Tarjeta` acento «Acciones propuestas».
- **R4**: WHEN `ColaViajes` se muestra en `/despacho` THE SYSTEM SHALL ofrecer `Filtros` (`toggle-group` con `aria-pressed`) con las opciones «Todos», «Con retraso» (`con_retraso=true`) y «Programados» (`estado=planificado`) **(pregunta 1)**, sincronizados en la URL junto con `q`, `viaje`, `cliente_id`, `desde` y `hasta` (enviados por `migracion-notificaciones` R15 y los KPIs de `pantalla-inicio`, mapeados a `clientes`, `desde` y `hasta` de `GET /api/v2/viajes`), y dibujar cada tarjeta con `folio`, `ChipEstado` (mapeo de `estados.ts`), `cliente_nombre` y `fecha_inicio` en `America/Mexico_City`, ruta del tramo activo (`origen → destino`), hora del tramo etiquetada («Cita HH:MM» o «Real HH:MM») y `Avatar` de iniciales con `operador` y `economico`.
- **R5**: WHEN el usuario selecciona una tarjeta de `ColaViajes` THE SYSTEM SHALL marcarla como activa con fondo `fondo`, borde de 2 px en `acento` y `aria-current="true"`, y actualizar la tarjeta de resumen central con el `folio`, `ChipEstado`, ruta del tramo activo, `operador`, `economico`, cita programada y enlace «Ver viaje» hacia el detalle del viaje.
- **R6**: WHILE `mapa-en-vivo` (id 20) y `motor-reglas` (id 18) no estén implementados THE SYSTEM SHALL mostrar, sin datos simulados:
  - en el bloque de mapa de `/despacho`: un estado `Vacio` con «El mapa de despacho llegará con la integración de GPS en vivo.»;
  - en la `Tarjeta` acento «Acciones propuestas»: un estado `Vacio` con «No hay acciones propuestas todavía. Las sugerencias automáticas llegarán con el motor de reglas.».

### Listado paginado de viajes (`/viajes`)

- **R7**: WHEN se renderiza `/viajes` THE SYSTEM SHALL mostrar:
  - `Filtros` (`toggle-group` con `aria-pressed`) sincronizados con la URL (`filtro`) para las opciones soportadas por `GET /api/v2/viajes`: «Todos», «Activos» (`solo_activos=true`), «Con retraso» (`con_retraso=true`), «Con incidencias» (`con_incidencias=true`), «Programados» (`estado=planificado`), «En curso» (`estado=en_curso`) y «Completados» (`estado=completado`) **(pregunta 1)**;
  - un `Campo` de búsqueda (`q`, sincronizado en la URL) y el conteo `"{total} viajes"`.
- **R8**: WHEN `GET /api/v2/viajes` devuelve viajes en `/viajes` THE SYSTEM SHALL dibujarlos en `Tabla` con encabezado en `tarjeta` y separadores `separador`, y las columnas:
  - «Folio»: enlace (`EnlaceBoton` variante `enlace`) con el `folio` hacia el detalle del viaje y `fecha_inicio` debajo en `America/Mexico_City` (la fila completa no es el botón ni el enlace);
  - «Ruta»: `<origen> → <destino>` del tramo activo y `cliente_nombre` debajo;
  - «Operador»: `Avatar` de iniciales y `operador`;
  - «Unidad»: `economico`;
  - «Cita»: hora de descarga programada del tramo activo en `America/Mexico_City` con `tabular-nums` (o «—» si falta) **(pregunta 2)**, omitiendo la columna `ETA` hasta `mapa-en-vivo` **(pregunta 3)**;
  - «Estado»: `ChipEstado` según `estados.ts`.
- **R9**: WHEN `total` es mayor que los viajes cargados en `/despacho` o `/viajes` THE SYSTEM SHALL mostrar un `Boton` (variante `borde`) «Mostrar más» (o «Cargar más viajes» en `/viajes`) que solicita la siguiente página (`pagina + 1` con `limite=50`) de `GET /api/v2/viajes` y añade los resultados sin duplicarlos.

### Estados de pantalla, texto largo y responsive

- **R10**: WHILE `GET /api/v2/viajes` está cargando inicialmente en `/despacho` o `/viajes` THE SYSTEM SHALL mostrar `Esqueleto` reservando el espacio de la cola, tabla y paneles sin saltos de layout.
- **R11**: WHILE la consulta devuelve 0 viajes sin filtros activos THE SYSTEM SHALL mostrar `Vacio` con «No hay viajes registrados todavía.»; y WHILE un filtro o búsqueda no devuelve resultados THE SYSTEM SHALL mostrar `Vacio` con «No hay viajes que coincidan con este filtro.» y un `Boton` (variante `borde`) «Limpiar filtros» que restablece «Todos» y limpia `q`.
- **R12**: IF `GET /api/v2/viajes` falla por error de red o respuesta distinta de 401 THE SYSTEM SHALL mostrar un `Aviso` de error (`role="alert"`) con «No pudimos cargar los viajes. Revisa tu conexión o vuelve a intentarlo.» y un `Boton` «Reintentar».
- **R13**: WHILE un texto de ruta, cliente u operador excede el ancho disponible THE SYSTEM SHALL partirlo en líneas sin truncarlo con «…» ni desbordar horizontalmente (`visual-direction` §6 y §8); `Tabla` en `/viajes` usará desplazamiento horizontal interno en pantallas angostas.
- **R14**: WHILE el ancho de pantalla es menor a 768 px (`390 px` de referencia) THE SYSTEM SHALL apilar las columnas de `/despacho`, mostrar `ColaViajes` como carrusel horizontal respetando `prefers-reduced-motion` (`docs/DISENO`), y mantener todos los controles interactivos con tamaño mínimo de 44 × 44 px y foco visible de 2 px en `acento`.
- **R15**: WHEN se verifican `/despacho` y `/viajes` a 1440 px y 390 px con Playwright THE SYSTEM SHALL cumplir contraste AA, ausencia de desbordamiento horizontal de página, uso exclusivo de tokens y componentes de `web/src/lib/ui/` (validado por la prueba de valores sueltos de `sistema-de-diseno`), y equivalencia estructural con `docs/referencia/capturas/02-despacho.webp` y `06-viajes.webp`.

## Fuera de alcance

- Aprobar, editar o descartar propuestas del motor de reglas y diálogo «¿Aprobar cambio de ruta?» (`motor-reglas`, id 18).
- Mapa interactivo con MapLibre, marcadores GPS, rutas y cálculo de ETA (`mapa-en-vivo`, id 20).
- Crear, editar o duplicar viajes y botón «Nuevo viaje» (`docs/product` §6; monitoreo no crea viajes).
- Notificaciones de campana (`migracion-notificaciones`, id 12).
- Selector de vista «Monitoreo / Vista cliente» (`docs/visual-direction` §9).

## Preguntas para el humano

1. **Filtros disponibles en `/despacho` y `/viajes` (R4, R7):** `06-viajes.webp` muestra «En ruta», «En riesgo» y «Sin GPS», y `02-despacho.webp` muestra «Alertas», pero `GET /api/v2/viajes` (R7 de `migracion-lectura-viajes`) solo filtra por `solo_activos`, `con_retraso`, `con_incidencias` y `estado` (`planificado`, `en_curso`, `completado`, `cancelado`). ¿Confirmas mostrar en `/despacho` «Todos», «Con retraso» y «Programados», y en `/viajes` los 7 filtros reales soportados por la API hoy («Todos», «Activos», «Con retraso», «Con incidencias», «Programados», «En curso», «Completados»)? **Recomiendo usar solo los filtros soportados por la API actual** y añadir «En riesgo» cuando llegue `motor-reglas` (18).
2. **Columna `Cita` en `/viajes` para viajes con varios tramos (R8):** `06-viajes.webp` muestra una sola hora en `Cita`. ¿Confirmas mostrar la `descarga_programada` del tramo activo del viaje (o `ultima_descarga` si ya concluyó) para que coincida con la ruta mostrada? **Recomiendo usar la del tramo activo.**
3. **Columna `ETA` en `/viajes` antes de `mapa-en-vivo` (R8):** `GET /api/v2/viajes` no devuelve `eta`. ¿Confirmas omitir la columna `ETA` hasta `mapa-en-vivo` (20) en lugar de mostrar una columna completa con «—»? **Recomiendo omitirla hasta `mapa-en-vivo` (20).**

## Aprobación

- [ ] Aprobado por humano (fecha: ____-__-__) ← usar YYYY-MM-DD; gate obligatorio antes de implementar

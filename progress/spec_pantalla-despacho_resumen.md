# Resumen de spec — `pantalla-despacho`

- **Requisitos escritos:** 15 (`R1`–`R15`) en `specs/pantalla-despacho/requirements.md` (`status: draft`, casilla de aprobación humana sin marcar).

## Dependencias con otras features

- **Requeridas antes de implementar (`progress/pantallas-componentes.md`):**
  - `sistema-de-diseno` (`in_progress`): `MarcoApp`, `EncabezadoPagina`, `Boton`, `EnlaceBoton`, `Campo`, `ChipEstado`, `Tarjeta`, `Aviso`, `Avatar`.
  - `migracion-lectura-viajes` (`in_progress`): `GET /api/v2/viajes` y `web/src/lib/api/cliente.ts`.
  - `pantalla-inicio` (7): `web/src/lib/dominio/{estados,viajes,fechas}.ts`, `Esqueleto`, `Vacio`, buscador ⌘K / Ctrl K, `CronogramaOperadores`, y configuración de Playwright.
- **Piezas compartidas que crea `pantalla-despacho` (8):**
  - `Filtros` (`toggle-group`) y `Tabla` (`table`) en `web/src/lib/ui/` (reusados en 9 y 10).
  - `ColaViajes` y lista paginada de viajes en `web/src/lib/ui/` (reusados en 10).
- **Features posteriores (fuera de alcance aquí):**
  - `pantalla-detalle-viaje` (9): destino del enlace «Ver viaje» y del `folio` en `/viajes`.
  - `motor-reglas` (18): «Acciones propuestas» y estado «En riesgo».
  - `mapa-en-vivo` (20): mapa de despacho y columna `ETA`.
  - `migracion-notificaciones` (12): campana con contador.

## Huecos de API detectados (documentados en `design.md`)

1. **Mapa de despacho (coordenadas GPS y rutas):** no existen en `migracion-lectura-viajes`; llegan con `mapa-en-vivo` (20). Mientras tanto se muestra un estado `Vacio` informativo.
2. **Acciones propuestas del motor de reglas y estado «En riesgo»:** llegan con `motor-reglas` (18). Mientras tanto la `Tarjeta` acento muestra `Vacio` informativo.
3. **Columna `ETA` en `/viajes`:** no existe en `GET /api/v2/viajes`; llega con `mapa-en-vivo` (20).
4. **Filtros «En ruta», «Sin GPS» y «Alertas» (`con_retraso OR con_incidencias`):** `GET /api/v2/viajes` aplica `AND` entre parámetros y no filtra por estado GPS; se usan los filtros soportados hoy.

## Preguntas para el humano (con recomendación)

1. **Filtros disponibles en `/despacho` y `/viajes` (`R4`, `R7`):** ¿confirmas mostrar solo los filtros soportados hoy por `GET /api/v2/viajes` («Todos», «Con retraso», «Programados» en `/despacho`; y los 7 filtros reales en `/viajes`) y agregar «En riesgo» cuando llegue `motor-reglas` (18)? **Recomendación:** sí, usar solo los filtros reales de la API actual.
2. **Columna `Cita` en `/viajes` para viajes multi-tramo (`R8`):** ¿mostramos la `descarga_programada` del tramo activo (o `ultima_descarga` si concluyó) para que coincida con la ruta mostrada? **Recomendación:** sí, usar la del tramo activo.
3. **Columna `ETA` en `/viajes` antes de `mapa-en-vivo` (`R8`):** ¿confirmas omitirla hasta `mapa-en-vivo` (20) en lugar de mostrar una columna llena de «—»? **Recomendación:** omitirla hasta `mapa-en-vivo` (20).

## Revisión 1

- **Parámetros de URL en `/despacho` (`R4`, `design.md`):** se agregaron `cliente_id`, `desde` y `hasta` a `validateSearch` de `/despacho` (además de `filtro`, `q`, `viaje`), mapeados a `GET /api/v2/viajes`, para honrar los enlaces de `migracion-notificaciones` (12) y los KPIs de `pantalla-inicio` (7).
- **Nombre de pieza compartida y tramo activo:** se confirmó `CronogramaOperadores` (de `pantalla-inicio`, 7) y se referenció la definición única de tramo activo en `progress/pantallas-componentes.md`.

## Decisiones (2026-12-16)

- Se cerraron las 3 preguntas técnicas conforme a `progress/preguntas-negocio.md` (Técnicas): filtros reales soportados por `GET /api/v2/viajes`, `Cita` del tramo activo (o `ultima_descarga` si concluyó) y omisión de la columna `ETA` hasta `mapa-en-vivo` (20). Se limpiaron las marcas `(pregunta N)` en `R4`, `R7` y `R8`.

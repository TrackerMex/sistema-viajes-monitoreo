# Despacho y Viajes

16 de diciembre de 2026 · rama `feat/pantalla-despacho` · versión `d330b8e`

## Entrega

El menú de monitoreo permite abrir `/despacho` y `/viajes`. Ambas vistas son
de lectura y comparten el cliente de la API, los filtros y la carga por páginas
de 50 viajes. La búsqueda del listado permanece en el enlace. El buscador
global sigue disponible con Ctrl K o ⌘ K.

- La cola muestra el viaje seleccionado, la ruta del tramo activo, la cita
  y el operador. Un enlace a otra página deja visible la cola y permite
  cargar los siguientes viajes. Se evita mostrar el primer folio como si
  fuera el solicitado.
- Los indicadores de Inicio conservan los clientes, el día y las condiciones
  de la consulta. «Con retraso» en Inicio conserva además el estado en curso.
  Los parámetros inválidos se descartan antes de consultar. El servidor
  valida la sesión y decide el alcance de la consulta.
- Viajes ofrece siete filtros. La cita de los viajes completados usa la última
  descarga. La fecha civil se mantiene en el día de CDMX y la validación
  manual del GPS no se cuenta como una señal del proveedor.
- El mapa y las propuestas muestran los mensajes informativos aprobados.
  El enlace «Ver viaje» queda listo para la pantalla de detalle (9).

## Implementación y pruebas

Los componentes `Filtros`, `ColaViajes`, `Tabla` y `ListaViajesPaginada` están
en `web/src/lib/ui/`. Los controles de shadcn se generaron con el CLI fijado
y se adaptaron a los tokens del proyecto. Las dependencias y el contrato de
la API permanecen iguales.

`web/src/lib/dominio/filtrosViajes.ts` valida los parámetros de la URL.
`web/src/lib/api/viajes.ts` deduplica por identificador, mantiene los resultados
cuando falla la página siguiente y permite reintentar. Las pruebas de las dos
rutas están juntas en `web/src/lib/ui/despacho.test.tsx` para que el generador
de rutas no cree destinos para los archivos de pruebas.

El [registro de requisitos](../specs/pantalla-despacho/traceability.md) enlaza
los 15 requisitos, las pruebas y los commits. En la ejecución del coordinador
pasaron 327 pruebas de Rust y 282 web, entre ellas 37 de integración de las
rutas y 19 de los tres componentes. Pasaron también build, tipos, lint,
formato y auditoría. La prueba real de Clerk y cuatro de regrabación del
PHP quedaron fuera de la suite estándar.

## Evidencia de navegador

Pasaron los 116 casos de Chromium a cuatro anchos en la versión final.
Las capturas utilizan una sesión sintética y respuestas simuladas del
contrato. El entorno de la prueba de Despacho fija el reloj al día del
escenario para que se vean las barras de los turnos. La navegación y
los controles táctiles se probaron junto con el contraste y la ausencia
de desborde de la página. En celular, el listado y la cola permiten
desplazamiento horizontal dentro de su propio espacio.

| Ancho | Despacho | Viajes |
|---|---|---|
| 1440 px | [Tres columnas](pantalla-despacho/despacho-1440.png) | [Tabla](pantalla-despacho/viajes-1440.png) |
| 1024 px | [Dos columnas](pantalla-despacho/despacho-1024.png) | [Tabla](pantalla-despacho/viajes-1024.png) |
| 768 px | [Cola y resumen](pantalla-despacho/despacho-768.png) | [Listado](pantalla-despacho/viajes-768.png) |
| 390 px | [Carrusel](pantalla-despacho/despacho-390.png) | [Listado](pantalla-despacho/viajes-390.png) |

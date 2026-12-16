# Mis viajes

16 de diciembre de 2026 · `feat/pantalla-mis-viajes` · versión `206838d`

## Entrega y permisos

- La guarda de cliente conserva el acceso de lector y editor. Se consulta
  `GET /api/v2/viajes` con tramos y páginas de 50. Una selección fuera de
  las páginas recibidas no revela si el viaje existe ni presenta otro en su
  lugar. Se puede buscar, cargar más o volver al primero.
- Los filtros, la búsqueda y la selección se conservan en el enlace. Las
  fechas salen del día de CDMX incluso al cambiar de año. El portal descarta
  parámetros de monitoreo y deja a PostgreSQL el aislamiento por cliente.
- `ResumenMisViajes` muestra ruta, cita, operador y avance del tramo activo.
  El cambio de tramo actualiza la tabla de la 9, sus instrucciones y el aviso
  de incidencias. E3 de lectura entrega tipo, severidad y fecha. Se ocultan
  notas, dirección y GEO incluso si aparecen en una respuesta inesperada.
  El portal reconoce Abierta, En seguimiento y Resuelta al recibir el dato
  de la 13. No se deduce un estado cuando falta.
- Un cambio de sesión de Clerk con la misma pestaña abierta podía reutilizar
  la cuenta anterior. La prueba de `556c921` reproduce el problema con dos
  identidades sintéticas. En `206838d` se desmontan las vistas previas y se
  vacía la caché. La prueba comprueba que desaparecen los datos anteriores
  y que el orden de peticiones vuelve a ser sesión y después listado.

## Diseño y comprobaciones

Las referencias 13 y 18 tienen encabezado, cola a la izquierda, resumen y
tabla. En móvil la cola pasa arriba como carrusel. El campo de búsqueda
conserva su etiqueta completa y usa un texto corto en el control. Se respeta
la preferencia de movimiento reducido. Sin métricas del proveedor, mapa
ni ETA simulados. Planificación, enlace, mapa y conversación corresponden
a las features 15, 19, 20 y 23.

El cambio de sesión y el regreso a origen con o sin hora se verificaron
tras los hallazgos de revisión. Para un regreso requerido sin hora se lee
«Pendiente». Una hora heredada de regreso no añade un hito a un tramo que
no lo requiere. Los 17 requisitos se enlazan en la matriz de trazabilidad.

La verificación integral del implementador pasó con 327 casos de Rust y 373
de Vitest, además de compilación, Clippy, lint, tipos, formato y auditorías de
Cargo y pnpm. Se repitieron tipos y compilación de la web tras los ajustes
de sesión y regreso. Se omitieron la sesión real de Clerk y la regrabación
de cuatro pruebas de PHP. Las pruebas de navegador usan un entorno sintético.

Chromium pasó 152 casos a 390, 768, 1024 y 1440 px en la versión 206838d,
incluyendo teclado, contraste AA, objetivos táctiles y ausencia de desbordamiento
de página. Se conservan las dos vistas por ancho en `progress/pantalla-mis-viajes/`.

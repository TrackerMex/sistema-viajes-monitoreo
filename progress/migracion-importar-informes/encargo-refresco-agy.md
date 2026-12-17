# Encargo: refrescar lo que cambia al importar (16, tracker-agy)

R35 pide «actualiza las consultas afectadas». Hoy, al confirmar, `ImportarExcel` solo vuelve a pedir las plantillas, que no cambian con una importación. Los viajes, unidades y despachos nuevos no se marcan como viejos, así que Viajes o Despacho pueden enseñar un momento la lista anterior.

1. Prueba en rojo: con las consultas de viajes, destacado y cronograma de Inicio, despachos, kpis y unidades en la caché, confirmar una importación las deja marcadas como viejas. Guíate por `web/src/lib/api/operacion.tsx` (R35 de la operación) y reutilízalo si cubre lo mismo; no inventes otra lista si ya hay una. No vuelvas a pedir lo que no está en pantalla.
2. Si el refresco falla, el aviso y «Reintentar consulta» que ya hiciste siguen igual: nunca se repite la confirmación. El texto habla de «catálogo de plantillas»; ajústalo a lo que de verdad se refresca.
3. Con un 403, además de lo que ya limpias, quita `plantillas` y `confirmada`, y la caché de ese cliente si guardas algo en ella.
4. La región «Vista previa de importación» existe vacía antes de validar nada. Que solo aparezca mientras se valida o cuando hay resultado, sin que la pantalla brinque al pasar de uno a otro.

Solo tocas `ImportarExcel.tsx`, sus pruebas y, si hace falta, `operacion.tsx`. `InformesPeriodo*` y `TablaDeInforme*` son de tracker-oc3. Sin Playwright. Sin commit. Informe: `informe-refresco-agy.md` y `listo-refresco-agy.md`.

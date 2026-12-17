# Encargo: hallazgos de la revisión cruzada de informes (16)

Origen: `cruce-informes.md`. Prueba roja primero, con su R-id. Cada quien lo suyo.

## tracker-oc3 (periodo, PDF y rutas de descarga)

- **1.** `vista_informe` y `categoria` son solo de monitoreo: 403 `sin_permiso` para los roles de cliente, también sin `formato`. Corrige la prueba que hoy espera 200.
- **2.** `estado` inválido al guardar o reemplazar: 400 `datos_invalidos`, nunca 500. Revisa los demás textos que llegan a un enum de la base.
- **3.** El PDF lleva hora de referencia en CDMX, filtros por nombre y desglose por tipo, también el de una copia guardada, con la hora **de la copia**.
- **4.** Nombre del archivo con tipo y fechas; nunca el id.
- **6.** Se conserva el «?», pero sin callarlo: si hubo sustituciones, el PDF dice al final «Algunos caracteres no se pueden mostrar en este archivo y aparecen como “?”. En pantalla se ven completos.» (enmienda técnica del leader, 2026-12-17, ya en design §9).
- **7.** Borra las funciones puras que nadie usa y pasa sus casos de borde a pruebas de integración contra la consulta real.
- **8.** La semilla incluye un viaje cancelado, un tramo sin salida programada y un viaje sin fecha final.
- **9.** Las opciones de cliente con `vista_informe` incluyen a quien solo tiene cancelados en el periodo.

## tracker-oc2 (copias guardadas)

- **5.** La copia del cliente no guarda ni devuelve `viaje_id`.
- **10.** El 409 de una copia repetida dice cuál es: agrega `informe_id` y `version` al cuerpo del error, solo si la copia es de quien pide, para que la web ofrezca reemplazarla. Declara la forma en OpenAPI.

Informe: sección «2j» en `informe-2.md` o `informe-2g.md`. Al terminar, `listo-2j-oc3.md` o `listo-2j-oc2.md` con una línea.

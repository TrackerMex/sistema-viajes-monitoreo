# Feature 16 · migracion-importar-informes

Borrador de Fase 4 para el leader, 2026-12-16. Ver [[../specs/migracion-importar-informes/requirements|requisitos]] y [[../specs/migracion-importar-informes/design|diseño]].

**41 requisitos EARS**, R1–R41, con 41 bloques TDD y 41 filas pendientes de trazabilidad. R10–R16 cubren los errores por fila y la confirmación. R40 y diseño §§2 y 11 trazan las nueve acciones de Bitácora (cinco de importaciones y cuatro de informes), las 20 fotografías existentes y las diferencias que requieren prueba de paridad. El inventario no asigna acciones del Planificador a la 16. Los KPI de periodo y las exportaciones vienen de la pantalla de Bitácora. El guardado del PHP admite contadores del navegador y las dos consultas de informes admiten sesión ausente. La API recalcula en servidor y protege también filtros y archivos.

## Dependencias

- **2 y 22** aportan el esquema importado. La tabla de errores de lote llega vacía. Mantener intactas las recargas y huellas de convivencia.
- **4 y 5** aportan sesión, rol efectivo, segundo factor, RLS, lecturas, reloj, retraso y cliente OpenAPI. Estrechar las políticas existentes de plantillas, lotes, errores e informes.
- **6–9** aportan componentes de tracker, Playwright, fila de KPIs, diálogos, Tabla y Filtros de Despacho y Segmentado de Detalle. Reusar Toast, Casilla, Campo multilínea y formularios de 13. Sin capturas propias de estas vistas. Revisar con dirección visual y DISENO. Tuteo supuesto de producto §7 en R32, R34 y R36.
- **11** instala la capacidad y su guarda. La 17 controla la transición. Antes del corte se bloquean también inspección y vista previa. Esta última persiste un lote. Reusar bitacora_eventos, recibos, GPS e incidencias de la 13, selección administrativa de la 14 y exclusión de viajes de admin del aviso de planificación de la 12.
- **13 y 15.** La 13 aporta horarios, empalmes, bloqueos, versión de viaje y resolución de despacho. La 15 aporta versiones y operador de unidad y la persistencia interna de altas y catálogo. Probar carreras entre Excel y portal.
- **Stack §5 y §6** fija calamine 0.40.0. PDF en servidor con **printpdf 0.8.2, versión a verificar por el leader**. Verificar licencia, fuente incrustable, compatibilidad y paginación. Alternativas en diseño §9 y al final del documento.

## Huecos de API

- El listado de la 5 da viajes y tramos, pero su resumen no da clasificación de tramos por periodo, tipos de incidencia ni versión de consulta. La 16 extiende GET /api/v2/viajes con vista de KPIs o ejecutivo, agregados previos a paginar y formatos de descarga. GET /api/v2/kpis/hoy queda intacto.
- Para clientes activos sin viajes, usar la lista de admin de la 14. La 16 añade faceta de clientes a la consulta de periodo. La 4 aporta asignaciones. La 11 aporta la fase. La 13 aporta estado y anulación de incidencias.
- La 16 agrega plantillas, inspección del libro, vista previa, confirmación y errores por lote, lista y detalle de copias, guardado, reemplazo, retiro y archivos PDF y CSV. El histórico por despacho conserva las lecturas de la 5 por separado.

## Decisiones (2026-12-16)

- N16, N17 y N29–N30 exigen XLSX local de valores, 25 MiB, hasta 2 000 filas seleccionadas y folio explícito único por cliente. El lugar de carga no sustituye al origen. Aplican operador comprobado, reglas de fechas y ocupación de la 13 y máximo de 20 tramos de la 15. Ningún error permite un alta parcial.
- Solo admin importa. Añade tramos a planificados compatibles, crea la unidad auxiliar solo en el lote validado y genera despacho por tramo. No reasigna, reactiva ni notifica como editor. El uso se suma en el primer cierre en la 13. Sheets se retira por fila en la 17.
- N4 y N31–N34 fijan KPI de viajes que cruzan el periodo e informes solo por salidas, permisos por autor y cliente, históricos solo admin, reemplazo confirmado y retiro lógico. PDF y CSV completos sin contactos, GEO, instrucciones, notas ni texto libre de incidencias, incluso para monitoreo.
- La 11 es dueña de `GET /api/v2/fase` (`escritura_nativa`, `solo_lectura`, `ultimo_refresco`, `atrasado`) y `useFase()`. Las rutas usan `EscrituraNativa` con `tracker_servicio` tras el rol y antes del cuerpo, y `db::fase::confirmar_escritura` en la transacción. Se prueban el bloqueo compartido, la transición exclusiva por `tracker_cambiar_fase` y los códigos 1, 4 y 5 de los comandos heredados.

## Comprobaciones

- Formato aplicado y comprobado con scripts/format y --check, ambos con salida 0. Verificados ids continuos R1–R41, 123 pasos TDD y correspondencia exacta con la tabla.
- El gate spec_ready terminó con salida 1 por aprobación pendiente. scripts/validate-feature-gates exige primero status: approved en requirements.md y se detiene antes de inspeccionar la casilla. Manteniendo status: draft no puede fallar exclusivamente por la casilla. Los cuatro archivos siguen en draft y «Aprobado por humano» sigue sin marcar. No se modificó feature_list.json.

## Revisión (cruzada API)

- Según [orden de API](orden-api.md) y [revisión §§2–4 y 6–8](revision-cruzada-api.md), la fase se consulta con `GET /api/v2/fase` de la 11. La 16 usa los componentes de 13, amplía `Campo` para archivo y reserva a admin la entrada del lote validado, separada de las funciones `tracker_prog_*` del editor y de la aplicación de solicitudes.
- Precisé versiones, cabeceras por operación, huella con los bytes del libro, autorización antes de repetir, eventos por entidad y orden común de bloqueos. Añadí pruebas de carreras, límites por viaje, operador y vínculos, pérdida de respuesta y paridad de informes con histórico sin doble conteo.
- Las decisiones de alcance y sus pruebas se incorporaron en la sección del 2026-12-16.
- Formato y `--check` con salida 0. `validate-feature-gates` para `spec_ready` devolvió 1 al exigir `status: approved` antes de evaluar la casilla. Se conserva el borrador sin aprobación. Las pruebas descritas son tareas de implementación.

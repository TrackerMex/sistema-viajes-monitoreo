# Feature 16 · migracion-importar-informes

Borrador de Fase 4 para el leader, 2026-12-16. Ver [[../specs/migracion-importar-informes/requirements|requisitos]] y [[../specs/migracion-importar-informes/design|diseño]].

**41 requisitos EARS**, R1–R41, con 41 bloques TDD y 41 filas pendientes de trazabilidad. R10–R16 cubren los errores por fila y la confirmación. R40 y diseño §§2 y 11 trazan las nueve acciones de Bitácora (cinco de importaciones y cuatro de informes), las 20 fotografías existentes y las diferencias que necesitan aprobación. El inventario no asigna acciones del Planificador a la 16. Los KPI de periodo y las exportaciones vienen de la pantalla de Bitácora. El guardado del PHP admite contadores del navegador y las dos consultas de informes admiten sesión ausente. La propuesta recalcula en servidor y protege también filtros y archivos.

## Dependencias

- **2 y 22** aportan el esquema importado. La tabla de errores de lote llega vacía. Mantener intactas las recargas y huellas de convivencia.
- **4 y 5** aportan sesión, rol efectivo, segundo factor, RLS, lecturas, reloj, retraso y cliente OpenAPI. Estrechar las políticas existentes de plantillas, lotes, errores e informes.
- **6–9** aportan componentes de tracker, Playwright, fila de KPIs, diálogos, Tabla y Filtros de Despacho y Segmentado de Detalle. Reusar Toast, Casilla, Campo multilínea y formularios de 13. Sin capturas propias de estas vistas. Revisar con dirección visual y DISENO. Tuteo supuesto de producto §7 en R32, R34 y R36.
- **11** instala la capacidad y su guarda. La 17 controla la transición. Antes del corte se bloquean también inspección y vista previa. Esta última persiste un lote. Reusar bitacora_eventos, recibos, GPS e incidencias de la 13, selección administrativa de la 14 y exclusión de viajes de admin del aviso de planificación de la 12.
- **13 y 15.** La 13 aporta horarios, empalmes, bloqueos, versión de viaje y resolución de despacho. La 15 aporta versiones y operador de unidad y la persistencia interna de altas y catálogo. Probar carreras entre Excel y portal.
- **Stack §5 y §6** fija calamine 0.40.0. Se propone PDF en servidor con **printpdf 0.8.2, versión a verificar por el leader**. Verificar licencia, fuente incrustable, compatibilidad y paginación. Alternativas en diseño §9 y al final del documento.

## Huecos de API

- El listado de la 5 da viajes y tramos, pero su resumen no da clasificación de tramos por periodo, tipos de incidencia ni versión de consulta. La 16 propone extender GET /api/v2/viajes con vista de KPIs o ejecutivo, agregados previos a paginar y formatos de descarga. GET /api/v2/kpis/hoy queda intacto.
- Para clientes activos sin viajes, usar la lista de admin de la 14. La 16 añadiría faceta de clientes a la consulta de periodo. La 4 aporta asignaciones. La 11 aporta la fase. La 13 aporta estado y anulación de incidencias.
- La 16 propone plantillas, inspección del libro, vista previa, confirmación y errores por lote, lista y detalle de copias, guardado, reemplazo, retiro y archivos PDF y CSV. El histórico por despacho conserva las lecturas de la 5 por separado.

## Preguntas para el humano y recomendaciones

1. **¿Qué entradas conservar?** Recomiendo XLSX local sin fórmulas, hasta 25 MiB y 2 000 filas seleccionadas. Convertir XLS y CSV a valores en XLSX. Resolver continuidad de Google Sheets en la 17 y aprobar los retiros.
2. **¿Cómo interpretar hojas y fechas?** Recomiendo plantillas, encabezado automático o posición confirmada, folio como PHP y filtro opcional por día. Horas de CDMX, cruce de día explícito y error visible en fecha inválida. Regreso según la 15.
3. **¿Qué hacer con campos faltantes o fichas contradictorias?** Recomiendo cuatro horarios y operador activo identificable. Admitir unidades nuevas válidas y corregir fichas existentes en el portal, sin reactivar ni sobrescribir al importar.
4. **¿Se permite un lote parcial?** Recomiendo bloquear si hay errores. Omitir con aviso los existentes, incluida papelera, y añadir solo a viajes planificados compatibles.
5. **¿Qué efectos genera el alta?** Recomiendo la misma lógica de viaje, despacho y catálogo de la 15, con admin como autor y sin aviso de planificación de cliente.
6. **¿Quién consulta, guarda y retira?** Recomiendo cálculo y guardado para monitoreo. Admin ve y retira cualquiera, monitorista solo sus copias nativas. Ambos roles cliente consultan y descargan únicamente copias nativas autorizadas.
7. **¿Qué se comparte y qué pasa con los históricos?** Recomiendo publicar al guardar para el cliente único, con título genérico, folio, unidad, ruta, estado, horarios, resumen GPS y tipos y totales de incidencia. Excluir contactos, GEO y texto libre interno. Históricos solo admin, con resumen si no se comprueba pertenencia. Separar incidencias de despacho.
8. **¿Qué mide cada periodo?** Recomiendo todos los tramos de viajes que cruzan el periodo para KPI y salidas programadas dentro del periodo para ejecutivo. Incluir cancelados, clasificar una vez cada tramo y aplicar la regla de retraso de la 5 en todas las salidas.
9. **¿Cuándo reemplazar o retirar?** Recomiendo confirmar por versión de la copia del mismo autor, cliente, periodo y filtros. Retiro lógico auditado, sin reemplazar históricos ni tocar viajes.
10. **¿Qué descargas ofrecer?** Recomiendo PDF de KPI e informes y CSV de detalle y diagnósticos. Guardar y exportar toda la selección del periodo. Usar el indicador solo para explorar. Someter a aprobación dejar fuera HTML y XLSX de salida.

## Comprobaciones

- Formato aplicado y comprobado con scripts/format y --check, ambos con salida 0. Verificados ids continuos R1–R41, 123 pasos TDD y correspondencia exacta con la tabla.
- El gate spec_ready terminó con salida 1 por aprobación pendiente. scripts/validate-feature-gates exige primero status: approved en requirements.md y se detiene antes de inspeccionar la casilla. Manteniendo status: draft no puede fallar exclusivamente por la casilla. Los cuatro archivos siguen en draft y «Aprobado por humano» sigue sin marcar. No se modificó feature_list.json.

## Revisión (cruzada API)

- Según [orden de API](orden-api.md) y [revisión §§2–4 y 6–8](revision-cruzada-api.md), la fase se consulta con `GET /api/v2/refresco` de la 11. La 16 usa los componentes de 13, amplía `Campo` para archivo y reserva a admin la entrada del lote validado, separada de las funciones `tracker_prog_*` del editor y de la aplicación de solicitudes.
- Precisé versiones, cabeceras por operación, huella con los bytes del libro, autorización antes de repetir, eventos por entidad y orden común de bloqueos. Añadí pruebas de carreras, límites por viaje, operador y vínculos, pérdida de respuesta y paridad de informes con histórico sin doble conteo.
- **Pendiente del humano.** P1–P5 y P7 conectan con 11 P4, 13 P2–P4 y P7–P9, 15 P1–P6 y 17 P6–P7/P11. Quedan por decidir formatos y Sheets, folio, fechas pasadas, regreso, origen, límite de tramos, vecinos incompletos, unidades y operador, ampliación y papelera, despacho, uso de rutas, aviso y visibilidad. Se conservan las propuestas y las demás preguntas.
- Formato y `--check` con salida 0. `validate-feature-gates` para `spec_ready` devolvió 1 al exigir `status: approved` antes de evaluar la casilla. Se conserva el borrador sin aprobación. Las pruebas descritas son tareas de implementación.

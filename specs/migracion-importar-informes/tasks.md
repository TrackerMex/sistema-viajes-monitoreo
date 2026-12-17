---
feature: "migracion-importar-informes"
status: approved
tags: [harness, spec]
---

# Tareas — [[migracion-importar-informes]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.

Antes de portar cada acción escribir primero su caso de paridad de R40, incluso si el PHP requiere una corrección de seguridad. Nombrar los tests con su R-id. Usar escenarios sintéticos y reloj fijo. Aplicar las decisiones P1–P10 y verificar dependencias de 11, 13, 14, 12 y 15 según [[../../progress/orden-api|orden de API]] antes de implementar.

## R1 — Sesión y segundo factor

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R1 al probar en lectura, escritura y descarga token ausente, cuenta sin rol, segundo factor faltante y verificación indisponible.
- [x] (2) Implementación mínima para reusar extractores de la 4 antes de abrir el cuerpo.
- [x] (3) Refactor con tests verdes.

## R2 — Importar solo como admin

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R2 al enviar un libro inválido como monitorista o cliente y cruzar plantilla, cliente inactivo y lote ajeno como admin. Probar por SQL suplantación de editor, aplicación de solicitud y ejecución sin lote autorizado.
- [x] (2) Implementación mínima para cerrar todas las rutas de importación y validar pertenencia.
- [x] (3) Refactor con tests verdes.

## R3 — Capacidad de escritura común

- [x] (1) Escribir test que falla para R3 al alternar la fase antes de leer un cuerpo inválido y durante la confirmación, y ensayar recargas y sincronización en ambas fases. Verificar fase ilegible y denegación de rol antes de procesar multipart. Verificar 42501 al escribir como `tracker_servicio`, códigos 1/4/5 en comandos heredados y cambio por `tracker_cambiar_fase` antes y después del bloqueo.
- [x] (2) Implementación mínima para usar `EscrituraNativa` de la 11 tras rol y antes del cuerpo, `db::fase::confirmar_escritura(&mut tx)` antes de mutar y conservar GET puros durante convivencia.
- [x] (3) Refactor con tests verdes.

## R4 — Aislamiento de usuarios

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R4 al consultar ids ajenos, opciones, totales y archivos tras perder una asignación y omitir el filtro en SQL con sesión reutilizada.
- [x] (2) Implementación mínima para limitar políticas y consultas por alcance, autor y proyección.
- [x] (3) Refactor con tests verdes.

## R5 — Operación y auditoría

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R5 al inducir un fallo en el último evento de un lote y comparar filas y eventos de cada acción exitosa y rechazada. Incluir alta y conservación de ruta oculta, reactivación de plantilla, despacho y rollback del recibo.
- [x] (2) Implementación mínima para persistir cambios, eventos de la 13 —con el escritor de eventos sin viaje de la 15 para plantilla, lote e informe y las políticas de la migración 0017— y recibo en la misma transacción. (enmienda técnica del leader, 2026-12-16).
- [x] (3) Refactor con tests verdes.

## R6 — Validación del contrato

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R6 al repetir campos, forzar cabeceras inválidas, exceso de cuerpo, método ajeno y base caída y revisar la salida y las trazas. Incluir los códigos nuevos `413 limite_excedido` y `422 archivo_invalido` de `AppError` y el 429 con `Retry-After` como variante `Limite` citada de la 19, y el mensaje 409 sin «viaje» de la 15 (enmienda técnica del leader, 2026-12-16). Probar por operación UUID, versión y huella con otro id, archivo o actor, respuesta perdida tras commit y denegación tras revocar acceso.
- [x] (2) Implementación mínima para validar DTO cerrados y traducir fallas sin exponer la entrada. Las altas en JSON usan `EnvioDeAlta` de la 14 y los archivos un extractor nuevo `EnvioArchivo` (sesión, rol, escritura nativa, clave, multipart acotado); la versión usa el formato que valida `envío.rs` y un recibo sin versión lleva la cadena vacía (enmienda técnica del leader, 2026-12-16).
- [x] (3) Refactor con tests verdes.

## R7 — Plantillas del cliente

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R7 al listar activas con empate y guardar nombre vacío, repetido en otro cliente, actualización y reactivación.
- [x] (2) Implementación mínima para resolver identidad por cliente y nombre con versión.
- [x] (3) Refactor con tests verdes.

## R8 — Tipo y tamaño del libro

> Antes de (1), una comprobación previa: una prueba que fije si `calamine` 0.40.0 distingue una celda con fórmula de un valor ya calculado. Si no distingue, la fórmula se rechaza al inspeccionar el XML del libro (enmienda técnica del leader, 2026-12-16).

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R8 al inspeccionar XLSX al límite y excedido, tipo suplantado, URL, libro protegido, macro y vínculo externo.
- [x] (2) Implementación mínima para acotar la carga y abrir un solo libro validado con calamine. (Arreglo posterior: nombres rotos y constantes del libro, `c230801`.)
- [x] (3) Refactor con tests verdes.

## R9 — Estructura y fórmulas

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R9 al procesar expansión excesiva, rango disperso, tiempo agotado y fórmula oculta con valor almacenado, según lo que fije la comprobación previa de R8 sobre fórmulas en calamine. (enmienda técnica del leader, 2026-12-16).
- [x] (2) Implementación mínima para aplicar presupuestos antes del análisis y señalar coordenadas sin crear lote.
- [x] (3) Refactor con tests verdes.

## R10 — Correspondencias y fecha

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R10 al cambiar de hoja, usar columna duplicada, encabezado desplazado, plantilla ajena, fecha inválida y destino reservado.
- [x] (2) Implementación mínima para detectar encabezados, comprobar columnas y filtrar conservando filas físicas.
- [x] (3) Refactor con tests verdes.

## R11 — Normalización por fila

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R11 al usar ceros iniciales, seriales de ambos calendarios, fecha imposible, campos ausentes, folio vacío y viaje de dos días. Sin folio u origen, error incluso con lugar de carga. Detectar mismo folio con otro económico, acento o mayúscula.
- [x] (2) Implementación mínima para normalizar texto, fechas, folio y numeración de grupo.
- [x] (3) Refactor con tests verdes.

## R12 — Reglas del portal

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R12 al repetir casos de la 13 compartidos con 15 con horarios iguales, cruce de día, operador ambiguo y empalmes de unidad u operador dentro y fuera del libro. Comparar 20 y 21 tramos, regreso al día siguiente, vecino histórico incompleto o sin operador comparado por unidad, regreso omitido, hora pasada de hoy y día pasado nuevo frente a histórico intacto.
- [x] (2) Implementación mínima para invocar el núcleo de la 13 sobre viajes completos y relacionar conflictos con filas. «Horarios anteriores a hoy» y el tope de 20 tramos vienen del alta de la 15, no de la 13. (enmienda técnica del leader, 2026-12-16).
- [x] (3) Refactor con tests verdes.

## R13 — Duplicados y papelera

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R13 al repetir número con otra ruta y comparar viaje ambiguo, cerrado, importado y eliminado. Distinguir folio reutilizado de repetición en papelera y rechazar ampliación en curso.
- [x] (2) Implementación mínima para clasificar por identidad completa sin modificar existentes.
- [x] (3) Refactor con tests verdes.

## R14 — Vista previa y diagnósticos

- [x] (1) — sin constancia de rojo previo en el historial; cada prueba se comprobó rompiendo el código en una copia. Escribir test que falla para R14 al validar 0, 1, 2 000 y 2 001 filas, varias causas en una fila y avisos junto con errores.
- [x] (2) Implementación mínima para guardar lote y diagnósticos en la tabla auxiliar nativa que el importador no toca, devolver conteos disjuntos y respetar el orden. (enmienda técnica del leader, 2026-12-16).
- [x] (3) Refactor con tests verdes.

## R15 — Confirmación concurrente

- [x] (1) — sin constancia de rojo previo en el historial; cada prueba se comprobó rompiendo el código en una copia. Escribir test que falla para R15 al alterar bytes, mapeo o plantilla, competir con el portal y repetir dos envíos simultáneos con la misma clave. Incluir reasignación de operador, competencia por económico nuevo, alta contra restauración y versiones de unidad y viaje.
- [x] (2) Implementación mínima para bloquear, revalidar y comparar huellas, versiones y recibos. Aplicar el orden de 13 §5 y reautorizar antes de repetir el resultado.
- [x] (3) Refactor con tests verdes.

## R16 — Alta atómica de programación

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R16 al comparar antes y después de un lote mixto con unidad nueva y existente, tramos omitidos y fallo de catálogo. Verificar vínculo en ambos sentidos y detector de 12 sobre altas de admin. Comprobar cero avisos y cero incrementos de uso, un despacho por tramo y rechazo total de ficha contradictoria sin reasignar operador.
- [x] (2) Implementación mínima para usar la función restringida de altas del lote de la `0017` (rol admin, no las `tracker_prog_*` del editor) con la persistencia interna de 15, contar viajes y tramos, auditar y cerrar el lote (enmienda técnica del leader, 2026-12-16).
- [x] (3) Refactor con tests verdes.

## R17 — KPI de periodo

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R17 al cruzar límites de fecha con más de una página, filtros combinados, cancelados y papelera y repetir la prueba de hoy.
- [x] (2) Implementación mínima para ampliar viajes de la 5 con agregación previa a paginar. (Barreras por separado, cancelados y heredados: `8c05299`.)
- [x] (3) Refactor con tests verdes.

## R18 — Cumplimiento por tramo

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R18 al contrastar con reloj fijo las cinco categorías, empate exacto, falta de real, regreso tardío y completado de viaje cancelado.
- [x] (2) Implementación mínima para compartir la clasificación por categoría; la regla de retraso R10 de la 5 solo divide los completados. (enmienda técnica del leader, 2026-12-16).
- [x] (3) Refactor con tests verdes.

## R19 — Informe ejecutivo

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R19 al comparar salidas fuera del intervalo, medianoche local, exclusión de salida nula incluso con inicio dentro del periodo, página vacía y todos los campos.
- [x] (2) Implementación mínima para proyectar tramos por salida en dos fases: lectura repetible para calcular y mostrar, y guardado en transacción de escritura que confirma la fase, bloquea la identidad, recalcula y compara la versión. (enmienda técnica del leader, 2026-12-16).
- [x] (3) Refactor con tests verdes.

## R20 — Tipos de incidencia

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R20 al mezclar alias, tipo vacío, Otro, dos incidencias por tramo, resuelta, anulada y seguimiento con id coincidente. Asegurar que «Otro» no arrastre notas ni descripciones libres.
- [x] (2) Implementación mínima para agregar por origen e identidad y normalizar los tipos de Bitácora.
- [x] (3) Refactor con tests verdes.

## R21 — Roles de informes

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R21 al recorrer la matriz de roles y probar fugas en JSON, buscador, título, metadatos, CSV y PDF. Verificar exclusiones de N4 incluso para admin y monitorista en copia, histórico y exportaciones. Ningún histórico para clientes ni monitorista.
- [x] (2) Implementación mínima para separar operaciones y generar la proyección autorizada.
- [x] (3) Refactor con tests verdes.

## R22 — Guardado de todas las páginas

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R22 al imponer totales falsos, guardar sin filas, cambiar un real y competir por el mismo periodo con dos autores.
- [x] (2) Implementación mínima para recalcular, cotejar referencia y versionar la copia por identidad.
- [x] (3) Refactor con tests verdes.

## R23 — Listado y detalle congelado

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R23 al combinar todos los filtros, paginar empates y modificar el viaje tras guardar.
- [x] (2) Implementación mínima para filtrar resúmenes antes de paginar y consultar la copia original.
- [x] (3) Refactor con tests verdes.

## R24 — Informes históricos

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R24 al leer pares de viaje y tramo, filas planas, JSON roto, cliente nulo y filas cruzadas.
- [x] (2) Implementación mínima para decodificar solo campos comprobados y conservar el resumen administrativo.
- [x] (3) Refactor con tests verdes.

## R25 — Retiro de informe

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R25 al intentar retirar como tercero, usar versión anterior, repetir solicitud y consultar archivos tras retiro.
- [x] (2) Implementación mínima para marcar retiro, invalidar acceso y preservar eventos y viajes.
- [x] (3) Refactor con tests verdes.

## R26 — PDF de la selección

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R26 al extraer texto de varias páginas con acentos, variar versión y forzar selección vacía y límites de salida.
- [x] (2) Implementación mínima para componer el modelo autorizado en el servidor y verificar el archivo antes de enviarlo. (Topes del PDF probados en `8c05299`.)
- [x] (3) Refactor con tests verdes.

## R27 — CSV de detalle y errores

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R27 al leer de vuelta comas, comillas, saltos y caracteres mexicanos de varias páginas y un lote ajeno.
- [x] (2) Implementación mínima para serializar columnas autorizadas y diagnósticos ordenados en UTF-8.
- [x] (3) Refactor con tests verdes.

## R28 — Contenido activo

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R28 al usar título con marcado, operadores de PDF y fórmulas literales con espacios, controles y signos de ancho completo.
- [x] (2) Implementación mínima para codificar por formato y prohibir recursos activos y rutas externas.
- [x] (3) Refactor con tests verdes.

## R29 — Flujo de importación

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R29 al recorrer la pantalla, localizar una fila, descargar errores, cambiar opciones y cancelar la confirmación.
- [x] (2) Implementación mínima para componer selección, correspondencias, validación y diálogo con la identidad del lote.
- [x] (3) Refactor con tests verdes.

## R30 — Pantallas de KPIs e informes

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R30 al filtrar desde indicadores, comparar gráfica y tabla y consultar una copia con cada rol.
- [x] (2) Implementación mínima para integrar navegación, filtros y acciones autorizadas con componentes comunes. (Arreglos de Informes: `ddf1515`; horas partidas y borde de tarjetas: `6e427d5`.)
- [x] (3) Refactor con tests verdes.

## R31 — Interfaz en convivencia

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R31 al abrir con fase desconocida y recibir 503 de solo lectura al confirmar. Probar pérdida de consulta y fase cambiada con igual hora de refresco.
- [x] (2) Implementación mínima para desactivar envíos y sincronizar el aviso con la fase común. Usar `useFase()` de 11. Leer solo `GET /api/v2/fase` con sus cuatro campos, sin asumir fase ante fallo. (La vuelta de solo lectura se arregló en `0c51832` y `ddf1515`.)
- [x] (3) Refactor con tests verdes.

## R32 — Estados vacíos

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R32 al abrir sin archivo, plantilla, resultados e informes y validar solo existentes.
- [x] (2) Implementación mínima para ofrecer el siguiente paso específico en cada vacío. (Los defectos de `InformesPeriodoHuecos.test.tsx` (`5fc19d7`) quedaron verdes en `0c51832` y `ddf1515`.)
- [x] (3) Refactor con tests verdes.

## R33 — Carga y solicitudes repetidas

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R33 al retrasar respuestas, cambiar cliente y pulsar dos veces durante una descarga o un envío.
- [x] (2) Implementación mínima para reservar espacio, anunciar actividad y descartar respuestas obsoletas.
- [x] (3) Refactor con tests verdes.

## R34 — Errores recuperables

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R34 al simular errores de fila, libro, red y cambios de versión durante el flujo.
- [x] (2) Implementación mínima para asociar mensajes de corrección al origen y recuperar sin repetir cambios.
- [x] (3) Refactor con tests verdes.

## R35 — Éxito y refresco

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R35 al confirmar plantilla, lote, guardado y retiro con fallo posterior al recargar consultas.
- [x] (2) Implementación mínima para anunciar resultado y destino y separar la actualización del envío. (Refresco tras importar: `48b3372`; consultas viejas tras importar: `a41abf6`.)
- [x] (3) Refactor con tests verdes.

## R36 — Permiso perdido

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R36 al acceder por URL sin rol y revocar la asignación con un detalle abierto.
- [x] (2) Implementación mínima para aplicar guardas, dar salida y limpiar caché y archivos. (Limpieza sin permiso: `48b3372` y `a41abf6`.)
- [x] (3) Refactor con tests verdes.

## R37 — Contenido largo

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R37 al usar títulos y rutas extensos en móvil y filas que cruzan una página del PDF.
- [x] (2) Implementación mínima para partir texto y contener el desplazamiento y los saltos. (Encabezados sin partir: `ddf1515`; horas enteras y borde de tarjetas: `6e427d5`.)
- [x] (3) Refactor con tests verdes.

## R38 — Antigüedad del GPS

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R38 al congelar una copia sin GPS, con validación sin fecha y con fecha antigua y verla días después.
- [x] (2) Implementación mínima para mostrar el estado y la antigüedad respecto del cálculo.
- [x] (3) Refactor con tests verdes.

## R39 — Accesibilidad

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R39 al recorrer las tres vistas y diálogos con teclado, axe y movimiento reducido en los cuatro anchos.
- [x] (2) Implementación mínima para ajustar foco, áreas, etiquetas, contraste y equivalencias de texto.
- [x] (3) Refactor con tests verdes.

## R40 — Paridad de las nueve acciones

- [x] (1) Escribir test que falla para R40 al contrastar las 20 fotografías, las escrituras pendientes y los cálculos del frontend sobre el escenario común. El libro de prueba de la vista previa es el `.xlsx` versionado `api/tests/fixtures/importaciones/preview-rows.xlsx`, generado por el programa versionado `scripts/generar-libro-preview` que crea esta feature. (enmienda técnica del leader, 2026-12-16). Comparar con la grabación de 13 y acreditar en 17 P6 que reales nativos e históricos no se duplican.
- [x] (2) Implementación mínima para registrar mapeos y verificar correcciones y decisiones de retiro autorizadas.
- [x] (3) Refactor con tests verdes.

## R41 — OpenAPI y cliente

- [x] (1) — sin constancia de rojo previo en el historial: la prueba y el código entraron en el mismo commit; quedan los nombres con su R-id. Escribir test que falla para R41 al comparar CLI, endpoint autenticado, esquemas de archivo y tipos versionados.
- [x] (2) Implementación mínima para publicar las extensiones y actualizar el cliente generado.
- [x] (3) Refactor con tests verdes.

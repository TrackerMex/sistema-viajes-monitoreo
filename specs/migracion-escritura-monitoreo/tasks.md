---
feature: "migracion-escritura-monitoreo"
status: draft        # draft | approved
tags: [harness, spec]
---

# Tareas — [[migracion-escritura-monitoreo]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.

> Antes de implementar, comprobar la aprobación del leader y usar las decisiones P1–P10. Usar R43 y R44 desde la primera ruta. Primero fijar la paridad de cada operación con el escenario sintético. Cada prueba nombra su R-id. Cada escritura se prueba también con las guardas, fase, aislamiento, concurrencia y auditoría de R1–R7.
>
> Orden sugerido de implementación tras la aprobación. Partir de 4, 5 y 11 según [[../../progress/orden-api|orden de API]]. Empezar por integración de fase, transacción y auditoría. Continuar con validación de horarios y casos por recurso. Terminar con interfaz, paridad completa y ensayo aislado. Actualizar [[traceability]] tras cada commit. El implementer y el reviewer verifican por separado según [[../../docs/verification|verificación]].

## R1 — Sesión y autorización

- [x] (1) Escribir test que falla para R1 al ejercitar cada ruta sin sesión, sin acceso, sin segundo factor, con rol incorrecto y con JWKS indisponible.
- [x] (2) Implementación mínima para reutilizar extractor, guardas y errores de la feature 4. Añadir `UsuarioEditor` compartida con 15.
- [x] (3) Refactor con tests verdes.

## R2 — Regla de oro

- [x] (1) Escribir test que falla para R2 al enviar como ambos roles cliente cada real, GPS, GEO, incidencia y estado por ruta y dentro de solicitudes, incluso sobre viaje propio.
- [x] (2) Implementación mínima para separar permisos por operación y columnas y excluir altas de viajes.
- [x] (3) Refactor con tests verdes.

## R3 — Fase compartida

- [x] (1) Escribir test que falla para R3 al probar rol denegado, cuerpo inválido autorizado en convivencia, escrituras activas y negativa de importación y sincronización. Incluir fase ilegible y transición con transacción abierta. Cubrir 1/4/5 en los comandos heredados, 42501 sin sesión, conmutación entre guarda y transacción, y espera del exclusivo hasta el commit.
- [x] (2) Implementación mínima para usar `EscrituraNativa` con `tracker_servicio` tras rol y antes del cuerpo, y `db::fase::confirmar_escritura(&mut tx)` al abrir la transacción. Reusar `AppError::SoloLectura` de 11.
- [x] (3) Refactor con tests verdes.

## R4 — Aislamiento y relaciones

- [x] (1) Escribir test que falla para R4 al cruzar clientes con igual folio, tramos y despachos ajenos y eliminados, luego repetir sin filtro y con permisos directos de tracker_app.
- [x] (2) Implementación mínima para filtrar por clientes y padres, restringir columnas y aplicar RLS.
- [x] (3) Refactor con tests verdes.

## R5 — Validación y errores

- [x] (1) Escribir test que falla para R5 al probar claves repetidas y desconocidas, métodos, límites, instantes imposibles y fallas de base sin filtraciones.
- [x] (2) Implementación mínima para cerrar los DTO y traducir rechazos a AppError.
- [x] (3) Refactor con tests verdes.

## R6 — Evento atómico

- [x] (1) Escribir test que falla para R6 al comparar cada entidad y evento antes y después de una cascada y provocar fallo en el último evento. Rechazar actor, origen, cliente o acción falsos incluso por SQL y comprobar ausencia de datos sensibles.
- [x] (2) Implementación mínima para crear `bitacora_eventos`, política base y `db/eventos.rs` en la transacción del caso.
- [x] (3) Refactor con tests verdes.

## R7 — Concurrencia e idempotencia

- [x] (1) Escribir test que falla para R7 al lanzar dos escrituras desde la misma versión y repetir una clave con igual y distinto cuerpo. Cubrir cabeceras inválidas, misma clave con otra versión, respuesta perdida, acceso revocado, cambio de real, despacho, baja y restauración de hijo y avance del reloj sin cambios.
- [x] (2) Implementación mínima para exponer `version` del viaje y recursos, comprobar `If-Match` y crear recibos compartidos por actor y `Idempotency-Key` según §5.
- [x] (3) Refactor con tests verdes.

## R8 — Nota inmutable

- [x] (1) Escribir test que falla para R8 al añadir una nota en un viaje cerrado, probar edición y borrado por API y SQL, enviar a papelera y restaurar.
- [x] (2) Implementación mínima para persistir texto plano en un evento de solo inserción.
- [x] (3) Refactor con tests verdes.

## R9 — Bitácora del viaje

- [x] (1) Escribir test que falla para R9 al mezclar dos viajes, empatar horas y paginar, comprobando autor, regla y ausencia de eventos internos en respuestas cliente. Comprobar lista positiva de incidencia, reales visibles y ausencia de notas y GEO incluso en seguimiento, filtros y conteos para ambos roles cliente.
- [x] (2) Implementación mínima para proyectar los eventos en el detalle de monitoreo. Aplicar R9 en DTO, filtros, OpenAPI y paridad de la 5.
- [x] (3) Refactor con tests verdes.

## R10 — Reales y operador de monitoreo

- [x] (1) Escribir test que falla para R10 al probar los seis reales, varios días, omisión, nulo y GEO-01 a GEO-06 sin cambiar programados, chofer ni incidencias.
- [x] (2) Implementación mínima para actualizar solo campos presentes y devolver valores persistidos.
- [x] (3) Refactor con tests verdes.

## R11 — Estado por reales

- [x] (1) Escribir test que falla para R11 al registrar el primer real, quitar uno de dos y luego el último, editar solo GEO.
- [x] (2) Implementación mínima para inferir estado solo al cambiar reales.
- [x] (3) Refactor con tests verdes.

## R12 — Validación GPS

- [x] (1) Escribir test que falla para R12 al probar seis conceptos, alias de lectura, faltantes, duplicados, valor desconocido y hora proporcionada por el navegador.
- [x] (2) Implementación mínima para normalizar la validación y usar el reloj de la API.
- [x] (3) Refactor con tests verdes.

## R13 — Transiciones del tramo

- [x] (1) Escribir test que falla para R13 al completar con otro en curso, siguiente eliminado, ruta oculta y tramo cerrado, intentar volver a pendiente con reales. Comparar primer cierre individual y en bloque con reapertura y reintento. Solo un uso y un evento de catálogo por incremento.
- [x] (2) Implementación mínima para validar transiciones y activar solo el siguiente elegible. Registrar el primer cierre y el uso de firma activa de forma atómica.
- [x] (3) Refactor con tests verdes.

## R14 — Estado agregado

- [x] (1) Escribir test que falla para R14 al cubrir tramos pendientes, terminados, mixtos, cancelados y eliminados y cancelar el último activo.
- [x] (2) Implementación mínima para centralizar el recálculo después de cambiar tramos.
- [x] (3) Refactor con tests verdes.

## R15 — Cambio del viaje

- [x] (1) Escribir test que falla para R15 al cancelar y completar con tramos mixtos, repetir el estado y tratar de eludir el cierre.
- [x] (2) Implementación mínima para aplicar solo las cascadas permitidas.
- [x] (3) Refactor con tests verdes.

## R16 — Reapertura

- [x] (1) Escribir test que falla para R16 al probar motivos de 9, 10, 500 y 501 caracteres, selección vacía y mixta, varios tramos y cancelados con y sin reales.
- [x] (2) Implementación mínima para validar el conjunto y registrar reapertura, tramos y viaje.
- [x] (3) Refactor con tests verdes.

## R17 — Incidencias importadas

- [x] (1) Escribir test que falla para R17 al importar dos veces en ambos modos con ids iguales en dos orígenes y verificar estados, huellas e historial vacío.
- [x] (2) Implementación mínima para resolver el estado inicial sin modificar filas importadas.
- [x] (3) Refactor con tests verdes.

## R18 — Alta de incidencia

- [x] (1) Escribir test que falla para R18 al probar tramo abierto y cerrado, fecha, tipo, severidad omitida e inválida, autor y aislamiento de otras incidencias.
- [x] (2) Implementación mínima para derivar el viaje, crear abierta y auditar.
- [x] (3) Refactor con tests verdes.

## R19 — Avance de incidencia

- [x] (1) Escribir test que falla para R19 al recorrer ambos pasos en los dos orígenes, probar salto, retroceso, repetición y tramo cerrado.
- [x] (2) Implementación mínima para validar transición bajo bloqueo y persistir un evento por paso.
- [x] (3) Refactor con tests verdes.

## R20 — Anulación

- [x] (1) Escribir test que falla para R20 al comprobar motivo, historial, fila original, rechazo de transición posterior y efectos en filtros, orden y KPI.
- [x] (2) Implementación mínima para guardar marca independiente y excluir anuladas de la operación.
- [x] (3) Refactor con tests verdes.

## R21 — Lista de incidencias

- [x] (1) Escribir test que falla para R21 al mezclar orígenes, fechas, anuladas, resueltas y varias páginas para comparar cinco filtros y totales.
- [x] (2) Implementación mínima para proyectar por origen, estado y orden estable.
- [x] (3) Refactor con tests verdes.

## R22 — Eliminación reversible

- [x] (1) Escribir test que falla para R22 al eliminar tramo, último tramo y viaje con hijos ya eliminados, otro viaje del mismo folio y motivo vacío. Cubrir con la 19 revocación al eliminar el viaje y token inválido tras restaurar.
- [x] (2) Implementación mínima para marcar solo el conjunto identificado, conservando los estados.
- [x] (3) Refactor con tests verdes.

## R23 — Consulta de papelera

- [x] (1) Escribir test que falla para R23 al comprobar viajes, tramos, históricos sin autor o estado y denegación para ambos clientes.
- [x] (2) Implementación mínima para proyectar los conjuntos y su posibilidad de restauración.
- [x] (3) Refactor con tests verdes.

## R24 — Restauración

- [x] (1) Escribir test que falla para R24 al probar conjuntos anidados, marcas sin evidencia y conflicto simultáneo de programación. Incluir folio reutilizado en otra unidad, con distinto acento y mayúsculas, «Requiere revisión» sin evidencia y restauración contra nueva ocupación.
- [x] (2) Implementación mínima para restaurar solo el conjunto validado o revertirlo completo.
- [x] (3) Refactor con tests verdes.

## R25 — Solicitud de edición

- [x] (1) Escribir test que falla para R25 al probar medianoche de CDMX, fecha alternativa, propuestas iguales, campos ajenos, cliente lector y dos altas simultáneas. Incluir viaje con fechas mixtas y formulario abierto al cambiar de día según P8. Probar días mixtos, folio en todos los despachos y tramo cerrado.
- [x] (2) Implementación mínima para validar ventana y cambios y conservar originales reales bajo bloqueo.
- [x] (3) Refactor con tests verdes.

## R26 — Bandejas de solicitudes

- [x] (1) Escribir test que falla para R26 al comparar dos solicitantes del mismo cliente, reasignación, filtro de grupo y resumen administrativo.
- [x] (2) Implementación mínima para separar historial propio y consultas de admin.
- [x] (3) Refactor con tests verdes.

## R27 — Revisión o rechazo

- [x] (1) Escribir test que falla para R27 al probar rechazo sin comentario, revisor indebido y estados terminales importados.
- [x] (2) Implementación mínima para validar estados de origen y registrar decisión y revisor.
- [x] (3) Refactor con tests verdes.

## R28 — Aplicación exacta

- [x] (1) Escribir test que falla para R28 al probar diez campos, folio repetido en otra fecha, destino ambiguo, propuesta manipulada y originales que cambiaron. Probar por SQL rol incorrecto y pérdida de vínculo en otro despacho del viaje.
- [x] (2) Implementación mínima para aplicar solo valores solicitados y sincronizar destinos comprobados. Restringir la función al admin con solicitud bloqueada.
- [x] (3) Refactor con tests verdes.

## R29 — Programación y empalmes

- [x] (1) Escribir test que falla para R29 al probar igualdad entre hitos y tramos, medianoche, regreso opcional posterior a descarga, extremos contiguos y doble ocupación de unidad u operador al aplicar, reabrir y restaurar. Incluir reasignación contra reapertura y ejemplos de vecino incompleto y fecha pasada en cambios frente a valores intactos. Distinguir días completos sin conflicto, vecino sin operador comparado solo por unidad, identidad incierta del viaje afectado, hora pasada de hoy y regreso sin hora.
- [x] (2) Implementación mínima para crear `domain/horarios.rs`, casos compartidos Rust/Zod y `db/programacion.rs` con el orden de bloqueos de §5.
- [x] (3) Refactor con tests verdes.

## R30 — Acciones del detalle

- [x] (1) Escribir test que falla para R30 al seleccionar otro tramo, verificar destino, programados en lectura, advertencias de cierre y cancelar sin enviar.
- [x] (2) Implementación mínima para componer formularios y acciones en las áreas de la feature 9. Integrar `Toast`, `Casilla`, `Campo` multilínea, TanStack Form y Zod.
- [x] (3) Refactor con tests verdes.

## R31 — Diálogos de alta

- [x] (1) Escribir test que falla para R31 al abrir desde detalle y lista, verificar folio y tramo, campos obligatorios y aviso de nota permanente.
- [x] (2) Implementación mínima para reutilizar diálogo de incidencia y añadir nota en la bitácora.
- [x] (3) Refactor con tests verdes.

## R32 — Tarjetas de incidencias

- [x] (1) Escribir test que falla para R32 al recorrer filtros con teclado, cambiar estado, anular y comprobar contador global y detalle.
- [x] (2) Implementación mínima para conectar tarjetas y acciones al origen y estado de cada incidencia.
- [x] (3) Refactor con tests verdes.

## R33 — Papelera y solicitudes en web

- [x] (1) Escribir test que falla para R33 al recorrer con cada rol la restauración, la comparación del admin y el historial propio. Comprobar elegibilidad y campos solicitables con las decisiones P8–P9.
- [x] (2) Implementación mínima para componer listas y confirmaciones según permisos.
- [x] (3) Refactor con tests verdes.

## R34 — Solo lectura en web

- [x] (1) Escribir test que falla para R34 al probar fase desconocida, apagada y 503 al enviar un formulario abierto. Alternar `escritura_nativa` y su inversa con igual `ultimo_refresco` y simular pérdida de consulta y pausa de corte.
- [x] (2) Implementación mínima para bloquear envíos y presentar el aviso común. Consumir `GET /api/v2/fase` de la 11 en `MarcoApp`. Reusar `useFase()` y comprobar los cuatro campos y el 503 de consulta.
- [x] (3) Refactor con tests verdes.

## R35 — Vacío

- [x] (1) Escribir test que falla para R35 al renderizar cada lista vacía con y sin permiso de alta y comprobar acciones navegables.
- [x] (2) Implementación mínima para presentar el texto y siguiente acción adecuados.
- [x] (3) Refactor con tests verdes.

## R36 — Carga

- [x] (1) Escribir test que falla para R36 al demorar consulta y envío, pulsar dos veces y comprobar foco e indicador.
- [x] (2) Implementación mínima para reservar espacio y bloquear reenvío mientras se guarda.
- [x] (3) Refactor con tests verdes.

## R37 — Recuperación

- [x] (1) Escribir test que falla para R37 al simular fallo de consulta, error de campo, 409 y respuesta perdida al enviar una nota.
- [x] (2) Implementación mínima para mostrar errores locales y reintentar con la misma clave cuando corresponda.
- [x] (3) Refactor con tests verdes.

## R38 — Confirmación

- [x] (1) Escribir test que falla para R38 al distinguir éxito, fallo de refresco y fallo de guardado sin duplicar acciones.
- [x] (2) Implementación mínima para anunciar la confirmación e invalidar consultas afectadas, creando `Toast` (`toast` de Base UI) y `Casilla` (`checkbox`) en `web/src/lib/ui/` (dueña 13; los reusan 18, 19 y 23).
- [x] (3) Refactor con tests verdes.

## R39 — Sin permiso

- [x] (1) Escribir test que falla para R39 al abrir URL restringida por cada grupo y cambiar la sesión con borrador activo.
- [x] (2) Implementación mínima para usar guardas y borrar caché y borradores al salir.
- [x] (3) Refactor con tests verdes.

## R40 — Contenido largo

- [x] (1) Escribir test que falla para R40 al probar textos sin espacios, numerosos tramos y acciones al pie a 390 px.
- [x] (2) Implementación mínima para ajustar apilado, salto de línea y desplazamiento local.
- [x] (3) Refactor con tests verdes.

## R41 — GPS sin dato o anterior

- [x] (1) Escribir test que falla para R41 al usar reloj fijo, sin estado, sin hora y con última validación de hace 42 minutos.
- [x] (2) Implementación mínima para mostrar antigüedad o ausencia sin simular telemetría.
- [x] (3) Refactor con tests verdes.

## R42 — Accesibilidad y capturas

- [x] (1) Escribir test que falla para R42 al medir controles, contraste y foco, recorrer diálogos con teclado y revisar los cuatro anchos con movimiento reducido.
- [x] (2) Implementación mínima para ajustar componentes y comparar con 07, 17, 09 y 10.
- [x] (3) Refactor con tests verdes.

## R43 — Paridad PHP

- [x] (1) Escribir test que falla para R43 al exigir las 26 entradas, las 19 fotos de lectura y casos de escritura antes de cada portado, con divergencias explícitas. Separar 39, 41, 42 y distinguir papelera, anulación y cancelación en la matriz de 17.
- [x] (2) Implementación mínima para completar las comparaciones y el mapeo aprobado en docs/api-v2.md. Entregar la grabación común y comparación de filas finales de §9.
- [x] (3) Refactor con tests verdes.

## R44 — OpenAPI y web

- [x] (1) Escribir test que falla para R44 al comparar CLI, GET y contrato versionado y fallar si faltan permisos, errores, tipos o rutas.
- [x] (2) Implementación mínima para registrar operaciones y regenerar el contrato y los tipos con pnpm.
- [x] (3) Refactor con tests verdes.

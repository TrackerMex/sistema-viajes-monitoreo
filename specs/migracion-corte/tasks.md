---
feature: "migracion-corte"
status: draft
tags: [harness, spec]
---

# Tareas — [[migracion-corte]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.

Nombrar cada test con el R-id y conservar la paridad de R3 al implementar cada paso. Las pruebas fallan y pasan primero en entornos aislados. Los cambios de PHP y hosting de R15 son tareas externas de sus responsables. En este repo se prueba la barrera y se comprueba su evidencia. La ejecución productiva requiere la autorización de R8 y R24. Verificar las dependencias de [[../../progress/orden-api|orden de API]] y usar la paridad de escrituras de 13.

## R1 — Inventario íntegro

- [ ] (1) Escribir test que falla para R1 al quitar un selector de cuerpo, repetir un id y alterar una huella o método.
- [ ] (2) Implementación mínima para cotejar índice, detalle, los ids de la matriz y versión de origen, calculando los conteos (portados, pendientes y fotografías) al empezar la feature y otra vez en la candidata, sin cifras fijas en la spec. (enmienda técnica del leader, 2026-12-16).
- [ ] (3) Refactor con tests verdes.

## R2 — Equivalente o retiro autorizado

- [ ] (1) Escribir test que falla para R2 al presentar una spec sin ruta, un retiro sin fecha y una operación con solo una parte cubierta. Probar las siete lecturas de 5, decisiones independientes de 48, 51, 56 y 57 y coincidencia entre inventario y acta para los cinco retiros de la 15. Rechazar aprobación global sin evidencia individual y verificar también 55.
- [ ] (2) Implementación mínima para validar evidencia por id, versión, prueba y decisión individual. Separar 39, 41 y 42 y exigir las pruebas de histórico y reales de 13 y 16 sin duplicar hechos.
- [ ] (3) Refactor con tests verdes.

## R3 — Paridad antes y después

- [ ] (1) Escribir test que falla para R3 al alterar respuesta, orden y estado final de lectura, escritura y consulta con efectos.
- [ ] (2) Implementación mínima para integrar las pruebas de la 3 y las de cada feature con sus diferencias documentadas.
- [ ] (3) Refactor con tests verdes.

## R4 — Regla de oro y aislamiento

- [ ] (1) Escribir test que falla para R4 al cruzar dos clientes, retirar asignación, omitir filtro SQL e intentar escribir reales o importar como rol no autorizado. Comparar proyecciones de detalle, seguimiento e informes con N4, incluidos filtros y descargas.
- [ ] (2) Implementación mínima para exigir sesión, segundo factor, RLS y matriz de permisos en las pruebas del candidato.
- [ ] (3) Refactor con tests verdes.

## R5 — Casos sin equivalencia directa

- [ ] (1) Escribir test que falla para R5 al duplicar un folio entre fechas, dejar un despacho sin tramo y una solicitud y una baja sin destino. Probar vecinos históricos incompletos, operador desconocido, paso de día y regreso, y distinguir 65–66, 76 y 77–78. Cubrir 62 y 72 con 13 y 15. Incluir folio repetido en otra unidad y mismo cliente, restauración sin enlace, regreso sin hora, vecino sin operador e incidencia importada abierta.
- [ ] (2) Implementación mínima para emitir conteos y exigir resolución verificable de cada caso. Reusar sin mutar el núcleo de programación y vínculos de la 13 según P11.
- [ ] (3) Refactor con tests verdes.

## R6 — Google Sheets

- [ ] (1) Escribir test que falla para R6 al dejar activo el ajuste de fecha, una descarga, una tarea histórica o un consumidor sin sustitución. Exigir decisiones separadas para 9, 28, 55 y las herramientas históricas. Comprobar ventana de 11 R19, cinco tablas con borrado físico, auto-recarga y XLSX local.
- [ ] (2) Implementación mínima para cotejar por flujo la decisión, aislamiento y evidencia de proveedor simulado.
- [ ] (3) Refactor con tests verdes.

## R7 — Make desde el navegador

- [ ] (1) Escribir test que falla para R7 al probar una página previamente cargada y una entrega incierta antes de guardar.
- [ ] (2) Implementación mínima para verificar receptor revocado incluso con reemplazo, entrega indispensable solo desde servidor autenticado y conciliación sin reenvío.
- [ ] (3) Refactor con tests verdes.

## R8 — Ventana y avisos

- [ ] (1) Escribir test que falla para R8 al omitir suplente, aviso o aprobación y reutilizar un acta de ensayo en producción. Probar segundo domingo a las 02:00 de CDMX, baja actividad, aviso T−48 h y actualizaciones, veto de cualquier integrante y silencio sin reapertura. Usar fecha y responsables simulados hasta disponer de datos reales.
- [ ] (2) Implementación mínima para validar ambiente, responsables, fecha, permisos y canales por ejecución. Distinguir titular y suplente, conformidad técnica y registro único de pendientes por el turno.
- [ ] (3) Refactor con tests verdes.

## R9 — Aislamiento de staging

- [ ] (1) Escribir test que falla para R9 al introducir un identificador de destino productivo o desconocido en cada adaptador de ensayo.
- [ ] (2) Implementación mínima para comprobar inventario de destinos y bloquear efectos fuera del entorno.
- [ ] (3) Refactor con tests verdes.

## R10 — Ensayo completo

- [ ] (1) Escribir test que falla para R10 al omitir la vuelta con cambios, interrumpir el script, repetirlo y simular pérdida del primario.
- [ ] (2) Implementación mínima para orquestar todos los escenarios de la sección 4 de diseño y validar evidencia y tiempos.
- [ ] (3) Refactor con tests verdes.

## R11 — Señales de freno

- [ ] (1) Escribir test que falla para R11 al simular el límite del 20 %, su exceso, diferencias nuevas y un tercer intento.
- [ ] (2) Implementación mínima para comparar con la línea base y detener la promoción para revisión.
- [ ] (3) Refactor con tests verdes.

## R12 — Restauración previa

- [ ] (1) Escribir test que falla para R12 al presentar archivos íntegros que no restauran relaciones, secuencias o permisos. La lista previa al corte incluye el ensayo del trámite con una instancia real de Clerk de la 14. (enmienda técnica del leader, 2026-12-16).
- [ ] (2) Implementación mínima para probar recuperación aislada y cotejar el manifiesto antes de T.
- [ ] (3) Refactor con tests verdes.

## R13 — Ejecución única y reanudación

- [ ] (1) Escribir test que falla para R13 al competir por la ventana, reiniciar tras una orden sin respuesta y cambiar de destino.
- [ ] (2) Implementación mínima para serializar la ejecución y recuperar paso, identidad y plazo desde evidencia durable.
- [ ] (3) Refactor con tests verdes.

## R14 — Drenaje

- [ ] (1) Escribir test que falla para R14 al dejar una corrida periódica, un reintento y una petición abierta al iniciar, con la detención como `stop` explícito del servicio `refresco` (enmienda técnica del leader, 2026-12-16). Interrumpir con SIGTERM antes y después del commit y entre usuarios de Clerk. Exigir salida 0 antes de 5 s sin reinicio, servidor vivo y prueba del exclusivo de fase libre, soltándolo de inmediato.
- [ ] (2) Implementación mínima para suspender lanzamientos y comprobar fin de las operaciones activas. Detener solo `refresco` según 11 §15.
- [ ] (3) Refactor con tests verdes.

## R15 — Cierre efectivo de los dos PHP

- [ ] (1) Escribir test que falla para R15 al probar las 47 escrituras, consultas con efectos, DDL, selectores alternos, tareas y entrada directa en aislamiento. Probar PHP solo para personal interno autorizado con fecha visible, dominio separado y cierre total si falla el aislamiento.
- [ ] (2) Implementación mínima para exigir pruebas externas de denegación y comparar estado de base y servicios sin editar legacy.
- [ ] (3) Refactor con tests verdes.

## R16 — Punto de retorno

- [ ] (1) Escribir test que falla para R16 al confirmar un cambio tardío o dañar el respaldo final tras el drenaje.
- [ ] (2) Implementación mínima para verificar restauración y conservar referencia física fuera del destino de vuelta.
- [ ] (3) Refactor con tests verdes.

## R17 — Última corrida

- [ ] (1) Escribir test que falla para R17 al inyectar códigos 1 a 5 y cualquier salida no nula adicional, marca anterior, reporte perdido y commit incierto. Distinguir 1 de fase ilegible, 4 por transición y 5 por encendido. Verificar TLS con identidad, IP restringida y solo SELECT.
- [ ] (2) Implementación mínima para coordinar importación completa y verificar contra la corrida registrada.
- [ ] (3) Refactor con tests verdes.

## R18 — Conteos y sumas

- [ ] (1) Escribir test que falla para R18 al alterar una columna con igual conteo, cambiar solo JSON, omitir una tabla y desajustar identidad.
- [ ] (2) Implementación mínima para exponer evidencia protegida de la comparación de las 29 tablas y verificar secuencias.
- [ ] (3) Refactor con tests verdes.

## R19 — Correcciones y omisiones

- [ ] (1) Escribir test que falla para R19 al introducir huérfanas en cascada, fechas implausibles y una ausencia inesperada con salida 0.
- [ ] (2) Implementación mínima para conciliar físico, importable, exclusiones y revisiones de la 22.
- [ ] (3) Refactor con tests verdes.

## R20 — Última sincronización

- [ ] (1) Escribir test que falla para R20 al cambiar una cuenta antes del cierre y hacer que la segunda pasada vuelva a modificarla. Probar también salida 1/4/5 antes de efectos en `clerk importar` y `clerk sincronizar`, con simulación y reintentos.
- [ ] (2) Implementación mínima para comparar plan, resultados y vínculos de dos pasadas de Clerk.
- [ ] (3) Refactor con tests verdes.

## R21 — Accesos finales

- [ ] (1) Escribir test que falla para R21 al mezclar usuarios pendientes, editor heredado, baja, cambio de cliente y privilegio adicional.
- [ ] (2) Implementación mínima para cotejar usuarios efectivos, vínculos, clientes, segundo factor y continuidad de admin.
- [ ] (3) Refactor con tests verdes.

## R22 — Falla de Clerk

- [ ] (1) Escribir test que falla para R22 al interrumpir después de crear una cuenta, simular 429, instancia equivocada y falla de login. Verificar resultados por usuario y prohibir reintento o congelación con resultado incierto.
- [ ] (2) Implementación mínima para recuperar resultados parciales con la 4 y activar la contingencia sin eludir identidad.
- [ ] (3) Refactor con tests verdes.

## R23 — Escrituras apagadas

- [ ] (1) Escribir test que falla para R23 al enviar cuerpos inválidos con y sin sesión y ejecutar detector y tareas nativas con fase apagada o ilegible. Incluir 42501 al intentar DML como `tracker_servicio`, funciones de tarea acotadas y fase cambiada entre extractor y transacción.
- [ ] (2) Implementación mínima para reutilizar `EscrituraNativa` de 11 y llamar a `db::fase::confirmar_escritura(&mut tx)` bajo el bloqueo asesor compartido hasta confirmar.
- [ ] (3) Refactor con tests verdes.

## R24 — Activación indivisible

- [ ] (1) Escribir test que falla para R24 al intentar activar sin permiso, sin protección durable, con una transacción concurrente y desde una réplica obsoleta. Probar que el servicio no puede cambiar la capacidad y que el exclusivo de despliegue espera al último escritor.
- [ ] (2) Implementación mínima para serializar el cambio por despliegue y comprobar que nunca haya dos escritores. Usar solo `tracker_cambiar_fase` de 11 en ambos sentidos y verificar instante y actor.
- [ ] (3) Refactor con tests verdes.

## R25 — Procesos incompatibles

- [ ] (1) Escribir test que falla para R25 al ejecutar importaciones y sincronización heredadas tras activar e iniciar dos detectores. Cubrir `clerk importar`, reintentos y refresco con código 5, denegación ante fase desconocida, referencia presente o ausente, primer viaje inmediato, reinicio y reversa con dos réplicas.
- [ ] (2) Implementación mínima para impedir accesos heredados antes de efectos y probar la operación nativa de 12 y 14.
- [ ] (3) Refactor con tests verdes.

## R26 — Apertura y tráfico

- [ ] (1) Escribir test que falla para R26 al mantener un cliente antiguo, una réplica sin actualizar y un evento faltante. Comprobar `GET /api/v2/fase` con cuatro roles, fase con hora fija, fallo de consulta, 503 y ausencia de instrucciones de escritura en PHP durante la pausa. Verificar `useFase()`, `escritura_nativa`, `solo_lectura`, `ultimo_refresco` y `atrasado=false` al activar.
- [ ] (2) Implementación mínima para comprobar proxy, navegación, roles y resultados persistidos por réplica y flujo.
- [ ] (3) Refactor con tests verdes.

## R27 — Observación y plazos

- [ ] (1) Escribir test que falla para R27 al avanzar reloj de prueba hasta T+30, T+40 y A+60 con señal ausente.
- [ ] (2) Implementación mínima para registrar controles por minuto y exigir decisión positiva en plazo.
- [ ] (3) Refactor con tests verdes.

## R28 — Decisión de contingencia

- [ ] (1) Escribir test que falla para R28 al simular una infracción crítica, dos rondas fallidas y ausencia de respuesta humana.
- [ ] (2) Implementación mínima para cerrar admisión y aplicar plazos de cinco y treinta minutos desde la primera señal.
- [ ] (3) Refactor con tests verdes.

## R29 — Detención nativa

- [ ] (1) Escribir test que falla para R29 al perder la respuesta de un commit mientras hay un trabajo y una operación remota pendientes. Mantener suspendidos refresco y sincronización aun después de apagar.
- [ ] (2) Implementación mínima para drenar y cerrar todas las vías antes de fijar la imagen final. Invocar `tracker_cambiar_fase(false, por)` sin reiniciar trabajos.
- [ ] (3) Refactor con tests verdes.

## R30 — Vuelta sin cambios

- [ ] (1) Escribir test que falla para R30 al comparar aborto anterior a la activación con una ventana sin tráfico en que escribió el detector, y al correr `clerk sincronizar` con la escritura apagada tras un cambio de contraseña nativo: debe impedirse o avisarse antes de reabrir PHP. (enmienda técnica del leader, 2026-12-16). Rechazar el procedimiento de retirada de convivencia desde la congelación.
- [ ] (2) Implementación mínima para probar ausencia de cambios tanto locales como remotos antes de omitir la exportación, y para definir el lugar de despliegue donde corren los trámites del operador de la 14 (`clerk invitar`, `vincular`, `reconciliar`, `correo` y `accesos`) con el rol dueño y `CLERK_SECRET_KEY` tras retirar `refresco`. (enmienda técnica del leader, 2026-12-16).
- [ ] (3) Refactor con tests verdes.

## R31 — Exportar todas las confirmaciones

- [ ] (1) Escribir test que falla para R31 al mezclar altas, bajas, compensaciones, marcas sin evento, un rollback y cambios con la misma hora. Incluir referencia, detecciones y lecturas de la 12 con o sin evento.
- [ ] (2) Implementación mínima para capturar movimientos transaccionales, contrastar imágenes y sellar el paquete.
- [ ] (3) Refactor con tests verdes.

## R32 — Aplicación idempotente

- [ ] (1) Escribir test que falla para R32 al simular, interrumpir antes y después de confirmar, repetir el paquete y cambiar una fila del destino.
- [ ] (2) Implementación mínima para aplicar en copia verificada por claves, versiones, recibo y orden de dependencias.
- [ ] (3) Refactor con tests verdes.

## R33 — Datos exclusivos y efectos remotos

- [ ] (1) Escribir test que falla para R33 al revertir nota, anulación, informe privado, usuario sin bcrypt, baja y aviso ya entregado. Conservar PostgreSQL y copia cifrada con evidencia de acceso auditado. Comprobar también enlaces revocados.
- [ ] (2) Implementación mínima para preservar originales y exigir continuidad y permisos comprobados sin repetir efectos.
- [ ] (3) Refactor con tests verdes.

## R34 — Conciliación de vuelta

- [ ] (1) Escribir test que falla para R34 al duplicar o perder una parte de una operación y contrastar accesos de ambos PHP.
- [ ] (2) Implementación mínima para verificar resultados independientes y autorizar solo el destino conciliado.
- [ ] (3) Refactor con tests verdes.

## R35 — Recuperación incompleta

- [ ] (1) Escribir test que falla para R35 al dañar un paquete, perder una confirmación o agotar el plazo de vuelta.
- [ ] (2) Implementación mínima para mantener pausa, escalar y preservar evidencias sin activar sincronizadores.
- [ ] (3) Refactor con tests verdes.

## R36 — Cierre y entrega

- [ ] (1) Escribir test que falla para R36 al cerrar sin autorización, sin aviso o con procesos heredados activos e intentar otro corte sin ensayo. Verificar retiro del servicio `refresco` y sus accesos solo en cierre positivo. En vuelta no reiniciar antes de conciliar.
- [ ] (2) Implementación mínima para registrar el único escritor y entregar evidencia a la 21 o al nuevo ensayo.
- [ ] (3) Refactor con tests verdes.

## R37 — Confidencialidad

- [ ] (1) Escribir test que falla para R37 al introducir marcadores sintéticos de datos personales y credenciales en errores, reportes y paquete de recuperación. Probar CSP y Sentry de web con transporte falso, sin datos de sesión y sin repetición de escrituras.
- [ ] (2) Implementación mínima para separar el acta depurada de artefactos protegidos y comprobar acceso restringido. Integrar telemetría depurada de la web en el proyecto nuevo según diseño §8.
- [ ] (3) Refactor con tests verdes.

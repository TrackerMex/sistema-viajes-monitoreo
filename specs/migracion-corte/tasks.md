---
feature: "migracion-corte"
status: draft
tags: [harness, spec]
---

# Tareas — [[migracion-corte]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.

Nombrar cada test con el R-id y conservar la paridad de R3 al implementar cada paso. Las pruebas fallan y pasan primero en entornos aislados. Los cambios de PHP y hosting de R15 son tareas externas de sus responsables. En este repo se prueba la barrera y se comprueba su evidencia. La ejecución productiva requiere la autorización de R8 y R24.

## R1 — Inventario íntegro

- [ ] (1) Escribir test que falla para R1 al quitar un selector de cuerpo, repetir un id y alterar una huella o método.
- [ ] (2) Implementación mínima para cotejar índice, detalle, 84 ids de la matriz y versión de origen.
- [ ] (3) Refactor con tests verdes.

## R2 — Equivalente o retiro autorizado

- [ ] (1) Escribir test que falla para R2 al presentar una spec sin ruta, un retiro sin fecha y una operación con solo una parte cubierta.
- [ ] (2) Implementación mínima para validar evidencia por id, versión, prueba y decisión individual.
- [ ] (3) Refactor con tests verdes.

## R3 — Paridad antes y después

- [ ] (1) Escribir test que falla para R3 al alterar respuesta, orden y estado final de lectura, escritura y consulta con efectos.
- [ ] (2) Implementación mínima para integrar las pruebas de la 3 y las de cada feature con sus diferencias documentadas.
- [ ] (3) Refactor con tests verdes.

## R4 — Regla de oro y aislamiento

- [ ] (1) Escribir test que falla para R4 al cruzar dos clientes, retirar asignación, omitir filtro SQL e intentar escribir reales o importar como rol no autorizado.
- [ ] (2) Implementación mínima para exigir sesión, segundo factor, RLS y matriz de permisos en las pruebas del candidato.
- [ ] (3) Refactor con tests verdes.

## R5 — Casos sin equivalencia directa

- [ ] (1) Escribir test que falla para R5 al duplicar un folio entre fechas, dejar un despacho sin tramo y una solicitud y una baja sin destino.
- [ ] (2) Implementación mínima para emitir conteos y exigir resolución verificable de cada caso.
- [ ] (3) Refactor con tests verdes.

## R6 — Google Sheets

- [ ] (1) Escribir test que falla para R6 al dejar activo el ajuste de fecha, una descarga, una tarea histórica o un consumidor sin decisión.
- [ ] (2) Implementación mínima para cotejar por flujo la decisión, aislamiento y evidencia de proveedor simulado.
- [ ] (3) Refactor con tests verdes.

## R7 — Make desde el navegador

- [ ] (1) Escribir test que falla para R7 al probar una página previamente cargada y una entrega incierta antes de guardar.
- [ ] (2) Implementación mínima para verificar receptor retirado o reemplazo aprobado y conciliación sin reenvío.
- [ ] (3) Refactor con tests verdes.

## R8 — Ventana y avisos

- [ ] (1) Escribir test que falla para R8 al omitir suplente, aviso o aprobación y reutilizar un acta de ensayo en producción.
- [ ] (2) Implementación mínima para validar ambiente, responsables, fecha, permisos y canales por ejecución.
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

- [ ] (1) Escribir test que falla para R12 al presentar archivos íntegros que no restauran relaciones, secuencias o permisos.
- [ ] (2) Implementación mínima para probar recuperación aislada y cotejar el manifiesto antes de T.
- [ ] (3) Refactor con tests verdes.

## R13 — Ejecución única y reanudación

- [ ] (1) Escribir test que falla para R13 al competir por la ventana, reiniciar tras una orden sin respuesta y cambiar de destino.
- [ ] (2) Implementación mínima para serializar la ejecución y recuperar paso, identidad y plazo desde evidencia durable.
- [ ] (3) Refactor con tests verdes.

## R14 — Drenaje

- [ ] (1) Escribir test que falla para R14 al dejar una corrida periódica, un reintento y una petición abierta al iniciar.
- [ ] (2) Implementación mínima para suspender lanzamientos y comprobar fin de las operaciones activas.
- [ ] (3) Refactor con tests verdes.

## R15 — Cierre efectivo de los dos PHP

- [ ] (1) Escribir test que falla para R15 al probar las 47 escrituras, consultas con efectos, DDL, selectores alternos, tareas y entrada directa en aislamiento.
- [ ] (2) Implementación mínima para exigir pruebas externas de denegación y comparar estado de base y servicios sin editar legacy.
- [ ] (3) Refactor con tests verdes.

## R16 — Punto de retorno

- [ ] (1) Escribir test que falla para R16 al confirmar un cambio tardío o dañar el respaldo final tras el drenaje.
- [ ] (2) Implementación mínima para verificar restauración y conservar referencia física fuera del destino de vuelta.
- [ ] (3) Refactor con tests verdes.

## R17 — Última corrida

- [ ] (1) Escribir test que falla para R17 al inyectar códigos 1 a 4, marca anterior, reporte perdido y commit incierto.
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

- [ ] (1) Escribir test que falla para R20 al cambiar una cuenta antes del cierre y hacer que la segunda pasada vuelva a modificarla.
- [ ] (2) Implementación mínima para comparar plan, resultados y vínculos de dos pasadas de Clerk.
- [ ] (3) Refactor con tests verdes.

## R21 — Accesos finales

- [ ] (1) Escribir test que falla para R21 al mezclar usuarios pendientes, editor heredado, baja, cambio de cliente y privilegio adicional.
- [ ] (2) Implementación mínima para cotejar usuarios efectivos, vínculos, clientes, segundo factor y continuidad de admin.
- [ ] (3) Refactor con tests verdes.

## R22 — Falla de Clerk

- [ ] (1) Escribir test que falla para R22 al interrumpir después de crear una cuenta, simular 429, instancia equivocada y falla de login.
- [ ] (2) Implementación mínima para recuperar resultados parciales con la 4 y activar la contingencia sin eludir identidad.
- [ ] (3) Refactor con tests verdes.

## R23 — Escrituras apagadas

- [ ] (1) Escribir test que falla para R23 al enviar cuerpos inválidos con y sin sesión y ejecutar detector y tareas nativas con fase apagada o ilegible.
- [ ] (2) Implementación mínima para aplicar una sola comprobación de fase y repetirla antes de confirmar en todas las familias.
- [ ] (3) Refactor con tests verdes.

## R24 — Activación indivisible

- [ ] (1) Escribir test que falla para R24 al intentar activar sin permiso, sin protección durable, con una transacción concurrente y desde una réplica obsoleta.
- [ ] (2) Implementación mínima para serializar el cambio por despliegue y comprobar que nunca haya dos escritores.
- [ ] (3) Refactor con tests verdes.

## R25 — Procesos incompatibles

- [ ] (1) Escribir test que falla para R25 al ejecutar importaciones y sincronización heredadas tras activar e iniciar dos detectores.
- [ ] (2) Implementación mínima para impedir accesos heredados antes de efectos y probar la operación nativa de 12 y 14.
- [ ] (3) Refactor con tests verdes.

## R26 — Apertura y tráfico

- [ ] (1) Escribir test que falla para R26 al mantener un cliente antiguo, una réplica sin actualizar y un evento faltante.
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

- [ ] (1) Escribir test que falla para R29 al perder la respuesta de un commit mientras hay un trabajo y una operación remota pendientes.
- [ ] (2) Implementación mínima para drenar y cerrar todas las vías antes de fijar la imagen final.
- [ ] (3) Refactor con tests verdes.

## R30 — Vuelta sin cambios

- [ ] (1) Escribir test que falla para R30 al comparar aborto anterior a la activación con una ventana sin tráfico en que escribió el detector.
- [ ] (2) Implementación mínima para probar ausencia de cambios tanto locales como remotos antes de omitir la exportación.
- [ ] (3) Refactor con tests verdes.

## R31 — Exportar todas las confirmaciones

- [ ] (1) Escribir test que falla para R31 al mezclar altas, bajas, compensaciones, marcas sin evento, un rollback y cambios con la misma hora.
- [ ] (2) Implementación mínima para capturar movimientos transaccionales, contrastar imágenes y sellar el paquete.
- [ ] (3) Refactor con tests verdes.

## R32 — Aplicación idempotente

- [ ] (1) Escribir test que falla para R32 al simular, interrumpir antes y después de confirmar, repetir el paquete y cambiar una fila del destino.
- [ ] (2) Implementación mínima para aplicar en copia verificada por claves, versiones, recibo y orden de dependencias.
- [ ] (3) Refactor con tests verdes.

## R33 — Datos exclusivos y efectos remotos

- [ ] (1) Escribir test que falla para R33 al revertir nota, anulación, informe privado, usuario sin bcrypt, baja y aviso ya entregado.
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

- [ ] (1) Escribir test que falla para R36 al cerrar sin autorización, sin aviso o con procesos heredados activos e intentar otro corte sin ensayo.
- [ ] (2) Implementación mínima para registrar el único escritor y entregar evidencia a la 21 o al nuevo ensayo.
- [ ] (3) Refactor con tests verdes.

## R37 — Confidencialidad

- [ ] (1) Escribir test que falla para R37 al introducir marcadores sintéticos de datos personales y credenciales en errores, reportes y paquete de recuperación.
- [ ] (2) Implementación mínima para separar el acta depurada de artefactos protegidos y comprobar acceso restringido.
- [ ] (3) Refactor con tests verdes.

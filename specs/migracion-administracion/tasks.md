---
feature: "migracion-administracion"
status: draft
tags: [harness, spec]
---

# Tareas — [[migracion-administracion]]

Seguir [[../../docs/verification|Verificación]] después de resolver las seis preguntas de [[requirements]] y obtener la aprobación. Identificar cada prueba con su R-id. Empezar con autorización, RLS y capacidad de escritura, y ejecutar las pruebas de paridad de una operación antes de escribir su caso de uso. La comprobación de Clerk en staging se hace con una cuenta de prueba de la instancia de desarrollo.

## R1 — Guarda de administración

- [x] (1) Test rojo. Cubrir cada método registrado con admin, no admin, admin sin MFA, token inválido y usuario inactivo, sin efectos al denegar.
- [x] (2) Implementación mínima. Registrar las rutas con UsuarioAdmin y preservar la precedencia de los errores.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R2 — Catálogo de clientes

- [x] (1) Test rojo. Importar el escenario y comparar los cuatro casos del GET. Añadir cliente vacío, conteos cruzados y empate de nombres.
- [x] (2) Implementación mínima. Consultar el catálogo y ambos agregados bajo la sesión de usuario.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R3 — Catálogo de usuarios

- [x] (1) Test rojo. Comparar los cuatro casos del GET. Añadir motivos de revisión, vínculos ausentes, clientes inactivos y nombre con coma.
- [x] (2) Implementación mínima. Proyectar el estado de acceso y la lista estructurada de clientes desde PostgreSQL.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R4 — Resumen administrativo

- [x] (1) Test rojo. Comparar los cuatro casos del GET. Probar el cambio de día local, papelera y empate en los cinco recientes.
- [x] (2) Implementación mínima. Consultar los conteos y recientes con reloj inyectable y ámbito admin.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R5 — Alta de cliente

- [x] (1) Test rojo. Comparar el alta válida en PHP y API v2. Probar duplicados por colación, alta simultánea y colisiones de slug.
- [x] (2) Implementación mínima. Separar alta de reactivación y resolver el slug usando la unicidad de la base.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R6 — Edición de cliente

- [x] (1) Test rojo. Probar rename, slug estable, id ausente, nombre en conflicto y ficha desactualizada.
- [x] (2) Implementación mínima. Actualizar por id y versión dentro de la mutación auditada.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R7 — Alta de usuario

- [x] (1) Test rojo. Comparar el alta legacy con la ficha nativa. Probar correo duplicado, roles válidos y que no se concede acceso sin vínculo.
- [x] (2) Implementación mínima. Guardar ficha, decisión y asignaciones, con validación y unicidad.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R8 — Invitación y vínculo con Clerk

- [x] (1) Test rojo. Usar Clerk falso para instancia incorrecta, correo no verificado, colisiones, invitación repetida, timeout y vínculo repetido. Probar login antes y después del vínculo.
- [x] (2) Implementación mínima. Agregar las operaciones de operador y su validación de identidad.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

> El ensayo con una instancia real de Clerk no se hizo: necesita las claves del humano. Pasa a `migracion-corte` (17), antes del corte.

## R9 — Edición de usuario y rol efectivo

- [x] (1) Test rojo. Comprobar la edición por id y el nuevo rol en auth/yo, accesos lista y RLS con el mismo token. Probar cuenta propia, admin, rol legacy y correo.
- [x] (2) Implementación mínima. Reusar las decisiones de rol y bloquear las transiciones reservadas al operador.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R10 — Alta combinada

- [x] (1) Test rojo. Grabar el caso PHP válido y comparar ambos ids y relación. Inyectar fallo al crear la ficha y probar correo duplicado, cliente inactivo y rollback.
- [x] (2) Implementación mínima. Componer las altas y la asignación bajo una transacción, reutilizando sus validaciones.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R11 — Reemplazo de asignaciones

- [x] (1) Test rojo. Probar adición, retiro, duplicados, último cliente, id inválido, vínculo histórico y conflicto concurrente. Verificar las consultas con un token anterior.
- [x] (2) Implementación mínima. Validar el conjunto y aplicar el reemplazo indivisible bajo el bloqueo administrativo.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R12 — Baja y reactivación de usuario

- [x] (1) Test rojo. Probar token anterior, persistencia de vínculos, reactivación sin clientes activos y fallo de Clerk seguido de reconciliación.
- [x] (2) Implementación mínima. Aplicar el estado local antes del trámite externo y reconciliar el baneo de forma repetible.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R13 — Baja y reactivación de cliente

- [x] (1) Test rojo. Probar que el cliente desaparece de auth/yo y de consultas con RLS, aun con token previo, y vuelve al reactivarse. Verificar monitoreo e historial.
- [x] (2) Implementación mínima. Actualizar el estado del cliente y reutilizar el cálculo de alcance activo.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R14 — Protección del último admin

- [x] (1) Test rojo. Intentar dos reducciones de acceso concurrentes y probar cambio de rol, baja y vínculo del último admin, además del bootstrap.
- [x] (2) Implementación mínima. Compartir el bloqueo y la comprobación del estado resultante entre el flujo web y el de operador.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R15 — Validación y respuestas seguras

- [x] (1) Test rojo. Probar JSON malformado, campos extra, ids, límites y método. Capturar respuestas y trazas con marcadores de credenciales para comprobar su ausencia.
- [x] (2) Implementación mínima. Validar DTO y tamaño, publicar errores AppError y aplicar no-store a las lecturas.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R16 — Auditoría transaccional

- [x] (1) Test rojo. Verificar actor, fecha, antes y después en cada familia de cambios. Forzar un error de auditoría y comprobar rollback, incluso en el alta combinada.
- [x] (2) Implementación mínima. Guardar el evento con la misma transacción y omitir eventos de éxito para operaciones sin cambio.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R17 — Capacidad de escritura

- [x] (1) Test rojo. Ejecutar todos los métodos de escritura y el aprovisionamiento nativo con capacidad apagada, y repetir en base de staging habilitada. Probar los comandos heredados en ambas fases.
- [x] (2) Implementación mínima. Aplicar una capacidad persistida y compartida por web, API y operador.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R18 — Privilegios y RLS

- [x] (1) Test rojo. Probar DML directo, ejecución de funciones con actores sin permiso, lectura de hash y aislamiento con clientes A y B. Verificar que importar completo e incremental siguen funcionando en convivencia.
- [x] (2) Implementación mínima. Aplicar los permisos mínimos y las guardas de las funciones dentro de la transacción de sesión.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R19 — Navegación y acceso web

- [x] (1) Test rojo. Entrar como cada rol por navegación y URL directa, y simular una pérdida de acceso con caché poblada.
- [x] (2) Implementación mínima. Montar el layout de admin con la guarda y limpiar el estado al recibir la denegación.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R20 — Carga sin saltos

- [x] (1) Test rojo. Retrasar cada GET y verificar reserva de espacio y estado accesible, sin vacíos anticipados.
- [x] (2) Implementación mínima. Mostrar el esqueleto y estado de carga en la región correspondiente.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R21 — Vacíos y solo lectura

- [x] (1) Test rojo. Entregar los dos catálogos vacíos y el resumen en cero, con capacidad encendida y apagada.
- [x] (2) Implementación mínima. Mostrar el texto y la acción apropiados para cada estado.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R22 — Error con recuperación

- [x] (1) Test rojo. Simular falla de red, error de campo y versión obsoleta con una captura ya iniciada.
- [x] (2) Implementación mínima. Recuperar consultas y conservar la captura al renderizar errores junto a su origen.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R23 — Confirmación, guardado y éxito

- [x] (1) Test rojo. Probar cancelación, doble clic, confirmación de cambios de acceso y toast posterior a una respuesta exitosa.
- [x] (2) Implementación mínima. Componer los estados de mutación y actualizar las consultas afectadas tras confirmar.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

## R24 — Contenido largo y accesibilidad

- [x] (1) Test rojo. Usar nombres largos y muchos clientes a 1440 y 390 px. Comprobar foco, teclado, etiquetas, contraste, estados textuales y textos completos.
- [x] (2) Implementación mínima. Componer tablas y filas apiladas con los componentes y tokens existentes.
- [x] (3) Refactor con tests verdes. Revisar el contrato y mantener las pruebas de regresión aplicables.

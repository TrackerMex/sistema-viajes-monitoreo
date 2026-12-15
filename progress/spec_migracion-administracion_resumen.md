# Spec de migracion-administracion

Feature 14. Borrador en [[../specs/migracion-administracion/requirements|Requisitos]] con **24 requisitos EARS**, 24 bloques TDD y 24 filas pendientes de trazabilidad. La aprobación humana sigue sin marcar.

## Preguntas para el humano

1. **Permisos y visibilidad.** ¿Confirman que solo admin accede a Administración y que los cambios de privilegio o estado de otros administradores pasan por el operador? **Recomendación:** sí. El admin web gestiona monitoristas y los dos roles cliente, y puede consultar el catálogo completo.
2. **Resumen y pestañas.** ¿Se publica el resumen PHP y se dejan fuera los permisos por pestaña? **Recomendación:** sí. Conservar los conteos y recientes. Derivar la navegación del rol efectivo y conservar `usuario_tabs` para el importador.
3. **Alta de clientes.** ¿Se conserva el alta combinada y se pide una reactivación explícita para un cliente inactivo? **Recomendación:** sí. Seleccionar clientes existentes por id, rechazar el alta con nombre repetido y conservar el slug al renombrar.
4. **Asignaciones.** ¿Puede el admin retirar clientes y debe quedar al menos un cliente activo por usuario activo de rol cliente al guardar? **Recomendación:** sí. Guardar el conjunto completo y aplicar la revocación a las peticiones siguientes.
5. **Clerk y correo.** ¿El admin web crea la ficha y el operador invita, vincula y gestiona cambios de correo? **Recomendación:** sí. Habilitar el acceso tras verificar la identidad en la instancia correcta de Clerk y conservar el vínculo al cambiar de correo.
6. **Bajas.** ¿Las bajas son reversibles y la reactivación restaura los vínculos conservados? **Recomendación:** sí. Revocar el acceso en Tracker de inmediato, completar el baneo en Clerk por operador y proteger al último admin con acceso.

La voz en tuteo usada en los estados de interfaz sigue el supuesto de producto documentado en [[../docs/product|Producto]] §7.

## Verificación

- `bash scripts/format --check specs/migracion-administracion` devolvió código 0. El script excluye `specs/` por diseño. Una comprobación adicional verificó la secuencia de requisitos, las tareas, la trazabilidad y la casilla pendiente.
- `bash scripts/validate-feature-gates migracion-administracion spec_ready` devolvió código 1. El validador exige primero `status: approved` y se detuvo en ese punto. El borrador conserva `status: draft` y la casilla sin marcar, según lo solicitado.

# Spec de migracion-administracion

Feature 14. Borrador en [[../specs/migracion-administracion/requirements|Requisitos]] con **24 requisitos EARS**, 24 bloques TDD y 24 filas pendientes de trazabilidad. La aprobación humana sigue sin marcar.

## Preguntas para el humano

1. **Permisos y visibilidad.** ¿Confirman que solo admin accede a Administración y que los cambios de privilegio o estado de otros administradores pasan por el operador? **Recomendación:** sí. El admin web gestiona monitoristas y los dos roles cliente, y puede consultar el catálogo completo.
2. **Resumen y pestañas.** ¿Se publica el resumen PHP y se dejan fuera los permisos por pestaña? **Recomendación:** sí. Conservar los conteos y recientes. Derivar la navegación del rol efectivo y conservar `usuario_tabs` para el importador.
3. **Alta de clientes.** ¿Se conserva el alta combinada y se pide una reactivación explícita para un cliente inactivo? **Recomendación:** sí. Seleccionar clientes existentes por id, rechazar el alta con nombre repetido y conservar el slug al renombrar.
4. **Asignaciones.** ¿Puede el admin retirar clientes y debe quedar al menos un cliente activo por usuario activo de rol cliente al guardar? **Recomendación:** sí. Guardar el conjunto completo y aplicar la revocación a las peticiones siguientes.
5. **Clerk y correo.** ¿El admin web crea la ficha y el operador invita, vincula y gestiona cambios de correo? **Recomendación:** sí. Habilitar el acceso tras verificar la identidad en la instancia correcta de Clerk y conservar el vínculo al cambiar de correo.
6. **Bajas.** ¿Las bajas son reversibles y la reactivación restaura los vínculos conservados? **Recomendación:** sí. Revocar el acceso en Tracker de inmediato, completar el baneo en Clerk por operador y proteger al último admin con acceso.

## Revisión (cruzada API, 2026-12-16)

Enmiendas técnicas de `progress/revision-cruzada-api.md` (§§2, 3) sobre la spec
aprobada; `status` y la casilla quedan como están (el leader las vuelve a
aprobar). No se renumeró ni borró ningún R-id. El negocio (§§4, 8) queda como
pregunta para el humano.

- **Capacidad: dueña 11** (`progress/orden-api.md`; R17, design «Identidad,
  operación y corte» p.5, Archivos): esta feature la reutiliza y es su
  dependencia (ya no «la primera de las dos que se implemente»).
- **Auditoría: dueña 13** (R16, design «Auditoría»; 13 define `bitacora_eventos`
  y su política base; esta feature amplía acciones y políticas mínimas).
- **Reintentos**: altas con `Idempotency-Key` UUID reutilizando los recibos de
  la 13; cabeceras por operación (`If-Match` con versión para cambios; 428/412
  vigentes) en R5, R7, R10 y design «Contrato de la API».
- **`Toast` (de la 13, dueña)** en design «Pantallas y pruebas»;
  **migración sin número fijo** («migración de esta feature»).
- **Dejado al humano**: preguntas 1–6 tal como están (permisos, resumen,
  altas, asignaciones, Clerk, bajas).

La voz en tuteo usada en los estados de interfaz sigue el supuesto de producto documentado en [[../docs/product|Producto]] §7.

## Verificación

- `bash scripts/format --check specs/migracion-administracion` devolvió código 0. El script excluye `specs/` por diseño. Una comprobación adicional verificó la secuencia de requisitos, las tareas, la trazabilidad y la casilla pendiente.
- `bash scripts/validate-feature-gates migracion-administracion spec_ready` devolvió código 1. El validador exige primero `status: approved` y se detuvo en ese punto. El borrador conserva `status: draft` y la casilla sin marcar, según lo solicitado.

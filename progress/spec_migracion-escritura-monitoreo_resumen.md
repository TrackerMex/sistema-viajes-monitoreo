# Fase 3 · migracion-escritura-monitoreo · 13

Borrador del 2026-12-16. [Requisitos y preguntas](../specs/migracion-escritura-monitoreo/requirements.md) · [Diseño y comparación PHP](../specs/migracion-escritura-monitoreo/design.md) · [Tareas](../specs/migracion-escritura-monitoreo/tasks.md) · [Trazabilidad](../specs/migracion-escritura-monitoreo/traceability.md).

**44 requisitos EARS**, 44 bloques TDD y 44 filas pendientes. La matriz de diseño §2 cubre 26 entradas del inventario, 15 de Bitácora y 11 del Planificador. Incluye las seis acciones duplicadas, las cuatro lecturas con 19 fotografías y las 22 escrituras. Las recomendaciones de alcance esperan decisión humana antes de implementar.

## Dependencias y entregas

- **2, 3 y 22** aportan importación, escenario de paridad y esquema de producción. Conservar el catálogo y las huellas durante las recargas de incidencias.
- **4 y 5** aportan sesión de Clerk, segundo factor, rol efectivo, transacción con RLS, filtros de cliente, detalle por id, otras lecturas y contrato OpenAPI.
- **6 y 9** aportan los componentes y el detalle. La 13 añade acciones al tramo elegido y al encabezado, estados a las incidencias y la bitácora del viaje a la columna lateral. Coordinar con 8 y 10 los accesos desde Viajes y Mis viajes. Comparar las capturas 07, 17, 09 y 10. La 11 ilustra la página de la feature 24.
- **11** instala la capacidad, guarda y estado de fase para todas las features. La 17 coordina la activación y reversa. Probar las escrituras antes del corte solo en copia aislada.
- **13** entrega auditoría, recibos, versión del viaje, validación de horarios, ocupación y vínculo de despacho. La 14 reutiliza la auditoría, la 15 y la 16 consumen el núcleo de programación y la 17 verifica. La 18, la 19 y la 23 amplían eventos en su ámbito. La 24 los consulta.

## Huecos de API

La web parte de los GET de la 5. Diseño §3 distingue los campos presentes de las ampliaciones propuestas.

- La 13 propone proyectar la fase de 11 y añadir versión en los recursos operables, eventos paginados del viaje para monitoreo (H1 de la 9), estado y conteo de abiertas (H3) e identificación por origen. La validación GPS no aporta ETA, velocidad ni posición (20).
- Falta paginar por incidencia y contar activas por origen. Propuesta en la 13 de una consulta de Incidencias y otra para Papelera, ausente de las lecturas operativas.
- Faltan la ventana de edición del despacho y las vistas de solicitudes propias y de admin con originales, cambios, vigentes y totales. Propuesta en la 13 para reutilizar en la 15.
- La coincidencia inversa entre despacho y tramo y el estado previo a un borrado histórico pueden ser indeterminados. La 13 bloquea operaciones ambiguas según la recomendación. La 17 debe revisar esos casos y decidir los retiros con el humano.

## Preguntas para el humano y recomendaciones

1. **¿Quién ejecuta los cambios de estado?** Reservarlos a monitorista y admin, incluidas las cancelaciones que hacía el editor en PHP.
2. **¿Qué ve el cliente?** Mantener las incidencias de sus viajes con el nuevo estado, en lectura. Reservar notas manuales y eventos internos a monitoreo. Alinear la respuesta con las preguntas de 9 y 10.
3. **¿Qué sigue vigente del formulario por despacho?** Concentrar la escritura en el tramo y conservar la consulta histórica. Validar antes del retiro los despachos sin tramo, confirmación de entrega, estatus y observaciones. Llevar fecha y origen/destino a la edición de programación.
4. **¿Cómo se cierra y se corrige?** Conservar avance de Bitácora, capturas parciales, advertencias y reapertura con motivo. Evitar modificar cerrados, activar eliminados o reactivar rutas ocultas. Cancelar el viaje si se cancela el último tramo no cancelado.
5. **¿Qué estado inicial tienen las importadas?** Abiertas, con procedencia explícita y sin altas ficticias. Separar el histórico por despacho de la cola de viajes y revisar volumen en staging. Permitir dar seguimiento y resolver después del cierre del tramo.
6. **¿Cómo corregir una incidencia equivocada?** Alta en tramo abierto y anulación motivada sin borrado físico. Excluir anuladas de la operación y conservar resueltas en el histórico.
7. **¿Cómo restaurar?** Mantener estados, agrupar por operación y restaurar únicamente ese conjunto. Mostrar «Requiere revisión» cuando falte evidencia histórica. Sin eliminación directa del cliente.
8. **¿Qué puede hacer cada parte en solicitudes?** Editor solicita pasado el día de captura, ambos roles cliente consultan las propias y solo admin revisa, aplica exactamente lo solicitado o rechaza con motivo. Sin forzar conflictos. Conservar canceladas históricas. Incluir el flujo cliente en la 13.
9. **¿Qué se puede aplicar y cómo se comprueban empalmes?** Mantener los diez campos PHP con vínculo único y tramo abierto. Validar al aplicar, reabrir y restaurar, incluido regreso requerido. Permitir extremos contiguos entre viajes. Revisar los casos sin horarios o sin identidad de operador suficiente.
10. **¿Se auditan detecciones y marcas personales?** Distinguirlas de cambios al catálogo y recuperar todo lo confirmado en la 17, cualquiera que sea la decisión de auditoría.

El tuteo de los mensajes es un supuesto de producto §7 (R31, R35, R37 y R39). Las decisiones de negocio y posibles retiros impiden una aprobación exclusivamente técnica.

## Verificación documental

- Formato aplicado y comprobación de formato en verde. Se verificó la correspondencia de R1 a R44 entre los tres documentos y los 132 pasos de TDD.
- `bash scripts/validate-feature-gates migracion-escritura-monitoreo spec_ready` terminó con código 1. El script comprueba primero que el frontmatter diga `status: approved` y se detiene ahí. No llega a comprobar la casilla mientras el documento está en borrador. Los cuatro archivos conservan `status: draft` y «Aprobado por humano» sigue sin marcar. La feature queda `pending` para el leader.

## Revisión 1 (leader, aplicada por OpenCode)

Puntos 2 y 3 de `progress/revision-cruzada-specs.md` (decisión del leader).
No se tocó nada más: el resto de la 13 y sus 9 preguntas quedan como están.

- **`bitacora_eventos`: columnas unificadas con pantalla-bitacora (24).**
  R6 decía «usuario de sesión, fecha y hora del servidor, acción, entidad,
  identificador»; ahora dice «instante del servidor, actor_id y actor_nombre
  de la sesión, acción, entidad, entidad_id» (más lo que ya tenía: cliente,
  viaje, tramo, antes, después, motivo y regla proponente). Design §5 lista las
  mismas columnas en el mismo orden que 24 Términos/R4 (`instante`,
  `actor_id`, `actor_nombre`, `accion`, `entidad`, `entidad_id`, más cliente,
  viaje, folio, tramo, antes, después, motivo y regla proponente).
- **13 crea `Toast` y `Casilla`.** Design §8 «Componentes» lo dice explícito
  (`Toast` de `toast` de Base UI y `Casilla` de `checkbox`, en
  `web/src/lib/ui/`; los reusan 18, 19 y 23 según
  `progress/pantallas-componentes.md`) y tasks R38 lo ata a la implementación.
  `Interruptor` (`switch`) sigue siendo de 19.
- **Spec 18 corregida en el mismo pase:** `Toast` y `Casilla` ahora dicen
  «de 13» (requirements R21, design «Reuso», tasks «Antes de R1»); el
  `Interruptor` del admin sigue diciendo «de 19», y la parte web de 18 sigue
  yendo después de 19 (dueña del `Interruptor`).
- **Lo de la 23:** nada que corregir. `mensajes-viaje` no nombra columnas de
  `bitacora_eventos` (usa nombres de acciones: `mensaje_enviado`,
  `aviso_operador_whatsapp`, y `regla_proponente` en `viaje_mensajes`), no usa
  `Casilla`, y su `Toast` ya decía «reusado de `migracion-escritura-monitoreo`»
  (requirements y design). Queda anotado aquí a pedido del leader.

## Revisión (cruzada API)

- Apliqué [orden de API](orden-api.md) y [revisión §§2–4 y 6–8](revision-cruzada-api.md). La 13 consume `EscrituraNativa` y `GET /api/v2/refresco` de la 11. Crea `UsuarioEditor`, `db/eventos.rs`, política por origen y acción, `db/recibos.rs`, versión opaca del viaje, `domain/horarios.rs`, `db/programacion.rs`, resolvedor de escritura y grabación de paridad. También entrega `Toast`, `Casilla`, `Campo` multilínea y formularios.
- Añadí pruebas de reintento autorizado, cabeceras, eventos atómicos, versiones, bloqueos y vínculos antes y después del cambio. La función de admin para solicitudes queda separada de las entradas del portal y de Excel.
- **Pendiente del humano.** P2–P4 y P7–P10 enlazan visibilidad, operaciones antiguas, uso de rutas, papelera, ventana y campos solicitables, folio, operador, horarios pasados o incompletos, regreso y alcance de auditoría. Cruzar especialmente con 15 P2–P6, 16 P2–P5 y 17 P6/P11. Las demás preguntas siguen abiertas.
- **Coordinación.** Al revisar, 15D §1 aún describía `UsuarioEditor` como nueva. La integración debe consumir la guarda de 13 según el reparto del leader.
- Formato y `--check` con salida 0. `validate-feature-gates` para `spec_ready` devolvió 1 al exigir `status: approved` antes de evaluar la casilla. Se conserva el borrador sin aprobación. Las pruebas descritas son tareas de implementación.

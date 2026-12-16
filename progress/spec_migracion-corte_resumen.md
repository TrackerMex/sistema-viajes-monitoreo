# Feature 17 · migracion-corte

Borrador del 2026-12-16. [[../specs/migracion-corte/requirements|37 requisitos EARS]] con 37 bloques TDD y 37 filas de trazabilidad pendientes. [[../specs/migracion-corte/design|Diseño]] §1 contiene la matriz, §3 los plazos, §§4–5 el ensayo y la carga final, §§6–7 la reversa y §8 los controles de cierre.

**Resultado del cotejo.** Los 84 ids del inventario coinciden exactamente en método, ruta, selector y asignación, sin duplicados. Son 45 de Bitácora y 39 del Planificador. Cuatro tienen equivalente en una feature terminada (salud y tres de autenticación), 65 siguen pendientes y hay 15 retiros propuestos, ninguno dado por aprobado. Las 190 fotografías, las pruebas de escritura, la página y los servicios externos simulados deben verificarse en la versión de corte. Un endpoint mixto requiere resolver también cualquier parte que deje de ofrecerse.

**Condición de vuelta.** Antes de abrir se exige ensayo completo con copia aislada y restauraciones verificadas. Se conserva MariaDB congelada. El script de reversa por implementar debe probar exportación, simulación, aplicación a otra copia y repetición sin duplicar nada. Reconciliar imágenes de PostgreSQL, cambios transaccionales, recibos, eventos y efectos remotos. El detector puede haber escrito incluso sin tráfico. Sin evidencia de continuidad para cada cambio o si hay riesgo de pérdida se mantienen cerrados ambos escritores. No se ejecutó un ensayo ni se cambió producción al redactar la spec.

## Dependencias y comprobaciones cruzadas

- **1–5 y 22.** Salud, importador, inventario, identidad y RLS, consultas y esquema real. Corrida final completa antes de añadir FK externas. Exigir las 29 tablas, conteos normalizados y huellas con JSON. El reporte actual expone el resultado conjunto, la 17 debe conservar ambas sumas. Revisar omisiones y fechas aun con código 0. Última sincronización heredada de Clerk y segunda pasada sin cambios. Validar vínculos, decisiones de rol y contingencia de acceso.
- **6–10.** Reusar las pantallas existentes para las pruebas de apertura. Sin nueva interfaz.
- **11.** Instala la capacidad de fase, guarda y consulta de refresco. Verificar permisos, proxy, separación de servidor y refresco, parada del programador, reintentos, sincronización de Clerk y uso de la limpieza histórica de Sheets.
- **12, 13, 14, 15, 16 y 23.** Todas las specs consultadas usan la capacidad común en PostgreSQL. Exigir comprobación por réplica y dentro de cada operación. En la 12 verificar también el detector al cambiar de fase, en la 14 los comandos nativos y efectos pendientes de Clerk, en la 16 la inspección y la vista previa, en la 23 la publicación desde reglas si se despliega. La 23 es posterior según stack. El borrador de la 15 confirma la fase y cinco propuestas de retiro. La 14 deja fuera la gestión insegura de usuarios del Planificador y sigue pendiente su retiro explícito.
- **21.** Recibe evidencia de la congelación, cobertura de endpoints y estabilidad. El cierre de la vuelta no autoriza limpieza.
- **Fuera del repositorio.** Los responsables externos de ambos PHP y del hosting deben bloquear entradas, DDL, tareas y efectos externos, acreditar la vuelta segura y probar que pueden conectar a una copia conciliada. Bloquear solo métodos de escritura HTTP dejaría vías abiertas.

## Huecos de API

La 5 cubre las lecturas de viajes, detalle, despachos, seguimiento, unidades, origen y destino y KPI de hoy. Salud y sesión vienen de 1 y 4. La 11 expone fase y último refresco para todos los roles por `GET /api/v2/refresco`. La 13 aporta los eventos y la papelera. El drenaje, las sumas, las decisiones y la recuperación requieren CLI y acta restringida en la 17. No se proponen endpoints públicos de despliegue.

## Preguntas para el humano y recomendaciones

1. **¿Cuándo?** Segundo domingo posterior al ensayo aprobado a las 02:00 de Ciudad de México si se confirma baja actividad y cobertura. Fijar fecha concreta antes del aviso.
2. **¿Quién decide?** Responsable de operación y suplente designados por el humano con conformidad de despliegue. Ambos equipos pueden frenar. Sin autorización se mantiene la pausa.
3. **¿A quién y cómo avisar?** A monitoreo y clientes por canales habituales 48 h antes, al inicio, ante cambios y al reanudar. Validar texto de P3 y responsable de cotejar una sola vez los pendientes de la pausa. El tuteo es supuesto de producto §7.
4. **¿Qué tiempos se aceptan?** Decidir a T+30, abrir a más tardar a T+40 y observar 60 min. Desde una falla, cinco minutos para decidir dentro de 30 para recuperar. Cero pérdidas de operaciones confirmadas. Reprogramar si el ensayo no cumple.
5. **¿Qué retiros del inventario y portal se aprueban?** Recomiendo resolver individualmente 48, 51, 55, 56 y 57 (usuarios, aviso 410 y diagnósticos) y 47, 50, 52, 69 y 71 (clientes, logística, duplicación y edición). Probar las sustituciones y confirmar consumidores antes de retirar.
6. **¿Qué queda del seguimiento anterior?** Retirar 39, 41 y el contrato en bloque de 42 al demostrar cobertura por tramo, conservar el histórico y resolver campos, solicitudes y despachos ambiguos.
7. **¿Qué se mantiene de Sheets?** Retirar 9 y 28, usar Excel local de admin y detener tareas históricas con la 11. Sin exportación automática salvo necesidad aprobada y ensayada.
8. **¿Se mantiene Make?** Retirar el envío desde el navegador y revocar el receptor. Si el aviso es indispensable, exigir alcance, costo, datos y entrega autenticada posterior a la confirmación antes de cortar.
9. **¿Quién consulta PHP congelado?** Solo personal interno autorizado con consultas aisladas y fecha de congelación visible. Cerrar el acceso público si no se garantiza aislamiento.
10. **¿Cómo conservar lo exclusivo y quién lo custodia?** Originales y bitácora recuperables, protección síncrona de confirmaciones, copia cifrada, acceso auditado y continuidad verificada. Acordar responsable, plazo y costo.
11. **¿Quién revisa excepciones?** Operación con el dueño de datos antes de T y en la carga final. Posponer si hay un viaje activo sin solución.
12. **¿Cómo volver sin debilitar accesos?** Revisión por cuenta con el responsable de accesos, sin recuperar permisos revocados ni contraseñas antiguas. Mantener bloqueado el retorno inseguro y recuperar la app nueva si falta equivalencia. Custodiar vínculos históricos antes de validar FK.

## Validación del borrador

Formato aplicado y comprobado, ambas salidas 0. Verificados 37 ids continuos, 111 pasos TDD, aprobación sin marcar y correspondencia de la matriz completa con el inventario. El gate spec_ready terminó con salida 1 por la aprobación pendiente. El script exige primero status: approved en requirements.md y sale antes de leer la casilla. Con los cuatro documentos en status: draft no puede fallar exclusivamente por la casilla. No se alteró el gate ni feature_list.json.

## Revisión (cruzada API)

- Apliqué [orden de API](orden-api.md) y [revisión §§2–4 y 6–8](revision-cruzada-api.md). La 17 consume la fase de 11, conserva `GET /api/v2/refresco` y asume el bloqueo exclusivo en ambos sentidos. El retiro del despliegue en convivencia de 11 R28 termina al congelar. Desde entonces se usa la reversa de 17.
- Amplié los ensayos de SIGTERM y conciliación de Clerk, salida distinta de cero incluido 5, `clerk importar` y reintentos, activación del detector con primera alta inmediata y dos réplicas, invalidación por fase y conservación de marcas incluso sin evento. La 13 aporta diagnóstico de programación y vínculos.
- Corregí la referencia a 13 P7 en 65–66 y distinguí cancelación, anulación y casos mixtos. El acta exige una resolución por id. Los siete equivalentes de 5 requieren prueba de la candidata. Se conservan las 84 filas y los 15 retiros **propuestos**.
- **Pendiente del humano.** P5–P8, P10 y P11 remiten a las preguntas de 11, 13, 14, 15 y 16 sobre retiros, históricos, Sheets, Make, excepciones de programación y recuperación. Siguen pendientes los responsables, plazos, avisos, consulta de PHP y contingencia de acceso. Nada autoriza una ventana real.
- **Coordinación.** Al revisar, 11D §6 todavía describía bloqueo de fila y no enumeraba `clerk importar`. Antes de integrar, contrastar con el bloqueo asesor compartido y el rechazo de todos los comandos heredados de la revisión §3. La 17 exige ambas comprobaciones.
- Formato y `--check` con salida 0. `validate-feature-gates` para `spec_ready` devolvió 1 al exigir `status: approved` antes de evaluar la casilla. Se conserva el borrador sin aprobación. Las pruebas descritas son tareas de implementación.

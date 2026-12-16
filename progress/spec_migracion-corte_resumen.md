# Feature 17 · migracion-corte

Borrador del 2026-12-16. [[../specs/migracion-corte/requirements|37 requisitos EARS]] con 37 bloques TDD y 37 filas de trazabilidad pendientes. [[../specs/migracion-corte/design|Diseño]] §1 contiene la matriz, §3 los plazos, §§4–5 el ensayo y la carga final, §§6–7 la reversa y §8 los controles de cierre.

**Resultado del cotejo.** Los 84 ids del inventario coinciden exactamente en método, ruta, selector y asignación, sin duplicados. Son 45 de Bitácora y 39 del Planificador. Cuatro tienen equivalente en una feature terminada (salud y tres de autenticación), 65 siguen pendientes y hay 15 retiros con verificación y aprobación individual exigidas por N49. Las 190 fotografías, las pruebas de escritura, la página y los servicios externos simulados deben verificarse en la versión de corte. Un endpoint mixto requiere resolver también cualquier parte que deje de ofrecerse.

**Condición de vuelta.** Antes de abrir se exige ensayo completo con copia aislada y restauraciones verificadas. Se conserva MariaDB congelada. El script de reversa por implementar debe probar exportación, simulación, aplicación a otra copia y repetición sin duplicar nada. Reconciliar imágenes de PostgreSQL, cambios transaccionales, recibos, eventos y efectos remotos. El detector puede haber escrito incluso sin tráfico. Sin evidencia de continuidad para cada cambio o si hay riesgo de pérdida se mantienen cerrados ambos escritores. No se ejecutó un ensayo ni se cambió producción al redactar la spec.

## Dependencias y comprobaciones cruzadas

- **1–5 y 22.** Salud, importador, inventario, identidad y RLS, consultas y esquema real. Corrida final completa antes de añadir FK externas. Exigir las 29 tablas, conteos normalizados y huellas con JSON. El reporte actual expone el resultado conjunto, la 17 debe conservar ambas sumas. Revisar omisiones y fechas aun con código 0. Última sincronización heredada de Clerk y segunda pasada sin cambios. Validar vínculos, decisiones de rol y contingencia de acceso.
- **6–10.** Reusar las pantallas existentes para las pruebas de apertura. Sin nueva interfaz.
- **11.** Instala la capacidad de fase, guarda y consulta de refresco. Verificar permisos, proxy, separación de servidor y refresco, parada del programador, reintentos, sincronización de Clerk y uso de la limpieza histórica de Sheets.
- **12, 13, 14, 15, 16 y 23.** Todas las specs consultadas usan la capacidad común en PostgreSQL. Exigir comprobación por réplica y dentro de cada operación. En la 12 verificar también el detector al cambiar de fase, en la 14 los comandos nativos y efectos pendientes de Clerk, en la 16 la inspección y la vista previa, en la 23 la publicación desde reglas si se despliega. La 23 es posterior según stack. La 15 sustituye cinco flujos y la 17 acredita por separado los retiros, incluidos los usuarios del Planificador fuera de la 14.
- **21.** Recibe evidencia de la congelación, cobertura de endpoints y estabilidad. El cierre de la vuelta no autoriza limpieza.
- **Fuera del repositorio.** Los responsables externos de ambos PHP y del hosting deben bloquear entradas, DDL, tareas y efectos externos, acreditar la vuelta segura y probar que pueden conectar a una copia conciliada. Bloquear solo métodos de escritura HTTP dejaría vías abiertas.

## Huecos de API

La 5 cubre las lecturas de viajes, detalle, despachos, seguimiento, unidades, origen y destino y KPI de hoy. Salud y sesión vienen de 1 y 4. La 11 expone fase y último refresco para todos los roles por `GET /api/v2/fase`. La 13 aporta los eventos y la papelera. El drenaje, las sumas, las decisiones y la recuperación requieren CLI y acta restringida en la 17. No se proponen endpoints públicos de despliegue.

## Decisiones (2026-12-16)

- N45–N48 fijan el segundo domingo tras el ensayo aprobado a las 02:00 CDMX, con baja actividad. Titular o suplente decide con conformidad técnica, cualquiera puede frenar y el silencio conserva la pausa. Avisos desde T−48 h, seguimiento de pendientes por folio y límites de 30/40/60/30 minutos.
- N49–N54 exigen evidencia individual de cada sustitución, histórico de seguimiento de consulta, retiro de Sheets y Make, PHP aislado para personal autorizado y recuperación íntegra en PostgreSQL con copia cifrada auditada. Se incorporaron los diagnósticos compartidos de programación, incidencias, solicitudes y papelera. N62 cubre respaldos y Sentry con datos mínimos.
- La 11 aporta `GET /api/v2/fase`, `useFase()`, `EscrituraNativa`, `db::fase::confirmar_escritura` y `tracker_servicio`. La 17 usa exclusivamente `tracker_cambiar_fase` con bloqueo exclusivo. Códigos 1, 4 y 5 de importación y Clerk frenan el avance. Se comprueba el cambio de siete a cinco tablas con borrado físico. Detener solo `refresco` en T, mantenerlo detenido al volver hasta conciliar y retirarlo al cerrar en la app nueva.
- **Dato pendiente antes del despliegue** · dominio y DNS, acceso remoto restringido y verificado a Hostinger, fecha concreta y nombres de responsables y suplentes. Hasta entonces, ensayo aislado. La 20 requiere proveedor GPS antes de activar el adaptador. No se ejecutó ningún corte ni se dio por verificado un retiro.

## Validación del borrador

Formato aplicado y comprobado, ambas salidas 0. Verificados 37 ids continuos, 111 pasos TDD, aprobación sin marcar y correspondencia de la matriz completa con el inventario. El gate spec_ready terminó con salida 1 por la aprobación pendiente. El script exige primero status: approved en requirements.md y sale antes de leer la casilla. Con los cuatro documentos en status: draft no puede fallar exclusivamente por la casilla. No se alteró el gate ni feature_list.json.

## Revisión (cruzada API)

- Apliqué [orden de API](orden-api.md) y [revisión §§2–4 y 6–8](revision-cruzada-api.md). La 17 consume la fase de 11, conserva `GET /api/v2/fase` y asume el bloqueo exclusivo en ambos sentidos. El retiro del despliegue en convivencia de 11 R28 termina al congelar. Desde entonces se usa la reversa de 17.
- Amplié los ensayos de SIGTERM y conciliación de Clerk, salida distinta de cero incluido 5, `clerk importar` y reintentos, activación del detector con primera alta inmediata y dos réplicas, invalidación por fase y conservación de marcas incluso sin evento. La 13 aporta diagnóstico de programación y vínculos.
- Corregí la referencia a 13 P7 en 65–66 y distinguí cancelación, anulación y casos mixtos. El acta exige una resolución por id. Los siete equivalentes de 5 requieren prueba de la candidata. Se conservan las 84 filas y los 15 retiros **propuestos**.
- Los criterios de retiro y custodia quedaron fijados en las decisiones del 2026-12-16. La evidencia real corresponde al ensayo y a la ventana.
- **Coordinación.** Se incorporó el protocolo definitivo de 11 §§6, 7, 11 y 15, incluidos ambos comandos de Clerk.
- Formato y `--check` con salida 0. `validate-feature-gates` para `spec_ready` devolvió 1 al exigir `status: approved` antes de evaluar la casilla. Se conserva el borrador sin aprobación. Las pruebas descritas son tareas de implementación.

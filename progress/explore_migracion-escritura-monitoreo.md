# explore: migracion-escritura-monitoreo (13)

Fecha: 2026-12-16

## 1. Mapa de escrituras (26 entradas de `docs/api-legacy.md` y requisitos de la 13)

### Endpoints PHP asignados a la 13

| Endpoint PHP (archivo:línea) | Tablas y columnas que escribe en PHP | Validación y respuesta PHP | R de la 13 | Notas de v2 |
|---|---|---|---|---|
| `POST bitacora:src/api/viajes.php?action=actualizar_tramo` (`:1009`) | `viaje_tramos` (`*_real`, `vacio_real`, `regreso_origen_real`, `operador_monitoreo`, `estado`), `viajes.estado` | Valida orden básico de reales; devuelve JSON con tramo (con `GEO` anterior por bug) | R10, R11, R14 | `PATCH /api/v2/viajes/{id}/tramos/{tramo_id}/seguimiento` |
| `PUT planificador:src/api/viajes.php?action=actualizar_tramo` (`:1602`) | `viaje_tramos` (mezcla programados, texto y reales si `admin`) | Restringe reales a `admin`; no sincroniza `viajes.estado` | R10, R11, R14 | Programación pasa a la 15; reales solo monitoreo aquí |
| `POST bitacora:src/api/viajes.php?action=completar_tramo` (`:1109`) | `viaje_tramos.estado`, `viajes.estado` | Activa siguiente pendiente; admite cerrados y eliminados | R13, R14 | `PUT .../tramos/{tramo_id}/estado` |
| `PUT planificador:src/api/viajes.php?action=completar_tramo` (`:1483`) | `viaje_tramos.estado`, `tramos_catalogo.veces_usada` | Rechaza cerrados; incrementa catálogo y puede reactivar ocultas | R13, R14 | Guardas de P + un uso en primer cierre efectivo |
| `POST bitacora:src/api/viajes.php?action=guardar_gps` (`:965`) | `viaje_tramos` (`gps_estado`, `gps_timestamp`) | Serializa JSON con hora de base; vacío guarda `[]` | R12 | `PUT .../tramos/{tramo_id}/gps` |
| `PUT planificador:src/api/viajes.php?action=guardar_gps` (`:1747`) | `viaje_tramos` (`gps_estado`, `gps_timestamp`) | Exige valor, acepta texto libre y hora del cliente | R12 | Validación estricta de 6 claves + hora del servidor |
| `POST bitacora:src/api/viajes.php?action=agregar_incidencia` (`:854`) | `viaje_incidencias` | Impide alta en cerrados; guarda autor; severidad inválida → `media` | R18 | `POST .../tramos/{tramo_id}/incidencias` |
| `POST planificador:src/api/viajes.php?action=agregar_incidencia` (`:1810`) | `viaje_incidencias` | Acepta cerrados; omite autor; rechaza severidad inválida | R18 | Conserva cierre y autor de B, rechazo de P |
| `POST bitacora:src/api/viajes.php?action=eliminar_incidencia` (`:924`) | `viaje_incidencias` (`DELETE` físico) | Comprueba tramo | R20 | Sustituido por `POST /incidencias/{origen}/{id}/anulaciones` con motivo |
| `DELETE planificador:src/api/viajes.php?action=eliminar_incidencia` (`:1905`) | `viaje_incidencias` (`DELETE` físico) | Comprueba viaje | R20 | Sin borrado físico en v2 |
| `POST bitacora:src/despachos/cambiar_estado_viaje.php` (`:118-174`) | `viajes.estado`, `viaje_tramos.estado` | Conserva completados; 409 si todos completados | R14, R15 | `PUT /api/v2/viajes/{id}/estado` (solo monitoreo) |
| `DELETE planificador:src/api/viajes.php?action=eliminar_tramo` (`:1947`) | `viaje_tramos.estado='cancelado'` | Cancela incluso completados con reales | R13, R14 | Cubierto por cambio de estado en monitoreo |
| `DELETE planificador:src/api/viajes.php?action=eliminar_viaje` (`:1996`) | `viajes.estado='cancelado'`, `viaje_tramos.estado='cancelado'` | Pierde estado de tramos ya hechos | R14, R15 | Cubierto por `PUT .../estado` en monitoreo |
| `POST bitacora:src/despachos/reabrir_viaje.php` (`:83-296`) | `viajes.estado`, `viaje_tramos.estado`, `viaje_reaperturas` | Solo `admin`; motivo y selección de tramos | R16 | `POST /api/v2/viajes/{id}/reaperturas` (todo monitoreo) |
| `DELETE planificador:src/api/viajes.php?action=eliminar_despacho` (`:2802`) | `despachos.eliminado_at`, `viaje_tramos.eliminado_at`, `viajes.eliminado_at` | Borrado lógico desde Planificador sin ventana | R22 | Sustituido por papelera de monitoreo (`POST .../papelera`) |
| `DELETE planificador:src/api/viajes.php?action=eliminar_registro` (`:2951`) | `despachos.eliminado_at`, `viaje_tramos.eliminado_at`, `viajes.eliminado_at` | Borra grupo por cliente, unidad y folio | R22 | Sustituido por papelera de monitoreo |
| `POST planificador:src/api/viajes.php?action=crear_solicitud_edicion` (`:2305`) | `solicitudes_edicion_tramo` | Ventana de edición y campos del despacho | R25 | `POST /api/v2/despachos/{id}/solicitudes-edicion` |
| `POST bitacora:src/api/viajes.php?action=cambiar_estado_solicitud_edicion` (`:771`) | `solicitudes_edicion_tramo` | Solo `admin`; pasa a `en_revision` o `rechazada` | R27 | `PUT /api/v2/solicitudes-edicion/{id}/estado` |
| `POST bitacora:src/api/viajes.php?action=aplicar_solicitud_edicion` (`:548`) | `solicitudes_edicion_tramo`, `despachos`, `viaje_tramos`, `viajes` | Solo `admin`; puede reemplazar valores y forzar conflictos | R28, R29 | `POST /api/v2/solicitudes-edicion/{id}/aplicaciones` |
| `POST bitacora:src/seguimiento/guardar_seguimiento.php` (`:58-500`) | `seguimiento_despacho`, `seguimiento_incidencias`, `viaje_tramos` | Upsert por folio/económico/fecha; reemplaza incidencias | R10, R12, R17–R20 | Sustituido por operaciones por tramo; la 17 verifica retiro |
| `POST bitacora:src/seguimiento/actualizar_fecha_programada.php` (`:67-112`) | `seguimiento_despacho.fecha_programada` | Mueve fecha en seguimiento | **Sin endpoint en 13** (retiro en 17) | R25–R29 cubren cambio por portal o solicitud |
| `POST bitacora:src/origen_destino/actualizar_origen_destino.php` (`:69-115`) | `despacho_origen_destino` | Modifica fila por folio/económico/día | **Sin endpoint en 13** (retiro en 17) | R25–R29 cubren cambio por portal o solicitud |

*(Además, las 4 lecturas de la tabla: `contar_solicitudes_edicion`, `listar_solicitudes_edicion` B y P, y `obtener_papelera.php` quedan cubiertas en R21, R23 y R26).*

### Requisitos de la 13 sin endpoint PHP equivalente (nuevos en v2)

- **R6–R7:** `bitacora_eventos`, recibos `Idempotency-Key` y `version` opaca (`If-Match`).
- **R8:** `POST /api/v2/viajes/{id}/notas` (notas manuales inmutables en `bitacora_eventos`).
- **R19:** `PUT /api/v2/incidencias/{origen}/{incidencia_id}/estado` (`abierta → en_seguimiento → resuelta`).
- **R24:** `POST /api/v2/papelera/{operacion}/restauraciones` (restauración reversible de papelera).

## 2. Paridad de escrituras (`scripts/grabar-fixtures.mjs` y `compose.fixtures.yml`)

- **Estado actual en `scripts/grabar-fixtures.mjs`:**
  - `restaurar()` carga `01_schema.sql`, `02_seed.sql`, `planificador.sql` y `escenario.sql` en `bitacora_fixtures` con reloj fijo en `FECHA_ANCLA` (`2026-12-11 12:00:00 -06:00`).
  - Ya soporta `tipo: "lectura-con-escritura"`: llama a `restaurar()` antes de cada caso, calcula `sumas()` antes/después y guarda `foto.efectos = cambiadas(antes, sumas())`.
  - **Qué falta:** hoy `endpoint.tipo === "escritura"` lanza `throw new Error("${endpoint.id}: tipo escritura no se graba")`.
- **Propuesta de extensión para grabar escrituras:**
  1. Admitir `tipo: "escritura"` en `grabar-fixtures.mjs`, ejecutando `restaurar()` antes de **cada caso** (aislamiento total entre casos, igual que `lectura-con-escritura`).
  2. Permitir en cada caso de `casos.json`:
     - `solicitud`: `metodo`, `consulta`, `cuerpo` (JSON o form) y `usuario`;
     - `tablas_estado` (lista de tablas y consultas/filtros clave, p. ej. `viaje_tramos WHERE id = 12`, `viajes WHERE id = 5`, `viaje_incidencias`, `solicitudes_edicion_tramo`): el grabador toma una **instantánea de filas antes y después** (normalizando timestamps con `<hora-php>` / `FECHA_ANCLA` si usa `NOW()`) y la guarda en `foto.estado_final` junto a `foto.efectos` y `foto.respuesta`.
  3. En la prueba de paridad en Rust (`api/tests/escritura_paridad.rs`): por cada caso, importar el escenario limpio, ejecutar la petición equivalente contra `/api/v2`, y comparar tanto la respuesta normalizada como las **filas finales** en PostgreSQL (documentando las diferencias intencionales en `docs/api-v2.md`, p. ej. anulación de incidencia en vez de `DELETE` físico o rechazo de cliente en columnas de monitoreo).

## 3. Datos del escenario (`api/tests/fixtures/paridad/escenario.sql`)

Al revisar `escenario.sql` ya existen filas muy útiles para la 13:
- **Reales y GPS:** Viaje `5` (`en_curso`, cliente 2) con tramo `12` (`en_curso`, tiene reales de patio/carga/salida y GPS) y tramo `13` (`pendiente`, sin reales ni despacho). Viaje `6` (`planificado`, cliente 2) multi-día (`@hoy` a `@manana`) con un tramo cancelado y otro en papelera.
- **Papelera:** Viajes `7` (cliente 2, borrado por `admin`) y `8` (cliente 1, borrado sin actor) en papelera.
- **Incidencias:** `seguimiento_incidencias` 1 y 2; conviene verificar que haya al menos una `viaje_incidencias` en un tramo abierto de cliente 2 y otra en cliente 1 para probar `agregar_incidencia`, `eliminar_incidencia`/anulación y transiciones `abierta → en_seguimiento → resuelta`.
- **Solicitudes de edición:** 9 filas en `solicitudes_edicion_tramo` (`1`–`4` `pendiente`, `5`–`6` `en_revision`, `7` `aplicada`, `8` `rechazada`, `9` `cancelada`).
- **Hueco / refuerzo recomendado en el escenario (solo datos de seed/inventados):**
  - Un viaje `completado` del cliente 2 con 2 tramos `completado` (para probar `reabrir_viaje.php` sobre uno o varios tramos) y un viaje `cancelado` con reales previos (para probar reapertura a `en_curso`).
  - Un tramo `pendiente` con `requiere_regreso_origen = 1` y horarios completos en cliente 2 (para probar `completar_tramo` + regreso + empalme en `aplicar_solicitud_edicion` / `reabrir`).
  - Un despacho ambiguo o sin vínculo único para probar que `aplicar_solicitud_edicion` y papelera detectan ambigüedad con `409`.

## 4. Riesgos y propuestas para el implementer

1. **Dependencia de `11` (`migracion-convivencia-lectura`) y `5` (`migracion-lectura-viajes`):** la 13 es la dueña de `bitacora_eventos`, `Idempotency-Key` y `version` del viaje, pero **reutiliza** `EscrituraNativa`, `AppError::SoloLectura` y `db::fase::confirmar_escritura` de la 11. **Propuesta:** implementar sobre `main` con 5 y 11 ya mergeadas (`progress/orden-api.md`: `5 → 11 → 13`).
2. **Permisos de `tracker_app` en `api/tests/auth_rls.rs`:** la 13 concede `INSERT`/`UPDATE` a `tracker_app` en tablas operativas y crea `bitacora_eventos`, recibos, estado nativo de incidencias y funciones `SECURITY DEFINER` para aplicar solicitudes. **Propuesta:** actualizar las listas explícitas de privilegios y políticas RLS en `auth_rls.rs` en el mismo commit de la migración.
3. **Diferencia entre `DELETE` físico en PHP y anulación/papelera en v2 en paridad:** al comparar filas finales contra `grabar-fixtures`, `eliminar_incidencia` borra en MariaDB mientras v2 anula. **Propuesta:** transformar la fotografía esperada en `escritura_paridad.rs` para las diferencias intencionales declaradas, igual que `lectura_paridad.rs` (5 R23).
4. **Aislamiento de casos en `grabar-fixtures --verificar`:** si un caso de escritura en `casos.json` no llama a `restaurar()`, contamina el siguiente. **Propuesta:** exigir `restaurar()` por cada caso de tipo `"escritura"` en `grabar-fixtures.mjs`.

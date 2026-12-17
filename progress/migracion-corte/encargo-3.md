# Encargo: inventario, paridad y datos operativos (17, parte 3)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. No haces commit.

## Qué construyes y pruebas en local

- **`api/tests/corte_inventario.rs` (R1, R2):**
  - Coteja los ids completos de `docs/api-legacy.md` (hoy 84: 45 de Bitácora + 39 del Planificador) contra la matriz de equivalencias en `docs/corte/matriz-equivalencias.md` y contra `feature_list.json`, **calculando los conteos al vuelo** (portados, pendientes y fotografías), sin cifras fijas (`17-C1`, `17-C4`).
  - Verifica que no haya duplicados, faltantes ni sobrantes, que toda feature no desplegada en la candidata quede como «ausencia registrada» (`17-C6`), y que ninguno de los 15 retiros por verificar (incluidos 9, 28, 39, 41, 42, 47, 48, 50, 51, 52, 55, 56, 57, 69, 71) quede aprobado por una referencia genérica al número de feature sin evidencia individual, fecha, alcance, motivo y responsable.
- **`api/tests/corte_equivalencia.rs` (R3, R4, R6, R7):**
  - Integra la verificación de paridad (`api/tests/fixtures/paridad/casos.json`, hoy 35 endpoints / 191 JSON, y `api/tests/fixtures/escrituras/`, 22 archivos) y aislamiento por rol/cliente/segundo factor (`R4`), incluyendo la regla de oro (`*_real`, `vacio_real`, `gps_*`, `operador_monitoreo`, incidencias prohibidos para cliente).
  - Verifica ausencia de llamadas o tareas activas hacia Google Sheets (`R6`: 9, 28, 55 y reemplazo por XLSX local de admin en `16`) y hacia Make (`R7`: cero envíos desde navegador/servidor y deduplicación en caso de reemplazo autenticado).
- **`api/tests/corte_datos_operativos.rs` (R5):**
  - Diagnóstico de solo lectura sobre los datos operativos usando `api/src/domain/horarios.rs`, `api/src/db/programacion.rs` y `api/src/db/vinculos.rs` (sin mutar): cuenta y relaciona despachos sin tramo único, ediciones por atender, eliminaciones sin estado recuperable, incidencias heredadas abiertas, empalmes de unidad/operador, vecinos históricos incompletos, folios duplicados por cliente fuera de papelera y campos exclusivos de seguimiento.
- **`docs/corte/matriz-equivalencias.md`:** matriz viva actualizada de los 84 ids con su estado calculable y enlace de resolución por id completo.

## Pruebas exigidas por requisito (TDD: roja primero)

- **R1** (`api/tests/corte_inventario.rs::r1_inventario_84_ids_sin_duplicados_ni_faltantes`): falla si se quita un selector de cuerpo, se repite un id o se altera una huella/método entre `docs/api-legacy.md` y la matriz.
- **R2** (`api/tests/corte_inventario.rs::r2_retiros_y_equivalencias_con_evidencia_individual`): falla si hay una spec sin ruta implementada marcada como lista, un retiro sin fecha/motivo/resolución individual, 39/41/42/48/51/55/56/57/47/50/52/69/71 sin evidencia propia, o si una lectura cuyo acceso PHP se cierra tras verificar su equivalente no queda registrada como portada en la matriz.
- **R3** (`api/tests/corte_equivalencia.rs::r3_paridad_lecturas_escrituras_y_efectos`): falla si cambia estado HTTP, orden, valores o estado final persistido respecto al escenario de paridad de `docs/verification.md` (`2026-12-11 12:00 -06:00`), salvo diferencias documentadas en `docs/api-v2.md`.
- **R4** (`api/tests/corte_equivalencia.rs::r4_aislamiento_roles_clientes_y_regla_de_oro`): falla si cruza dos clientes, permite acceso con alcance revocado o usuario sin clientes, omite segundo factor en monitoreo o deja que cliente escriba columnas reales/incidencias o que monitoreo cree viajes manualmente.
- **R5** (`api/tests/corte_datos_operativos.rs::r5_diagnostico_operativo_y_bloqueo_sin_destino`): falla si asocia solo por folio, da por libre un vecino incompleto/sin operador, omite incidencias importadas abiertas o deja pasar una operación sin destino aprobado.
- **R6** (`api/tests/corte_equivalencia.rs::r6_retiro_google_sheets_y_reemplazo_xlsx`): falla si queda activo el ajuste de fecha (9), descarga (28), aviso 410 (55) o exportación automática a Sheets.
- **R7** (`api/tests/corte_equivalencia.rs::r7_retiro_make_navegador_y_deduplicacion`): falla si queda envío a Make desde el navegador o si un reemplazo de servidor envía antes del commit o sin deduplicación.

## Piezas reutilizables y trampas

- Reusa `api/tests/legacy_inventario.rs`, `api/tests/legacy_fotografias.rs`, `api/tests/legacy_grabacion.rs`, `api/tests/lectura_paridad.rs`, `api/tests/lectura_aislamiento.rs`, `api/tests/monitoreo_paridad.rs`, `api/src/domain/horarios.rs`, `api/src/db/programacion.rs` y `api/src/db/vinculos.rs`.
- **Trampas (`17-C1`, `17-C4`):** no pongas «4 portados / 65 pendientes» ni «190 fotografías» fijos en la matriz ni en los asserts; `casos.json` tiene 35 endpoints y 191 archivos JSON de caso en `api/tests/fixtures/paridad/`.
- **Qué espera datos externos:** verificación en producción de la revocación del receptor Make y cese del Apps Script en Google Sheets, y revisión de excepciones reales de datos con operación antes de T.

Informe: `progress/migracion-corte/informe-3.md`.

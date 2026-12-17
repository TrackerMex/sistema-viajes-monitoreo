# Informe 1c — aplicar el lote y diagnósticos en CSV (tracker-oc3, R16 y R27)

Origen: `encargo-1c-oc3.md`. Sin commit. Base `tracker_dev_16_oc3` en
127.0.0.1:5433; corridas con `CARGO_TARGET_DIR=api/target/oc3`,
`CARGO_BUILD_JOBS=3` y `--test-threads=1`. La lectura del XLSX, la vista
previa (R14) y la revalidación al confirmar (R15) son del otro agente: no
se tocaron sus archivos salvo mis líneas en los `mod.rs` y en
`routes/importaciones.rs` (el handler de errores CSV).

## Qué quedó construido

- **Firma publicada primero.** `progress/migracion-importar-informes/firma-aplicar.md`
  quedó escrita antes de implementar: `aplicar(tx, usuario, lote_id, &Revision)`
  en `api/src/casos/importaciones/aplicar.rs`, sin abrir ni confirmar la
  transacción, y devuelve `TotalesDeAplicacion { viajes_creados,
  viajes_afectados, tramos_creados, lote_importado }`.
- **Aplicar el lote (R16)** en `api/src/db/importaciones_alta.rs` (las
  llamadas a las funciones restringidas `tracker_imp_*` de la 0017) y
  `api/src/casos/importaciones/aplicar.rs` (la orquesta):
  - Exige rol admin en la sesión y en la base (`tracker_rol_actual`), y
    confirma la escritura nativa dentro de la transacción (503
    `solo_lectura` si está apagada, 403 si el rol cambió a media
    transacción aunque el token diga admin).
  - Crea las unidades auxiliares de la revisión con
    `tracker_imp_crear_unidad` (la ficha de una existente no se toca; si
    el viaje pide otro operador que el de la unidad, 400 sin aplicar).
  - Viaje nuevo con `tracker_imp_insertar_viaje` («Importado desde
    Excel», autor de la sesión, `planificado`) o ampliación de fechas con
    `tracker_imp_actualizar_fechas`; tramos solo con columnas programadas
    en `pendiente`; un despacho por tramo con
    `tracker_imp_insertar_despacho` (sin `planificador_creado_at`: no
    nace aviso de planificación del cliente); ningún real ni GPS sale del
    archivo y el real ya capturado de un tramo existente no cambia.
  - Firma de ruta con `tracker_imp_registrar_ruta` y la etiqueta del PHP
    (ruta o firma con barras, 86 caracteres y 8 hex de SHA-1; se agregó
    `sha1 = "=0.11.0"` directo, ya estaba en el lock como transitiva):
    registrar no suma usos de la ruta.
  - Eventos en la misma transacción: `unidad_creada`, `viaje_creado`,
    `tramo_creado`, `despacho_creado`, `ruta_agregada`/`ruta_cambiada` y
    `lote_importado` al cerrar con `tracker_imp_cerrar_lote` (el lote
    importado nuevo y la vista consumida por `vista_id`).
- **CSV de diagnósticos (R27).** `GET /api/v2/importaciones/lotes/{id}/errores.csv`
  dejó de ser provisional: solo `admin` (extractor y caso lo exigen) y
  solo lotes propios (la RLS `lote_propio`/`diagnostico_propio` lo corta
  también con SQL directo; ajeno e inexistente dan el mismo 404).
  Columnas `hoja,fila,campo,gravedad,mensaje,correccion`, en el orden de
  la vista (hoja, fila, columna, código), UTF-8 con CRLF, cada campo
  entrecomillado con las comillas duplicadas y las fórmulas neutralizadas
  reutilizando las utilidades del CSV de informes (ahora compartidas como
  `pdf::generar_csv_campos`). Sin valores de las celdas: los diagnósticos
  guardados nunca los traen.

## Pruebas (rojas primero)

`api/tests/importaciones_alta.rs` (6) y
`api/tests/importaciones_diagnosticos.rs` (2), contra
`tracker_dev_16_oc3`:

- `r16_aplicar_crea_unidad_viajes_tramos_despachos_y_eventos`: totales,
  unidad auxiliar, viaje nuevo y ampliado, tramos sin reales, despachos
  sin planificador, firma sin usos, los seis eventos y el lote cerrado.
- `r16_aplicar_choque_a_media_transaccion_revierte_todo`: otra alta
  siembra la unidad auxiliar en otra conexión; aplicar choca (23505 →
  conflicto), la transacción se revierte y no queda aplicación parcial.
- `r16_aplicar_segunda_vez_sobre_el_mismo_lote_declina`: la vista ya
  consumida no se aplica dos veces ni duplica viajes.
- `r16_aplicar_con_rol_perdido_es_403`,
  `r16_aplicar_con_fase_apagada_es_503` (sin efectos),
  `r16_aplicar_unidad_existente_con_otro_operador_no_aplica`.
- `r27_csv_de_diagnosticos_en_orden_y_con_escape` (encabezados, orden
  distinto al de inserción, fórmula neutralizada, comillas duplicadas,
  CRLF, nombre sin id) y `r27_csv_solo_admin_y_lotes_propios`
  (404 ajeno/inexistente, 403 monitorista, 401 sin sesión).

## Mutaciones (6, en rojo y revertidas)

1. Económico de la unidad auxiliar cambiado por otro texto →
   `r16_aplicar_crea_unidad…` cae (no encuentra la unidad creada).
2. Al ampliar el viaje existente, pasar el inicio también como fin →
   la misma prueba cae (fechas del viaje existente).
3. Omitir el alta del despacho de cada tramo → cae (conteo de despachos).
4. Orden del CSV por `orden` de inserción en vez de por hoja/fila/
   columna/código → `r27_csv_de_diagnosticos…` cae.
5. Quitar `neutralizar_formula` en `generar_csv_campos` (la fórmula del
   mensaje deja de neutralizarse) → la misma prueba cae.
6. Acción del evento del lote cambiada a `lote_validado` →
   `r16_aplicar_crea_unidad…` cae (sin su evento `lote_importado`).

Tras revertir la sexta, las dos suites quedaron en verde (ver Resultados).

## Resultados

`importaciones_alta` 6/6 e `importaciones_diagnosticos` 2/2 en verde;
`clippy --test importaciones_alta --test importaciones_diagnosticos
--lib -D warnings` limpio; `git diff --check` limpio en lo de esta parte.
La suite completa y el `init.sh` quedan para la integración con la
confirmación del otro agente (su `confirmar` todavía responde 500 a
propósito: revalida y llama a esta firma, publicada en `firma-aplicar.md`).

## Pendiente que no es de esta parte

- La confirmación (R15) debe revalidar el archivo contra la misma
  `Revision`, abrir la transacción de escritura y pasarla a `aplicar`;
  si la revalidación no cuadra con lo guardado, responde 409 sin llamar.
- La etiqueta de la firma usa SHA-1 como el PHP; la firma misma la
  normaliza Rust (minúsculas Unicode y espacios) igual que el SQL de la
  0017 salvo en casos de borde de collation, donde manda la función de
  la base para el catálogo.

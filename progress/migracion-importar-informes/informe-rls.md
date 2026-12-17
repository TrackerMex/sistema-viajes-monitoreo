# Informe aislamiento RLS y rollback (`tracker-agy`, feature 16)

## Archivo creado

- `api/tests/importaciones_rls.rs`

## Pruebas implementadas y verificadas (`tracker_dev_16_agy` en 5433)

1. **`r4_rls_sola_aisla_plantillas_lotes_diagnosticos_e_informes_por_rol_cliente_y_autor`**:
   - Como `tracker_app` con `SELECT` directo sin `WHERE`:
     - Dos administradores (`ADMIN` y `ADMIN_OTRO`): cada admin ve `import_plantillas_excel`, **solo sus propios** lotes (`import_lotes` y `importacion_lotes`) y diagnósticos (`importacion_diagnosticos`), `informes_guardados` no retirados, `informes_control` completos, y `0` filas en `informes_proyeccion`.
     - `MONITORISTA`: `0` filas en `import_plantillas_excel`, `import_lotes`, `importacion_lotes`, `importacion_diagnosticos` e `informes_proyeccion`; en `informes_guardados` e `informes_control` ve **solo** su copia nativa no retirada.
     - `cliente_editor` (`EDITOR_BAJIO`) y `cliente_lector` (`LECTOR_BAJIO`, `LECTOR_NORTE`): `0` filas en `import_plantillas_excel`, `import_lotes`, `importacion_lotes`, `importacion_diagnosticos`, `informes_guardados` e `informes_control`; en `informes_proyeccion` ven **solo** copias no retiradas de sus clientes.
2. **`r4_escrituras_directas_prohibidas_para_tracker_app`**:
   - `DELETE` directo sobre las 7 tablas (`import_plantillas_excel`, `import_lotes`, `importacion_lotes`, `importacion_diagnosticos`, `informes_guardados`, `informes_control`, `informes_proyeccion`) rechazado incluso para `ADMIN`.
   - `INSERT`/`UPDATE` directo sobre `importacion_lotes`, `importacion_diagnosticos`, `informes_control`, `informes_proyeccion` rechazado para `tracker_app`.
   - `INSERT`/`UPDATE` en `import_plantillas_excel` rechazado para `MONITORISTA`, `cliente_editor`, `cliente_lector`, y para `ADMIN` cuando `capacidad_escritura` está apagada (`solo_lectura`).
3. **`r5_rollback_si_falla_auditoria_en_plantilla_informe_retiro_y_recibo`**:
   - Provoca fallo en `bitacora_eventos` con trigger `BEFORE INSERT` de prueba (`prueba_fallo_auditoria`), sin tocar código de producción:
     - **Plantilla** (`PUT /api/v2/importaciones/plantillas`): responde `500` y no queda la plantilla.
     - **Copia de informe** (`POST /api/v2/informes`): responde `500` y no queda fila en `informes_guardados`, `informes_control` ni `informes_proyeccion`.
     - **Retiro de informe** (`DELETE /api/v2/informes/{id}`): responde `500` y `retirado_en` sigue `NULL` en `informes_control` e `informes_proyeccion`.
     - **Recibo / aplicación de lote** (`casos::importaciones::aplicar::aplicar`): falla y revierte `import_lotes.estado` (`preview`) y `viajes`.

## Cinco mutaciones sobre `db/migrations/0017_importar_informes.sql` (una por tabla, en copia `/home/pakotako/.cache/tracker-copias/rls-16-agy`)

1. **M1 (`import_plantillas_excel`)**: `lectura_tracker_app` a `USING (true)` → **CAYÓ** (`r4_rls_sola...` `FAILED`).
2. **M2 (`importacion_lotes`)**: quitar `AND actor_id = (SELECT tracker_usuario_actual())` en `lote_propio` → **CAYÓ** (`r4_rls_sola...` `FAILED`).
3. **M3 (`importacion_diagnosticos`)**: `diagnostico_propio` a `USING (true)` → **CAYÓ** (`r4_rls_sola...` `FAILED`).
4. **M4 (`informes_control`)**: quitar `AND autor_id = (SELECT tracker_usuario_actual())` en `control_de_informes` → **CAYÓ** (`r4_rls_sola...` `FAILED`).
5. **M5 (`informes_proyeccion`)**: quitar filtro `cliente_id` en `informe_del_cliente` → **CAYÓ** (`r4_rls_sola...` `FAILED`).

## Verificación

- `bash scripts/format api/tests/importaciones_rls.rs`: **OK formato aplicado**.
- `DATABASE_URL="postgres://tracker:tracker@127.0.0.1:5433/tracker_dev_16_agy" CARGO_TARGET_DIR=/home/pakotako/.cache/tracker-copias/target-16-agy CARGO_BUILD_JOBS=3 cargo test --test importaciones_rls -- --test-threads=2`: **3 pasaron, 0 fallaron**.
- 5/5 mutaciones de la 0017 muertas. Sin commit.

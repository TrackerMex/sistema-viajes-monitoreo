# Informe: fase apagada a media petición en las rutas que faltaban (16, tracker-sq2)

Origen: `encargo-fase-sq2.md`. Sin commit. Solo `api/tests/importaciones_guardas.rs`; base `tracker_dev_16_sq2` en `127.0.0.1:5433`, `CARGO_TARGET_DIR=api/target/sq2`, `CARGO_BUILD_JOBS=3`.

## Qué se hizo

1. **`POST /informes`, `PUT /informes/{id}` y `DELETE /informes/{id}`** en la carrera de fase: una transacción retiene el lado exclusivo del bloqueo de fase, la petición espera (comprobado en `pg_locks`), la fase se apaga y se confirma, y la petición recibe 503. Después no cambia el número de copias, la copia sembrada conserva su versión y no queda retirada, y no hay recibo nuevo.
2. **`POST /importaciones/vistas-previas` y su confirmación**: la vista previa rechazada no cambia los lotes ni deja recibo; la confirmación (con una vista previa real antes) recibe 503 sin crear viajes ni recibo y sin marcar el lote como importado. El libro sale de `comun::importar` (`Libro`, `hoja`, `C`, `partes`, `cuerpo_multipart`), las mismas ayudas que usa `importaciones_confirmar.rs`.
3. **R6, decidido en la spec**: un encabezado inventado (`X-Inventada`) se ignora y la petición sigue funcionando; faltar `Idempotency-Key` da 400. Faltar `If-Match` en `PUT /informes/{id}` da **400** en el árbol (el contrato de otras rutas publica 428 `version_requerida`: conviene que el contrato diga cuál es el suyo).
4. **Tiempo**: el coste dominante es `escenario()` (importar el escenario del PHP) una vez por `#[sqlx::test]`. Se consolidó la prueba de fase ilegible dentro de la matriz (un escenario menos) y las seis carreras viven en **una sola** prueba (un escenario para todas en vez de uno por ruta). La corrida final: **188.26 s para 5 pruebas** (antes, 170.83 s para 4).

## Pruebas

| R-id | Prueba | Estado |
|---|---|---|
| R3 | `importaciones_guardas.rs::r3_la_fase_se_apaga_entre_la_guarda_y_la_escritura_en_las_demas_rutas` | Verde |
| R6 | `importaciones_guardas.rs::r6_cabecera_inventada_se_ignora_y_las_obligatorias_faltan_400` | Verde |
| R3 | La fase ilegible se integró en `r1_r2_r3_la_matriz_de_cada_ruta_del_contrato` | Verde |

## Comandos y resultados reales

- `cargo test --test importaciones_guardas` → **5 passed, 0 failed** (188.26 s).
- `cargo clippy --all-targets -- -D warnings` → limpio.
- `bash scripts/format api/tests/importaciones_guardas.rs` → aplicado.

## Notas

- La aserción de la confirmación es por diferencia: no aparecen viajes nuevos y el recibo no cambia. No afirmé uno por uno «sin tramo ni despacho» porque el 503 aborta antes de cualquier escritura y la transacción se revierte; si quieren la prueba explícita de cada tabla, se agrega.
- La petición de `PUT /informes/{id}` sin `If-Match` da 400 hoy; el encargo decía 400 y el árbol lo cumple.

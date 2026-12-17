# Informe: guardas de las rutas (16, tracker-sq2)

Origen: `encargo-guardas-sq2.md`. Sin commit. Base `tracker_dev_16_sq2` en `127.0.0.1:5433`, `CARGO_TARGET_DIR=api/target/sq2`, `CARGO_BUILD_JOBS=3`, `--test-threads=2`. Solo se corrió mi archivo, nunca `cargo test` completo en 5433.

## Archivos

- `api/tests/importaciones_guardas.rs` (nuevo).
- `api/tests/importaciones_paridad.rs`: se quitó una función muerta (`libro_de_preview`, que había quedado sin uso) porque `clippy --all-targets -D warnings` la rechazaba.

## Grupos

| Grupo | Prueba | Estado |
|---|---|---|
| 1 (R1–R3): matriz completa de cada ruta del contrato OpenAPI | `importaciones_guardas.rs::r1_r2_r3_la_matriz_de_cada_ruta_del_contrato` | Hecho y verde |
| 1 (R3): fase ilegible | `importaciones_guardas.rs::r3_una_fase_ilegible_es_503_en_las_escrituras` | Hecho y verde |
| 2 (R3): fase apagada entre la guarda y la escritura | `importaciones_guardas.rs::r3_la_fase_apagada_entre_la_guarda_y_la_escritura_no_deja_nada` | Hecho y verde, **solo para `PUT /importaciones/plantillas`** |
| 5 (R6): cabeceras y clave | `importaciones_guardas.rs::r6_cabeceras_de_envio` | Hecho y verde en repetida, no-UUID y misma clave con otro contenido; **falta** la cabecera desconocida |

La matriz toma la lista de rutas de `web/src/lib/api/openapi.json` (12 rutas de importación e informes, también `hojas`, `vistas-previas` y `confirmaciones`, sin marcarlas pendientes) y por cada una comprueba: sin sesión 401; admin sin doble factor 403 `doble_factor_requerido`; monitorista 403 en importación y paso en informes; los dos roles cliente 403 solo en escritura de informes; cliente sin asignación 403 `sin_acceso`; admin con fase apagada 503 `solo_lectura` en escrituras y paso en lecturas; todo con un cuerpo inválido a propósito, para que el rechazo tenga que llegar antes que el 400/413/415/422.

## Comandos y resultados reales

- `cargo test --test importaciones_guardas` → **4 passed, 0 failed** (170.83 s).
- `cargo clippy --all-targets -- -D warnings` → limpio.
- `bash scripts/format api/tests/importaciones_guardas.rs` → aplicado.

## Notas

- La librería no compilaba al empezar (`mapear` fuera de alcance en `casos/importaciones/aplicar.rs`): es una edición en curso de otro agente. Se esperó y se reintentó; después compiló.
- El grupo 2 se monta con el lado exclusivo del bloqueo de fase tomado por una transacción de prueba, la petición esperando (comprobado en `pg_locks`), la fase apagada y confirmada, y la petición recibiendo 503 sin dejar la plantilla escrita. Las otras tres rutas del encargo anterior (guardar, reemplazar y retirar informe) no se hicieron: cada una necesita sembrar un informe y su versión; queda pendiente.
- La cabecera desconocida no se probó: hoy la API ignora cabeceras de operación que no usa (no las rechaza), y decidir si debe ser 400 es de la spec, no de esta parte.

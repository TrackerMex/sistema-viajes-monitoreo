# Informe 10 — huecos de prueba de la API del mapa (20, tracker-sq2)

Origen: `encargo-10-sq2.md` y `cobertura.md`. Sin commit. Base `tracker_dev_20_sq2` en `127.0.0.1:5437`, `CARGO_TARGET_DIR=api/target/sq2`, `CARGO_BUILD_JOBS=3`. No se tocaron `domain/mapa.rs`, `casos/mapa/seguimiento_vivo.rs`, `viaje_mapa.rs` ni el mapa del enlace.

## Archivos

- `api/src/routes/envio.rs`: `leer_json` pasa a `pub(super)` y se elimina la copia de `routes/gps.rs`. **Aviso:** además de esa palabra agregué `visit_f64` al lector: no aceptaba números decimales y el cuerpo del GPS los trae (`lat`, `lng`, `velocidad`, `rumbo`), así que reusarlo tal cual rompía 7 pruebas del receptor. Es un hueco del lector de la 14, no un cambio de su contrato (solo lo hace más permisivo con decimales).
- `api/src/routes/gps.rs`: sin `Campo`/`Lector`; usa `super::envio::leer_json`.
- `api/tests/mapa_gps.rs`: tres pruebas nuevas (convivencia, no bloqueo y dos pasadas).
- `api/tests/mapa_ubicaciones.rs`: la prueba del evento de R6 ahora afirma `actor_nombre` por nombre y nunca por correo.
- `specs/mapa-en-vivo/traceability.md` y `progress/mapa-en-vivo/cobertura.md`: filas de R2, R3 y R6 completadas.

## R-id → prueba

| R-id | Prueba |
|---|---|
| R2/R3 (convivencia) | `mapa_gps.rs::r2_r3_en_convivencia_el_receptor_guarda_y_la_purga_borra` |
| R3 (no bloquea lecturas) | `mapa_gps.rs::r3_la_purga_no_bloquea_lecturas_ni_ingesta` |
| R3 (dos pasadas) | `mapa_gps.rs::r3_dos_pasadas_a_la_vez_borran_cada_fila_una_vez` |
| R6 (contenido del evento) | `mapa_ubicaciones.rs::r6_patch_ubicaciones_actualiza_y_registra_evento_en_misma_tx` |
| R1/R2 (lector compartido) | las pruebas del receptor, sin cambios, siguen en verde |

Detalles: la convivencia apaga la fase de forma explícita (`tracker_cambiar_fase(false, …)`) y afirma que el receptor responde 202 y que la purga borra. La de no bloqueo abre una transacción de purga con la llave y un lote borrado sin confirmar, y desde otra conexión como `tracker_app` lee la última posición con `statement_timeout = '2s'` (sin `sleep`) y el receptor guarda otra posición; si la purga bloqueara, la consulta fallaría por el tope. La de dos pasadas corre dos `retencion::pasada` reales en paralelo y afirma que la suma de totales es 400 y que no queda ninguna fila.

## Comandos y resultados reales

- `cargo test --test mapa_gps` → **17 passed**.
- `cargo test --test mapa_ubicaciones --test mapa_funciones --test mapa_ingesta` → **9, 5 y 7 passed**.
- `cargo clippy --all-targets -- -D warnings` → limpio (después de quitar dos `unwrap` de mi unitaria).
- `cargo fmt --check` → limpio.
- `mapa_en_vivo.rs::r5_leer_la_ultima_posicion_y_la_traza_no_recorre_el_historial` **falla**, pero no es de esta parte: ese archivo de prueba está sin seguimiento y los fuentes que prueba (`domain/mapa.rs`, `casos/mapa/*`, `db/viajes.rs`) tienen cambios sin commit de otro agente.

## Cinco mutaciones (la prueba que las nota)

| Punto | Mutación | Resultado |
|---|---|---|
| 1 | `routes/gps.rs` vuelve a `serde_json::from_slice` | Detectada: `r2_cuerpo_json_estricto` falla (el NUL da 500) |
| 2 | `ingesta.rs` vuelve a mirar `capacidad_escritura` | Detectada: `r2_r3_en_convivencia…` falla (503 en vez de 202) |
| 3 | La purga toma `LOCK TABLE … ACCESS EXCLUSIVE` | Detectada: `r3_la_purga_no_bloquea…` falla por el `statement_timeout` |
| 4 | El evento firma con `u.email` | Detectada: `r6_patch_ubicaciones_actualiza…` falla |
| 5 | `retencion.rs` no acumula (`total = borradas`) | Detectada: `r3_dos_pasadas…` falla (la suma no da 400) |

Todas revertidas.

## Dudas

- El encargo decía cambiar solo `pub(super)` en `envio.rs`; el `visit_f64` fue necesario para no romper el receptor. Si se prefiere no tocar el lector de la 14, habría que volver a una copia local en `gps.rs`.
- El fallo de `mapa_en_vivo.rs` es de la parte que otro agente está integrando; conviene que quien integre lo vea antes de cerrar la 20.

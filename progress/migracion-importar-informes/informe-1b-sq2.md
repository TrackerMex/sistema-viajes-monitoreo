# Informe 1b-sq2 — paridad de la importación (16, tracker-sq2)

Fecha: 2026-12-17. Worktree `importar-16`. Sin commit.

## Archivos

- `api/tests/importaciones_paridad.rs` (nuevo).
- `docs/api-v2.md`: sección nueva «Importación desde Excel (16): operaciones v2 y diferencias deliberadas con el PHP fotografiado», con las diferencias por id (`imp-*`) y su motivo, sin tocar las secciones existentes.

La base `tracker_dev_16_sq2` se creó en el PostgreSQL de `127.0.0.1:5433` y se le aplicaron las 17 migraciones de este worktree (`sqlx migrate run` con `db/migrations` copiado al contenedor). Compilación con `CARGO_BUILD_JOBS=3` y `CARGO_TARGET_DIR=api/target/sq2`.

## R-id → prueba → estado

| R-id | Prueba | Estado |
|---|---|---|
| R40 (foto y libro) | `importaciones_paridad.rs::r40_mapeo_de_plantillas_y_del_libro` | **Verde.** La foto de `plantillas_listar` mapeada campo por campo; el libro `preview-rows.xlsx` reproduce las seis `rows` de la foto de `preview`; el mapeo cubre los destinos y no `source_row`. |
| R40 (paridad contra v2) | `importaciones_paridad.rs::r40_paridad_plantillas_preview_y_commit` | **Roja, por la ruta provisional.** `plantillas_listar` ya compara en verde contra la foto (con `version` aparte); `preview` responde hoy `500 error_interno` porque su manejador sigue provisional: `left: 500, right: 200`. No está `#[ignore]` ni aflojada. |
| R41 | `importaciones_paridad.rs::r41_contrato_coincide_con_lo_publicado` | **Roja por el contrato versionado de la web.** La CLI y el `openapi.json` de `web/src/lib/api/openapi.json` difieren solo en `components.schemas.PlantillaNueva.required`: la CLI ya no exige `nombre` (`serde(default)`) y la copia web todavía lo lista. Se documenta como diferencia y se arregla con `pnpm --dir web generar:api`; no se ajustó el tipo a mano. La comparación CLI ↔ ruta autenticada corre después de esa aserción. |

La prueba de paridad compara `plantillas_listar` con la foto (admin, 401 sin sesión y 403 para lector/editor); la vista previa se manda con el libro real en multipart (no con las `rows` del navegador); las filas 6 y 7 deben salir omitidas, la 4 con error y las 2, 3 y 5 con error; los conteos deben ser disjuntos y sumar lo seleccionado; ningún diagnóstico repite valores del archivo; `plantilla_guardar` se compara con la fila que dejó el PHP; y la confirmación se espera 400 por la diferencia documentada (el PHP importó 2 viajes y 2 tramos de filas sin operador, horarios ni folio; la v2 no puede crearlas).

## Comandos y resultados reales

| Comando | Resultado |
|---|---|
| `cargo test --test importaciones_paridad -- --test-threads=2` | `1 passed; 2 failed`: el mapeo pasa, la paridad queda en el `500` de `preview` y R41 en la diferencia del contrato web |
| `cargo test --test importaciones_paridad r40_mapeo -- --test-threads=1` (estado final, tras `rustfmt`) | `1 passed; 0 failed` |
| `bash scripts/format --check api/tests/importaciones_paridad.rs docs/api-v2.md` | «OK formato al día» |

## Cinco mutaciones (la prueba que las nota)

Cada una aplicada sola al mapeo de `importaciones_paridad.rs` y revertida; la prueba que la detecta es `r40_mapeo_de_plantillas_y_del_libro`:

| Mutación | Resultado |
|---|---|
| M1: `nombre` toma `updated_at` en `plantillas_esperadas` | Detectada (falla el pin de plantillas) |
| M2: `instante_de` sin el desfase `-06:00` | Detectada |
| M3: `mapeo_del_libro` incluye todos los encabezados (también `source_row`) | Detectada |
| M4: `DESTINOS` con `cita_carga_x` en vez de `cita_carga` | Detectada |
| M5: los valores del mapeo van en mayúsculas | Detectada |

## Dudas y lo que falta

- La paridad de `preview` compara hoy lo grueso (filas, estados, totales, higiene de diagnósticos), no cada campo normalizado de cada fila: el contrato de la v2 lo fija la parte 1 y afinará la comparación cuando su lector exista.
- La confirmación se espera 400 por R11/R12. Si la parte 1 normalizara las filas 2 o 3 como válidas (por ejemplo, tomando el operador de la unidad), la expectativa se discute con la spec; no se cambia sola.
- `escenario(&pool)` importa el escenario del PHP desde MariaDB y cada corrida con base tarda alrededor de un minuto.

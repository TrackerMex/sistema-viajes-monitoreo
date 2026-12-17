# Informe: huecos de prueba de la API (16, tracker-sq2)

Origen: `encargo-huecos-api-sq2.md`. Sin commit. Base `tracker_dev_16_sq2` en `127.0.0.1:5433`, `CARGO_TARGET_DIR=api/target/sq2`, `CARGO_BUILD_JOBS=3`. No se tocaron `casos/importaciones/`, `db/importaciones*` ni `routes/importaciones.rs`; de la API se corrigieron `api/src/pdf.rs` y los manejadores de `routes/{informes,viajes}.rs` (los dos únicos sitios donde viven los topes del archivo).

## Archivos

- `api/tests/informes_huecos.rs` (nuevo): la RLS y las funciones administrativas llamadas directo como `tracker_app`, una semilla de periodo con cancelados y sin `fecha_fin`, el retiro de un heredado por admin y los topes del PDF.
- `api/src/pdf.rs`: `LimitesDeArchivo` (páginas, bytes y tiempo) con `LIMITES_DE_ARCHIVO` de producción (500 páginas, 25 MiB, 30 s); `generar_pdf`/`generar_pdf_async` delegan en `generar_pdf_con_limites`/`generar_pdf_async_con_limites`; `ErrorPdf` gana `DemasiadoGrande` y `TiempoAgotado`.
- `api/src/routes/informes.rs` y `api/src/routes/viajes.rs`: los dos `match` de `ErrorPdf` traducen las variantes nuevas (413 y 503).
- `api/tests/importaciones_guardas.rs`: **no se creó** (ver «Lo que falta»).

## R-id → prueba

| R-id | Prueba | Estado |
|---|---|---|
| R21 | `informes_huecos.rs::r21_rls_de_informes_guardados_por_autor` | Verde: un monitorista no ve por SQL la copia nativa de otro |
| R22 | `informes_huecos.rs::r22_reemplazar_llamado_directo_respeta_la_version` | Verde: la función rechaza una versión vieja y acepta la vigente |
| R25 | `informes_huecos.rs::r25_retirar_llamada_directo_respeta_autor_y_admin` | Verde: no retira la ajena, sí la propia |
| R25 | `informes_huecos.rs::r25_admin_retira_un_heredado_y_la_segunda_peticion_da_404` | Verde |
| R17/R18 | `informes_huecos.rs::r17_r18_semilla_con_cancelados_y_sin_fecha_fin` | Verde: cinco categorías, cada una ≥ 1, y suman el total, con un completado en viaje cancelado y un viaje sin `fecha_fin` |
| R26 | `informes_huecos.rs::r26_los_topes_se_prueban_chicos_y_los_de_produccion_son_los_de_la_spec` | Verde: topes chicos de páginas y bytes rechazan sin archivo; los de producción son 500/25 MiB/30 s |
| R26 | `informes_huecos.rs::r26_el_tiempo_agotado_no_entrega_un_archivo` | Verde |

## Mutaciones repetidas (1, 2, 3 y 6)

| # | Mutación | Prueba | Resultado |
|---|---|---|---|
| 1 | `0017`: quitar `c.autor_id = tracker_usuario_actual()` de la política de `informes_guardados` del monitorista | `r21_rls_de_informes_guardados_por_autor` | **Sigue sobreviviendo**: la política de `informes_control` vuelve a ocultar la copia ajena. Para verla caer habría que quitar las dos barreras a la vez, que ya no es una mutación. Es redundancia, no hueco |
| 2 | `0017`: quitar `(admin OR autor)` del `UPDATE` de `tracker_informe_retirar` | `r25_retirar_llamada_directo_respeta_autor_y_admin` | **Sigue sobreviviendo** por lo mismo: la política `cambiar_informes` exige lo mismo que la función |
| 3 | `0017`: quitar `x.version = version_esperada` de `tracker_informe_reemplazar` | `r22_reemplazar_llamado_directo_respeta_la_version` | **Cae** |
| 6 | `pdf.rs`: `MAX_PAGINAS_PDF` 500 → 10 000 | `r26_los_topes_se_prueban_chicos…` | **Cae** |

## Comandos y resultados reales

- `cargo test --test informes_huecos` → **7 passed**.
- `cargo test --test informes_archivos` → **10 passed**.
- `cargo clippy --all-targets -- -D warnings` → limpio.
- `bash scripts/format` de los archivos tocados → aplicado.

## Lo que falta (no terminado en esta vuelta)

El encargo pedía ocho grupos en dos archivos nuevos. Entregado: los grupos 3 (en parte), 6, 7 y 8. **Pendientes:** el grupo 1 (matriz completa de rutas del contrato), el 2 (fase apagada entre la guarda y la escritura), el 4 (fallo del evento en plantilla, informe y retiro), el 5 (cabeceras y clave de R6) y el resto del 3 (copia de otro cliente, lotes, diagnósticos), que irían en `importaciones_guardas.rs`, sin crear. Las mutaciones 1 y 2 no pueden caer con una sola barrera rota porque cada una tiene otra política que la duplica; queda anotado para el leader.

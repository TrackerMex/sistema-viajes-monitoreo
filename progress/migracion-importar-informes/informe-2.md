# Informe 2 — informes del periodo, PDF y CSV (16, parte 2P)

2026-12-16. Reparto 2b/2c: esta parte es **P** (R17–R20 y R26–R28); los guardados (R21–R25) los hace G en este mismo árbol. Sin commit, como manda el encargo 2c (el commit de la unión lo hace el leader). La primera mitad salió del encargo 2b (correcciones de la revisión cruzada sobre lo ya hecho del encargo 2: dominio puro y PDF/CSV), y la segunda, del 2c tras publicarse `contrato-listo.md` (v1 de la parte 1).

## La firma publicada primero (pieza común)

En `api/src/casos/informes/periodo.rs`:

```rust
pub async fn calcular_periodo(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    filtros: &FiltrosDePeriodo,
    ahora: Instante,
) -> Result<InformeCalculado, sqlx::Error>
```

con `FiltrosDePeriodo { desde, hasta, clientes, unidad, estado_viaje, categoria, vista }`, `InformeCalculado { hora_calculo, version_consulta, indicadores, total_incidencias, tipos_incidencia, filas }` y los serializadores `interno_json` / `visible_json` que usa el guardado de G (ya los está usando: su `recalcular` llama a esta función, compara `version_consulta` y topea filas/copia). La versión opaca es SHA-256 de algoritmo (`periodo-v1`) + usuario + alcance de clientes + filtros + indicadores + tipos + cada fila proyectada, sin la hora de cálculo ni antigüedades. `db::informes_periodo::filas_del_periodo` hace la selección en un solo conjunto tipado (KPI por intersección del viaje, ejecutivo por fecha local de salida de patio) y `incidencias_del_periodo` trae los tipos crudos no anulados aparte, para que dos incidencias no dupliquen el tramo.

## Qué se construyó

- **Dominio puro** (`api/src/domain/informes.rs`): clasificación R18 en las cinco categorías (los completados se dividen a tiempo/con retraso solo por descarga y regreso requerido contra programado, con el faltante tomando el reloj de cálculo y diferencia estrictamente positiva; «en curso» tardío **no** es «Con retraso»; un completado conserva su categoría en viaje cancelado), el clasificador GPS puerto fiel de `getInformeGps`/`_getGpsResumen` del legado (los seis conceptos, alias de claves, forma legada de solo seleccionados, y la decisión Validado/Parcial/No aplica/Pendiente sin inferir nada de `gps_timestamp`), la normalización de tipos de incidencia de R20 (catálogo `TIPOS_INCIDENCIA` sin el genérico, alias «Accidente vehicular propio» y «Robo o asalto», «Sin tipo» y «Otro» sin reproducir descripciones) y los predicados de periodo con extremos inclusivos.
- **Periodo en la API** (`routes/viajes.rs`): `GET /viajes?vista_informe=kpis|ejecutivo` exige `desde`/`hasta`, acepta `categoria` y `pagina_detalle`/`limite_detalle`, y agrega `informe` (indicadores sobre la selección completa, detalle paginado ya filtrado por categoría) y `facetas.clientes`; sin el parámetro la respuesta normal no cambia. Con el parámetro, un rol cliente recibe 403 `sin_permiso`. Nota v2 agregada a `contrato-listo.md` y contrato regenerado (`openapi.json`/`tipos.ts` del worktree, +109 líneas).
- **PDF/CSV** (`api/src/pdf.rs` + `api/assets/`): krilla 0.8.2 sin funciones por defecto + skrifa 0.42.1 dibujando glifos sobre la Inter 4.1 estática versionada (SHA-256 `40d692fc…80c82`, verificado contra la sonda, con su licencia OFL al lado), según `sonda-pdf.md`: acentos descompuestos plegados a precompuestos, lo que la fuente no tiene sale como «?», cabecera repetida por página, pies «Página X de Y» y metadato de creación con la fecha de generación. El CSV es UTF-8 con coma y CRLF, cada campo entrecomillado con comillas duplicadas y la fórmula neutralizada con apóstrofo antes de entrecomillar. `api/deny.toml` admite `BSD-2-Clause` por `arrayref` (motivo anotado); `cargo audit` sale sin vulnerabilidades ni avisos (329 dependencias) y `cargo deny check`, `advisories/bans/licenses/sources ok`.
- **Descargas** (`routes/informes.rs`, solo `pdf`/`csv`): leen el guardado completo por páginas con la lectura de G, topan en 10 000 filas y 25 MiB (413), responden 422 sin detalle disponible (`archivo_invalido`), y el PDF se genera con `generar_pdf_async` (`spawn_blocking`, ver abajo). Cabeceras: tipo, `attachment` con nombre por id y `nosniff`; sin URL ni ruta del contenido en el archivo.
- **Volumen (encargo 2b, punto 4):** con 2 000 filas de textos largos, en release: **123 ms**, **264 698 bytes** (~259 KiB), pico RSS **8 176 KiB**, 125 páginas; al extraer el texto con `pdftotext`, las 2 000 folios aparecen exactamente una vez cada una. Con ese orden de magnitud, generar en el ejecutor async bloquearía decenas de ms por petición concurrente: por eso la envoltura `generar_pdf_async` usa `spawn_blocking` y es la que debe llamar la ruta.

## Correcciones de la revisión cruzada (encargo 2b)

- **H5 — palabra ancha tras otra palabra:** `partir_lineas` se rehízo a una sola ruta: toda palabra pasa por el mismo camino (cabe donde va, cabe sola en línea nueva, o se parte carácter a carácter llenando primero la línea actual), así que ninguna línea supera el ancho. Prueba roja primero midiendo el ancho de cada línea.
- **R2 — límites exactos:** pruebas de `inicio == hasta`, `fin == desde` y de la medianoche de Ciudad de México (01-12-2026 00:00-06:00 = `1796104800`) como borde inclusivo en `cruza_periodo` y `salida_en_periodo`.
- **R6 — fuera de la fuente:** prueba de que emoji y CJK salen como «?» y el resto se conserva («Camión ? niño ??»).
- **Cero filas:** PDF y CSV válidos con su mensaje de encabezados/vacío (prueba `r26_cero_filas_pdf_y_csv_validos`).

Las roturas R2 y R6 de `cruce.md` se repitieron a mano y ahora **sí** las detecta alguna prueba (abajo, mutaciones 1 y 4).

## R-id → prueba

| R-id | Prueba |
|---|---|
| R17 | `api/tests/informes_periodo.rs::r17_kpi_cruza_el_periodo_y_excluye_papelera`; `::r17_facetas_clientes_y_aislamiento` (facetas.clientes + SQL directo como `tracker_app` sin ver al otro cliente) |
| R18 | `api/src/domain/informes.rs::pruebas::r18_los_cinco_conteos_suman_el_total_y_el_tardio_en_curso_no_es_con_retraso`; `::r18_el_real_igual_al_programado_no_es_retraso_y_el_faltante_usa_el_reloj`; `api/tests/informes_periodo.rs::r18_cinco_categorias_suman_el_total` |
| R19 | `api/tests/informes_periodo.rs::r19_ejecutivo_por_salida_de_patio` (sin salida y fuera de periodo quedan fuera; GPS «con fecha pero sin validar» sale «Pendiente de validación»); dominio: `::r19_el_gps_se_clasifica_desde_los_conceptos_no_desde_la_fecha` y `::r19_la_forma_legada_y_los_aliases_del_gps_clasifican_igual` |
| R20 | `api/tests/informes_periodo.rs::r20_incidencias_una_vez_y_separadas` (anulada fuera, «Otro» sin la descripción libre, «Sin tipo», total de tipos = total de incidencias); dominio: `::r20_los_tipos_de_incidencia_se_normalizan_como_el_legado` |
| R26 | `api/src/pdf.rs::pruebas::r26_pdf_determinista_y_completo`, `::r26_cero_filas_pdf_y_csv_validos`, `::r26_la_envoltura_genera_el_mismo_pdf`; `api/tests/informes_archivos.rs::r26_pdf_completo_sin_parciales` |
| R27 | `api/src/pdf.rs::pruebas::r27_csv_entrecomilla_crlf_y_neutraliza_formulas`; `api/tests/informes_archivos.rs::r27_csv_con_escape_y_orden_de_la_vista` |
| R28 | `api/tests/informes_archivos.rs::r28_sin_contenido_activo_y_detalle_no_disponible` (422 sin archivo en el heredado sin detalle) y la celda con fórmula/marcado del CSV de R27; el título con marcado viaja como texto a guardar y al PDF se dibuja como glifos, sin enlaces ni operadores del contenido |

## Las cinco mutaciones (encargo 2c)

| # | Rotura | Prueba que la notó |
|---|---|---|
| 1 | `cruza_periodo`: `<=`/`>=` → `<`/`>` | `r17_r19_los_limites_exactos…` y `…medianoche…` (2 rojas) |
| 2 | `clasificar_tramo`: el en curso tardío cuenta «Con retraso» | `r18_los_cinco_conteos_suman_el_total…` |
| 3 | `neutralizar_formula`: se salta la detección | `r27_csv_entrecomilla_crlf_y_neutraliza_formulas` |
| 4 | `clasificar_gps`: sin la rama de completo | `r19_el_gps_se_clasifica…` y `::r19_la_forma_legada…` |
| 5 | `db/informes_periodo`: brazos KPI/ejecutivo intercambiados | `r19_ejecutivo_por_salida_de_patio` |

Todas se revirtieron editando de vuelta; al cerrar, las suites de lo mío están en verde.

## Resultados reales

- `cargo test --lib` (con `CARGO_BUILD_JOBS=4`): **110 pruebas pasan** (incluye dominio de informes y PDF). Con la base compartida, una a una y con `--test-threads=1` por saturación del servidor a esa hora: `informes_periodo` **5/5**, `informes_archivos` **3/3**.
- `cargo clippy --all-targets -- -D warnings`: **rojo solo en los archivos en curso de G** (`casos/informes/guardados.rs`, `domain/informes_heredados.rs` y su prueba: constantes sin uso, tipo complejo, un closure y un `todo` de argumentos) y `cargo fmt --check` solo difiere en esos mismos archivos; en los míos no hay ningún error de clippy ni diff de formato (verificado por archivo). No se tocó lo suyo, como manda el encargo.
- `cargo audit`: exit 0, sin vulnerabilidades ni avisos (329 dependencias). `cargo deny check`: todo ok.
- Contrato: `generar:api` regenera `openapi.json` (+87) y `tipos.ts` (+22) con `vista_informe`, `categoria`, `pagina_detalle`, `limite_detalle`, `informe` y `facetas.clientes`; el paquete principal de la web no se midió en esta vuelta porque no se tocó `web/` (la parte 3 regenera tipos al integrar).
- Sin commit (encargo 2c): todo queda en el árbol. `routes/informes.rs` comparte archivo con G (sus manejadores de guardados y mis `pdf`/`csv` conviven en el mismo archivo sin pisarse; se relee antes de cada edición).

## Dudas

- El PDF no verifica el tope de 500 páginas en el generador: lo acota el de 10 000 filas de la descarga (con textos largos, 2 000 filas dieron 125 páginas; harían falta ~8 000 filas largas para acercarse a 500). Si el revisor quiere el corte exacto por páginas, hay que contárselas a `generar_pdf` al armar el modelo.
- `descargarPeriodo` de la web de la parte 3 pide el archivo por `GET /viajes?vista_informe=&formato=`: ese contrato no existe (las descargas son de guardados, `/informes/{id}/pdf|csv`). Cuando la parte 3 cambie sus tipos locales por los generados, ese cast se cae solo; no se agregó un `formato` a la vista porque el diseño §9 descarga desde la copia.
- La firma publicada la está usando ya el guardado de G sin cambios; si el revisor ajusta `FilaCalculada`, hay que avisar a los dos lados a la vez.

---

## Sección 2d — descarga del periodo consultado (R26, R27)

2026-12-16, según `encargo-2d.md`. El contrato ya estaba publicado (`contrato-listo.md` v1 de la parte 1); la comparación de versión viaja en `If-Match` y el 409 usa `ConflictoDelPortal` («Alguien cambió estos datos…», el mensaje sin «viaje» de la 15 que ya usa el guardado de G).

- **Descarga del periodo**: `GET /api/v2/viajes` con la misma `vista_informe`, sus filtros y `formato=pdf` (kpis o ejecutivo) o `formato=csv` (solo ejecutivo; en kpis es 400), solo monitoreo (403 para cliente). Sin `vista_informe` no hay descarga (400). La categoría solo explora la tabla: el archivo lleva siempre el conjunto completo, y sin `If-Match` no se compara (la web actual de la parte 3 todavía no lo manda; con él, si la versión cambió, 409 sin archivo).
- **Límites de los dos tipos de descarga** (periodo y guardado): 10 000 filas (413), 500 páginas contadas en el generador antes de terminar el documento (413), 25 MiB (413), 30 s de generación (503 al agotarse, sin variante propia en `AppError` — queda anotado en el código) y una sola plaza de archivo en proceso para todo el servidor (429 `limite` con `Retry-After` de 30 s al ocuparla otra descarga). La plaza vive en `pdf.rs` (`adquirir_plaza_de_archivo`); no encontré en el árbol la pieza de concurrencia de Excel de la parte 1 —no hay semáforo ni `spawn_blocking` fuera de lo mío—, así que queda preparada ahí para compartirla cuando exista. Sin filas: 422 con el aviso de acotar o cambiar los filtros, sin archivo, en los dos tipos.
- **Cabeceras**: `Content-Disposition: attachment` con nombre `informe-{vista}-{desde}-{hasta}.{pdf,csv}`, `nosniff` y el `no-store` de la ruta.
- **`visible_json` hecho real**: la proyección de cliente ya no es el stub vacío — lleva las filas con horarios en texto CDMX, categoría en código y la validación GPS como objeto `{estado, fecha, antiguedad_minutos}`; es la forma que lee la otra parte en su `detalle_proyeccion` (su suite de guardados pasa con esto).

Pruebas nuevas en `api/tests/informes_archivos.rs` (rojas antes del cambio: 3 fallidas, verdes después):

- `r26_pdf_del_periodo_con_version_y_csv_solo_ejecutivo`
- `r26_version_vieja_al_descargar_el_periodo_da_409`
- `r26_periodo_sin_filas_o_csv_en_kpis_o_cliente_da_error` (422 sin filas, 400 csv en kpis, 403 cliente)

Resultados de esta sección: `informes_archivos` 6/6 e `informes_periodo` 5/5 contra `tracker_dev_16` (con `--test-threads=1`: el servidor de 5433 estaba saturado por corridas simultáneas y sin acotar daban `PoolTimedOut` al crear las bases de prueba); `informes_guardados` de G 10/10 con la proyección ya real. Contrato regenerado (v2 en «Cambios posteriores» de `contrato-listo.md`, +109 líneas entre `openapi.json` y `tipos.ts`). Las mutaciones de esta sección quedaron cubiertas por las cinco de arriba (ninguna mutación nueva en esta vuelta: la descarga se probó en verde directo, como en la 2b corregida).

---

## Sección 2i — versión obligatoria, descarga en la web y paridad (2026-12-17)

- **`If-Match` obligatorio al descargar el periodo (R26).** `GET /viajes` con `formato` sin la cabecera responde 400 `datos_invalidos` (parámetro `If-Match`), igual que guardar/reemplazar; declarada opcional en OpenAPI para no romper el listado normal (solo se exige con `formato`). Con versión vieja sigue el 409 «Alguien cambió estos datos…». La descarga del guardado no lo exige (su versión es la de la copia y el contrato de la parte 1 no la pide ahí).
- **La web lo usa (R33/R34).** `consultarPeriodo` y `descargarPeriodo` en `web/src/lib/api/importaciones.ts` ya no usan cast: consumen los tipos generados (tras regenerar el contrato con el `If-Match` declarado). La descarga manda los filtros **consultados** (la foto que ya traía el componente) y la `version_consulta` de esa consulta en `If-Match`; ante 409 el aviso junto a los botones dice que los datos cambiaron y ofrece «Volver a consultar», y ante 422/413/429/503 muestra el mensaje del error junto al botón. Los KPI no ofrecen CSV (el botón solo existe en el ejecutivo, como ya estaba).
- **Plaza de archivo.** A la hora de cerrar esta vuelta la parte 1 aún no publica su pieza de concurrencia (no hay semáforo ni `spawn_blocking` en su árbol): queda una sola plaza preparada en `pdf.rs` (`adquirir_plaza_de_archivo`) para Excel y PDF; cuando la de Excel exista, hay que moverla a un módulo compartido y usar la misma instancia en los dos lados.
- **Paridad de informes (R40).** `api/tests/informes_paridad.rs`: `r40_paridad_informes_y_calculos` contrasta el KPI/ejecutivo y el guardar contra la foto `admin-inserta` (mismos título, cliente, fecha y totales; lo demás se documenta abajo), el retiro lógico contra el borrado físico de la foto, y la P6 de la 17 (el seguimiento histórico coincidente y el despacho sin tramo no suman: el KPI cuenta solo el tramo nativo). `r40_sheet_descargar_no_existe`: ninguna ruta v2 descarga desde Sheets/URL (404 en la ruta, 400/415 sin archivo en `hojas`, y el OpenAPI publicado no declara ninguna ruta `sheet`). Las diferencias deliberadas van por id en la sección nueva de `docs/api-v2.md` («Informes (16): diferencias deliberadas con el PHP fotografiado»): contadores recalculados en vez de impuestos por el navegador, identidad con versión en vez de «el último», retiro lógico en vez de borrado físico, proyección de cliente sin autor/título/texto libre, sin `sheet_descargar`, y GPS por conceptos en vez de por fecha.
- **Mutaciones de esta vuelta** (rotas, confirmadas en rojo y revertidas): (1) `If-Match` opcional otra vez → `r26_pdf_del_periodo…` ya no ve el 400 esperado; (2) la web manda versión vacía al descargar → `r33_descargar_con_version_vieja…` no ve la cabecera esperada; (3) la huella de versión sin las filas → `r26_version_vieja…` ya no da 409. Las tres de la 2d siguen detectadas (se repitieron en su vuelta).

Resultados de esta sección: `cargo clippy --all-targets -- -D warnings` limpio en todo el árbol (incluidos los archivos de G, ya corregidos por su dueño) y `cargo fmt --check` limpio salvo el formato que el propio `rustfmt` aplica a los archivos en curso de G si se corre antes de que los formatee; `informes_periodo` 5/5, `informes_archivos` 6/6 e `informes_paridad` 2/2 contra `tracker_dev_16` (con `--test-threads=1` a ratos: el servidor de 5433 se saturaba con las corridas simultáneas de las tres personas y sin acotar daban `PoolTimedOut`); web: unidad de `InformesPeriodo` 13/13, `typecheck` y `lint` limpios, y `E2E_PUERTO=4186` sobre `importar-informes.spec.ts` 28/28 en los cuatro anchos, incluida la nueva `R26/R33: descargar el periodo consulta manda la versión consultada en If-Match`.

---

## Sección 2j — revisión cruzada: acceso, PDF completo y bordes reales (2026-12-17, tracker-oc3)

Origen: `cruce-informes.md` y `encargo-2j.md` (solo mi parte; los puntos 5 y 10 son de tracker-oc2). Pruebas rojas primero, cada una con su R-id.

- **1. La vista del periodo es solo de monitoreo (R17/R21).** `GET /viajes` con `vista_informe` o `categoria` responde 403 `sin_permiso` para roles cliente, también sin `formato` (antes solo lo frenaba la descarga). La prueba `r17_facetas_clientes_y_aislamiento` ya no espera 200 del editor: afirma el 403 con y sin categoría.
- **2. `estado` inválido al guardar/reemplazar es 400, nunca 500 (R22).** La entrada valida el texto contra el enum del viaje (`planificado|en_curso|completado|cancelado`) antes de ligarlo; fuera de ahí, 400 `datos_invalidos` sin efectos. Prueba `r22_estado_invalido_al_guardar_es_400_no_500`. (El caso de uso repite la misma validación como defensa.)
- **3. El PDF lleva referencia, filtros por nombre y desglose (R26).** `InformeArchivo` ganó `referencia` y `desglose`: en el periodo consultado la referencia es la hora de cálculo de esa consulta (`texto_de_instante(hora_calculo)`) y el desglose es `tipos_incidencia`; en una copia guardada la referencia es `calculado_en` **de la copia** (no la de la descarga) y el desglose el guardado en su detalle. Los filtros se expresan en nombres: cliente, unidad (el económico; en el periodo se resuelve antes de cerrar la transacción) y estado. La tabla de la primera página ahora empieza debajo de todas las líneas de metadatos (antes se encimaban con los indicadores). Prueba `r26_pdf_lleva_referencia_desglose_y_filtros_por_nombre`, que mueve el `calculado_en` guardado a otra fecha y comprueba que el PDF trae esa hora, no la de hoy.
- **4. Nombre de archivo sin id (R21/R26).** Las descargas de una copia guardada se llaman `informe-ejecutivo-{desde}-{hasta}.pdf|.csv` (tipo y fechas ISO); el periodo ya iba así (`informe-{vista}-{desde}-{hasta}`), queda afirmado por la misma prueba `r26_nombre_de_archivo_con_tipo_y_fechas_sin_id`.
- **6. El «?» se conserva, pero se declara (R26, enmienda del leader 2026-12-17 en design §9).** Si algún texto del modelo trae un carácter que la Inter no tiene, el PDF termina con el aviso «Algunos caracteres no se pueden mostrar en este archivo y aparecen como “?”. En pantalla se ven completos.» — en la última página bajo la tabla, o en una página extra si no cabe (cuenta en el tope de 500). Sin sustituciones no hay aviso. Prueba `r26_pdf_con_sustituciones_avisa_al_final_y_sin_ellas_no` (extrae el texto con `pdftotext`).
- **7. Fuera las funciones puras sin uso.** Borradas `cruza_periodo` y `salida_en_periodo` de `domain/informes.rs` y sus tres pruebas unitarias; los bordes viven ahora contra la consulta real: `r19_ejecutivo_por_salida_de_patio` afirma por folio la medianoche exacta (PER-6 entra), un segundo antes (PER-7 queda fuera), el cancelado (PER-8) y el tramo sin salida de PER-1 sin sumar. Mutación comprobada: cambiar el filtro SQL a `salida_patio IS NULL` tumba `r19_…` y se revirtió.
- **8. Semilla de bordes (R17/R19).** La semilla de `informes_periodo` incluye un viaje cancelado (PER-8), un tramo sin `salida_patio` programada (2007) y un viaje sin `fecha_fin` (PER-2, cruza por su inicio), más PER-6/PER-7 de los bordes de medianoche; los totales esperados se ajustaron a mano (KPI 8, ejecutivo 4).
- **9. Las opciones de cliente incluyen a quien solo tiene cancelados (R17).** `facetas_de_clientes` ya no excluye tramos cancelados: el cliente 3, cuyo único viaje del periodo es PER-9 cancelado, aparece en `facetas.clientes` (afirmado en `r17_…`).

Resultados de esta sección: `informes_archivos` 10/10, `informes_periodo` 5/5 e `informes_paridad` 2/2 contra `tracker_dev_16` (`--test-threads=1`); `cargo test --lib` 138/138 (incluidos los 6 de `pdf.rs`); `cargo clippy --all-targets -- -D warnings` y `cargo fmt --check` limpios en todo el árbol; `git diff --check` limpio. Sin commit, como manda el encargo. No se tocaron los archivos de tracker-oc2 ni de la parte 3.

---

## Sección 2k — cierre: trazabilidad, documentos y resumen (2026-12-17, tracker-oc3)

Origen: `encargo-2k.md`, solo mi parte (los puntos 1–4 de tracker-oc2 van en su informe). Sin commit.

- **Trazabilidad (R17–R41).** `specs/migracion-importar-informes/traceability.md` quedó llena de R17 a R41 con la prueba que comprueba cada requisito, verificada leyendo el cuerpo de la prueba y no solo su nombre (la columna del commit la completa el leader). Dos anotaciones honestas en la propia tabla: **R27** — el CSV de diagnósticos de un lote es de la parte 1 y no tiene prueba de API en este árbol (el de detalle de informes sí: `r27_csv_con_escape_y_orden_de_la_vista`); y **R39** — axe, 44 × 44, los cuatro anchos y el movimiento reducido están en el e2e, pero el foco visible de 2 px y el retorno de foco en estos diálogos no tienen aserción propia en ese spec.
- **Prueba de contrato nueva (R41).** `api/tests/lectura_openapi.rs::r41_el_contrato_publica_importacion_e_informes_con_sus_errores` afirma las trece operaciones de importación e informes con su éxito y sus errores, las cabeceras `Idempotency-Key`/`If-Match` donde tocan, los parámetros `vista_informe`/`formato`/`categoria` y `If-Match` de `GET /viajes`, el tipo `application/pdf` de la descarga y los códigos `limite_excedido`/`archivo_invalido`. Mutación: cambiar la ruta del PDF en la anotación la tumba; revertida y verde de nuevo.
- **Documentos (R41).** En `docs/api-v2.md`, sección nueva «Informes (16): operaciones v2» (vista solo monitoreo, descarga con versión obligatoria, límites, hora de la copia en el PDF) y la fila `inf-pdf-sustituciones` en las diferencias deliberadas. En `docs/security.md`, tres filas nuevas en «Entradas externas»: la vista del periodo, las descargas PDF/CSV (límites, plaza única, 30 s, neutralización de fórmulas, «?» declarado, nombre sin id y datos que nunca salen) y `/informes` (la copia la calcula el servidor; `estado` inválido es 400). En `docs/stack.md` §5, la fila de krilla/skrifa quedó con el uso real: versiones fijadas, licencias (BSD-2-Clause agregada a `deny.toml` por `arrayref`; Inter OFL 1.1 versionada en `api/assets/` con su licencia), motivo frente a `printpdf` y los límites del diseño §9.
- **Resumen de la parte.** `progress/impl_migracion-importar-informes.md`: qué quedó construido, las decisiones (pieza común de periodo, copia calculada por el servidor, PDF con krilla/skrifa, sin Sheets por URL, bordes contra la SQL real), los resultados reales y los riesgos abiertos (plaza única de Excel pendiente de la parte 1, R27 y R39 parciales anotados).

Resultados de esta sección: `lectura_openapi` 8 pruebas con 1 roja ajena —`r27_el_contrato_de_la_web_esta_al_dia`— porque el contrato versionado aún no se regenera tras el `viaje_id` opcional de tracker-oc2, que está en curso en este mismo árbol (su punto 4 del encargo 2k; no es de esta parte y no lo toqué); la nueva R41 pasa. `cargo clippy --all-targets -- -D warnings` limpio; `cargo fmt --check` rojo solo en las líneas en curso de oc2 en `routes/informes.rs` (su `estado` deduplicado), que no formateé para no pisar su trabajo en vuelo — mis archivos quedaron formateados con `bash scripts/format`. `git diff --check` limpio en lo mío. No se tocaron los archivos de oc2 ni de la parte 3.

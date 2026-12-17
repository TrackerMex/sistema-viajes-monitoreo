# Cobertura comprobada de la 16 (tracker-sq2): R1–R13 y R16–R28

Fecha: 2026-12-17. Worktree `importar-16`. Revisión de solo lectura sobre lo que ya tiene commit (`HEAD` al empezar), con las pruebas leídas en el árbol y las mutaciones en una copia de `$TMPDIR` sacada con `git archive HEAD | tar -x`. R14 y R15 no se cuentan (en curso). La 23 y demás features ajenas no se tocan.

Cómo se juzga cada obligación: **Cubierta** si hay una prueba que afirma esa obligación justo; **Débil** si la prueba existe pero solo cubre el caso fácil (se dice qué falta); **Sin prueba** si no encontré ninguna que la afirme. Leí el cuerpo de las pruebas que cito, no solo su nombre.

## R-id por R-id

### Importación (R1–R13, R16)

| R | Obligación | Prueba | Estado |
|---|---|---|---|
| R1 | Cualquier ruta exige sesión y rol efectivo antes del recurso o del archivo; 401/403/MFA/403 de rol/503 de indisponibilidad | `importaciones_plantillas.rs::r7_solo_admin_401_403_mfa_403_otros_roles_y_perdida_de_rol` (una ruta), `importaciones_diagnosticos.rs::r27_csv_solo_admin_y_lotes_propios` (otra) | **Débil**: no hay una prueba que recorra todas las rutas de importación con la matriz completa de sesión/rol; solo dos rutas la tienen, y ninguna afirma el orden «sesión antes que el archivo» con un multipart inválido (lo que pide el encargo-1 para R1) |
| R2 | Solo `admin` en todas las operaciones, cliente activo, plantilla del cliente | `importaciones_plantillas.rs::r7_solo_admin_...` y `r7_plantillas_activas_...`; `importaciones_alta.rs::r16_aplicar_con_rol_perdido_es_403` | **Débil**: cubierto para plantillas y alta; no lo vi para `hojas`, `vistas-previas` y `confirmaciones` (R14/R15 en curso) |
| R3 | 503 `solo_lectura` con la fase apagada o ilegible antes del cuerpo y otra vez dentro de la tx | `importaciones_alta.rs::r16_aplicar_con_fase_apagada_es_503` | **Débil**: una sola ruta; no vi la segunda comprobación dentro de la transacción (apagar la fase entre la guarda y el commit) para ninguna |
| R4 | Alcance por cliente, 404 uniforme, lista vacía, RLS | `importaciones_plantillas.rs::r7_plantillas_activas_...` (lista del cliente); `importaciones_diagnosticos.rs::r27_csv_solo_admin_y_lotes_propios` (lote ajeno) | **Débil**: no hay una prueba de RLS directa (con el filtro explícito desactivado) para plantillas, lotes ni diagnósticos, que es lo que pide R4 |
| R5 | Evento por entidad y rollback total | `importaciones_plantillas.rs::r7_plantillas_activas_...` (evento de plantilla); `importaciones_alta.rs::r16_aplicar_choque_a_media_transaccion_revierte_todo` | **Débil**: el rollback por auditoría fallida de una plantilla/lote no está probado; el de alta sí |
| R6 | Parámetros, cabeceras, cuerpo y huella; repetir tras retirar; 409 con otra huella | `importaciones_plantillas.rs::r7_mapeo_invalido_y_reactivacion` (repetición y versión); `importaciones_paridad.rs` (mío, en curso) | **Débil**: no vi las cabeceras repetidas/desconocidas, la clave no UUID ni el 409 con otra huella para las rutas de importación; el 413/422 está en `importaciones_archivo.rs` y `r9_...` |
| R7 | Lista solo activas del cliente, orden, alta/actualización por nombre, reactivación, autor | `importaciones_plantillas.rs::r7_plantillas_activas_ordenadas_crear_actualizar_version_y_evento`, `r7_mapeo_invalido_y_reactivacion`, `r7_solo_admin_...` | **Cubierta** en lo esencial (leí las tres) |
| R8 | Libro único `.xlsx`, 25 MiB, calamine, 415/413/422, sin URL | `importaciones_archivo.rs::r8_hojas_encabezados_y_tipos_de_un_libro`, `r8_spike_calamine_fórmulas_y_tipos`, `r8_un_libro_protegido_con_macros_vinculos_u_objetos_no_se_procesa`, `r8_la_inspección_por_http`; `importaciones_excel_huecos.rs::h1…h8` | **Cubierta** |
| R9 | Límites de expansión, estructura, tiempo y fórmulas; sin lote | `importaciones_archivo.rs::r9_el_paquete_no_puede_engañar_a_quien_lo_lee`, `r9_límites_de_expansión`, `r9_la_selección_cabe_en_2000_filas_y_16_mib`, `r9_tiempo_y_memoria_agotados_cierran_el_proceso`; `importaciones_excel_huecos.rs::h5…h8` | **Cubierta** |
| R10 | Correspondencias, ambiguas/faltantes, reservadas, filtro de fecha, filas vacías | No encontré prueba de API en este árbol (las de vista previa son de R14/R15, en curso) | **Sin prueba** |
| R11 | Obligatorios, normalización, agrupación, folio único por cliente | Igual | **Sin prueba** |
| R12 | Reglas de 13/15, empalmes, medianoche, 20 tramos | Igual | **Sin prueba** |
| R13 | Tramos repetidos, ya importados, papelera, ampliación | Igual | **Sin prueba** |
| R16 | Alta atómica del lote, detector sin aviso, ficha contradictoria | `importaciones_alta.rs::r16_aplicar_crea_unidad_viajes_tramos_despachos_y_eventos`, `r16_aplicar_choque_a_media_transaccion_revierte_todo`, `r16_aplicar_segunda_vez_sobre_el_mismo_lote_declina`, `r16_aplicar_unidad_existente_con_otro_operador_no_aplica`, `r16_aplicar_con_rol_perdido_es_403`, `r16_aplicar_con_fase_apagada_es_503` | **Cubierta** en lo probado por la API; el detector de la 12 no lo vi afirmado en este árbol |

### Informes (R17–R28)

| R | Obligación | Prueba | Estado |
|---|---|---|---|
| R17 | KPI por viajes que cruzan el periodo inclusivo, todos sus tramos, cancelados incluidos, sin papelera; facetas | `informes_periodo.rs::r17_kpi_cruza_el_periodo_y_excluye_papelera`, `r17_facetas_clientes_y_aislamiento` | **Débil**: la semilla no tiene viajes cancelados (el requisito dice incluirlos) y no hay caso de `fecha_fin` nula; `GET /kpis/hoy` no se afirma contra su contrato anterior |
| R18 | Cada tramo en una sola categoría, cinco suman, retraso solo en completados, real igual no es retraso | `informes_periodo.rs::r18_cinco_categorias_suman_el_total`; `domain/informes.rs::pruebas::r18_los_cinco_conteos_suman_el_total_y_el_tardio_en_curso_no_es_con_retraso`, `r18_el_real_igual_al_programado_no_es_retraso_y_el_faltante_usa_el_reloj` | **Débil en la integración**: la prueba de API no tiene ningún tramo cancelado (solo afirma `cancelados == 0`), así que quitar la rama de cancelado del dominio no la haría caer; la unitaria del dominio sí lo cubre, pero el dominio no es la consulta real (ver «Pruebas que pasarían con el código mal»). |
| R19 | Ejecutivo por fecha local de salida de patio inclusiva; sin salida, fuera; GPS clasificado; vacío cero | `informes_periodo.rs::r19_ejecutivo_por_salida_de_patio` | **Cubierta** en lo esencial (leí el cuerpo: medianoche exacta y un segundo antes son de la siguiente vuelta del agente; aquí al menos hay tramo sin salida y cancelado) |
| R20 | Una vez por incidencia no anulada, resueltas incluidas, sin seguimiento, tipo normalizado, total coincide | `informes_periodo.rs::r20_incidencias_una_vez_y_separadas`; `domain/informes.rs::pruebas::r20_los_tipos_de_incidencia_se_normalizan_como_el_legado` | **Cubierta** |
| R21 | Matriz de roles, proyección del cliente, retiro por autor/admin, exclusión de datos internos | `informes_guardados.rs::r21_matriz_de_roles_y_proyeccion_cliente`, `r21_sql_directo_como_tracker_app_no_escribe_la_proyeccion`, `r21_tipos_de_incidencia_en_la_proyeccion_sin_texto_libre`, `r21_copia_del_cliente_sin_viaje_id` | **Cubierta** (leí la matriz: autor, título libre, teléfono, roles, heredado) |
| R22 | Guardar recalcula, rechaza filas/contadores/autor, 409 por versión, reemplazo con identidad y versión, 413 | `informes_guardados.rs::r22_guardar_recalcula_y_compara_version`, `r22_reemplazar_con_version_y_recibo`, `r22_tope_no_sobreescribe_la_copia_previa`, `r22_seleccion_vacia_y_fase_apagada_antes_del_400`, `r22_rol_perdido_a_media_peticion_es_403_no_500`, `r22_copia_repetida_409_da_referencia_a_la_existente`, `r22_estado_invalido_es_400_no_500`; `informes_archivos.rs::r22_estado_invalido_al_guardar_es_400_no_500` | **Cubierta** |
| R23 | Filtros antes de paginar, orden, total, detalle congelado, lista sin detalle | `informes_guardados.rs::r23_listado_y_detalle_congelado`, `r23_q_acentos_y_comodines_literales`, `r23_pagina_no_lee_detalles_ajenos` | **Cubierta** |
| R24 | Histórico distinguido, contadores originales, detalle cerrado, pertenencia incierta | `informes_guardados.rs::r24_historico_con_pertenencia_incierta`, `r24_error_de_base_en_pertenencia_se_propaga` | **Cubierta** |
| R25 | Retiro lógico con versión, 409 vieja, 404 retirada, viajes intactos | `informes_guardados.rs::r25_retiro_con_version`; `informes_paridad.rs::r40_paridad_informes_y_calculos` (retiro contra la foto) | **Débil**: la prueba cubre el autor; no vi afirmado el retiro de un heredado por admin ni el 404 de una segunda petición sobre el ya retirado en la misma prueba |
| R26 | PDF con título, periodo, filtros, referencia, resumen, todas las filas, numeración; límites; sin parcial | `informes_archivos.rs::r26_pdf_completo_sin_parciales`, `r26_pdf_del_periodo_con_version_y_csv_solo_ejecutivo`, `r26_version_vieja_al_descargar_el_periodo_da_409`, `r26_periodo_sin_filas_o_csv_en_kpis_o_cliente_da_error`, `r26_pdf_lleva_referencia_desglose_y_filtros_por_nombre`, `r26_nombre_de_archivo_con_tipo_y_fechas_sin_id`, `r26_pdf_con_sustituciones_avisa_al_final_y_sin_ellas_no`; `pdf.rs::pruebas::r26_pdf_determinista_y_completo` | **Débil en los límites**: ninguna prueba supera las 500 páginas ni los 25 MiB ni agota los 30 s (ver mutación 6) |
| R27 | CSV de detalle y de diagnósticos con encabezados, filas, orden, UTF-8, separación y escape | `informes_archivos.rs::r27_csv_con_escape_y_orden_de_la_vista`; `pdf.rs::pruebas::r27_csv_entrecomilla_crlf_y_neutraliza_formulas`; `importaciones_diagnosticos.rs::r27_csv_de_diagnosticos_en_orden_y_con_escape`, `r27_csv_solo_admin_y_lotes_propios` | **Cubierta** |
| R28 | Marcado, instrucciones PDF, enlaces y fórmulas como texto; sin contenido activo | `informes_archivos.rs::r28_sin_contenido_activo_y_detalle_no_disponible`, `r26_pdf_con_sustituciones_avisa_al_final_y_sin_ellas_no`; `pdf.rs::pruebas::r27_csv_entrecomilla_crlf_y_neutraliza_formulas` | **Cubierta** en CSV y PDF; el marcado en la web es de la parte 3 |

## Trazabilidad contra `specs/migracion-importar-informes/traceability.md`

No la edité. Lo que no cuadra:

- **R1–R16 están «pendiente»**, aunque ya hay pruebas con R-id para R7 (3), R8 (4), R9 (4), R16 (6), R27 (2) y R40/R41 (2). La tabla no refleja lo que existe.
- **R17**: cita `r17_facetas_clientes_y_aislamiento` con «roles cliente 403» y «faceta con solo cancelados»; la prueba real no tiene ningún cancelado en la semilla, así que no prueba eso.
- **R18**: cita las dos pruebas que existen, pero la de API no tiene cancelados.
- **R25**: cita `informes_paridad.rs::r40_paridad_informes_y_calculos` como «retiro contra la foto»; no leí ese cuerpo para confirmarlo (digo que lo supongo).
- **R26/R27/R28**: los nombres citados existen; falta el límite de páginas/bytes.
- **R40/R41**: citan archivos que yo acabo de escribir en este worktree (sin commit todavía): al momento de leer la tabla no estaban en HEAD. Eso es una fila que cita una prueba que aún no existe en lo publicado.

## Pruebas que pasarían con el código mal

- `r18_cinco_categorias_suman_el_total` no tiene ningún tramo cancelado: quitar la rama «Cancelado» del clasificador no la hace caer.
- `r17_kpi_cruza_el_periodo_y_excluye_papelera` no tiene viaje cancelado ni `fecha_fin` nula.
- Las pruebas de PDF no superan los límites (500 páginas, 25 MiB, 30 s): cambiar los topes no las hace caer.
- Las pruebas de R1/R2/R3 están repartidas en dos o tres rutas y no en todas.

## Mutaciones (diez obligaciones)

En la copia de `$TMPDIR` (`git archive HEAD | tar -x`), con `tracker_dev_16_sq2` y `CARGO_TARGET_DIR` propio. Cada mutación se aplica una vez, se corre la prueba indicada y se revierte. Se numeran una sola vez.


| # | Obligación rota | Mutación | Prueba que cayó | Resultado |
|---|---|---|---|---|
| 1 | Aislamiento por cliente en informes guardados | `0017`: quitar `c.autor_id = tracker_usuario_actual()` de la política de `informes_guardados` del monitorista | `informes_guardados::r21_matriz_de_roles_y_proyeccion_cliente` | **Sobrevive**: la política de `informes_control` (otra capa) sigue ocultando lo ajeno. No es hueco, pero la prueba no cubre la primera barrera sola |
| 2 | Quién puede retirar | `0017`: quitar `(admin OR autor)` del `UPDATE` de `tracker_informe_retirar` | `informes_guardados::r25_retiro_con_version` | **Sobrevive**: la política `cambiar_informes` de `informes_control` vuelve a exigir admin o autor. La comprobación de la función no está probada por sí sola |
| 3 | Inmutabilidad/versión al reemplazar | `0017`: quitar `x.version = version_esperada` del `UPDATE` de `tracker_informe_reemplazar` | `informes_guardados::r22_reemplazar_con_version_y_recibo` | **Sobrevive**: el caso en Rust ya compara la versión antes de llamar. Barrera redundante sin prueba directa |
| 4 | Cálculo de indicadores (cancelado) | `domain/informes.rs`: quitar la rama `cancelado` de `clasificar_tramo` | `domain::informes::pruebas::r18_los_cinco_conteos…` | **Detectada** (solo en la unitaria; la de API no tiene cancelados) |
| 5 | Fórmulas en el CSV | `pdf.rs`: `neutralizar_formula` sin el apóstrofo | `pdf::pruebas::r27_csv_entrecomilla_crlf_y_neutraliza_formulas` | **Detectada** |
| 6 | Límites del PDF | `pdf.rs`: `MAX_PAGINAS_PDF` 500 → 10 000 | `informes_archivos::r26_pdf_completo_sin_parciales` | **Sobrevive**: ninguna prueba supera el tope de páginas (hueco real) |
| 7 | Alta del lote: operador de la unidad | `casos/importaciones/aplicar.rs`: quitar la comprobación operador/unidad | `importaciones_alta::r16_aplicar_unidad_existente_con_otro_operador_no_aplica` | **Detectada** |
| 8 | Evento del informe sin datos de más | `casos/informes/guardados.rs`: agregar `titulo` al evento | `informes_guardados::r22_guardar_recalcula_y_compara_version` | **Detectada** (la restricción de la 0017 rechaza) |
| 9 | Filtro temporal del ejecutivo | `db/informes_periodo.rs`: quitar el tope `hasta` de la fecha de salida | `informes_periodo::r19_ejecutivo_por_salida_de_patio` | **Detectada** |
| 10 | Alta del lote: conteos del cierre | `casos/importaciones/aplicar.rs`: `cerrar_lote(…, 0, afectados, 0)` | `importaciones_alta::r16_aplicar_crea_unidad_viajes_tramos_despachos_y_eventos` | **Detectada** |

Resumen: **6 detectadas y 4 sobrevivientes**. Tres sobreviven por una segunda barrera (no son huecos de seguridad, sí de prueba directa) y una, el tope de páginas del PDF, es un hueco real: agregar una prueba que pida un PDF de más de 500 páginas (o bajar `MAX_PAGINAS_PDF` en una prueba con un modelo grande).

Cada mutación se aplicó una vez sobre la copia y se revirtió; la copia queda intacta en `$TMPDIR`.


# Cobertura cláusula por cláusula — mapa-en-vivo (R1–R13)

Revisión del 2026-12-17 (encargo-9-oc3). Cada cláusula se lee contra la
prueba que fallaría si el código no la cumple. **Cubierta**: hay prueba que
afirma justo esa obligación. **Débil**: hay prueba cerca pero no afirma
esta cláusula (se dice qué falta). **Sin prueba**: no hay prueba efectiva
hoy en el árbol (incluye «escrita pero sin implementar»).

| Req | Cláusula | Prueba (`archivo::nombre`) | Estado |
|---|---|---|---|
| R1 | Existen `ubicaciones` y `posiciones_gps` con `geography(Point,4326)` y `geocerca Polygon` | `mapa_ingesta.rs::r1_columnas_geograficas_indices_y_clave_de_deduplicacion` | Cubierta |
| R1 | Índices GIST espaciales | La misma (exige `gist punto` y `gist geocerca`) | Cubierta (existencia; ningún uso en consulta) |
| R1 | Índice `(unidad_id, ts DESC)` | La misma | Cubierta |
| R1 | Índice `(unidad_id, cliente_id, ts DESC)` para la última posición (design §Esquema) | La misma (agregada en la vuelta 6) | Cubierta |
| R1 | Deduplicación `(unidad_id, ts)` | La misma (inserta repetida y exige violación única) | Cubierta |
| R1 | Monitoreo lee todo; cliente, solo sus posiciones | `mapa_ingesta.rs::r1_un_cliente_solo_ve_sus_posiciones_y_ninguna_ubicacion_aun_con_sql_directo` (incluye rol mentido en memoria y usuario inexistente) | Cubierta |
| R1 | Ubicaciones solo monitoreo (design) | La misma (0 lugares para clientes) | Cubierta |
| R1 | Nadie con sesión escribe posiciones ni ubicaciones; sin DELETE (design §6) | `mapa_ingesta.rs::r1_nadie_con_sesion_escribe_posiciones_y_un_cliente_no_cambia_ubicaciones` | Cubierta |
| R1 | Funciones con `search_path` pg_temp al final y EXECUTE mínimo | `mapa_ingesta.rs::r1_las_funciones_dejan_pg_temp_al_final_y_solo_las_ejecuta_quien_debe` | Cubierta |
| R1 | Texto del lugar normalizado (sin acentos/mayúsculas/espacios) | `mapa_ingesta.rs::r1_un_lugar_se_reconoce_…` | Cubierta |
| R2 | Latitud `-90..90` y longitud `-180..180` (bordes incluidos) | `domain/gps.rs::pruebas::r2_bordes_de_coordenadas_velocidad_y_rumbo`; `mapa_gps.rs::r2_ingesta_fuera_de_rango_es_400_nunca_500`; `mapa_funciones.rs::r2_registrar_coordenadas_en_el_borde_y_no_finitas` | Cubierta |
| R2 | No finitos (NaN, ±Inf, 1e400) rechazados | Las mismas + `mapa_gps.rs::r2_la_guarda_sql_detiene_nan_porque_postgres_lo_ordena_arriba` | Cubierta |
| R2 | Velocidad `>= 0` finita | `r2_bordes_de_coordenadas…`; `r2_ingesta_fuera_de_rango…` | Cubierta |
| R2 | Rumbo `0..360` | Las mismas | Cubierta |
| R2 | Instante: formato RFC 3339 y ventana (5 min futuro / 30 días) | `domain/gps.rs::pruebas::r2_bordes_del_instante`; `mapa_funciones.rs::r2_registrar_instante_en_el_borde`; `r2_ingesta_fuera_de_rango…` | Cubierta |
| R2 | Rechazo sin guardar nada (inválido y no autenticado) | `r2_ingesta_fuera_de_rango…` (0 filas), `r2_ingesta_sin_secreto_o_apagado_es_401` | Cubierta |
| R2 | Idempotente: repetir no duplica y responde igual de bien (202) | `mapa_gps.rs::r2_ingesta_acepta_repetida_y_guarda_una_sola_vez`; `mapa_funciones.rs::r2_registrar_guardada_repetida…` | Cubierta |
| R2 | Ambigua y desconocida indistinguibles hacia afuera | `mapa_gps.rs::r2_ingesta_ambigua_y_desconocida_dan_la_misma_respuesta` | Cubierta |
| R2 | Corre en convivencia sin `EscrituraNativa`/`confirmar_escritura` | `mapa_gps.rs::r2_r3_en_convivencia_el_receptor_guarda_y_la_purga_borra` (fase apagada de forma explícita) | Cubierta |
| R2 | Proveedor falso para pruebas (`falso` no arranca en producción) | `mapa_gps.rs::r2_proveedor_falso_publica_y_el_servicio_registra`; el no-arranque en `main.rs` no tiene prueba | Débil: falta afirmar que el servidor no arranca con `falso` |
| R2 | Secreto constante y mínimo de longitud al configurar | `mapa_gps.rs::r2_un_secreto_corto_impide_arrancar_y_no_se_muestra` | Cubierta |
| R2 | Límite de peticiones 429 por origen + tras proxy de confianza | `mapa_gps.rs::r2_ingesta_pasado_el_limite_es_429` (con `Retry-After`), `r2_origen_detras_del_proxy_y_dos_origenes`, `r2_los_fallos_no_gastan_la_cuota_del_proveedor` | Cubierta |
| R2 | Cuerpo ≤ 64 KiB (413), solo JSON (415), JSON estricto (400) | `mapa_gps.rs::r2_ingesta_cuerpo_grande_413_y_tipo_no_json_415`, `r2_cuerpo_json_estricto` (repetidas, NUL, profundo, número enorme, inválido, identificador vacío, longitud) | Cubierta |
| R3 | Elimina únicamente lo anterior a 90 días (el borde exacto se queda) | `mapa_gps.rs::r3_retencion_purga_por_lotes_y_no_dos_a_la_vez`; `mapa_funciones.rs::r3_purgar_en_el_borde_de_90_dias_y_por_lotes` | Cubierta |
| R3 | Sin bloquear lecturas en vivo (lotes, SKIP LOCKED) | `mapa_gps.rs::r3_la_purga_no_bloquea_lecturas_ni_ingesta` (con `statement_timeout` corto, no `sleep`) | Cubierta |
| R3 | Sin dos pasadas a la vez | `r3_retencion…` (llave advisory tomada por otra sesión → 0) | Cubierta |
| R3 | Una pasada cancelada no deja la llave tomada | `mapa_gps.rs::r3_una_pasada_cancelada_no_deja_la_llave_tomada` | Cubierta |
| R3 | Corre siempre, también en convivencia | `mapa_gps.rs::r2_r3_en_convivencia_el_receptor_guarda_y_la_purga_borra` | Cubierta |
| R4 | `km_restantes = ST_Distance × 1.25 / 1000` | `domain/eta.rs::pruebas::r4_calculo_normal_con_velocidad_mayor_a_10_y_sinuosidad` (80 000 m → 100 km a mano); de la base a la respuesta, `mapa_en_vivo.rs::r5_el_mapa_del_viaje_…` y `r4_lo_que_recibe_el_receptor_sale_…` | Cubierta |
| R4 | `avance_pct` 0–100 (recorte, total cero, restante > total) | `r4_total_cero_restante_mayor_que_total_sin_coords_y_no_finitos`; `r4_redondeo_con_medios_hacia_arriba` (62.5 → 63) | Cubierta |
| R4 | `detenido` = velocidad ≤ 2 con GPS reciente | `eta.rs::r4_borde_detenido_exactamente_2_kmh` y `r4_borde_antiguedad…` (1800 sí, 1801 no) | Cubierta |
| R4 | ETA con umbral único (>10 reciente; ≤10 → 60 km/h) | `eta.rs::r4_borde_exactamente_10_kmh_usa_velocidad_operativa_60` (valor exacto 21 386 s) | Cubierta |
| R4 | ETA/`km` nulos sin posición ni geocodificación, nunca inventados | `eta.rs::r4_total_cero…`; `domain/mapa.rs::pruebas::r4_sin_posicion_o_sin_coordenadas_…`, `r4_una_posicion_vieja_de_antes_del_viaje_…`, `r4_un_reloj_adelantado_…`, `r4_a_los_30_minutos_justos_…` (con reales y sin ellos) | Cubierta |
| R4 | Redondeos: km a 1 decimal con medios hacia arriba | `eta.rs::r4_redondeo_con_medios_hacia_arriba` (1.25 km → 1.3) | Cubierta |
| R4 | «Sin GPS» > 30 min: `detenido=false`, `eta` null (contrato-listo) | API: `mapa_en_vivo.rs::r4_detenida_vieja_y_sin_georreferenciar`, `r4_lo_que_recibe_el_receptor_sale_…`; web: `inicio.test.tsx::R12 (4b/3)`; dominio: `r4_borde_antiguedad…` | Cubierta |
| R5 | Sesión 401 / MFA 403 en ambas rutas | `mapa_en_vivo.rs::r5_piden_sesion_segundo_factor_y_rol` | Cubierta |
| R5 | Filtro por clientes + RLS; 404 en viaje ajeno | `r5_cada_cliente_ve_solo_…`, `r5_el_mapa_de_un_viaje_que_no_se_ve_es_404`, `r5_la_rls_y_el_filtro_de_cliente_bastan_cada_uno` (cada barrera sola, como `tracker_app`), `r5_perder_el_acceso_a_media_peticion_…` | Cubierta |
| R5 | 200 `no-store` con última posición, traza, paradas, eta, km, avance, velocidad, detenido | `r5_seguimiento_vivo_da_…`, `r5_el_mapa_del_viaje_trae_…`, `r5_fuera_de_curso_…`, `r5_con_dos_viajes_…`, `r5_el_operador_de_la_unidad_…`, `r5_la_traza_cabe_en_500_puntos_…`; coste: `r5_leer_la_ultima_posicion_y_la_traza_no_recorre_el_historial` | Cubierta |
| R5 | Aviso «Falta georreferenciar…» sin coordenadas origen/destino | `mapa_en_vivo.rs::r5_sin_georreferenciar_sale_el_aviso_y_la_posicion`; `domain/mapa.rs::pruebas::r5_sin_origen_o_sin_destino_…`; web: `MapaTracker.test.tsx::R9: sin coordenadas muestra…` | Cubierta |
| R6 | Lista de monitoreo, no verificados primero | `mapa_ubicaciones.rs::r6_get_ubicaciones_no_verificadas_primero_con_no_store` | Cubierta |
| R6 | PATCH guarda `punto` y valida rangos lat/lng | `r6_patch_ubicaciones_actualiza_y_registra_evento_en_misma_tx`; `r6_validaciones_rango_campo_desconocido_no_finito_y_404` | Cubierta |
| R6 | Cliente 403 `sin_permiso` en lista y PATCH | `r6_solo_monitoreo_401_403_mfa_403_clientes_y_perdida_de_rol_y_405` (+ `r6_los_rechazos_de_los_extractores_son_json_del_proyecto`) | Cubierta |
| R6 | Rol perdido a media petición → 403 (no lista vacía) | `r6_perder_el_rol_a_media_peticion_da_403` | Cubierta |
| R6 | Funciona en convivencia (sin escritura nativa) | `r6_patch_ubicaciones_funciona_durante_convivencia` | Cubierta |
| R6 | Evento de auditoría en la misma transacción | `r6_patch_ubicaciones_actualiza…` afirma la acción, `antes`, `despues` y que el actor va por nombre (nunca correo) | Cubierta |
| R6 | 401 sin sesión, 403 MFA, 405 con `Allow`, `no-store` | `r6_solo_monitoreo…` | Cubierta |
| R7 | Sondeo cada 30 s como base | `web/src/lib/api/mapa.ts` (`INTERVALO_SONDEO_MAPA_MS = 30_000`); `-seguimiento.test.tsx::R7 (4d/7): sondea a los 30 s…` | Cubierta |
| R7 | SSE de motor-reglas acelera cuando esté disponible | — | Sin prueba (no implementado en esta feature) |
| R8 | MapLibre + tiles OpenFreeMap positron sin API key | `MapaTracker.test.tsx::R8: usa estilo OpenFreeMap positron…`; `e2e/seguimiento.spec.ts::dibuja MapLibre…` (petición al estilo) | Cubierta |
| R8 | Estilo en grises sin colores de estado | `MapaTracker.test.tsx::R8: desatura capas vectoriales…`; `grisesDelEstiloMapa.test.ts` | Cubierta |
| R8 | Marcadores y capas fuera del estado de React (`useRef` imperativo) | `MapaTrackerLineas.test.tsx::R8: 50 actualizaciones…` (sin recrear marcadores, sin quitarlos, mismos nodos DOM) | Cubierta (encargo 11) |
| R9 | Marcador 44×44, tono de estado, aro blanco 2 px, ícono por estado, nombre accesible | `MapaTracker.test.tsx::R8/R9: dibuja marcadores 44×44 con aria-label…`; `e2e/seguimiento.spec.ts` (caja del marcador) | Cubierta (aro e ícono: `R9: el círculo del marcador…` y desaturación; el aro de 2 px solo se ve en la captura) |
| R9 | Recorrido en `texto`, retraso en `retraso`, programado punteado en `acento` | `MapaTrackerLineas.test.tsx::R9: recorrido en texto continuo…` y `R9: con retraso…` (leen `addLayer`; el recorrido queda encima desde `ca65909`) | Cubierta |
| R9 | Botones Acercar/Alejar/Centrar 44×44 en `fondo` con `flotante` | `R8/R9: dibuja marcadores… controles 44×44…` | Cubierta en tamaño/nombres; la sombra no se afirma |
| R9 | Leyenda siempre visible con ícono y texto por estado | La misma + e2e (leyenda dentro del lienzo) | Cubierta |
| R9 | Sin coordenadas: `Vacio` + texto de ruta personalizada | `MapaTracker.test.tsx::R9: sin coordenadas muestra…` | Cubierta |
| R10 | Ficha flotante (`shadow-flotante`) en Mapa y fija en Mixta | `FichaUnidadSombra.test.tsx::R10: flotante lleva shadow-flotante y la fija no` y por omisión | Cubierta (encargo 11) |
| R10 | Contenido: folio, último GPS y antigüedad, económico, chip, imagen `alt=""`, avatar+operador, chips, % en texto | `FichaUnidad.test.tsx::muestra datos, chips, porcentaje en texto, enlaces…` (folio, TN-101, operador, 72 km/h, 64 %, ETA 17:10, `alt=""`) | Cubierta |
| R10 | «Ver viaje» negro y «Compartir seguimiento» de la 19 | La misma (`href` con 420; botón Compartir presente) | Cubierta |
| R10 | Esc/cerrar 44×44 cierra y devuelve foco; al abrir, foco al título; si hay diálogo, Esc no cierra | `FichaUnidad.test.tsx` (tres pruebas: cierre con foco, `R10: Esc no cierra…`, `R10 (4d/2): al abrir…`), `-seguimiento.test.tsx::R10/R13 (4d/2)` | Cubierta |
| R11 | Destino «Seguimiento en vivo» (`MapPinned`), miga, h1, buscador ⌘K | `e2e/seguimiento.spec.ts` afirma miga y h1; el buscador por etiqueta en el mismo e2e | Cubierta |
| R11 | Segmentado Mapa·Mixta·Lista + «Compartir seguimiento» | e2e (modo Lista por Segmentado) | Cubierta en modo Lista; Mixta solo aparece en la prueba de foco |
| R11 | Lista lateral con Filtros, mapa y lista equivalente accesible | e2e (`complementary` «Lista de unidades», filtro Alertas) | Cubierta |
| R11 | Modo Lista: tabla propia de unidades (`shadcn/table`) | e2e (`table` «Unidades en seguimiento») | Cubierta |
| R11 | En móvil el destino va bajo «Más» si no cabe | `MarcoSeguimiento.test.tsx::R11: monitoreo lo tiene visible…` y `R11: administración también…` (listas reales de `destinosDeMonitoreo`; cabe entre los primeros cuatro y no va a «Más») | Cubierta (encargo 11) |
| R12 | Inicio: mini «Red en vivo», leyenda, ETA/velocidad/km/detenido | `inicio.test.tsx::R12: Inicio muestra «Red en vivo»…` + `(4b/3)` Sin GPS; e2e integración Inicio | Cubierta (web, API simulada) |
| R12 | Despacho con mapa y Viajes con columna ETA | `e2e/seguimiento-integracion.spec.ts` (Despacho, Viajes) | Cubierta (web) |
| R12 | Detalle y Mis viajes: ETA y mapa del trayecto | e2e integración (Detalle, Mis viajes «solo sus viajes»); `SeccionMapaDelViaje.test.tsx` | Cubierta (web) |
| R12 | Público: mapa+ETA con `mostrar_mapa`, sin operador si `mostrar_operador=false`, mínimos del enlace | `enlaces_publico.rs::r12_el_mapa_del_enlace_trae_lo_minimo` (lista cerrada de claves), `r12_sin_permiso_o_fuera_de_curso_…`, `r12_el_enlace_no_ensena_posiciones_…`, `r12_antes_del_primer_real_…`; cada barrera por separado: `ver_publico.rs::pruebas::r12_el_mapa_se_busca_solo_…` (API) y `mapa_funciones.rs::r12_enlace_mapa_matriz…` (SQL); e2e integración Público | Cubierta |
| R13 | Esqueleto cargando / vacío / error con «Reintentar» | `-seguimiento-error.test.tsx::R13: con datos viejos…` (aviso con fecha, un solo reintento, ficha conservada) y `R13: sin datos…`; `MapaTracker.test.tsx::R8/R13` (lista equivalente sin mapa) | Cubierta (encargo 11) |
| R13 | Textos largos parten sin truncar; 390 px apila y desplaza la tabla en su contenedor | `e2e/seguimiento-integracion.spec.ts::390 px: económico de 20 caracteres…` | Cubierta |
| R13 | Objetivos 44×44, contraste AA, axe a 1440 y 390, capturas comparadas con la referencia | `e2e/seguimiento.spec.ts::accesibilidad axe AA, objetivos táctiles 44×44…`; comparación manual en `comparacion-visual.md` (sin comparar píxeles en la suite, por encargo) | Débil en la suite; cubierta a mano en comparacion-visual.md |

## Mutaciones ejecutadas (10, en la copia, una numeración)

Copia en `/tmp/opencode/mapa20-copia` (sin `target/` ni `node_modules`;
`mapa_gps.rs` y `gps/mod.rs`/`config.rs` restaurados al commit `8edb85b`
porque el árbol trae pruebas nuevas sin implementar de otro agente).
Cada mutación se aplicó solo en la copia, se corrió la prueba y se
revirtió; el worktree nunca se rompió.

| # | Qué se rompió | Prueba que cayó |
|---|---|---|
| 1 | Política `ver_posiciones` a `USING (true)` | `mapa_ingesta.rs::r1_un_cliente_solo_ve_…` |
| 2 | `tracker_enlace_mapa` sin exigir `mostrar_mapa` | `mapa_funciones.rs::r12_enlace_mapa_matriz_…` |
| 3 | Regla de oro de ubicaciones: guardas del caso (lista y `exigir_monitoreo`) a no-op — la ruta siguió atajando al cliente en GET, pero la pérdida de rol a media petición dejó de dar 403 | `mapa_ubicaciones.rs::r6_solo_monitoreo_…_y_perdida_de_rol_y_405` |
| 4 | Secreto: comparación siempre verdadera | `mapa_gps.rs::r2_ingesta_sin_secreto_o_apagado_es_401` |
| 5 | Límite: `intentarlo` nunca bloquea | `mapa_gps.rs::r2_ingesta_pasado_el_limite_es_429` |
| 6 | Purga: la pasada devuelve 0 sin borrar | `mapa_gps.rs::r3_retencion_purga_…` |
| 7 | Umbral «Sin GPS» 30 min → 999 999 s | `domain/eta.rs::r4_borde_antiguedad_…` |
| 8 | `detenido` ignorando la vigencia (posición vieja) | `domain/eta.rs::r4_borde_antiguedad_…` |
| 9 | Latitud admitida hasta 91 | `domain/gps.rs::r2_bordes_de_coordenadas_…` |
| 10 | Futuro permitido de 5 min → 50 días | `domain/gps.rs::r2_bordes_del_instante` |

Nota de la 3: quitar solo la guarda del caso no tumbó la prueba (la ruta
`UsuarioMonitoreo` y la RLS sostienen el 403 de GET); cayó al quitar
también el re-chequeo dentro de la transacción, que es el que cubre la
pérdida de rol a media petición. La defensa en profundidad funciona, pero
ninguna prueba afirma por separado cada capa.

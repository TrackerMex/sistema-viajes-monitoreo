# Informe de la parte A · Programación (R1–R27, R43, R48, R49)

La API de esta parte está completa y en commit. `cargo test` completo pasa en la base propia de la 15: 630 pruebas, ninguna en rojo. No hay bloqueos.

## Qué te toca

1. **Base de datos.** La 0015 cambió en `6e79fd6`. En 5435 recreé la base `tracker` y ya tiene la versión nueva. Cualquier otra base con la 0015 anterior se tiene que recrear: `sqlx` rechaza la migración cambiada. No toqué `tracker_dev_15` (5433), que estaba en la 0011.
2. **Cuando se integre la 16** falta la prueba de un alta contra la confirmación de Excel (design §8): esa ruta no existe en esta rama. Puede usar `a_la_vez`, de `api/tests/comun/programar.rs`.

## Corrección de la 0015 (`6e79fd6`)

- **Una ruta activa toma todos los textos del tramo (R21).** Antes solo se actualizaban `ruta` e `instrucciones`; ahora también `origen`, `lugar_carga` y `destino`, como `materializar_ruta_historial_catalogo` del PHP. El dueño de las funciones tiene `UPDATE` sobre esas tres columnas y el evento `ruta_cambiada` trae los cinco campos.
- **Un texto vacío heredado ya no borra el del catálogo.** Es otro error que apareció al comparar con el PHP: un tramo importado con `ruta` o `instrucciones` vacías las borraba del catálogo al corregirlo. La función los trata como ausentes, igual que `null_if_empty`.
- **Firma de más de 2 600 bytes (R21, R30).** Programar con tres lugares llenos de emojis distintos daba 500. Ahora el viaje se guarda y la ruta no entra al catálogo; ocultarla responde 204.
- **Pruebas del otro informe.** Revisé `portal_cliente_cobertura.rs` y `portal_cliente_contrato.rs` antes de guardarlas. La de R48 resolvía una solicitud que no existía, así que habría pasado también con el admin: ahora crea la solicitud y comprueba que el admin sí puede y el editor no. Lo demás fue limpieza, sin cambiar lo que comprueban.

## Cierres del 2026-12-16 (`3e9b6c8`)

- **Tamaño del cuerpo.** El mayor cuerpo válido, sin espacios sobrantes, mide 695 662 bytes al programar y 696 063 al corregir: 20 tramos con 2 865 caracteres cada uno, y 12 bytes por carácter. Son 12 y no 6 porque un emoji cuenta como un carácter y se escapa con dos `\uXXXX`. El límite es 1 MiB en `POST /viajes` y `PATCH /viajes/{id}`; lo declara cada ruta en `routes/mod.rs`. Las demás siguen en 64 KiB, y ahí cabe el tramo más grande de `POST /viajes/{id}/tramos`.
- **Mensaje del 413:** «La petición supera el tamaño permitido.», sin número. En `web/` solo el contrato generado nombra el límite.
- **Horarios fuera del calendario (H1).** `revisar_tramo` responde 400 en el campo: «debe ser de un año entre el 1 y el 9999 en hora de Ciudad de México». Vale para las tres rutas. Si faltaran las fechas del viaje, ahora se revierte todo en vez de conservar las anteriores.
- **Ruta activa y firma larga (S1).** Enmendados el diseño, R21 y R30, con prueba de la firma larga. El código de la ruta activa quedó incompleto hasta `6e79fd6`.

## Commits

| Commit | Qué trae |
|---|---|
| `833d711` | Contrato completo de la 15 y primera versión de la 0015 |
| `71b870f` | Reglas de programación y `casos.json`, compartido con la web |
| `f3f0296` | Empalmes, bloqueos compartidos y eventos del editor |
| `6535b43` | Programar, agregar tramos y corregir; `dia_captura` |
| `e71784c` | Pruebas de concurrencia y de permisos en la base |
| `fc955a2` | Bloqueo común del catálogo de rutas, índice del folio y documentos |
| `0d6dbb3` | 405 con los métodos de cada ruta |
| `3e9b6c8` | Cuerpo de hasta 1 MiB, horarios fuera del calendario y prueba de la firma larga |
| `6e79fd6` | Ruta activa con todos sus textos y firma de hasta 2 600 bytes (último cambio de la 0015); pruebas de cobertura y del contrato |

## Requisito → prueba → commit

La tabla completa, con las pruebas de cobertura y las de la web, es `specs/migracion-portal-cliente/traceability.md`.

Abreviaturas, todas en `api/tests/` salvo las dos últimas:

- `P` = `portal_cliente_programar.rs`, commit `6535b43`
- `T` = `portal_cliente_tramos.rs`, commit `6535b43`
- `S` = `portal_cliente_permisos.rs`, commit `e71784c`
- `C` = `portal_cliente_concurrencia.rs`, commit `e71784c`
- `D` = `api/src/domain/programacion.rs`, commit `71b870f`
- `K` = `api/src/routes/captura.rs`, commit `833d711`

| R | Pruebas |
|---|---|
| R1 | `S::r1_r2_sesion_rol_y_fase_van_antes_que_el_envio` |
| R2 | `S::r1_r2_sesion_rol_y_fase_van_antes_que_el_envio`, `S::r2_r48_con_la_escritura_apagada_la_base_tampoco_deja` |
| R3 | `P::r3_lo_que_no_es_del_cliente_responde_igual_que_lo_que_no_existe`, `T::r3_un_viaje_o_un_tramo_que_no_puede_ver_es_404` |
| R4 | `P::r4_un_campo_de_monitoreo_es_403_antes_que_cualquier_400`, `S::r4_la_api_rechaza_cada_campo_de_monitoreo_al_agregar_y_al_corregir`, `S::r4_r48_las_funciones_no_alcanzan_las_columnas_de_monitoreo`, `K::r4_busca_campos_de_monitoreo_en_la_raiz_y_en_cada_tramo` |
| R5 | `P::r5_r12_nombra_el_primer_campo_que_falta_o_que_no_cumple`, `T::r5_los_errores_de_una_correccion_usan_el_numero_del_tramo`, `S::r5_una_clave_repetida_se_rechaza_tambien_dentro_de_un_tramo`, `K::r5_cada_error_nombra_el_campo_y_la_regla_sin_repetir_el_valor`, `K::r5_distingue_ausente_de_nulo_y_respeta_los_limites`, `P::r5_r11_el_viaje_valido_mas_grande_se_guarda_y_un_byte_mas_es_413` (`3e9b6c8`), `T::r5_r25_la_correccion_valida_mas_grande_se_guarda_y_un_byte_mas_es_413` (`3e9b6c8`), `T::r5_r23_el_tramo_valido_mas_grande_cabe_en_64_kib` (`3e9b6c8`), `P::r5_r16_un_horario_fuera_del_calendario_es_400_y_no_guarda_nada` (`3e9b6c8`), `T::r5_r16_un_horario_fuera_del_calendario_es_400_al_agregar_y_al_corregir` (`3e9b6c8`) |
| R6 | `P::r6_r7_si_falla_un_evento_se_revierte_todo_sin_contar_el_error`, `S::r6_sin_base_responde_503_sin_detalles` |
| R7 | `P::r11_r20_r21_r22_guarda_el_viaje_completo_en_una_operacion`, `P::r6_r7_si_falla_un_evento_se_revierte_todo_sin_contar_el_error`, `T::r25_corrige_el_viaje_sus_tramos_y_sus_despachos_en_una_operacion`, `T::r25_sin_cambios_responde_200_sin_eventos` |
| R8 | `P::r8_repetir_un_envio_confirmado_da_lo_mismo_aunque_ya_sea_otro_dia`, `T::r8_r9_una_repeticion_se_responde_antes_de_comparar_la_version`, `C::r8_el_mismo_envio_dos_veces_a_la_vez_crea_un_solo_viaje` |
| R9 | `T::r8_r9_una_repeticion_se_responde_antes_de_comparar_la_version`, `T::r9_un_cambio_de_monitoreo_vence_la_version_del_cliente`, `C::r9_dos_correcciones_con_la_misma_version_solo_confirman_una` |
| R10 | `C::r10_dos_viajes_de_la_misma_unidad_solo_confirman_uno`, `C::r10_el_mismo_operador_en_dos_unidades_solo_confirma_una`, `C::r10_el_mismo_folio_en_dos_unidades_solo_confirma_uno`, `C::r10_intercambiar_operadores_a_la_vez_no_se_interbloquea`, `C::r10_reasignar_un_operador_contra_una_reapertura`, `C::r10_un_alta_contra_la_restauracion_de_la_papelera`, `C::r10_corregir_o_agregar_contra_un_alta_de_la_misma_unidad`, `C::r10_relee_lo_que_cambio_mientras_esperaba_el_bloqueo`, `C::r10_r21_el_alta_espera_al_cierre_que_suma_el_uso_de_sus_rutas` (`fc955a2`) |
| R11 | `P::r11_r20_r21_r22_guarda_el_viaje_completo_en_una_operacion`, `P::r11_un_viaje_admite_veinte_tramos_y_no_veintiuno`, `P::r5_r11_el_viaje_valido_mas_grande_se_guarda_y_un_byte_mas_es_413` (`3e9b6c8`) |
| R12 | `D::r12_a_r16_casos_compartidos_con_la_web`, `D::r12_a_r16_se_informan_en_orden`, `P::r5_r12_nombra_el_primer_campo_que_falta_o_que_no_cumple` |
| R13 | `D::r12_a_r16_casos_compartidos_con_la_web`, `P::r13_r14_r15_los_horarios_van_en_orden_y_los_tramos_encadenados` |
| R14 | `D::r12_a_r16_casos_compartidos_con_la_web`, `D::r14_un_tramo_heredado_sin_descarga_termina_con_el_ultimo_dia_del_viaje`, `P::r13_r14_r15_los_horarios_van_en_orden_y_los_tramos_encadenados`, `T::r14_r23_tras_un_tramo_sin_descarga_se_sale_al_dia_siguiente` |
| R15 | `D::r12_a_r16_casos_compartidos_con_la_web`, `P::r13_r14_r15_los_horarios_van_en_orden_y_los_tramos_encadenados` |
| R16 | `D::r12_a_r16_casos_compartidos_con_la_web`, `P::r16_hoy_es_el_dia_de_mexico_hasta_la_medianoche`, `C::r16_r26_la_medianoche_que_pasa_mientras_espera_cuenta`, `P::r5_r16_un_horario_fuera_del_calendario_es_400_y_no_guarda_nada` (`3e9b6c8`), `T::r5_r16_un_horario_fuera_del_calendario_es_400_al_agregar_y_al_corregir` (`3e9b6c8`) |
| R17 | `P::r17_un_empalme_de_la_unidad_o_del_operador_es_409`, `api/src/domain/horarios.rs::r17_r28_a_un_tramo_heredado_se_le_estiman_los_dias_del_viaje` (`f3f0296`) |
| R18 | `P::r18_el_operador_del_viaje_queda_asignado_a_la_unidad` |
| R19 | `P::r19_r20_un_folio_no_se_repite_ni_pisa_un_despacho`, `esquema_indices.rs::r19_el_folio_normalizado_se_busca_por_su_indice` (`fc955a2`) |
| R20 | `P::r11_r20_r21_r22_guarda_el_viaje_completo_en_una_operacion`, `P::r19_r20_un_folio_no_se_repite_ni_pisa_un_despacho` |
| R21 | `P::r11_r20_r21_r22_guarda_el_viaje_completo_en_una_operacion`, `P::r21_completa_la_ruta_del_catalogo_y_no_reactiva_la_oculta`, `C::r10_r21_el_alta_espera_al_cierre_que_suma_el_uso_de_sus_rutas` (`fc955a2`), `P::r21_r30_una_firma_de_mas_de_700_caracteres_no_entra_al_catalogo` (`3e9b6c8`), `P::r21_r30_una_firma_de_mas_de_2600_bytes_no_entra_al_catalogo`, `T::r21_r25_un_texto_vacio_heredado_no_borra_el_del_catalogo` y `portal_cliente_cobertura.rs::r21_completar_una_ruta_activa_toma_todos_los_campos_no_vacios` (`6e79fd6`) |
| R22 | `P::r11_r20_r21_r22_guarda_el_viaje_completo_en_una_operacion`, `T::r23_agrega_un_tramo_al_final_con_su_despacho_su_ruta_y_sus_fechas`, `T::r25_corrige_el_viaje_sus_tramos_y_sus_despachos_en_una_operacion`, `T::r5_r16_un_horario_fuera_del_calendario_es_400_al_agregar_y_al_corregir` (`3e9b6c8`) |
| R23 | `T::r23_agrega_un_tramo_al_final_con_su_despacho_su_ruta_y_sus_fechas`, `T::r23_valida_el_tramo_nuevo_contra_el_ultimo_y_contra_los_empalmes`, `T::r14_r23_tras_un_tramo_sin_descarga_se_sale_al_dia_siguiente`, `T::r23_un_viaje_no_pasa_de_veinte_tramos`, `T::r5_r23_el_tramo_valido_mas_grande_cabe_en_64_kib` (`3e9b6c8`) |
| R24 | `T::r24_a_un_viaje_terminado_no_se_le_agregan_tramos` |
| R25 | `T::r25_corrige_el_viaje_sus_tramos_y_sus_despachos_en_una_operacion`, `T::r25_sin_cambios_responde_200_sin_eventos`, `T::r5_r25_la_correccion_valida_mas_grande_se_guarda_y_un_byte_mas_es_413` (`3e9b6c8`) |
| R26 | `D::r26_la_causa_sale_en_el_orden_de_la_matriz`, `T::r26_la_ventana_de_correccion_termina_a_medianoche_de_mexico`, `T::r26_responde_la_causa_del_primer_tramo_que_no_se_puede_corregir`, `C::r16_r26_la_medianoche_que_pasa_mientras_espera_cuenta` |
| R27 | `T::r27_revisa_lo_que_cambia_y_a_sus_vecinos_pero_no_lo_demas`, `T::r27_el_viaje_corregido_no_se_empalma_ni_repite_folio_con_otros`, `T::r27_un_tramo_que_deja_de_tener_despacho_unico_se_revierte`, `T::r5_r16_un_horario_fuera_del_calendario_es_400_al_agregar_y_al_corregir` (`3e9b6c8`) |
| R30 (la parte de la firma larga) | `P::r21_r30_una_firma_de_mas_de_700_caracteres_no_entra_al_catalogo` (`3e9b6c8`), `P::r21_r30_una_firma_de_mas_de_2600_bytes_no_entra_al_catalogo` (`6e79fd6`) |
| R43 | `T::r43_cada_tramo_trae_su_dia_de_captura_en_hora_de_mexico` |
| R48 | `S::r48_la_base_solo_deja_programar_al_editor_y_por_sus_funciones`, `S::r4_r48_las_funciones_no_alcanzan_las_columnas_de_monitoreo`, `S::r2_r48_con_la_escritura_apagada_la_base_tampoco_deja`; las listas de permisos de `auth_rls.rs` y `convivencia_rol_api.rs` (`833d711`) |
| R49 | `lectura_openapi.rs::r26_openapi_31_con_operaciones_unicas_sesion_parametros_y_errores`, `lectura_openapi.rs::r27_el_contrato_de_la_web_esta_al_dia` (ya existían; el contrato nuevo entró en `833d711` y `6535b43`), `lectura_comun.rs::r1_otro_metodo_es_405_sin_consultar_la_base` (`0d6dbb3`) |

## Lo más delicado

- **Regla de oro en tres capas.** La API responde 403 a cada campo de monitoreo, las funciones `tracker_prog_*` no reciben ninguno y su dueño no tiene permiso sobre esas columnas. Cada capa tiene su prueba sin depender de las otras.
- **Concurrencia.** `a_la_vez` retiene el bloqueo de un recurso, manda las dos peticiones y lo suelta cuando PostgreSQL confirma que las dos esperan. Si una no llega a esperar, la prueba falla. Contra reaperturas, restauraciones y correcciones se prueban los dos órdenes.
- **Un defecto mío, corregido en `fc955a2`.** El alta y el cierre de tramos de la 13 tomaban bloqueos distintos sobre el catálogo de rutas y podían interbloquearse.
- **Medianoche.** R16 y R26 usan el reloj fijado un segundo antes y en la medianoche de México, y también cuando el día cambia mientras la petición espera.
- **405 (`0d6dbb3`).** La propuesta de B no funcionaba: cuando corre ese filtro, Axum ya eligió el manejador, y HEAD llegaba al de GET. Ahora cada ruta declara sus métodos.

## Archivos

- **Base:** `db/migrations/0015_portal_cliente.sql`, su sección en `db/migrations/README.md` y `db/produccion/arranque.sql`.
- **Dominio:** `api/src/domain/{programacion,horarios,roles}.rs`.
- **Casos:** `api/src/casos/viajes/{programar_viaje,agregar_tramo,corregir_programacion,programacion,obtener_viaje,mod}.rs`.
- **Consultas:** `api/src/db/{programacion,viajes_del_portal,viajes,eventos,version}.rs`.
- **Rutas:** `api/src/routes/{programacion,viajes,captura,envio,respuestas,auth,mod,openapi}.rs` y `api/src/error.rs`.
- **Pruebas:** las cuatro `portal_cliente_*` de la tabla, `portal_cliente_{cobertura,contrato}.rs`, `api/tests/comun/{programar,clerk}.rs` y `api/tests/fixtures/programacion/casos.json`.
- **Contrato:** `web/src/lib/api/{openapi.json,tipos.ts}`.
- **Documentos:** códigos de error en `docs/conventions.md`, el 405 en `docs/api-v2.md` y las pruebas aprobadas que cambiaron, con su motivo, en `progress/impl_migracion-portal-cliente.md`.

## Comprobaciones

Sobre `6e79fd6`, con `DATABASE_URL=postgres://tracker:tracker@localhost:5435/tracker`:

| Comando | Resultado |
|---|---|
| `cargo test` | 630 pasan, 0 fallan, 6 ignoradas |
| `cargo test --test portal_cliente_{programar,tramos,permisos,concurrencia,cobertura,contrato}` | 17, 21, 7, 12, 12 y 1 pasan (incluidas en las 630) |
| `cargo clippy --all-targets -- -D warnings` y `cargo fmt --check` | Sin avisos |
| `docker exec tracker-pruebas-15 aplicar-migraciones` | 0001 a 0011 y 0015 aplicadas |
| `pnpm generar:api` y `pnpm typecheck` | Sobre `3e9b6c8`: regenerado, en commit y sin errores. Después no cambió el contrato |

Las 6 ignoradas ya lo estaban: piden Clerk, el build de Vite o Docker.

No corrí `./init.sh`, Vitest ni Playwright.

## Decisiones que no estaban en la spec

Todas son técnicas. Dime si cambias alguna.

1. **Folio de un viaje en la papelera.** Con la misma unidad, fecha y número de tramo, el alta responde 409 `folio_repetido`, aunque R19 solo mira fuera de la papelera. Sin eso, el despacho nuevo quedaría sin vínculo (R20) y el cliente no podría corregirlo.
2. **Corregir exige que cada tramo conserve su despacho** (R27). Un tramo heredado sin salida de patio se vincula por la fecha de inicio del viaje: si la corrección la mueve, responde `sin_despacho`, salvo que el mismo envío complete esa salida.
3. **Tramos cancelados.** Al cambiar el folio, su despacho también lo recibe, para no quedar suelto.
4. **Viaje heredado sin operador.** Al agregar un tramo se compara solo por unidad.
5. **Evento `viaje_corregido`** cuando los tramos cambian las fechas del viaje (R22), con la función `tracker_prog_actualizar_fechas`, que el diseño no nombra.
6. **La `version` del editor es distinta de la de monitoreo**, porque RLS no le deja ver los eventos. Cada uno compara la suya.
7. **Al repetir un envío** (R8) la respuesta es el viaje como está en ese momento, no una copia de la primera.
8. **Una corrección sin cambios** responde 200 aunque ya sea otro día: R25 va antes que R26.

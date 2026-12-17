# Informe de la parte 1: enlace con sesión, migración y papelera

R1 a R6 y R19 están completos. La vista pública (R7–R9) ya corre contra la función real de `0016_enlaces.sql`.

Commits: `b8d1f0c` (migración y contrato), `7186929` (código y pruebas), `590b710` (documentos).

## Requisitos y pruebas

Archivos en `api/tests/`. Todas las pruebas entraron en `7186929`.

| R-id | Pruebas |
|---|---|
| R1 | `enlaces_acceso.rs::r1_crear_devuelve_el_enlace_y_deja_su_evento`, `::r1_un_enlace_nuevo_reemplaza_al_activo`, `::r1_uno_vencido_no_estorba_ni_deja_evento_de_revocado`, `::r1_dos_personas_a_la_vez_dejan_un_solo_enlace`, `::r1_el_token_no_sale_en_eventos_recibos_trazas_ni_errores`, `::r1_r6_los_eventos_de_un_enlace_tienen_dueno_y_campos_cerrados`; `enlaces_validacion.rs::r1_repetir_el_envio_devuelve_el_mismo_enlace_sin_rotarlo`, `::r1_la_misma_clave_con_otros_datos_es_un_conflicto`, `::r1_repetir_el_envio_de_un_enlace_apagado_es_un_conflicto`; `enlaces_fase.rs::r1_r3_r4_con_la_escritura_apagada_503_y_sin_cambios`; `../src/domain/enlaces.rs::r1_el_token_tiene_32_bytes_es_distinto_cada_vez_y_no_sale_en_debug`, `::r1_la_huella_es_el_sha256_del_texto_del_token` |
| R2 | `enlaces_acceso.rs::r2_ver_devuelve_el_activo_o_404` |
| R3 | `enlaces_acceso.rs::r3_actualizar_conserva_el_token_y_lo_omitido`, `::r3_una_vigencia_que_ya_paso_no_mata_el_enlace`, `::r3_guardar_lo_mismo_no_deja_evento`, `::r3_r4_sin_enlace_activo_404`; `enlaces_validacion.rs::r3_repetir_un_cambio_no_lo_aplica_dos_veces` |
| R4 | `enlaces_acceso.rs::r4_revocar_apaga_la_url_y_borra_el_token`, `::r3_r4_sin_enlace_activo_404` |
| R5 | `enlaces_validacion.rs::r5_lo_omitido_toma_su_valor_por_defecto`, `::r5_un_cuerpo_invalido_nombra_el_campo_y_no_cambia_nada`, `::r5_la_ruta_la_clave_y_el_tipo_se_comprueban`; `../src/domain/enlaces.rs::r5_solo_hay_tres_vigencias_en_horas_exactas` |
| R6 | `enlaces_acceso.rs::r6_el_editor_de_un_cliente_no_toca_los_viajes_de_otro`, `::r6_un_lector_recibe_403_y_sin_sesion_401`, `::r6_head_y_otros_metodos_no_se_permiten`, `::r6_rls_aisla_a_los_clientes_con_sql_directo`, `::r6_ningun_rol_de_la_api_lee_la_huella`; `enlaces_fase.rs::r6_la_sesion_y_el_rol_van_antes_que_la_fase_y_la_fase_antes_que_el_cuerpo`, `::r6_rls_no_deja_escribir_enlaces_con_la_fase_apagada`; `auth_rls.rs::r14_tracker_app_solo_lee_las_26_tablas_y_el_catalogo_de_emergencias` y las `r16_*` |
| R7, R8 (la función) | `enlaces_acceso.rs::r7_el_retraso_y_el_operador_son_los_del_detalle`, `::r7_r8_la_funcion_solo_devuelve_lo_visible_y_permitido`; `enlaces_publico.rs::r8_los_cuatro_casos_dan_el_mismo_404`, ahora con el viaje en la papelera; `convivencia_rol_api.rs::r25_reaplicar_rechaza_roles_con_permisos_ajenos_sin_corregirlos`, con un dueño sin superusuario |
| R19 | `enlaces_acceso.rs::r19_la_papelera_revoca_el_enlace_y_restaurar_no_lo_revive`, `::r19_un_tramo_no_revoca_y_el_ultimo_si`, `::r19_un_alta_que_espera_a_la_papelera_no_deja_un_enlace_vivo` |
| Contrato | `lectura_openapi.rs::r1_r8_el_enlace_publica_sus_cinco_rutas_y_solo_la_publica_va_sin_sesion` |

## Comandos y resultado

Con `DATABASE_URL` en 5437 y `CARGO_BUILD_JOBS=4`:

| Comando | Resultado |
|---|---|
| Pruebas nuevas antes de implementar | 29 fallan (404 de los manejadores provisionales) y 2 pasan: permisos de la migración y orden de guardas, ya hechos en `b8d1f0c` |
| `cargo test` completo, sobre el código de `7186929` | 635 pasan, 0 fallan, 6 ignoradas (10 min) |
| `cargo clippy --all-targets -- -D warnings` | sin avisos |
| `bash scripts/format --check` de `api/src`, `api/tests` y los documentos | al día. El SQL no tiene formateador |
| `cargo run -- openapi` contra `openapi.json` | iguales |
| `pnpm --dir web typecheck` | pasa, en `b8d1f0c` |

Roturas a propósito: quitar la revocación en la papelera pone en rojo dos pruebas de R19; cambiar el bloqueo del viaje, la tercera. Quitar el filtro por cliente de la consulta no rompe nada porque RLS responde igual: son dos barreras y las pruebas no separan la primera.

No corrí `./init.sh` ni las pruebas de navegador.

## Decisiones

1. **Reintento sin guardar el token.** El recibo guarda `{"enlace_id": n}`. Un reintento vuelve a leer el enlace y arma la misma URL. Si ya se desactivó, se reemplazó o venció, responde 409 `conflicto` («Ese enlace ya no está activo. Crea uno nuevo.», `AppError::EnlaceInactivo`).
2. **Revocar borra el token en claro.** Quedan la fila y su huella.
3. **La vigencia cuenta desde la creación, también en `PATCH`.** Si el plazo pedido ya pasó, 400 sin cambios, para que guardar no mate el enlace en silencio.
4. **Los eventos de un enlace tienen campos cerrados** por una restricción de `bitacora_eventos`: permisos y vencimiento. Guardar lo mismo no deja evento, y cerrar uno ya vencido tampoco.
5. **El mismo bloqueo por viaje que la papelera.** Un alta simultánea no deja un enlace vivo en un viaje eliminado.
6. **La función pública recorta en la base.** Sin permiso, ni el operador ni los horarios salen de PostgreSQL. No abre con el cliente o la unidad inactivos. Un viaje cancelado sí abre y se ve cancelado.
7. **`tracker_enlace_publico` pertenece al dueño de las tablas.** No hizo falta un rol nuevo ni tocar `arranque.sql`. `db/seguimiento_publico.rs` quedó igual.
8. **Un cuerpo inválido da 400 antes de mirar el viaje**, exista o no.

## Archivos fuera de mi lista

Ninguno era de otra parte, salvo el último:

- `routes/respuestas.rs`: código `limite`.
- `routes/envio.rs`: admite `{}` solo en el `POST` de enlaces.
- `tests/comun/{mod,enlaces}.rs`, `tests/lectura_openapi.rs` y `tests/convivencia_rol_api.rs`.
- `routes/seguimiento_publico.rs` (parte 2): solo el nombre de dos esquemas. `Tramo` pisaba el del detalle y la web no compilaba.

## Pendiente para el leader

- **Trazabilidad.** No toqué `traceability.md` porque otra parte lo está editando. Faltan R1–R6 y R19: salen de la tabla de arriba con `7186929`.
- **`regreso_origen_real`.** La función ya lo entrega con horarios, pero el DTO público de la parte 2 no lo expone.
- **Despliegue.** Hay que definir `API_PROXIES_DE_CONFIANZA` con la red de Traefik; si no, todos comparten un solo límite. El token viaja en la ruta, así que conviene confirmar que el proxy no guarde registro de accesos de `/api/v2/s/` ni de `/s/`.
- **Unión con otras ramas.** `auth_rls.rs` espera 5 políticas de `INSERT` en `bitacora_eventos`. Si otra migración suma una, hay que ajustar el número.
- **Firma de commits.** `5d9dafb` y `9ee4b82` llevan otro `Co-Authored-By`, no el que pide el encargo.

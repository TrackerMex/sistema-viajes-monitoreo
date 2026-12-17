# Informe 1 — API de mensajes, avisos y campana (23, R1–R9)

Las tres partes (A, B y C) están integradas y en commit. Ningún caso provisional queda.

| Commit | Qué trae |
|---|---|
| `ca7b19a` | Migración `0018_mensajes_viaje.sql`, seis rutas y contrato para la web |
| `b86a341` | Casos, consultas, reglas, pruebas, `docs/api-v2.md` y `docs/security.md` |
| `94a9143` | Pruebas que faltaban según las mutaciones |

## R-id → prueba → commit

`V` = `api/tests/mensajes_viaje.rs`, `K` = `api/tests/mensajes_campana.rs`, `A` = `api/tests/mensajes_avisos.rs`,
`D` = `api/src/domain/mensajes.rs`, `L` = `api/src/db/mensajes_lecturas.rs`. Sin marca, la prueba está en `b86a341`;
con (†), en `94a9143`. La migración y las rutas de todos los requisitos están en `ca7b19a`.

| R-id | Pruebas |
|---|---|
| R1 | `V::r1_todas_las_rutas_piden_sesion_y_nunca_se_guardan_en_cache` |
| R2 | `V::r2_la_conversacion_trae_sus_campos_exactos_en_orden`, `V::r2_abre_en_lo_mas_reciente_y_antes_de_va_hacia_atras`, `V::r2_un_parametro_invalido_o_un_mensaje_de_otro_viaje_da_400`, `V::r2_un_viaje_que_no_se_ve_da_siempre_el_mismo_404`, `V::r2_rls_aisla_la_conversacion_sin_ningun_filtro`, `V::r2_rls_de_los_mensajes_aisla_por_si_sola` (†), `K::r2_r3_r7_r8_las_consultas_filtran_por_cliente_aun_sin_rls` (†) |
| R3 | `V::r3_los_cuatro_roles_envian_con_su_origen_y_dejan_un_evento`, `V::r3_el_cuerpo_lleva_de_1_a_2000_caracteres_y_ningun_campo_mas`, `V::r3_un_viaje_que_no_se_ve_da_el_mismo_404_sin_guardar_nada`, `V::r3_en_convivencia_responde_solo_lectura_antes_que_el_cuerpo`, `V::r3_repetir_la_clave_devuelve_el_mismo_mensaje_sin_duplicarlo`, `V::r3_envios_simultaneos_con_la_misma_clave_dejan_un_mensaje`, `V::r3_un_reintento_no_recupera_un_mensaje_de_un_cliente_que_ya_no_es_suyo`, `V::r3_sin_evento_no_queda_el_mensaje`, `V::r3_un_mensaje_no_cambia_la_version_del_viaje`, `V::r3_perder_el_acceso_antes_de_escribir_da_403`, `V::r3_perder_el_acceso_tras_la_comprobacion_da_403` (†), `V::r3_perder_el_acceso_mientras_escribe_da_403`, `V::r3_rls_fija_autor_origen_viaje_y_fase_de_un_mensaje`, `V::r3_un_evento_solo_puede_ser_de_un_mensaje_propio_y_sin_su_texto`, `V::r3_rls_de_los_recibos_de_un_lector` |
| R4 | `V::r4_los_demas_metodos_dan_405_con_sus_metodos_permitidos`, `V::r4_la_base_no_deja_editar_ni_borrar_un_mensaje_ni_a_un_admin` |
| R5 | `A::r5_cliente_recibe_403_sin_permiso_y_otros_metodos_405_con_allow` |
| R6 | `A::r6_solo_lectura_responde_503_antes_que_400_del_cuerpo`, `A::r6_viaje_o_tramo_no_visible_responde_404_identico`, `A::r6_valida_mensaje_y_tramo_id_en_cuerpo`, `A::r6_telefono_operador_respaldo_unidad_codificacion_y_evento_sin_telefono`, `A::r6_telefonos_de_la_ficha_que_no_sirven_dan_400_y_no_500`, `A::r6_idempotencia_sin_telefono_en_huella_y_409_si_cambia_cuerpo`, `A::r6_dos_envios_a_la_vez_con_la_misma_clave_dejan_un_aviso`, `A::r6_perder_el_acceso_a_media_peticion_da_403`, `A::r6_rol_perdido_a_media_peticion_da_403_y_sql_directo_tracker_app_bloqueado` (reforzada en †), `A::r6_aviso_con_tramo_id_responde_201_y_evento_lleva_tramo_numero`, y en `D` las cuatro `r6_…` y `r3_r6_el_tope_cuenta_caracteres_sin_los_espacios_de_los_lados` |
| R7 | `K::r7_monitoreo_ve_solo_mensajes_del_cliente_con_sus_campos_y_orden`, `K::r7_cliente_ve_monitoreo_y_regla_pero_no_lo_suyo_y_sin_ajenos_vacio`, `K::r7_solo_lectura_se_deriva_de_la_fase_aun_con_la_base_llena`, `K::r7_r8_la_campana_ve_los_mismos_viajes_que_la_conversacion`, `K::r7_mas_de_50_conversaciones_se_cuentan_completas`, `K::r7_rol_perdido_a_media_peticion_es_403_no_500`, `L::r7_la_campana_usa_los_indices_parciales` |
| R8 | `K::r8_marcar_una_y_todas_solo_tocan_lo_propio`, `K::r8_marcar_nunca_retrocede_ni_resucita_leidos`, `K::r8_una_marca_que_espera_a_otra_no_la_hace_retroceder` (†), `K::r8_capacidad_apagada_da_503_de_las_marcas_antes_que_el_400`, `K::r8_viaje_ajeno_o_en_papelera_es_404_y_no_toca_filas` |
| R9 | `V::r9_una_regla_publica_su_mensaje_con_su_evento`, `V::r9_el_mensaje_de_una_regla_avisa_al_cliente`, `V::r9_si_el_motor_revierte_no_queda_nada`, `V::r9_rechaza_textos_invalidos_viajes_ocultos_y_la_convivencia`, `V::r9_solo_el_servicio_puede_firmar_como_una_regla`, `V::r9_una_tabla_temporal_no_engana_a_la_funcion` |

También cubren la 0018 `auth_rls` (tablas, columnas y políticas) y `convivencia_escritura`, que recorre todas las
escrituras del contrato.

## Por qué cambió `api/src/db/recibos.rs`

El recibo es lo último que escribe un envío. Si la persona pierde su acceso entre el evento y el recibo, la RLS de
`recibos_escritura` lo rechaza con `42501`. `Recibo::confirmar` lo convertía en 500, y la regla es que perder el rol a media
petición da 403. Ahora da `403 sin_permiso`. La transacción se revierte igual que antes: no queda nada guardado.

`confirmar` es compartido, así que el cambio alcanza a todas las escrituras con recibo:

- viajes (`casos/guardar_viaje.rs`), incidencias y papelera;
- solicitudes de cambio;
- catálogos: unidades, operadores, contactos, números de emergencia y rutas frecuentes;
- alta de cliente, de usuario y combinada en administración;
- crear y actualizar el enlace público.

En ellas solo cambia esa carrera, de 500 a 403. La clave repetida sigue dando 409 y los demás errores siguen igual. Las
pruebas de esas rutas pasan sin tocarlas.

## Qué corregí al integrar B y C

- **Teléfonos (C).** Una extensión se pegaba a los dígitos, y `0123456789` y `+47 1234 5678` recibían el `52` de México: el
  enlace abría el chat de otro número. Ahora el número termina en la primera letra, uno que empieza con 0 da 400 y uno con
  `+` conserva su código de país.
- **Envíos (A y C).** El aviso no tomaba el bloqueo del viaje, leía el viaje antes de reservar la clave y respondía al 409
  con otro texto. Perder el acceso al guardar daba 500. Los dos envíos comparten ahora `casos/mensajes/envio.rs`:
  bloqueos, visibilidad, reintento, evento y recibo.
- **Operador de otro cliente (C).** Un operador de otro cliente asignado por error a la unidad ya no se usa.
- **Campana (B).** Contaba viajes que el detalle no abre (cliente o unidad inactivos, o sin tramos vigentes): el aviso no se
  podía abrir ni marcar como leído. Ahora usa la misma visibilidad que la conversación.
- **Capas.** `domain` ya no usa `AppError` ni `db` importa tipos de `casos`.
- **Índices.** La prueba de B medía consultas escritas aparte y con `enable_seqscan` apagado. Ahora mide la consulta real, como
  `tracker_app`, con 40 000 mensajes.

La corrección de C (`tramo_numero` en el evento) llegó antes de integrar y está incluida con su prueba.

## Mutaciones

Rompí 21 puntos de permisos, aislamiento e idempotencia, y de la migración 0018. Quedan detectados 20:

- 17 cayeron a la primera.
- 3 no los notaba nadie y ahora sí: leer avisos con un rol cliente (la prueba contaba con la tabla vacía), el `42501` al
  insertar el mensaje y la política de mensajes sin la ayuda de la de viajes.
- 1 sobrevive y no cambia el resultado: quitar la reserva de la clave. El bloqueo del viaje ya ordena los envíos
  repetidos a un mismo viaje. Se conserva por ser el orden de las demás escrituras.

Todo se revirtió: `git diff` sobre `api/src` y `db` quedó vacío.

## Comandos y resultados

Con `CARGO_BUILD_JOBS=4` y `DATABASE_URL` de `tracker_dev_23`:

| Comando | Resultado |
|---|---|
| `cargo test --test mensajes_viaje`, `mensajes_campana`, `mensajes_avisos` | 30, 12 y 11, sin fallas |
| `cargo test --lib` | 102, sin fallas |
| `auth_rls`, `bitacora_global`, `lectura_openapi`, `convivencia_rol_api`, `esquema_paridad` | 16, 17, 7, 2 y 23, sin fallas |
| Las cinco `administracion_*` | 47, sin fallas |
| Recibos: `monitoreo_*`, `enlaces_*`, `portal_*`, `notificaciones_*` | sin fallas |
| `convivencia_escritura` | falló la primera vez: esperaba el texto general en las marcas nuevas. R8 pide el de la 12; actualicé la prueba y pasa |
| `cargo clippy --all-targets -- -D warnings` y `scripts/format --check` | limpios |
| `pnpm --dir web generar:api` | el contrato no cambió |

No corrí `./init.sh` (así lo pide el encargo), ni las pruebas de importador, Clerk, fotografías del PHP y esquema de
producción, ni las de la web.

## Decisiones que la spec no fijaba

- Los eventos usan las entidades `mensaje` y `aviso_operador`, no `viaje`: un mensaje no vence la versión de un formulario
  abierto. Salen en la bitácora general y no en la del detalle.
- La campana trae hasta 50 conversaciones y `no_leidos` cuenta todas.
- `tramo_id: null` da 400. Un `{id}` mal formado da 404, como en el detalle.
- Un teléfono del operador que está pero no sirve da 400, sin pasar al de la unidad.
- El evento de una regla lo escribe la función SQL de la 0018 y no `db/eventos.rs`: `tracker_servicio` no escribe tablas.
- La 0018 cambia dos políticas de `recibos_escritura` (0007) para admitir a `cliente_lector`, que también envía mensajes.
- Fuera del reparto toqué `routes/notificaciones.rs` (tres funciones pasan a `pub(super)`), `tests/comun/mod.rs` y
  `tests/convivencia_escritura.rs`.

## Pendiente

- `specs/mensajes-viaje/traceability.md` y las casillas de `tasks.md`: no las toqué; la tabla de arriba sirve para llenarlas.
- `api/target/avisos` y `api/target/campana` (3.9 GB cada una) son compilaciones de C y B, fuera de git. Se pueden borrar
  cuando ellos terminen.

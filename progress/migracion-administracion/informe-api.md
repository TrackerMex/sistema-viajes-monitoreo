# Informe de la API — `migracion-administracion` (14)

Rama `feat/migracion-administracion`, sin push. Cubre R1–R7 y R9–R18 del lado de la API y la base. R8 y la parte de
operador de R9, R12, R14, R16 y R17 están en [informe-operador.md](informe-operador.md); las pantallas, en
[trazabilidad-web.md](trazabilidad-web.md).

## Qué quedó

- Las nueve operaciones de `/api/v2/admin` del contrato, con sus tipos web generados.
- La migración `0012_administracion.sql`: `usuarios.origen`, `password_hash` nulo solo en fichas nativas, catálogo
  cerrado de auditoría, bloqueo administrativo, comprobación del último admin, y las ocho funciones
  `tracker_admin_*` del rol `tracker_administracion`. Detalle en [sql.md](sql.md).
- El importador reconoce `origen` como columna nativa, y `clerk sincronizar` no ve las fichas nativas.
- `docs/api-v2.md` (contrato, errores y equivalencia con el PHP) y `docs/security.md`.

## Archivos

- Base: `db/migrations/0012_administracion.sql`, `db/produccion/arranque.sql`.
- API: `api/src/domain/administracion.rs`, `api/src/db/{administracion,vinculos,mod}.rs`,
  `api/src/casos/administracion/`, `api/src/routes/administracion.rs`, `api/src/routes/administracion/`,
  `api/src/routes/{envio,respuestas,openapi,mod}.rs`, `api/src/error.rs`, `api/src/importador/{catalogo,plan}.rs`.
- Web generado: `web/src/lib/api/{openapi.json,tipos.ts}`.
- Pruebas nuevas: `api/tests/administracion_{base,lectura,clientes,usuarios,paridad}.rs`,
  `api/tests/comun/administracion.rs`.
- Pruebas que ya existían y cambié: `convivencia_rol_api.rs`, `esquema_paridad.rs`, `produccion_esquema.rs`,
  `lectura_openapi.rs`, `lectura_recursos.rs`.

## Requisito → prueba → commit

Los archivos están en `api/tests/`: `ba` = `administracion_base.rs`, `le` = `administracion_lectura.rs`,
`cl` = `administracion_clientes.rs`, `us` = `administracion_usuarios.rs`, `pa` = `administracion_paridad.rs`,
`oa` = `lectura_openapi.rs`, `ro` = `convivencia_rol_api.rs`. El commit es el que añadió la prueba.

| R | Prueba | Commit |
|---|---|---|
| R1 | `le::r1_solo_entra_un_admin_con_segundo_factor_y_antes_de_mirar_el_cuerpo`, `le::r1_r15_los_get_no_se_guardan_ni_aceptan_parametros_y_otro_metodo_es_405` | `7741b7a` |
| R2 | `le::r2_el_catalogo_de_clientes_cuenta_sin_multiplicar_y_ordena_por_nombre_e_id` | `7741b7a` |
| R3 | `le::r3_el_catalogo_de_cuentas_distingue_rol_origen_revision_y_vinculo`, `le::r3_la_version_cambia_con_lo_editable_y_no_con_lo_demas` | `7741b7a` |
| R4 | `le::r4_el_resumen_usa_el_hoy_de_mexico_con_la_papelera_y_cinco_recientes`, `le::r4_el_dia_del_resumen_cambia_a_medianoche_de_mexico_y_no_de_utc` | `7741b7a` |
| R2, R3, R4 | `pa::r2_r3_r4_los_tres_get_coinciden_con_sus_fotografias` | `54bf863` |
| R5 | `cl::r5_r16_el_alta_crea_un_cliente_activo_y_repetir_la_clave_no_lo_duplica`, `cl::r5_un_nombre_repetido_da_409_y_un_slug_repetido_lleva_sufijo`, `cl::r5_dos_altas_a_la_vez_del_mismo_nombre_crean_un_cliente` | `1e8e723` |
| R6 | `cl::r6_renombrar_conserva_slug_y_estado_y_un_nombre_ajeno_da_409`, `cl::r6_un_duplicado_importado_puede_guardar_su_nombre_actual`, `cl::r6_sin_version_da_428_con_una_vieja_412_y_sin_fila_404`, `cl::r6_de_dos_ediciones_con_la_misma_version_gana_una` | `1e8e723` |
| R7 | `us::r7_r16_el_alta_guarda_ficha_decision_y_clientes_y_queda_pendiente_de_vinculacion`, `us::r7_un_alta_rechazada_no_deja_nada_y_un_correo_ocupado_conserva_su_cuenta`, `us::r7_dos_altas_a_la_vez_con_el_mismo_correo_crean_una_cuenta` | `1e8e723` |
| R5, R6, R7, R10, R12 | `pa::r5_r6_r7_r10_r12_las_tres_escrituras_dejan_lo_del_php_o_su_diferencia_declarada` (22 fotografías) | `54bf863` |
| R9 | `us::r9_r16_cambiar_nombre_y_rol_es_atomico_y_vale_desde_la_siguiente_peticion`, `us::r9_un_rol_automatico_o_pendiente_pasa_a_ser_una_decision`, `us::r9_los_cambios_de_rol_no_permitidos_no_guardan_ni_el_nombre`, `us::r9_la_version_la_vence_tambien_un_cambio_del_operador` | `1e8e723` |
| R10 | `us::r10_r16_el_alta_combinada_crea_o_elige_el_cliente_en_una_operacion`, `us::r10_un_rechazo_revierte_tambien_el_cliente_nuevo` | `1e8e723` |
| R10, R15, R16 | `us::r10_r15_r16_un_fallo_a_la_mitad_revierte_todo_y_no_expone_lo_capturado` (falla la auditoría después de crear el cliente; respuesta y trazas sin el correo) | `54bf863` |
| R11 | `us::r11_r16_reemplazar_los_clientes_cambia_el_alcance_con_el_mismo_token`, `us::r11_un_conjunto_invalido_no_deja_cambios_y_un_inactivo_se_conserva_o_retira`, `us::r11_un_monitorista_sin_clientes_los_recibe_y_despues_pasa_a_cliente_editor` | `1e8e723` |
| R11 | `us::r11_de_dos_reemplazos_con_la_misma_version_gana_uno` | `54bf863` |
| R11 | `routes::administracion::entrada::pruebas::r11_los_ids_repetidos_son_un_conjunto` (unitaria) | `7741b7a` |
| R12 | `us::r12_r16_la_baja_corta_el_acceso_al_instante_y_conserva_todo` | `1e8e723` |
| R12, R14 | `us::r12_r14_el_estado_de_un_admin_es_del_operador_y_el_ultimo_no_se_quita` | `1e8e723` |
| R13 | `cl::r13_desactivar_un_cliente_quita_el_alcance_sin_borrar_nada_y_reactivarlo_lo_devuelve` | `1e8e723` |
| R14 | `ba::r14_el_ultimo_admin_cuenta_rol_estado_vinculo_y_baneo` | `ed23178` |
| R14 | `us::r14_un_cambio_web_espera_al_operador_y_revalida_al_actor` | `1e8e723` |
| R15 | `cl::r15_una_entrada_invalida_no_escribe_ni_repite_lo_que_llego`, `us::r15_r16_ni_la_bitacora_ni_los_recibos_guardan_correos` | `1e8e723` |
| R15 | `domain::administracion::pruebas::{r15_un_nombre_va_recortado_en_un_renglon_y_hasta_150_caracteres, r15_un_correo_se_normaliza_y_se_valida_sin_pasar_de_190}`, `routes::administracion::entrada::pruebas::r15_rechaza_lo_desconocido_lo_nulo_y_lo_de_otro_tipo_sin_repetirlo` (unitarias) | `7741b7a` |
| R15 | `oa::r15_administracion_publica_cada_mutacion_con_su_cabecera_y_sus_errores` | `54bf863` |
| R16 | `ba::r16_el_evento_del_operador_lleva_su_identidad_y_no_admite_datos_de_identidad` | `ed23178` |
| R16 | `ba::r16_admin_y_monitorista_leen_los_eventos_administrativos_y_ningun_cliente_los_ve` | el de la enmienda (abajo) |
| R16 | `cl::r16_si_falla_la_auditoria_no_queda_el_cambio` | `1e8e723` |
| R17 | `le::r17_en_convivencia_se_consulta_y_toda_escritura_contesta_solo_lectura` | `7741b7a` |
| R18 | `ba::r18_el_rol_de_las_operaciones_no_entra_ni_salta_rls_y_sus_funciones_estan_cerradas`, `ba::r18_tracker_app_no_lee_hashes_ni_escribe_las_tablas_administrativas`, `ba::r18_llamar_a_una_funcion_sin_ser_admin_o_en_lectura_no_lee_ni_cambia_nada`, `ba::r18_solo_una_ficha_nativa_puede_no_tener_hash` | `ed23178` |
| R18 | `ba::r18_importar_completo_e_incremental_siguen_y_sus_filas_son_legacy`, `ba::r18_la_sincronizacion_heredada_no_ve_las_fichas_nativas` | `54bf863` |
| R16, R18 | `ro::r25_reaplicar_rechaza_roles_con_permisos_ajenos_sin_corregirlos` (ahora también corre las operaciones con un dueño que no es superusuario), `ro::r25_r11_dos_aplicaciones_router_real_y_permisos_con_y_sin_sesion` (los tres GET con el rol de producción) | `06cfda5` |

El código de cada requisito entró en `5b51bc0` (contrato), `ed23178` (base) y `7741b7a` (operaciones). Los documentos,
en `8739fc7` (`docs/api-v2.md`) y `d008b34` (`docs/security.md`, que commiteó el operador junto con sus filas).

## Comandos y resultado

Todos con `DATABASE_URL` de `tracker_dev_14`, recreada con 0001–0012.

| Comando | Resultado |
|---|---|
| `cargo test --test administracion_{base,lectura,clientes,usuarios,paridad}` | 9, 8, 10, 18 y 2 pasan |
| `cargo test --test lectura_recursos`, antes de ajustar la prueba | 12 pasan, 1 falla por la restricción nueva de auditoría (decisión 12). Después, 13 pasan |
| `cargo test`, por partes, de la biblioteca (63) y de las 51 suites de `api/tests/` que no graban con Docker | Todas pasan. Ignoradas: la de Clerk real y una de `convivencia_web`. Falta `legacy_grabacion`, que levanta contenedores |
| `cargo clippy --all-targets -- -D warnings` | Sin avisos. Antes fallaba por `type_complexity` en `comun/administracion.rs`; lo corrige un alias de tipo en `06cfda5` |
| `cargo fmt --check`, `scripts/format --check` de los dos documentos | Al día |
| 11 mutaciones del SQL en una copia aparte | 9 hacen fallar al menos una prueba. Las otras dos, abajo |

Mutaciones que sobrevivieron a la primera corrida:

- **Registrar un evento al repetir la baja de una cuenta.** Faltaba la comprobación. La añadí en
  `us::r12_r16_la_baja_corta…` (`06cfda5`) y ya la detecta.
- **Quitar el filtro de admin de `tracker_admin_usuarios`.** No cambia nada porque las políticas RLS de lectura
  exigen lo mismo. Al quitar las dos barreras a la vez, falla `ba::r18_llamar_a_una_funcion…`.

**Orden de TDD:** las pruebas de lectura y escritura se escribieron junto con el código, no antes. El rojo previo fue
el 500 de los handlers provisionales, y la mayoría pasó a la primera. Las mutaciones son la evidencia de que fallan
cuando deben.

No corrí `./init.sh`, como pide el encargo.

## Decisiones

1. **Orden de las comprobaciones al cambiar una ficha:** permiso, versión y cambio. Un cambio que la deja igual
   contesta 200 sin evento. En `PUT …/clientes`, el mismo conjunto contesta 200 aunque la versión sea vieja: es el
   reintento de una respuesta perdida (R11).
2. **`reservado_al_operador` o `ultimo_admin`:** el segundo solo si el cambio quitaría al último admin. El nombre se
   puede editar en cualquier cuenta, también en una `admin` y en la propia.
3. **Enmienda de R11** (2026-12-16): `PUT …/clientes` admite cuentas `monitorista` y sin rol decidido, y ahí el
   conjunto puede quedar vacío. Las `admin` y la propia siguen siendo del operador.
4. **Lector heredado sin decisión:** al recibir su primer cliente activo pasa solo a `cliente_lector`. Es la regla de
   la vista de la feature 4, no una decisión nueva.
5. **Rol de una cuenta inactiva:** 409 `conflicto`. Primero se reactiva.
6. **Guardar el mismo rol sobre uno automático** crea la decisión, con `decidido_por = 'usuario:<id>'`.
7. **Recibos:** guardan ids y la huella del envío. Al repetir la clave se relee la ficha vigente. La misma clave con
   otros datos es 409 `conflicto`.
8. **Entradas:** un campo desconocido es 400 y el error no repite su nombre. Un nombre no admite caracteres de
   control. El correo solo admite ASCII y un dominio con punto. `HEAD` es 405.
9. **Auditoría:** los eventos de `cliente` y `usuario` los leen `admin` y `monitorista`. La base rechaza correos, contraseñas,
   tokens y enlaces como claves, y que lleven viaje, folio o tramo.
10. **Sin llave foránea** de `decisiones_rol` y `vinculos_clerk` hacia `usuarios`: la 0004 la deja para el corte.
11. **Slug:** el primer libre se busca bajo el bloqueo, para no consumir ids con cada colisión.
12. **`lectura_recursos.rs` (feature 13):** insertaba a mano eventos de `usuario` con viaje y folio, que la base ya
    no admite. Conservé las dos filas con una entidad ajena, así que sigue probando el filtro de la bitácora del
    viaje. El rechazo de la forma vieja está en `ba::r16_el_evento_del_operador…`.

## Para el reviewer

- **Monitoreo y clientes inactivos:** al desactivar un cliente, sus viajes salen también de los listados de
  monitoreo. Es la regla R6 de `migracion-lectura-viajes`, anterior a esta feature. La prueba de R13 comprueba que
  monitoreo conserva el acceso a las filas por RLS, no en los listados.
- **`db/produccion/arranque.sql`** no estaba en la tabla de dueños del contrato. Lo cambié para admitir el rol
  `tracker_administracion`: sin eso, volver a aplicar el script fallaría.
- **`ed23178`** incluye consultas de `api/src/db/operador.rs` que había escrito el operador.
- **La 0012 cambió después de `ed23178`** (en `54bf863`, el slug). Una base de desarrollo que aplicó la versión
  anterior hay que recrearla: SQLx rechazará la suma distinta.

## Falta o queda abierto

1. `specs/migracion-administracion/traceability.md` sigue en «pendiente»: la arma el coordinador con esta tabla.
2. `AGENTS.md` §9.4 no lista los comandos nuevos del operador. No es un archivo mío.

## Enmienda: quién lee los eventos administrativos

La 0012 restringía a `admin` la lectura de los eventos de `cliente` y `usuario`. Era una decisión mía que la spec no
pedía y que contradecía la N5 de `specs/pantalla-bitacora` (`admin` y `monitorista` ven los mismos eventos). Quité ese
`ALTER POLICY`: queda la política de la 0007. `ck_bitacora_eventos_administracion` no cambia.

La prueba nueva falló contra la 0012 anterior (monitorista recibía la lista vacía) y pasa con el cambio. Compara las
filas completas de los dos roles, y comprueba que no ven ninguna los tres usuarios cliente ni una sesión sin actor.

**Rutas.** Cinco consultas de `api/src` leen `bitacora_eventos` y ninguna muestra estos eventos a un cliente. El
detalle del viaje y su versión filtran por las entidades del viaje y exigen monitoreo. La papelera exige monitoreo y
mira solo `viaje`. Las solicitudes miran solo `solicitud` y, como el resultado de aplicarlas, exigen `admin`.

**Nota del operador.** `--nota` se guarda como motivo del evento y es texto libre: ahora también la lee `monitorista`.

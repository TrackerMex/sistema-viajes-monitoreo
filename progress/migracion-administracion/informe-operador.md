# Informe del operador — `migracion-administracion` (14)

Rama `feat/migracion-administracion`. Sin push. Clerk real no se llamó en ningún momento: todo corre contra el
servidor falso de las pruebas.

## Qué quedó

| Comando | Qué hace |
|---|---|
| `clerk invitar` | Pide a Clerk que invite al correo de una ficha activa y sin vínculo, nativa o importada. Con una invitación pendiente no manda otra; vencida o revocada, la vuelve a emitir |
| `clerk vincular --clerk <user_…>` | Une la ficha con la identidad que indica el operador. Repetir el mismo par no cambia nada; un conflicto nunca se reasigna |
| `clerk reconciliar` | Lleva a Clerk el baneo o su reversión según `activo` de PostgreSQL |
| `clerk correo --correo <nuevo>` | Pone en la ficha el correo principal verificado de la misma identidad. No cambia nada en Clerk |
| `accesos asignar` | Igual que en la feature 4, ahora con bloqueo administrativo, último admin y evento |
| `accesos desactivar` y `reactivar` | Estado de una cuenta `admin`; las demás se cambian en Administración |

Los cuatro trámites de `clerk` piden `--control <id>` (cuenta ya vinculada que prueba la instancia) y
`--por <nombre>`. Solo corren con la escritura nativa encendida y conservan el lado compartido del bloqueo de fase
en su propia conexión hasta terminar. `clerk importar`, `clerk sincronizar`, `importar` y `refrescar` no cambian.

## Archivos

- `api/src/clerk/backend.rs`: `external_id`, correo principal verificado, invitaciones, forma del id.
- `api/src/casos/clerk/`: `tramite.rs` (cuenta de control, rechazos), `invitar_ficha.rs`, `vincular_ficha.rs`,
  `reconciliar_baneo.rs`, `cambiar_correo.rs`, `mod.rs`.
- `api/src/casos/accesos/`: `asignar_rol.rs`, `cambiar_estado.rs`, `mod.rs`.
- `api/src/cli/clerk.rs`, `api/src/cli/accesos.rs`.
- `api/src/db/operador.rs`: guarda de fase nativa y consultas del operador, como cede `sql.md`.
- `api/tests/clerk_operador.rs`, `api/tests/accesos_cli.rs`, `api/tests/comun/clerk.rs`.
- Fotografías: `scripts/grabar-fixtures`, `.mjs` y `.test.mjs`, `api/tests/fixtures/paridad/casos.json` y
  `api/tests/fixtures/escrituras/bitacora/src/admin/` (22 fotos).
- `docs/despliegue.md`: «El primer admin» y «Trámites del operador».

## Requisito → prueba → commit

`op` = `api/tests/clerk_operador.rs`, `ac` = `api/tests/accesos_cli.rs`, `co` = `api/tests/convivencia_comandos.rs`.

| R | Prueba | Commit |
|---|---|---|
| R5, R6, R7, R10 | 22 fotografías del PHP (`clientes` 9, `usuarios` 7, `cliente_usuario` 6). Son la referencia; las pruebas de paridad son de la API | `dd28d39` |
| R8 | `op::r8_la_invitacion_envia_solo_el_correo_y_no_lee_el_enlace`, `op::r8_solo_cuenta_una_invitacion_pendiente_de_la_direccion_exacta`, `op::r8_el_correo_principal_solo_esta_verificado_si_clerk_lo_dice`, `op::r8_un_id_de_clerk_tiene_la_forma_del_vinculo`, `op::r8_argumentos_invalidos_terminan_con_1_y_el_uso_sin_conectarse` | `f7d487c` |
| R8 | `op::r8_invitar_manda_una_invitacion_y_repetir_no_manda_otra`, `op::r8_una_invitacion_vencida_o_revocada_se_vuelve_a_emitir`, `op::r8_invitar_acepta_el_conflicto_de_clerk_y_dice_si_ya_hay_cuenta`, `op::r8_invitar_solo_admite_fichas_activas_y_sin_vinculo`, `op::r8_si_clerk_no_responde_termina_con_1_y_no_cambia_nada` | `f7d487c` |
| R8 | `op::r8_sin_una_cuenta_de_control_valida_no_se_tramita`, `op::r8_r16_vincular_da_acceso_registra_el_evento_y_se_puede_repetir`, `op::r8_vincular_exige_el_correo_principal_verificado_y_exacto`, `op::r8_un_vinculo_en_conflicto_no_se_reasigna`, `op::r8_si_la_ficha_cambia_mientras_clerk_responde_no_se_vincula` | `f7d487c` |
| R9 | `op::r9_r16_el_correo_cambia_solo_con_la_misma_identidad_verificada`, `op::r9_el_correo_no_cambia_si_es_de_otra_ficha_o_no_hay_vinculo_activo` | `f7d487c` |
| R9 | `ac::r9_r16_asignar_deja_un_evento_con_el_operador_y_la_nota`, `ac::r9_el_operador_solo_cambia_el_estado_de_un_admin`, `ac::r9_argumentos_de_estado_invalidos_terminan_con_1_y_el_uso_sin_conectarse` | `b6e13d7` |
| R12 | `op::r12_reconciliar_lleva_a_clerk_solo_el_baneo_pendiente`, `op::r12_un_error_de_clerk_conserva_la_baja_y_permite_repetir`, `op::r12_si_el_estado_cambia_mientras_clerk_responde_manda_el_ultimo` | `f7d487c` |
| R12 | `ac::r9_r12_el_operador_da_de_baja_y_reactiva_a_un_admin` | `b6e13d7` |
| R14 | `ac::r14_el_primer_admin_se_decide_antes_de_encender_la_escritura`, `ac::r14_con_otro_admin_inactivo_no_se_quita_el_ultimo`, `ac::r14_con_otro_admin_sin_vinculo_no_se_quita_el_ultimo`, `ac::r14_con_otro_admin_baneado_no_se_quita_el_ultimo`, `ac::r14_dos_comandos_a_la_vez_no_dejan_tracker_sin_admin` | `b6e13d7` |
| R15 | Todas las de `op` que corren el comando pasan por `tramitar`, que falla si la salida trae un correo, un hash, la clave, un enlace o el cuerpo de Clerk | `f7d487c` |
| R15 | `scripts/grabar-fixtures.test.mjs`: 4 pruebas `R15` (sin `password_hash`, clave al azar, rechazo de una clave en `casos.json`, freno si aparece un hash) | `dd28d39` |
| R16 | `op::r16_si_la_auditoria_falla_el_vinculo_se_revierte` | `f7d487c` |
| R16 | `ac::r16_si_la_auditoria_falla_el_rol_y_el_estado_no_cambian` | `b6e13d7` |
| R14, R16 | `op::r14_r16_el_operador_trabaja_con_un_rol_dueno_sin_superusuario` | `84b8fcf` |
| R17 | `op::r17_con_la_escritura_apagada_o_cambiando_no_se_llama_a_clerk`, `op::r17_el_tramite_conserva_el_bloqueo_de_fase_y_el_de_clerk_hasta_terminar` | `f7d487c` |
| R17 | `ac::r17_el_estado_de_un_admin_solo_cambia_con_la_escritura_encendida` | `b6e13d7` |
| R17 | Heredados rechazados en una base habilitada: `co::r13_todos_los_comandos_rechazan_el_corte_antes_de_tocar_clerk_y_maria` (ya existía) | — |

Las consultas de `api/src/db/operador.rs` entraron con `ed23178`: el implementer de API commiteó el archivo
cuando yo ya las había escrito ahí.

## Comandos y resultado

| Comando | Resultado |
|---|---|
| `cargo test --test accesos_cli` antes de implementar | 10 pasan, 10 fallan (rojo esperado) |
| `cargo test --test accesos_cli --test clerk_cli --test clerk_operador` | 20, 20 (1 ignorada, la de Clerk real) y 24 pasan |
| `cargo test --test convivencia_comandos --test convivencia_refresco --test convivencia_rol_api` | 3, 9 y 2 pasan |
| `cargo test --test legacy_fotografias --test legacy_inventario --test calidad --test monitoreo_escrituras_php` | 9, 26, 26 y 12 pasan |
| `cargo clippy --all-targets -- -D warnings` y `cargo fmt --check` sobre `84b8fcf` | Sin avisos |
| `node --test scripts/grabar-fixtures.test.mjs` | 17 pasan |
| `scripts/grabar-fixtures --escrituras --verificar --solo …` | Los tres endpoints: todas las fotografías son iguales, código 0. Puertos 8083 y 8084 libres después |
| Seis mutaciones en una copia aparte (sin bloqueo, sin `external_id`, sin exigir verificado, sin releer la ficha, sin cuenta de control, sin repetir al cambiar el estado) | Las seis hacen fallar al menos una prueba |

Las pruebas de los trámites de `clerk` no tienen un rojo previo registrado: las escribí junto con el código y
pasaron a la primera. Las mutaciones son la comprobación de que sí fallan cuando deben. No corrí `./init.sh`, como
pide el encargo.

## Decisiones

1. **Códigos**: 0 hecho o ya estaba; 1 configuración, PostgreSQL o Clerk sin respuesta; 2 los datos no lo permiten
   o Clerk respondió un error; 4 bloqueo ocupado; 5 fase equivocada.
2. **Cuenta de control**: otra cuenta, activa, vinculada y sin baneo, que la Backend API debe encontrar con el
   correo de su ficha como principal verificado. Que haya entrado con una sesión del emisor lo confirma el operador
   (paso 3 de «El primer admin»); el comando no puede comprobarlo.
3. **`external_id` ajeno**: una identidad que `clerk importar` creó para otro usuario se rechaza al vincular.
4. **Repetir `accesos asignar` con el mismo rol** renueva quién, cuándo y la nota, como pide la feature 4 (R10),
   y no añade evento.
5. **`accesos asignar` corre con la escritura apagada o encendida**, porque el primer admin se decide antes del
   corte. `desactivar` y `reactivar` exigen la encendida.
6. **Invitar y reconciliar no dejan evento en `bitacora_eventos`**: no hay mutación de negocio local y el catálogo
   de acciones está cerrado. Escriben en la traza el operador, los ids y el resultado.
7. **Nota libre**: `--nota` se guarda tal cual como motivo del evento; el operador no debe poner ahí datos
   personales.

## Cambios en archivos sin dueño en el contrato

- `scripts/grabar-fixtures`, `.mjs` y `.test.mjs`: la tabla `usuarios` se puede fotografiar solo en `src/admin/` y
  sin `password_hash`; la clave de un alta es al azar y la foto dice `<clave>`.
- `api/tests/legacy_inventario.rs`: la revisión de secretos cubre también `api/tests/fixtures/escrituras`.

## Falta o queda abierto

Los puntos 2 y 4 quedaron resueltos en «Cierre».

1. **Ensayo contra Clerk en staging** (tarea 2 de R8): necesita la instancia y las claves del humano. Los códigos
   `duplicate_record` y `form_identifier_exists`, y el filtro `query` de las invitaciones, salen del OpenAPI público
   de Clerk y no se han probado contra el servicio.
2. **Fichas del PHP sin vínculo después del corte**: R8 limita el trámite a fichas nativas. Una cuenta importada que
   estaba inactiva al corte y se reactiva después no tiene cómo vincularse, porque `clerk importar` ya no corre. Lo
   decide el leader: ampliar R8 o vincularlas todas antes del corte.
3. **Dónde corre el operador tras el corte**: hoy es el contenedor `refresco`, el único con el rol dueño y la clave.
   `migracion-corte` debe conservar un lugar con esas dos variables.
4. **Documentos que no son míos**: la fila `CLERK_SECRET_KEY` de `docs/conventions.md` y la de `tracker-api clerk`
   en `docs/security.md` solo nombran `importar` y `sincronizar`; `AGENTS.md` §9.4 no lista los comandos nuevos.

## Cierre

**R8 ampliado** (enmienda del 2026-12-16 en `requirements.md`). `clerk invitar` y `clerk vincular` admiten cualquier
ficha activa y sin vínculo, nativa o importada del PHP. Solo se quitó la restricción de origen; las demás
comprobaciones son las mismas.

| R | Prueba en `api/tests/clerk_operador.rs` | Commit |
|---|---|---|
| R8 | `r8_una_importada_inactiva_al_corte_se_reactiva_se_invita_y_se_vincula`, `r8_una_importada_pasa_por_las_mismas_comprobaciones` (identidad ajena, `external_id` ajeno, correo distinto o sin verificar, y ya vinculada) | `d008b34` |

**Documentos.** `docs/despliegue.md`: cuentas importadas sin vínculo y el aviso para la 17. `docs/conventions.md`: fila
`CLERK_SECRET_KEY`. `docs/security.md`: fila nueva para los trámites de `clerk`, otra para `accesos desactivar` y
`reactivar`, y los campos que se leen de Clerk.

Tres líneas de `docs/security.md` en `d008b34` no son mías: la fila «Catálogos y cambios de clientes y cuentas» y los
controles R18 y R15/R16. Otro agente las estaba escribiendo en el mismo archivo y entraron completas en mi commit.

**Comandos**

| Comando | Resultado |
|---|---|
| `cargo test --test clerk_operador` antes del cambio | 24 pasan, 2 fallan (las dos nuevas, con «la ficha se importó del PHP») |
| `cargo test --test clerk_operador --test accesos_cli --test clerk_cli --test calidad` | 26, 20, 20 (1 ignorada, la de Clerk real) y 26 pasan |
| `cargo fmt --check` | Sin cambios |
| `cargo clippy --all-targets -- -D warnings` | **Falla** por `type_complexity` en `api/tests/comun/administracion.rs:155`, archivo del implementer de API que entró en `7741b7a`. Con solo esa regla permitida, no hay más avisos |

**Pendiente, no es una falla**

1. Ensayo con Clerk real en staging, al final y con las claves del humano.
2. Lugar del operador después del corte, con el rol dueño y `CLERK_SECRET_KEY`: lo resuelve la 17.
3. Dato para la reversa de la 17: una cuenta importada que vinculó el operador queda sin huella de contraseña. Si la
   escritura nativa se apaga y vuelve a correr `clerk sincronizar`, enviará a Clerk la contraseña del PHP y
   reemplazará la que la persona creó allá. Es la regla de la feature 4 (durante la convivencia manda el PHP), pero
   conviene avisar a esas personas.

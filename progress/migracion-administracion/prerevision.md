# Pre-revisión de Administración (14)

Fecha: 2026-12-16. Worktree `.claude/worktrees/administracion-14`, rama
`feat/migracion-administracion`. No se cambió código, pruebas ni specs: este
informe es el único archivo escrito.

**La rama se movió durante la revisión.** Se revisó la foto del HEAD `8739fc7`
más lo sin commit; el agente que seguía trabajando hizo varios commits mientras
corría esta revisión (el último cambio de producto, el trámite de fichas
importadas de R8, es `d008b34`). Las conclusiones valen para esa foto y hay que
releer el informe si la rama vuelve a cambiar de código.

## Cómo se revisó

- Lectura completa de `specs/migracion-administracion/` (requirements, design,
  tasks, traceability), `docs/security.md`, `CHECKPOINTS.md` y el diff
  `git diff main...HEAD` más lo sin commit (129+ archivos).
- Lectura del SQL nuevo (`db/migrations/0012_administracion.sql`), de las rutas
  (`api/src/routes/administracion*`), los casos (`api/src/casos/administracion`,
  `casos/accesos`, `casos/clerk`), la capa `db/` y la web de Administración.
- Pruebas corridas en este worktree (base
  `postgres://tracker:tracker@localhost:5433/tracker_dev_14`,
  `CARGO_TARGET_DIR=api/target/revision`, `CARGO_BUILD_JOBS=4`):

  | Suite | Resultado |
  |---|---|
  | `cargo test --test administracion_base` | 9 pasan |
  | `cargo test --test administracion_lectura` | 8 pasan |
  | `cargo test --test administracion_clientes` | 10 pasan |
  | `cargo test --test administracion_usuarios` | 18 pasan |
  | `cargo test --test clerk_operador` | 26 pasan |
  | `cargo test --test accesos_cli` | 20 pasan |
  | `vitest` de `web/src/lib/api/administracion.test.tsx`, `web/src/lib/dominio/administracion.test.ts`, `web/src/lib/ui/admin/*`, `web/src/lib/navegacion.test.ts` | 66 pasan (8 archivos) |

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `oxlint` y
  `scripts/format --check` sobre los archivos de la rama: todos limpios.
- `api/tests/administracion_paridad.rs` **no se evaluó**: otro agente la estaba
  terminando, como avisa el encargo.

## Veredicto

No encontré ningún hueco de seguridad ni de regla de negocio que pueda
reproducir. Las siete búsquedas del encargo están cubiertas por pruebas que
pasan y que revisé una por una contra el código. Lo que queda por resolver es
proceso (trazabilidad sin llenar, paridad en curso, e2e de navegador no
corrido), no producto.

## Requisito por requisito

| R | ¿Se cumple? | Evidencia: prueba que lo sostiene y que fallaría si se rompiera |
|---|---|---|
| R1 | Sí | `administracion_lectura.rs::r1_solo_entra_un_admin_con_segundo_factor_y_antes_de_mirar_el_cuerpo`: en las 9 rutas, sin token 401, admin sin 2FA 403 `doble_factor_requerido`, monitorista y ambos roles cliente 403 `sin_permiso`, sin rol 403 `sin_acceso`, con URL y cuerpo inválidos y cero eventos. La guarda `UsuarioAdmin` va antes de `EscrituraNativa`, ruta y cuerpo en `api/src/routes/administracion.rs`. |
| R2 | Sí | `administracion_lectura.rs::r2_el_catalogo_de_clientes_cuenta_sin_multiplicar_y_ordena_por_nombre_e_id` (conteos con subconsultas en `db/administracion.rs:77-95`, inactivos incluidos). |
| R3 | Sí | `r3_el_catalogo_de_cuentas_distingue_rol_origen_revision_y_vinculo` y `r3_la_version_cambia_con_lo_editable_y_no_con_lo_demas`; el nombre con comas viaja en `jsonb_agg` (`0012:176-183`), no en texto concatenado. |
| R4 | Sí | `r4_el_resumen_usa_el_hoy_de_mexico_con_la_papelera_y_cinco_recientes` y `r4_el_dia_del_resumen_cambia_a_medianoche_de_mexico_y_no_de_utc`; la zona la fija `transaccion_de_lectura` y el reloj es inyectable. |
| R5 | Sí | `administracion_clientes.rs::r5_r16_el_alta_crea_un_cliente_activo_y_repetir_la_clave_no_lo_duplica`, `r5_un_nombre_repetido_da_409_y_un_slug_repetido_lleva_sufijo`, `r5_dos_altas_a_la_vez_del_mismo_nombre_crean_un_cliente` (la segunda usa `Idempotency-Key` y recibe la ficha sin duplicar). |
| R6 | Sí | `r6_renombrar_conserva_slug_y_estado_y_un_nombre_ajeno_da_409`, `r6_sin_version_da_428_con_una_vieja_412_y_sin_fila_404`, `r6_de_dos_ediciones_con_la_misma_version_gana_una`, `r6_un_duplicado_importado_puede_guardar_su_nombre_actual`. |
| R7 | Sí | `administracion_usuarios.rs::r7_r16_el_alta_guarda_ficha_decision_y_clientes_y_queda_pendiente_de_vinculacion`, `r7_un_alta_rechazada_no_deja_nada_y_un_correo_ocupado_conserva_su_cuenta`, `r7_dos_altas_a_la_vez_con_el_mismo_correo_crean_una_cuenta`. |
| R8 | Sí (con la enmienda del 16 ya implementada en `d008b34`) | `clerk_operador.rs::r8_*`: invitación que solo manda el correo, invitación pendiente exacta, correo principal verificado, vínculo idempotente con evento, conflicto que no se reasigna, instancia de control, ficha que cambia mientras Clerk responde (`r8_si_la_ficha_cambia_mientras_clerk_responde_no_se_vincula`), importada reactivada que se invita y vincula (`r8_una_importada_inactiva_al_corte_se_reactiva_se_invita_y_se_vincula`) y las mismas comprobaciones para importadas (`r8_una_importada_pasa_por_las_mismas_comprobaciones`). |
| R9 | Sí | `administracion_usuarios.rs::r9_r16_cambiar_nombre_y_rol_es_atomico_y_vale_desde_la_siguiente_peticion`, `r9_un_rol_automatico_o_pendiente_pasa_a_ser_una_decision`, `r9_los_cambios_de_rol_no_permitidos_no_guardan_ni_el_nombre`, `r9_la_version_la_vence_tambien_un_cambio_del_operador`; `clerk_operador.rs::r9_*` del correo; `accesos_cli.rs::r9_el_operador_solo_cambia_el_estado_de_un_admin`. |
| R10 | Sí | `r10_r16_el_alta_combinada_crea_o_elige_el_cliente_en_una_operacion`, `r10_un_rechazo_revierte_tambien_el_cliente_nuevo`, `r10_r15_r16_un_fallo_a_la_mitad_revierte_todo_y_no_expone_lo_capturado`. |
| R11 | Sí | `r11_r16_reemplazar_los_clientes_cambia_el_alcance_con_el_mismo_token`, `r11_un_conjunto_invalido_no_deja_cambios_y_un_inactivo_se_conserva_o_retira`, `r11_de_dos_reemplazos_con_la_misma_version_gana_uno`, `r11_un_monitorista_sin_clientes_los_recibe_y_despues_pasa_a_cliente_editor` (la enmienda del 16). |
| R12 | Sí | `administracion_usuarios.rs::r12_r16_la_baja_corta_el_acceso_al_instante_y_conserva_todo` (`/auth/yo` responde 403 `sin_acceso` con el token de antes, y conserva asignaciones, decisión y vínculo), `r12_r14_el_estado_de_un_admin_es_del_operador_y_el_ultimo_no_se_quita`; `clerk_operador.rs::r12_*` del baneo; `accesos_cli.rs::r9_r12_el_operador_da_de_baja_y_reactiva_a_un_admin`. |
| R13 | Sí | `administracion_clientes.rs::r13_desactivar_un_cliente_quita_el_alcance_sin_borrar_nada_y_reactivarlo_lo_devuelve`. |
| R14 | Sí | `administracion_base.rs::r14_el_ultimo_admin_cuenta_rol_estado_vinculo_y_baneo`; `administracion_usuarios.rs::r14_un_cambio_web_espera_al_operador_y_revalida_al_actor` (la petición web espera el bloqueo y el actor pierde admin mientras espera: 403 y cero cambios); `accesos_cli.rs::r14_dos_comandos_a_la_vez_no_dejan_tracker_sin_admin` (dos comandos esperan el bloqueo, uno pasa y queda 1 admin), `r14_con_otro_admin_baneado/inactivo/sin_vinculo_no_se_quita_el_ultimo`, `r14_el_primer_admin_se_decide_antes_de_encender_la_escritura`; `clerk_operador.rs::r14_r16_el_operador_trabaja_con_un_rol_dueno_sin_superusuario`. |
| R15 | Sí | `administracion_clientes.rs::r15_una_entrada_invalida_no_escribe_ni_repite_lo_que_llego` (incluye 413), `administracion_usuarios.rs::r10_r15_r16...` y `r15_r16_ni_la_bitacora_ni_los_recibos_guardan_correos`; unitarias de `routes/administracion/entrada.rs` y `routes/envio.rs`; `r1_r15_los_get_no_se_guardan_ni_aceptan_parametros_y_otro_metodo_es_405`. |
| R16 | Sí | Las pruebas `r5_r16`, `r6`, `r7_r16`, `r9_r16`, `r10_r16`, `r11_r16`, `r12_r16`, `r16_si_falla_la_auditoria_no_queda_el_cambio` (web y operador), `r16_el_evento_del_operador_lleva_su_identidad_y_no_admite_datos_de_identidad`, `r16_solo_un_admin_lee_los_eventos_administrativos`. |
| R17 | Sí | `administracion_lectura.rs::r17_en_convivencia_se_consulta_y_toda_escritura_contesta_solo_lectura`; `clerk_operador.rs::r17_con_la_escritura_apagada_o_cambiando_no_se_llama_a_clerk` y `r17_el_tramite_conserva_el_bloqueo_de_fase_y_el_de_clerk_hasta_terminar`; `accesos_cli.rs::r17_el_estado_de_un_admin_solo_cambia_con_la_escritura_encendida`. |
| R18 | Sí | `administracion_base.rs::r18_el_rol_de_las_operaciones_no_entra_ni_salta_rls_y_sus_funciones_estan_cerradas`, `r18_tracker_app_no_lee_hashes_ni_escribe_las_tablas_administrativas`, `r18_llamar_a_una_funcion_sin_ser_admin_o_en_lectura_no_lee_ni_cambia_nada` (monitorista, ambos roles cliente, actor inactivo y transacción sin actor), `r18_solo_una_ficha_nativa_puede_no_tener_hash`, `r18_importar...`, `r18_la_sincronizacion_heredada_no_ve_las_fichas_nativas`. |
| R19 | Sí en pruebas unitarias; e2e sin correr | `navegacion.test.ts` («R19: destino Administración»), `admin/Permiso.test.tsx` («R19: SinPermisoAdministracion»), `api/administracion.test.tsx` («R19: useDenegacionAdmin»), `admin/rutas.test.tsx`; `web/e2e/administracion.spec.ts` («R19: otro rol ve el aviso sin permiso y jamás se consulta la administración»). |
| R20 | Sí en pruebas unitarias | `Resumen.test.tsx`, `Usuarios.test.tsx`, `Clientes.test.tsx` («R20…»: espacio reservado, `aria-busy`, «Cargando administración…»). |
| R21 | Sí en pruebas unitarias | Vacíos con «Agregar…», aviso de solo lectura y acciones omitidas en `Clientes.test.tsx` y `Usuarios.test.tsx`; e2e «R21: en solo lectura…». |
| R22 | Sí en pruebas unitarias | `administracion.test.tsx` («R22 R23: useOperacionAdmin», «R22: diálogo con salida cuando la red falla (hook real)»); e2e de 412, red caída y 503 `solo_lectura`. |
| R23 | Sí en pruebas unitarias | Confirmaciones con nombre y ubicación, envío doble bloqueado (`guardando`/`deshabilitado`) y diálogos de confirmación antes de bajar o retirar asignaciones. |
| R24 | Cubierto por e2e, no ejecutado aquí | `web/e2e/administracion.spec.ts` («R19 R24: admin recorre… con capturas, axe y sin desborde» a 390 px); las capturas de `progress/` las está regenerando otro agente. |

## Los siete focos del encargo

1. **Un monitorista o un cliente que alcance `/api/v2/admin`.** No reproducido.
   Por HTTP lo corta `UsuarioAdmin` (R1: 403 en las 9 rutas, probado con
   monitorista y ambos roles cliente). Con SQL directo como `tracker_app`, las
   funciones `tracker_admin_*` vuelven a comprobar el rol dentro de la base
   (`0012:135-152`) y la proyección `tracker_admin_usuarios()` devuelve cero
   filas a cualquier otro rol (`0012:157-186`); probado en R18 para
   monitorista, editor y lector. Los eventos administrativos de
   `bitacora_eventos` solo los lee un admin (`0012:117-120`, probado).
2. **Dejar a Tracker sin ningún admin con acceso, también con dos
   operaciones a la vez.** No reproducido. Toda reducción de acceso toma el
   mismo bloqueo (`tracker_bloquear_administracion`, `0012:41-46`) y después
   revalida: la web en `tracker_admin_exigir` y los comandos del operador en
   `casos/accesos/asignar_rol.rs:57` y `casos/accesos/cambiar_estado.rs:69`.
   `tracker_es_ultimo_admin` ciñe el conteo a admins efectivos, activos,
   vinculados y sin baneo (`0012:51-59`). La prueba de dos comandos a la vez
   verifica que ambos esperan el bloqueo y que queda exactamente 1 admin.
   La web no puede quitar admin: lo rechaza con `reservado_al_operador` o
   `ultimo_admin`.
3. **Que la web pueda crear o convertir a alguien en admin.** No reproducido.
   La web solo ofrece `monitorista`, `cliente_editor` y `cliente_lector`
   (`web/src/lib/dominio/administracion.ts:43-47`); la API rechaza `admin` en
   el alta y en la edición (`0012:313-315` y `367-370`), y la política RLS
   `decidir_administracion`/`corregir_administracion` vuelve a impedir una
   decisión `admin` (`0012:609-622`). Probado en `r9_los_cambios_de_rol_no_permitidos…`
   y en el R18 de SQL directo.
4. **Que una baja no corte el acceso en la siguiente petición.** No
   reproducido. `accesos_efectivos` devuelve rol nulo para una cuenta
   inactiva, y cada petición resuelve el acceso con `tracker_acceso_por_clerk`
   (`0004_auth_roles.sql:147-181,216-235`). `r12_r16_la_baja_corta_el_acceso_al_instante…`
   comprueba con el token emitido antes de la baja que `/auth/yo` responde 403
   `sin_acceso`.
5. **Reintentos que repitan un cambio, o una versión vieja que pise un cambio
   ajeno.** No reproducido. Las altas llevan recibo por actor y clave
   (`db/recibos.rs`), las ediciones llevan `If-Match` contra una versión
   derivada de lo editable y se comprueban bajo el bloqueo. Probado en
   `r5_r16…`, `r6_de_dos_ediciones…`, `r11_de_dos_reemplazos…`,
   `r9_la_version_la_vence_tambien_un_cambio_del_operador` y en la clave
   repetida con otro cuerpo (409 `conflicto`).
6. **Correos, hashes, claves o respuestas de Clerk en respuestas, trazas o
   eventos.** No reproducido. El catálogo administrativo sí devuelve el correo
   (R3 y R4 lo piden). Los eventos lo excluyen por la restricción de
   `bitacora_eventos` (`0012:97-115`) y las trazas solo llevan ids y
   resultados; `r15_r16_ni_la_bitacora_ni_los_recibos_guardan_correos` busca
   `@`, `user_escenario` y `$2y$` en ambas tablas. El cliente de Clerk no lee
   el enlace de invitación (`backend.rs`) y un error solo expone estado y
   `code`.
7. **Acciones que la web permite y la API rechaza, o al revés.** No
   reproducido. Comparé las dos orillas: la web esconde dar de baja,
   reactivar, asignar clientes y cambiar rol para la cuenta propia y las
   admin, y la API los rechaza igual; la web esconde el rol en cuentas
   inactivas y la API responde `cuenta_inactiva`; la web no ofrece añadir
   clientes inactivos ni deja un cliente activo sin cliente activo, igual que
   la API; la asignación a un monitorista la aceptan las dos (R11 del 16).
   Las únicas diferencias que vi son que la API es más estricta (rechaza un
   `cliente_id` inactivo en el alta combinada, que la web ni ofrece) y que un
   error de negocio se muestra como aviso del diálogo, no junto al campo.

## Hallazgos reproducidos

Ninguno. No encontré un caso que pueda reproducir con archivo, línea y pasos.

## Sospechas (no reproducidas)

- **`vinculos_clerk.baneado` puede quedar desfasado** si alguien banea o
  desbanea a mano en el panel de Clerk sin `tracker-api clerk reconciliar`.
  `tracker_es_ultimo_admin` confía en esa columna: si dijera `baneado = true`
  de alguien que en realidad sí puede entrar, el último admin real quedaría
  desprotegido ante `accesos asignar`/`desactivar`. No se puede reproducir sin
  una instancia real de Clerk; se confirmaría con un vínculo marcado a mano y
  una operación del operador sobre el único admin.
- **La restricción de auditoría filtra claves, no valores**: un `motivo`,
  `--nota` o `--por` con un correo o un token quedaría escrito tal cual en
  `bitacora_eventos`. Es texto que teclea el operador, no una credencial del
  sistema, pero no hay nada que lo impida.
- **`useDenegacionAdmin` no se reinicia** al recuperar el rol: tras un 403
  hay que recargar la página para ver Administración otra vez
  (`web/src/lib/api/administracion.tsx:214-237`). Es UX, no acceso.
- **RLS en `decisiones_rol` y `vinculos_clerk`** (`0012:575-576`) depende de
  que el dueño de las tablas siga sin estar sujeto a RLS (no hay
  `FORCE ROW LEVEL SECURITY`) para que la vista `accesos_efectivos` siga
  viendo todo. Nadie lo va a romper hoy, pero un `FORCE` futuro daría cero
  filas en toda la autenticación.
- **`importador/plan.rs:179-186`**: la condición nueva emite
  `ColumnaDesconocida` si una columna nativa apareciera en el origen; con
  `usuarios.origen` no pasa porque MariaDB no la tiene. Es código muerto hoy.
- **La foto se mueve**: el agente que seguía trabajando hizo commits durante
  esta revisión. Cualquier veredicto debe repetirse sobre el HEAD final.

## Checkpoints

| Checkpoint | Estado |
|---|---|
| C1 arnés completo | Sí |
| C2 estado coherente | Sí; la feature sigue `in_progress` (correcto: no está cerrada) |
| C3 arquitectura | Sí: dominio sin SQL, casos en `casos/`, SQL en `db/` y la barrera en migraciones |
| C4 TDD y pruebas con R-id | Sí: cada R tiene al menos una prueba que lo nombra |
| C5 trazabilidad | **No todavía**: `specs/migracion-administracion/traceability.md` tiene las 24 filas «pendiente». Es el cierre pendiente de la feature, no un defecto del producto |
| C6 spec aprobada | Sí: `requirements.md` con `status: approved` y casillas del humano y de las enmiendas |
| C7 sin código huérfano | Sí en lo revisado |
| C8 seguridad | Sí: entradas nuevas en `docs/security.md`, sin secretos en el diff, validación en el borde y pruebas de acceso denegado |
| C9 stack y dependencias | Sin dependencias nuevas; `stack-check` no se corrió aquí |
| C10 formato | Sí: rustfmt, clippy, oxlint y oxfmt limpios |
| C11 producto y diseño | Cubierto por la revisión de web de otro agente; las capturas y el informe de diseño están en `progress/` |

## Lo que esta revisión no cubre

- `api/tests/administracion_paridad.rs` (en curso por otro agente).
- Las pruebas e2e de Playwright: necesitan el servidor de desarrollo y
  navegador; no las corrí.
- La revisión visual de las pantallas (C11) y las capturas: las lleva otro
  agente.

# Informe 1C — Aviso al operador por WhatsApp (`mensajes-viaje`, R5 y R6)

Sin commits. Trabajado solo en los archivos asignados a C dentro de `mensajes-23` usando `CARGO_TARGET_DIR="$PWD/api/target/avisos"`.

## Archivos

- `api/src/domain/mensajes.rs`: `validar_aviso` (1–1 000 caracteres sin espacios laterales), `resolver_telefono` (operador primero, respaldo en `unidades.telefonos` solo por ausencia, primer número separado por `,`/`/`, 10 dígitos → `52...`, rango 10–15 dígitos) y `enlace_de_whatsapp` con `percent_encoding::utf8_percent_encode(..., NON_ALPHANUMERIC)`.
- `api/src/db/avisos_operador.rs` (nuevo) y `api/src/db/mod.rs` (`pub mod avisos_operador;`): `destino_del_viaje`, `tramo_del_viaje`, `insertar` y `obtener` sobre `viaje_avisos_operador`.
- `api/src/casos/mensajes/avisar_operador.rs`: caso de uso `avisar_operador` con orden `Usuario` → `fase::confirmar_escritura` → `exigir_viaje` → `parsear_entrada` (rechaza `tramo_id: null`, `<= 0` o campos desconocidos) → `Recibo::nuevo` (con `cliente_id = None` para monitoreo según política `guardar_recibo_propio` de la 0018 y guardando solo `aviso.id` en el resultado del recibo para no persistir teléfono ni texto en `recibos_escritura`) → `tramo_del_viaje` → `resolver_telefono` → `db::insertar` → `eventos::registrar` (`aviso_operador_whatsapp`, `aviso_operador`, sin `antes`/`despues`/`motivo`).
- `api/tests/mensajes_avisos.rs` (nuevo): 7 pruebas de integración contra PostgreSQL.

## R-id → prueba

| R-id | Prueba (`api/tests/mensajes_avisos.rs`) |
|---|---|
| R5 | `r5_cliente_recibe_403_sin_permiso_y_otros_metodos_405_con_allow` |
| R6 | `r6_solo_lectura_responde_503_antes_que_400_del_cuerpo` |
| R6 | `r6_viaje_o_tramo_no_visible_responde_404_identico` |
| R6 | `r6_valida_mensaje_y_tramo_id_en_cuerpo` |
| R6 | `r6_telefono_operador_respaldo_unidad_codificacion_y_evento_sin_telefono` (acentos, emoji, `&`, `#`, `%`, `+`, `\n`, respaldo sin operador, 400 si operador tiene teléfono inválido, evento sin teléfono/URL/texto) |
| R6 | `r6_idempotencia_sin_telefono_en_huella_y_409_si_cambia_cuerpo` |
| R6 | `r6_rol_perdido_a_media_peticion_da_403_y_sql_directo_tracker_app_bloqueado` |

## Mutaciones verificadas (5/5 detectadas)

1. `domain/mensajes.rs`: quitar `utf8_percent_encode` en `enlace_de_whatsapp` → detectada (`r6_telefono_operador_respaldo_unidad_codificacion_y_evento_sin_telefono`).
2. `domain/mensajes.rs`: caer a `unidad_tel` cuando `operador_tel` es inválido → detectada (`r6_telefono_operador_respaldo_unidad_codificacion_y_evento_sin_telefono`).
3. `domain/mensajes.rs`: quitar límite `> AVISO_MAXIMO` en `validar_aviso` → detectada (`r6_valida_mensaje_y_tramo_id_en_cuerpo`).
4. `casos/mensajes/avisar_operador.rs`: quitar `tramo_del_viaje` → detectada (`r6_viaje_o_tramo_no_visible_responde_404_identico`).
5. `casos/mensajes/avisar_operador.rs`: omitir devolución de `recibo.anterior` → detectada (`r6_idempotencia_sin_telefono_en_huella_y_409_si_cambia_cuerpo`).

## Verificaciones

- `bash scripts/format --check api/src/domain/mensajes.rs api/src/db/avisos_operador.rs api/src/db/mod.rs api/src/casos/mensajes/avisar_operador.rs api/tests/mensajes_avisos.rs`: OK (`5 archivo(s)`, formato al día).
- `CARGO_TARGET_DIR="$PWD/api/target/avisos" cargo test --manifest-path api/Cargo.toml --test mensajes_avisos -- --test-threads=2`: **7 passed; 0 failed**.
- `CARGO_TARGET_DIR="$PWD/api/target/avisos" cargo clippy --manifest-path api/Cargo.toml --lib --test mensajes_avisos -- -D warnings`: OK (0 warnings). Nota: `--all-targets` falla hoy solo por dos `expect_err()` preexistentes en `api/tests/mensajes_viaje.rs:724,962` (archivo de A, sin tocar).
- Corrección posterior (`tramo_id` → `tramo_numero`): `db::avisos_operador::tramo_del_viaje` devuelve `Option<i32>` y `avisar_operador` lo pasa a `Evento::tramo_numero`; añadida `r6_aviso_con_tramo_id_responde_201_y_evento_lleva_tramo_numero` (incluye tramo en papelera → 404); `mensajes_avisos` completo: **8 passed; 0 failed**, y `clippy` limpio.

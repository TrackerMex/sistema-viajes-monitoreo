# Informe 1B — campana de mensajes y marcas (23, R7–R8)

Sin commit. Archivos propios, ninguno ajeno tocado:

- `api/src/casos/mensajes/notificaciones_mensajes.rs` (implementa el stub
  de A: `listar_sin_leer`, `marcar_leidos`, `SinLeer`, `Marca`).
- `api/src/db/mensajes_lecturas.rs` (nuevo): `listar` y `marcar`.
- `api/src/db/mod.rs`: solo mi línea `pub mod mensajes_lecturas;`.
- `api/tests/mensajes_campana.rs` (nuevo): 9 pruebas.

Reuso sin copiar: `exigir_rol`/`exigir_viaje` de `casos/mensajes/mod.rs`,
`fase::confirmar_escritura` con `AppError::para_notificaciones` (el mensaje
de las marcas de la 12), `estado_copia::para_usuario` para derivar
`solo_lectura` en la misma foto que el listado (espejo de la 12: si la fase
no se puede leer, vale `true` y se avisa por traza), y la estructura
`Conversacion` de `db/mensajes.rs` que la ruta de A serializa.

## Tabla R-id → prueba

| R-id | Prueba (`api/tests/mensajes_campana.rs`) |
|---|---|
| R7 | `r7_monitoreo_ve_solo_mensajes_del_cliente_con_sus_campos_y_orden` — campos exactos de conversación y último mensaje, orden por último mensaje descendente, `no_leidos` por viaje y total, `no-store` |
| R7 | `r7_cliente_ve_monitoreo_y_regla_pero_no_lo_suyo_y_sin_ajenos_vacio` — el cliente no cuenta lo suyo, sí monitoreo y regla; sin ajenos, lista vacía y ceros; sin rol efectivo 403; planificaciones siguen 403 para clientes |
| R7 | `r7_solo_lectura_se_deriva_de_la_fase_aun_con_la_base_llena` — apagada → `true` con la lista igual; ilegible (sin fila) → `true` |
| R7/R8 | `r7_rol_perdido_a_media_peticion_es_403_no_500` — caso directo con rol cambiado en la base: `SinPermiso`; sin rol efectivo: `SinAcceso` |
| R7 | `r7_con_volumen_las_consultas_pueden_usar_los_indices_parciales` — 6000 mensajes sembrados y `EXPLAIN` como `tracker_app` con los índices parciales de la 0018 |
| R8 | `r8_marcar_una_y_todas_solo_tocan_lo_propio` — una y todas solo afectan el registro propio; SQL directo como `tracker_app` con otro `usuario_id` viola la RLS (42501) y la fila propia sí se marca |
| R8 | `r8_marcar_nunca_retrocede_ni_resucita_leidos` — dos marcas a la vez, repetir no retrocede, un mensaje nuevo cuenta exactamente uno y remarcar sí avanza la fila |
| R8 | `r8_capacidad_apagada_da_503_de_las_marcas_antes_que_el_400` — 503 con el mensaje de las marcas de la 12 antes que el 400 del cuerpo; sin clave ni recibo; `marcar-todas` vacío y `{}` sí, con un campo de más 400 |
| R8 | `r8_viaje_ajeno_o_en_papelera_es_404_y_no_toca_filas` — cliente ajeno y papelera: 404, cero filas tocadas y la campana ya no lista la conversación |

Notas de B aplicadas: la consulta de la campana agrupa por viaje con la
condición de «otra parte» literal por rol y el total por ventana antes del
`LIMIT 50` (así `no_leidos` cuenta también las que no caben); marcar usa
`GREATEST` en el conflicto, así que dos marcas concurrentes nunca
retroceden `ultimo_mensaje_id`; marcar todas resuelve su conjunto en una
sola sentencia dentro de la transacción de usuario (solo lo visible al
pedirlo). En `listar`, un detalle encontrado al depurar: `SUM() OVER ()`
devuelve `numeric`; va con `::bigint` para decodificar a `i64`.

Rojo primero: las 9 pruebas fallaron contra el stub de A (500 interno)
antes de implementar.

## Mutaciones (cinco puntos rotos y revertidos)

1. Invertir la condición de «otra parte» por rol → cae
   `r7_monitoreo_ve_solo...`.
2. Quitar el `GREATEST` (la marca deja el valor anterior en el conflicto) →
   no lo notaba ninguna prueba: se reforzó
   `r8_marcar_nunca_retrocede...` con el avance de una fila existente ya
   marcada, y entonces sí cae.
3. Quitar `v.eliminado_at IS NULL` del `JOIN` al listar → no lo notaba
   nadie porque la prueba de papelera solo sembraba un mensaje propio: se
   sembró también uno del cliente y entonces sí cae.
4. Invertir la derivación de `solo_lectura` (`encendida` en vez de
   `!encendida`) → cae `r7_solo_lectura...`.
5. Quitar `exigir_rol` al listar → cae `r7_rol_perdido...`.

Las cinco se revirtieron editando; no queda resto en el árbol.

## Comandos y resultados reales

- `CARGO_BUILD_JOBS=4 CARGO_TARGET_DIR=api/target/campana
  DATABASE_URL=postgres://127.0.0.1:5434/tracker_dev_23 cargo test
  --test mensajes_campana`: **9/9**.
- `cargo clippy --lib --test mensajes_campana -- -D warnings`: limpio.
  `cargo clippy --all-targets`: sigue rojo solo por dos `expect_err()` en
  `tests/mensajes_viaje.rs` (724, 962) del archivo de A, en paralelo; no lo
  toqué, como manda el reparto. A mitad de la vuelta el árbol tampoco
  compilaba por `db/avisos_operador.rs` de C; esperé un minuto y compiló.
- `bash scripts/format` sobre mis cuatro archivos: aplicado.

## Para A / notas

- Nada de A hizo falta cambiar. La ruta ya pide el cuerpo de `marcar-todas`
  con `notificaciones::Todas` (campo de más → 400) y el extractor
  `EscrituraDeNotificaciones` da el 503 antes del cuerpo; el caso vuelve a
  confirmar la escritura en su transacción con el mensaje de las marcas.
- Un `404` de `exigir_viaje` en `marcar_leidos(Una)` sale después de
  `confirmar_escritura`: con la capacidad apagada manda el 503, también en
  el caso directo.

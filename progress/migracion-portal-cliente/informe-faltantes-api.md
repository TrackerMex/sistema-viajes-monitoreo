# Informe — pruebas de API que faltaban en la 15 (R1, R2, R5, R10, R15, R21, R23, R28, R35, R48, R49)

Método: dos archivos nuevos, `api/tests/portal_cliente_cobertura.rs`
(12 pruebas) y `api/tests/portal_cliente_contrato.rs` (1 prueba), reusando
`api/tests/comun/` sin tocarlo. Cada prueba se rompió en una copia del
árbol dentro de `/tmp/opencode/portal15-faltantes` (con
`CARGO_TARGET_DIR=/tmp/opencode/portal15-falt-target` propio) y se vio el
rojo antes de darla por buena; la copia se borró al terminar. No se tocó
`api/src/` del worktree ni `legacy/`, sin commits. La corrida final en el
worktree (misma base `5435`, `CARGO_BUILD_JOBS=4`): **cobertura 11/12 en
verde; contrato 1/1 en verde; clippy `-D warnings` limpio sobre los dos
archivos; formato aplicado**. La única roja es el hallazgo de abajo, que
falla ya contra el código tal cual está.

> **Cierre (`6e79fd6`).** El hallazgo de R21 está corregido y sus 12 pruebas pasan.
> La corrección de abajo se completó con algo que faltaba: los textos vacíos de
> un tramo heredado no reemplazan a los del catálogo, como en el PHP. Al revisar
> las pruebas, la de R48 ahora crea la solicitud de edición y comprueba que el
> admin sí puede resolverla; antes pedía una que no existía.

## Hallazgo (falla de entrada): R21 no completa origen/lugar/destino de una ruta activa

- **Prueba:** `portal_cliente_cobertura.rs::r21_completar_una_ruta_activa_toma_todos_los_campos_no_vacios`.
  Siembra una ruta activa del catálogo (id 51) con la firma normalizada de
  `Patio León · Planta 2 → Patio Querétaro`, cruda en mayúsculas
  (`PATIO LEON`, `PLANTA 2`) y programa un viaje con esos mismos lugares ya
  normalizados, `ruta="R-1"`, `instrucciones="Nueva"`. R21 y design §4
  («los valores no vacíos del tramo reemplazan a los de una activa»)
  mandan completar todos los campos no vacíos; la prueba exige
  `origen="Patio León"`, `lugar_carga="Planta 2"`, además de ruta e
  instrucciones.
- **Resultado hoy:** `ruta` e `instrucciones` sí se actualizan, pero
  `origen` y `lugar_carga` quedan `PATIO LEON`/`PLANTA 2` (la fila devuelta
  es `{"ruta":"R-1","origen":"PATIO LEON","lugar_carga":"PLANTA 2",...}`
  contra lo esperado). Es decir, hoy solo se completan esos dos campos.
- **Causa:** en `db/migrations/0015_portal_cliente.sql`, la rama `ELSIF`
  de `tracker_prog_registrar_ruta` solo compara y actualiza `ruta` e
  `instrucciones` (y lo que devuelve en `antes`/`despues`); el PHP legado
  sí actualizaba también `origen`, `lugar_carga` y `destino`
  (`materializar_ruta_historial_catalogo`, `COALESCE` en los tres).
- **Corrección exacta** (validada en la copia: con ella la prueba pasa;
  sin el grant, la función muere con 500 por permiso de columna):
  1. En la rama `ELSIF ... c.activo`, añadir a la condición y al `UPDATE`
     de `tracker_prog_registrar_ruta` los tres campos con el patrón
     coalesce existente:
     `OR c.origen IS DISTINCT FROM coalesce(origen_nuevo, c.origen)` (y
     `lugar_carga`, `destino`), y en el `SET`:
     `origen = coalesce(origen_nuevo, x.origen),
      lugar_carga = coalesce(lugar_carga_nuevo, x.lugar_carga),
      destino = coalesce(destino_nuevo, x.destino)`,
     incluyendo los tres en el `jsonb_build_object` de `antes`/`despues`
     para que el evento `ruta_cambiada` los refleje.
  2. Ampliar el permiso por columna de la misma migración:
     `GRANT UPDATE (ruta, origen, lugar_carga, destino, instrucciones,
     activo) ON tramos_catalogo TO tracker_programacion;`
     (hoy es solo `(ruta, instrucciones, activo)`).
  La prueba queda roja en el árbol hasta que ese ajuste se aplique; la
  fila R21 de `traceability.md` lo dice («falla hoy: …»).

## Pruebas nuevas y su mutación (rojo visto en la copia)

| Prueba | Qué rompe la mutación en la copia | Rojo |
|---|---|---|
| `portal_cliente_contrato.rs::r49_el_openapi_publica_cada_operacion_del_portal` | operationId `programar_viaje` → `programar_viaje_mutado` | `left: "programar_viaje_mutado" != "programar_viaje"` en `/api/v2/viajes` |
| `r10_r35_dos_altas_de_unidad_a_la_vez_solo_confirman_una` | quitar `bloquear_texto("economico",…)` en `unidades::crear` | la 2ª ya no espera el bloqueo asesor: tipos `["relation","transactionid"]` ≠ `["advisory","relation"]` |
| `r2_programar/corregir/un_catalogo_con_la_fase_apagada_a_mitad_...` (3) | quitar `fase::confirmar_escritura` en `catalogos::abrir` | la petición ni se detiene en la fase (timeout de 30 s de la espera) |
| `r48_el_editor_no_usa_la_entrada_de_monitoreo` | quitar `AND (SELECT tracker_es_monitoreo())` en `tracker_huella_papelera` (0010) | la huella deja de ser `None`: devuelve el SHA |
| `r1_sin_segundo_factor_...` | `if false && !sesion.segundo_factor` en `routes/auth.rs` | responde `sin_permiso` en vez de `doble_factor_requerido` |
| `r1_clerk_caido_...` | mapear `NoDisponible` a `SinSesion` en `routes/auth.rs` | 401 en vez de 503 `autenticacion_no_disponible` |
| `r5_query_y_cabecera_repetida_...` (query) | quitar el rechazo de query en `exigir_json` (`envio.rs`) | 201 en vez de 400 |
| `r5_query_y_cabecera_repetida_...` (cabecera) | `unica()` se queda con la primera cabecera | 201 en vez de 400 |
| `r15_sin_hora_de_regreso_...` | `TramoProgramado::fin()` ignora el regreso en `domain/horarios.rs` | el viaje de las 19:00 entra (201) en vez de 409 |
| `r23_regreso_invalido_y_fecha_pasada_...` | neutralizar los chequeos de regreso en `domain/programacion.rs` | acepta el regreso a la hora de descarga (201 vs 400) |
| `r23_...` (fecha pasada) | neutralizar el corte `fecha < hoy` en el mismo archivo | acepta el tramo de ayer (201 vs 400) |
| `r28_la_ocupacion_estimada_...` | `estimada: false` fijo en `db/programacion.rs::empalmes` | `estimada=false` contra lo esperado `true` |
| `r21_completar_una_ruta_activa_...` | — (falla de entrada, arriba); con la corrección exacta en la copia pasa a verde | rojo hoy: `origen/lugar_carga` crudos sin completar |

Notas de comportamiento que las pruebas fijan y que conviene saber:

- **R2 determinista:** la prueba retiene el lado exclusivo del bloqueo
  asesor de fase (`0x747261636b666173`, el de `tracker_cambiar_fase`),
  deja que la petición pase la guarda del extractor (que lee sin bloqueo)
  y se detenga en `confirmar_escritura` (bloqueo compartido), apaga la
  escritura en esa misma transacción y confirma: la petición ve la fase ya
  apagada y responde 503 `solo_lectura` sin guardar nada, en programar,
  corregir y un alta de catálogo.
- **R48:** `tracker_resolver_solicitud` no rechaza con 42501 al editor:
  regresa `false` fuera del rol admin (y la prueba exige `false` más foto
  intacta); `tracker_huella_papelera` regresa `NULL` sin sesión de
  monitoreo; `tracker_evento_edicion` sí es 42501 (EXECUTE solo para
  `tracker_solicitudes`).
- **R49:** la enumeración es explícita por operación (18: 12 escrituras
  con cuerpo/cabeceras/códigos y 7 lecturas, `GET /viajes/{id}` incluida
  por el `dia_captura` de R43), con los parámetros requeridos de las
  consultas y los opcionales de empalmes/rutas-frecuentes.
- **R28:** la ocupación estimada conserva la salida de patio real y estima
  solo el fin (fin del día de `fecha_fin`): inicio `2026-12-16T08:00:00-06:00`,
  fin `2026-12-18T00:00:00-06:00`, `estimada=true`.

## Trazabilidad

Filas actualizadas en `specs/migracion-portal-cliente/traceability.md`
(R1, R2, R5, R10, R15, R21, R23, R28, R35, R48, R49) con los nombres nuevos
y «pendiente» en la columna de commit; se quitaron las notas «falta:» de
R1, R2, R5, R10, R15, R23, R28 y R48 (cubiertas ahora) y la de R21 quedó
como «falla hoy» con este informe. Los puntos 12–24 del informe anterior
eran de web y no se tocaron (este encargo era la API).

## Comandos (en este worktree)

```bash
CARGO_TARGET_DIR=/tmp/opencode/portal15-falt-target CARGO_BUILD_JOBS=4 \
DATABASE_URL=postgres://tracker:tracker@localhost:5435/tracker \
LEGACY_ADMIN_DATABASE_URL=mysql://root:root@localhost:3307/ \
cargo test --test portal_cliente_cobertura --test portal_cliente_contrato
cargo clippy --test portal_cliente_cobertura --test portal_cliente_contrato -- -D warnings
```

Resultado: cobertura **11 verdes, 1 roja (R21, hallazgo)**; contrato
**1 verde**; clippy sin avisos sobre los dos archivos.

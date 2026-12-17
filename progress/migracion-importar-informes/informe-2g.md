# Informe 2G — informes guardados (16, R21–R25)

Sin commit. Compilado aparte con
`CARGO_TARGET_DIR=api/target/guardados` contra
`postgres://127.0.0.1:5433/tracker_dev_16`. La pieza común de P
(`calcular_periodo`, `interno_json`, `visible_json`) se usó tal cual en
guardar/reemplazar; los manejadores de PDF/CSV no los toqué.

## Archivos

- `api/src/casos/informes/guardados.rs` (nuevo): listar, obtener
  (congelado por rol), guardar, reemplazar y retirar.
- `api/src/db/informes_guardados.rs` (nuevo): mapeo de monitoreo y de
  proyección, `tracker_informe_guardar/reemplazar/retirar`, control,
  versión vigente, pertenencia heredada y el evento de retiro sin cliente.
- `api/src/domain/informes_heredados.rs` (nuevo): parser puro de las
  copias del PHP (pares `{v,t}` y filas planas).
- `api/src/routes/informes.rs`: solo mis cinco manejadores (listar,
  obtener, guardar, reemplazar, retirar) y sus conversiones; pdf/csv de P
  intactos. Una línea en `db/mod.rs`, `domain/mod.rs` y
  `casos/informes/mod.rs`.
- `api/tests/informes_guardados.rs` (nuevo): 10 pruebas de integración.

## Tabla R-id → prueba

| R-id | Prueba (`archivo::nombre`) |
|---|---|
| R21 | `informes_guardados.rs::r21_matriz_de_roles_y_proyeccion_cliente` — admin todo distinguido por origen; monitorista solo sus nativas; cliente solo proyección («Informe ejecutivo», sin autor, título, teléfono ni operador) y heredado 404; guardar/eliminar como cliente 403 sin tocar filas |
| R21 | `::r21_sql_directo_como_tracker_app_no_escribe_la_proyeccion` — SQL directo como `tracker_app` no escribe la proyección (42501) |
| R22 | `::r22_guardar_recalcula_y_compara_version` — título vacío y cuerpo que impone `filas`/`autor_nombre` 400; guardado 201 con la versión recalculada; reintento con la misma clave devuelve la misma copia (un solo control); misma identidad con otra clave 409; si el cálculo cambió, guardar con la versión vieja 409 sin sobrescribir |
| R22 | `::r22_reemplazar_con_version_y_recibo` — sin `If-Match` 400; versión vieja 409; reemplazo correcto 200 conservando `creado_en`; reintento con la misma clave no duplica el evento; otro autor 404; el detalle refleja lo nuevo congelado |
| R22 | `::r22_tope_no_sobreescribe_la_copia_previa` — selección sobre 10 000 tramos → 413 `limite_excedido` y la copia previa queda intacta (su versión y su total) |
| R22 | `::r22_seleccion_vacia_y_fase_apagada_antes_del_400` — selección vacía 400 sin copia; con la capacidad apagada, 503 `solo_lectura` aunque el título sea inválido |
| R22 | `::r22_rol_perdido_a_media_peticion_es_403_no_500` — caso directo con rol cambiado en la base: `SinPermiso`, no 500 |
| R23 | `::r23_listado_y_detalle_congelado` — filtrar antes de paginar (cliente, periodo que se cruza, texto por autor/económico, unidad, solo incidencias), total y orden correctos; la lista no trae el detalle; el detalle conserva lo guardado aunque el viaje cambie después |
| R24 | `::r24_historico_con_pertenencia_incierta` — pares `{v,t}` y filas planas se reconocen con sus contadores originales; viaje de otro cliente, cliente nulo o JSON inválido → solo resumen administrativo con «Detalle histórico no disponible» (`detalle_disponible=false`, sin filas inventadas); más las unitarias del dominio `domain/informes_heredados.rs::pruebas::r24_*` |
| R25 | `::r25_retiro_con_version` — sin `If-Match` 400; versión vieja 409 sin retirar; retiro correcto 200 con `retirado_en`; fuera de lista y detalle; segunda petición nueva 404; un solo evento `informe_retirado`; viajes intactos; admin retira un heredado con la versión de su resumen |

Flujo de guardado (como pide el reparto): sesión y rol
(`UsuarioMonitoreo`), fase (`EscrituraNativa` en la ruta +
`confirmar_escritura` en la transacción), recibo con la huella del cuerpo,
recalculado con reloj propio de la pieza común, comparación de la
`version_consulta` que vio la persona (409 `ConflictoDelPortal`, el mensaje
sin «viaje»), topes (10 000 tramos / 16 MiB) **antes** de escribir, función
SQL de la 0017 (23505 → 409, 42501 → 403) y evento `informe_*` en la misma
transacción. El retiro de un heredado sin cliente registra su evento con
la vía propia de `db/informes_guardados.rs` porque
`registrar_en_catalogo` exige un cliente en el JOIN y la política
`evento_informe` sí admite cliente nulo.

## Mutaciones (cinco, cada una roja y revertida)

1. Invertir `puede_reemplazar` (autor por no-autor) → cae `r21_matriz...`.
2. Quitar la comparación de `version_consulta` al recalcular → cae
   `r22_guardar_recalcula...`.
3. Quitar `exigir_rol` en `guardar` → cae `r22_rol_perdido...`.
4. Quitar la comprobación de pertenencia del heredado → cae
   `r24_historico...`. (La primera versión de esta mutación no la notaba
   nadie porque la prueba de papelera de R25 solo sembraba un mensaje
   propio; al sembrar también uno del cliente, la mutación de quitar
   `eliminado_at` del listado también quedó cubierta por esa misma prueba,
   ya revertida.)
5. Quitar el evento al retirar → cae `r25_retiro...` (cuenta de eventos).

## Comandos y resultados reales

- `cargo test --test informes_guardados`: **10/10** (con
  `--test-threads=2`: el servidor de pruebas iba saturado por las suites en
  paralelo; en solitario también pasan).
- `cargo test --lib informes_heredados`: **2/2** (unitarias del parser).
- `cargo clippy --lib --test informes_guardados -- -D warnings`: limpio.
  `cargo clippy --all-targets` sigue rojo solo por lints en código de P en
  curso (`domain/informes.rs`: igualdad contra `false` ×2 en sus pruebas;
  `pdf.rs`: `unwrap()` ×3 en sus pruebas) — no los toqué, como manda el
  reparto; a mitad de la vuelta el árbol tampoco compilaba por
  `db/informes_periodo.rs` de P: esperé un minuto y compiló.
- `bash scripts/format` sobre mis archivos: aplicado; la suite propia
  re-corrida tras el formato: 10/10 y clippy acotado en 0.

## Notas para P / el líder

- Para el detalle de cliente, `tipos_incidencia` va vacío: la proyección
  no guarda el desglose por tipo (solo el conteo por fila). Si la web lo
  necesita para cliente, hay que decidir si entra en `visible_json`.
- El listado de monitoreo carga `datos_informe` para poder filtrar por
  unidad/texto antes de paginar; con volúmenes grandes de copias conviene
  un índice o la proyección ligera. Lo dejo anotado, no lo cambié.
- `papelera` de un viaje no oculta la copia guardada (es congelada, R23);
  el retiro de la copia es la única baja, como pide R25.

## Vuelta 2h

Cuatro correcciones sobre lo anterior, con prueba roja primero en cada una.

1. **La lista ya no carga todos los detalles (R23).** Filtro, total,
   orden y página van en SQL:
   - La 0017 (editada en su sitio; no está en `main`) suma `unidad_id` y
     `economicos` a `informes_control` e `informes_proyeccion`, que
     `tracker_informe_guardar`/`reemplazar` escriben desde el detalle
     (económicos distintos de las filas). Los `GRANT UPDATE` de la 0017
     se amplían a esas columnas (sin eso, el rol importador no puede
     escribirlas y reemplazar daba 42501).
   - Nativas: unidad y económicos se filtran por esas columnas; la
     disponibilidad de la página se comprueba leyendo solo el detalle de
     las copias de la página.
   - Históricos: su detalle solo viaja cuando hay filtro por unidad o
     texto (las nativas nunca en la lista), y se cruza uno a uno sin
     acumularlos; sin esos filtros, solo se lee el detalle de los
     históricos de la página para `detalle_disponible`.
   - Cliente: la proyección filtra y pagina en SQL (`unidad_id`,
     económicos, título fijo y fechas); el detalle se pide aparte solo
     para las copias de la página.
   - Pruebas: `r23_pagina_no_lee_detalles_ajenos` (200 copias; la más
     antigua, fuera de la página 1, trae un JSON imposible de leer y la
     página 1 responde igual con su total; `EXPLAIN` como `tracker_app`
     sobre el índice de creación) además de las de R23 anteriores, que
     ahora pasan por SQL.
   - **Ojo: `tracker_dev_16` hay que recrearla** (la 0017 cambió); esta
     vuelta corrió contra la base nueva `tracker_dev_16g` en el mismo
     servidor 5433, que creé para no tocar la de la parte 1.
2. **Acentos y comodines (R23).** La búsqueda usa la misma normalización
   de la 5: `COLLATE ci_ai LIKE ... ESCAPE '\'` con el patrón escapado de
   `patron_que_contiene`, así que «leon» encuentra «LEÓN», «ÑANDÚ» se
   encuentra por «ñandu» y «NANDU», y `%`/`_` son literales. En memoria
   (históricos) `sin_acentos` ahora baja con `to_lowercase` Unicode
   completo antes de quitar acentos. Prueba:
   `r23_q_acentos_y_comodines_literales` (incluye un histórico «LEÓN»
   encontrado por «leon» como admin).
3. **Errores tapados (R24).** `detalle_monitoreo` propaga el error de la
   consulta de pertenencia; solo la respuesta «no pertenece» quita el
   detalle. Prueba: `r24_error_de_base_en_pertenencia_se_propaga`
   (sin `SELECT` sobre tramos para `tracker_app`, el detalle da 500
   `error_interno`; restaurado el permiso, vuelve el detalle).
4. **Tipos de incidencia del cliente (R20/R21).** `visible_json` (solo esa
   función de `periodo.rs`, de P) suma `tipos_incidencia`
   `{tipo, cantidad}` ya normalizados, y el detalle del cliente los
   devuelve desde la proyección. Prueba:
   `r21_tipos_de_incidencia_en_la_proyeccion_sin_texto_libre` (el tipo libre
   «Se ponchó una llanta...» llega como «Otro», la suma de tipos coincide
   con el total de incidencias y el texto libre no aparece).

Mutaciones de esta vuelta (cinco, rojas y revertidas): pedir la lista sin
paginar en SQL; quitar `COLLATE ci_ai` de la búsqueda; volver a tragar el
error de pertenencia (`.ok()`); quitar `tipos_incidencia` de
`visible_json`; y volver a minúsculas solo ASCII en `sin_acentos`.

Comandos: `cargo test --test informes_guardados` con
`DATABASE_URL=...@127.0.0.1:5433/tracker_dev_16g`: **14/14** (más las 2
unitarias del parser heredado). `cargo clippy --lib --test
informes_guardados -- -D warnings`: limpio (el de `--all-targets` sigue
rojo solo por lints en pruebas de P: `domain/informes.rs` y `pdf.rs`, ya
anotados en la vuelta anterior). Formato aplicado a mis archivos; la SQL
de la 0017 no tiene formateador automático y quedó con el estilo del
archivo. Nota: la disponibilidad de una copia nativa en la lista se
comprueba leyendo el detalle solo de las copias de la página, como pide
el encargo; si ese detalle estuviera corrupto, la lista lo marca no
disponible sin dejar de responder.

## Vuelta 2j (hallazgos 5 y 10 del cruce, más el 400 de `estado`)

1. **La copia del cliente no guarda ni devuelve `viaje_id` (cruce 5).**
   `visible_json` (solo esa función de `periodo.rs`) ya no escribe la
   clave, y `detalle_proyeccion` la ignora aunque una copia antigua la
   trajera, devolviendo `viaje_id: 0` en la fila del cliente (el DTO
   compartido lo exige como entero; 0 no es ningún viaje). La copia
   interna de monitoreo no cambia. Prueba:
   `informes_guardados.rs::r21_copia_del_cliente_sin_viaje_id` (el detalle
   guardado en la proyección no contiene la clave, el cliente recibe 0 en
   cada fila y monitoreo conserva el id real).
2. **El 409 de duplicada referencia la copia (cruce 10).** Nueva variante
   `AppError::InformeDuplicado { id, version }`: mismo código
   `conflicto`, mensaje propio («Ya guardaste una copia de este informe.
   Reemplázala para actualizarla.») y el cuerpo del error suma
   `informe_id` y `version` (declarados en `DetalleDelError` de
   `routes/respuestas.rs`, o sea en OpenAPI, y omitidos en el resto de
   errores). Al chocar `uq_informes_control_vigente`, el caso busca la
   copia vigente del autor en una lectura nueva y devuelve esa referencia
   solo si es suya; si no la encuentra, queda el 409 genérico. Prueba:
   `::r22_copia_repetida_409_da_referencia_a_la_existente`.
3. **`estado` inválido al guardar: 400, nunca 500 (cruce 2, en mi
   camino).** El caso valida `estado` contra
   `planificado|en_curso|completado|cancelado` antes de recalcular;
   cualquier otro texto es `datos_invalidos`. Prueba:
   `::r22_estado_invalido_es_400_no_500` (y no se crea ninguna copia).

Rojo primero en las tres (fallaban contra el código anterior). Mutaciones
de esta vuelta: no aplican nuevas; las de la vuelta anterior siguen
cubiertas por la suite.

Resultados: `cargo test --test informes_guardados` en
`tracker_dev_16g`: **17/17**. `cargo clippy --lib --test
informes_guardados -- -D warnings` limpio; el de `--all-targets` sigue
rojo solo por lints en código de P en curso (ya anotados). Formato
aplicado. A mitad de la vuelta el árbol no compilaba por
`InformeArchivo` de P a medias: esperé un minuto y compiló, sin tocarlo.

## Vuelta 2k (cierre)

1. **`viaje_id` opcional en el contrato.** `FilaDeInforme.viaje_id` y
   `FilaGuardada.viaje_id` pasan a `Option`: monitoreo conserva el id
   real y la proyección del cliente va nula (ya no se guarda esa clave,
   cruce 5). La web no arma enlaces con el id de las filas del cliente
   (no lo consultaba). Prueba actualizada:
   `informes_guardados.rs::r21_copia_del_cliente_sin_viaje_id` (roja
   antes: devolvía `0`; ahora `null` en el cliente y el id real en
   monitoreo, y la proyección guardada sin la clave).
2. **La web usa el 409 de la copia repetida (R22, R33).**
   `ErrorDeApi` lleva `informe_id`/`version` del cuerpo del error y
   `importaciones.ts` suma `reemplazarInforme`. Al guardar, si viene un
   409 con esa referencia, la pantalla ofrece «Reemplazar la copia
   guardada» y lo hace con esa versión reutilizando el título ya escrito
   (de paso se corrigió que el guardado mandaba `version_consulta: ""` en
   vez de la de la consulta). Si la copia vuelve a cambiar, el aviso
   explica que cambió otra vez, conserva el título y la oferta sigue con
   la versión nueva. Pruebas: unitaria
   `InformesPeriodo.test.tsx::r22_guardar_con_copia_repetida_ofrece_reemplazarla_sin_reescribir_el_titulo`
   y e2e `importar-informes.spec.ts::R22/R33: el 409 de copia repetida
   ofrece reemplazarla con su versión` (a 1440, con `E2E_PUERTO=4186`:
   captura el `If-Match: "v9"` y el mismo título en el PUT).
3. **Validación de `estado` en una sola función de dominio.**
   `domain::informes::estado_de_viaje_valido` la usan la ruta
   (`informe_nuevo_de`) y el caso (`validar_estado` quedó como envoltorio
   de error); fuera de ahí no queda ninguna lista repetida. La prueba
   `r22_estado_invalido_es_400_no_500` de la vuelta anterior sigue
   cubriendo el 400 de punta a punta.
4. **Contrato regenerado.** `pnpm --dir web generar:api` tras el cambio
   de `viaje_id` opcional, y la entrada «v3» quedó en
   `contrato-listo.md` §Cambios posteriores (incluye el aviso de recrear
   `tracker_dev_16` por la 0017 de la vuelta 2h).

Resultados: `cargo test --test informes_guardados` en
`tracker_dev_16g`: **17/17**. Web: unitarias de informes **16/16**,
`typecheck` y `lint` en 0, e2e nuevo en verde a 1440 con puerto 4186.
`cargo clippy --lib --test informes_guardados -- -D warnings` limpio; el
de `--all-targets` sigue rojo solo por lints en pruebas de P ya anotados.
Formato aplicado a lo tocado.

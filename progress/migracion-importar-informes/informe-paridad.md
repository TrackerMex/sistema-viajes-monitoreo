# Informe de paridad — importación desde Excel (16)

Sin commit. Solo se tocó `api/tests/importaciones_paridad.rs`. Ninguna
fotografía se regrabó ni se editó; los fixtures quedaron intactos
(`git status` solo marca ese archivo de pruebas). Sin Docker.

## Diagnóstico del rojo de la línea 455

**La prueba mandaba un mapeo incompleto.** El libro fotografiado
(`preview-rows.xlsx`, generado desde `filas.json`) trae 14 columnas y entre
ellas **no hay `operador` ni `salida_carga`**. `mapeo_del_libro()` solo
mapeaba los encabezados presentes, y la ruta de vista previa exige el
mapeo completo: `revisar_mapeo` (`api/src/domain/importaciones/
columnas.rs:263-265`) rechaza con `SinColumna` cualquier destino
obligatorio sin asignar, vía `leer_mapeo` en la ruta, con 400
«Revisa «mapeo.operador»: falta asignarle una columna».

Eso es lo que pide la spec para la **vista previa**: R10 («señalar
columnas ambiguas o faltantes») y design §4 («Exigir corrección manual
ante … destino obligatorio sin mapear»), más R11 (operador identificable
y los cuatro horarios por tramo). El PHP nunca vio este problema porque
su `preview` recibía las filas ya parseadas por el navegador, con
`operador: ""` y `salida_carga: null` como valores válidos
(`legacy/bitacora/src/importaciones/importar_viajes.php:393-396` solo
exige unidad, fecha, origen y destino; 416 y 427 rellenan el resto).

## Corrección de la prueba (sin aflojar comparaciones)

`libro_para_preview()` construye el libro que se manda desde las mismas
filas de `filas.json` (las de la fotografía del PHP) añadiendo las dos
columnas que la v2 exige: `operador` con el operador de la unidad del
escenario (LB-201, «Carlos Ramírez Vega»; vacío en la fila 4) y
`salida_carga` solo en la fila 2 (`2026-12-12 10:00`, entre su cita y su
descarga). `mapeo_del_libro()` suma ambos destinos. Ninguna aserción se
aflojó; las que cambian de esperado nombran su motivo:

- La fila vacía 4 no aparece en la selección (R10: se omiten las filas
  vacías; el PHP la contaba con cuatro errores). `seleccionadas` pasa de
  6 a 5, y la prueba afirma explícitamente que la 4 no está.
- Las filas 2 y 5 quedan `con_errores` por el tramo repetido (R13), como
  ya esperaba la prueba; cambió el motivo anotado de la fila 2.
- Las filas 6 y 7 (ya importada / en papelera) quedan `con_errores` y no
  `omitidas`: traen aviso de `ya_importado`/`en_papelera` pero los
  horarios vacíos son errores de campos que no se tapan con el aviso
  (R11/R12 y design §5.4 «Mantener los errores de campos de una fila
  aunque también tenga un aviso»). El PHP las daba por válidas.

## La prueba llega a la confirmación y compara la base

La sección de commit se movió **antes** de la de `plantilla_guardar`
(ver abajo por qué) y ahora sí se ejecuta: confirma con el libro y las
opciones de la vista y recibe **400**, como ya esperaba la prueba
contra el commit del PHP. Después compara la base contra una foto
tomada antes de la vista previa:

- conteos de `viajes`, `viaje_tramos` y `unidades` idénticos;
- ningún lote nuevo en estado `importado`;
- cero viajes con folio `LB-IMP-01` (el PHP creó 2 viajes y 2 tramos
  con esta misma foto);
- el lote de la vista sigue sin consumirse (su estado no es `importado`);
- la ficha de la unidad LB-201 (operador) no se tocó.

Con eso, `r40_paridad_plantillas_preview_y_commit` avanza hasta
`plantilla_guardar` y ahí sigue roja por lo siguiente.

## La API exigía de más al guardar una plantilla (corregido en el encargo siguiente)

> Actualización (encargo-plantilla): el guardado ya acepta mapeos
> incompletos con al menos una correspondencia válida
> (`revisar_correspondencias`, ver informe-plantilla.md) y esta suite
> quedó completa en verde. El texto siguiente era el diagnóstico
> original.

La foto de `plantilla_guardar` trae un mapeo **parcial** de cuatro
destinos (`unidad`, `fecha_inicio`, `origen`, `destino`) y el PHP lo
guardó. La v2 responde 400 «Revisa «folio»: falta asignarle una
columna»:

- `api/src/casos/importaciones/plantillas.rs:207` — al guardar, el caso
  valida con `revisar_mapeo(&entrada.mapeo)`, la misma función que exige
  la completitud de destinos obligatorios para la vista previa.
- `api/src/domain/importaciones/columnas.rs:263-265` — esa función
  rechaza con `SinColumna` cualquier obligatorio ausente.

Para **guardar** una plantilla la spec no pide completitud: design §4
dice «Guardar solo correspondencias no vacías con destinos permitidos y
encabezados de hasta 255 caracteres», y las plantillas que ya viven en
el escenario son parciales de cuatro destinos (la lista de la v2 las
compara bien en esta misma prueba). La completitud se exige al **usar**
el mapeo en una vista previa, no al guardarlo. Corrección sugerida (no
aplicada, por el encargo): que la ruta de guardado valide las entradas
(permitidos, no vacíos, ≤255, sin repetir) sin el chequeo de
obligatorios, dejándolo para la vista previa. Con eso,
`plantilla_guardar` guardaría la fila de la foto y la prueba compararía
nombre, mapeo y encabezados guardados como ya afirma.

## Diferencias con el PHP: cuáles están en la spec

| # | Diferencia | ¿En la spec? | Qué gana / pierde quien lo usa |
|---|---|---|---|
| 1 | `preview` recibe el `.xlsx` real y lo lee el servidor (calamine); el PHP recibía `rows` ya parseadas por el navegador | Sí, R8/R10 (`imp-preview-libro`) | Gana: el servidor no confía en el navegador. Pierde: nada visible; el flujo web es el mismo |
| 2 | Sin columnas `operador`/`salida_carga`: el PHP las rellenaba vacías y validaba; la v2 exige mapearlas (400 de mapeo) y tener operador y los cuatro horarios por fila | Sí, R10/R11 | Gana: no entran viajes sin operador ni sin salida de carga imposibles de operar. Pierde: un libro sin esas columnas ya no previsualiza hasta mapearlas/corregir el archivo (el error nombra la columna) |
| 3 | Folio vacío: el PHP generaba `IMP-LB299-20261212-0fa872`; la v2 lo marca error | Sí, R11 (folio explícito obligatorio) | Gana: el folio lo asigna la persona, sin sufijos sorpresa. Pierde: hay que capturar el folio por fila |
| 4 | Tramo repetido dentro del archivo: el PHP marcaba solo la fila 5; la v2 marca las dos implicadas (2 y 5) | Sí, R13 | Gana: se señalan las dos filas del choque. Pierde: nada práctico; ambas hay que corregirlas de todos modos |
| 5 | Fila vacía: el PHP la contaba como error (4 campos); la v2 la omite de la selección | Sí, R10 y design §4 («Omitir filas vacías») | Gana: la vista no se ensucia con filas sin datos y los conteos son de filas con algo. Pierde: `seleccionadas` ya no suma el total físico de filas con renglón |
| 6 | Filas ya importadas o en papelera sin horarios: el PHP las daba por válidas (omitidas); la v2 las deja `con_errores` (aviso + errores de campos) | Sí, R11/R12 y design §5.4 | Gana: un archivo incompleto no se mezcla con lo ya importado sin señalarlo. Pierde: reimportar un libro viejo sin horarios muestra errores donde el PHP mostraba solo avisos |
| 7 | Conteos: `summary` del PHP vs `totales` disjuntos de la v2 que suman `seleccionadas` | Sí, R14 | Gana: cada fila cuenta una vez en un solo estado. Pierde: hay que reaprender los nombres al comparar |
| 8 | Commit: el PHP aplicó la foto (2 viajes, 2 tramos, aun sin operador/horarios/folio); la v2 responde 400 y no escribe nada | Sí, R15/R16 | Gana: nada a medias ni viajes imposibles; la vista queda consumible tras corregir. Pierde: lo que el PHP «importaba» hay que corregirlo antes de confirmar |
| 9 | Guardar plantilla: el PHP guardaba el mapeo parcial de la foto; la v2 lo rechazaba por incompleto | **No** para el guardado (design §4 solo pide no-vacío, permitido, ≤255); sí al usarlo en preview | Corregido tras este informe: guardar acepta parciales con ≥1 correspondencia válida y la suite de paridad quedó en verde. Al usarla sin corregir, la vista previa sigue dando 400 con el destino que falta |
| 10 | `plantilla_guardar` devuelve `{id}` (PHP) vs plantilla completa con versión y 201/200 (v2) | Sí, R7 (`imp-plantilla-guarda`) | Gana: la respuesta trae la versión para el siguiente `If-Match`. Pierde: nada |

## Estado de la suite

- `r40_mapeo_de_plantillas_y_del_libro`: verde.
- `r41_contrato_coincide_con_lo_publicado`: verde.
- `r40_paridad_plantillas_preview_y_commit`: completa en verde tras
  corregir el guardado de plantillas (punto 9, actualizado arriba).
- `importaciones_confirmar` (1e): 9/9 en la misma corrida.

## Vuelta oc4 (2026-12-17): comparación campo por campo

La suite ya corría verde, pero la vista previa solo comparaba estados y
totales parciales, y la confirmación solo el 400 y unos conteos. Ahora cada
campo se compara contra la fotografía, sin aflojar nada:

- **`valores` por fila** (filas 2, 3, 6 y 7 de `valid_rows` de la foto, y la
  5 completa): las 16 claves presentes y cada valor, con las
  transformaciones escritas en `valor_v2` — horarios sin segundos
  (`06:00:00` → `06:00`), regreso `sí` solo donde el libro lo trae (el
  vacío se muestra nulo, no «no»), texto vacío en nulo (el PHP usaba `""`),
  `fecha_fin` derivada de `fecha_inicio` aunque el libro no la mapea, y
  ausencia de placas, equipos, teléfono e instrucciones (sin columna en el
  libro; en el PHP ya venían vacías). Dos diferencias nuevas que la
  comparación destapó y quedan nombradas: la fila 3 **no trae tramo
  numerado** en la v2 (el PHP sí, tras generarle el folio; sin folio no hay
  grupo que numerar, R11) y la fila 3 sí trae el aviso `unidad_nueva` (el
  PHP no avisaba del alta de LB-299).
- **Diagnósticos**: lista exacta de 22 tuplas (fila, campo, gravedad,
  código), cada columna contra la posición del encabezado en el libro,
  hoja y textos no vacíos, y los diagnósticos globales iguales a los de
  las filas. La fila vacía 4 no aparece (R10) contra los 4 errores del PHP.
- **Totales exactos** contra el `summary` fotografiado (6/4/2/2):
  `{seleccionadas 5, nuevas 0, omitidas 0, con_errores 5, avisos 3,
  fuera_de_fecha 0, viajes 0}` (R14). Los 3 avisos son los 2 del PHP más
  `unidad_nueva`.
- **Confirmación**: el cuerpo del 400 campo por campo
  (`datos_invalidos`, «Revisa «vista_previa»: …»), el `summary` del commit
  fotografiado (2 viajes, 2 tramos, 2 afectados) contra la base: cero
  viajes `LB-IMP-01`, cero folios generados `IMP-LB299-%`, cero unidades
  `LB-299`, conteos de viajes/tramos/unidades intactos, un solo lote nuevo
  (la vista) y en estado `preview`, sin lote `importado` nuevo (R15/R16).

Corrida: `tracker_dev_16_oc4` en 127.0.0.1:5433 (base propia creada desde
la plantilla de la 16g, sin tocar contenedores),
`CARGO_TARGET_DIR=/home/pakotako/.cache/tracker-copias/target-16-oc4-paridad`,
solo `--test importaciones_paridad -- --test-threads=2`: **3/3 en verde**.
`clippy --test importaciones_paridad -D warnings`: limpio. Sin commit.

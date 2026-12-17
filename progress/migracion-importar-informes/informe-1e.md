# Informe 1e — nombres rotos aceptados y confirmación R15 (16)

Sin commit. **A** toca `api/src/excel/paquete.rs` y
`api/tests/importaciones_excel_huecos.rs`. **B** crea
`api/src/casos/importaciones/confirmar.rs`, lo registra en
`api/src/casos/importaciones/mod.rs`, cablea la ruta en
`api/src/routes/importaciones.rs` (con `EnvioArchivoConVersion`, plaza y el
`DefaultBodyLimit` de 26 MiB que le faltaba a esta ruta) y
`api/tests/importaciones_confirmar.rs` (nuevo, 9 pruebas). Se esperó a la
firma de la vista previa (`firma-previa.md`) y a que `analisis.rs`,
`db/importaciones.rs` y `resultado.rs` compilaran antes de implementar.

## A. Nombres definidos rotos (`paquete.rs`)

`revisar_nombre_definido` acepta ahora, tras el rechazo por vínculo externo:

- Los valores de error solos o con su hoja: `#REF!`, `#NAME?`, `#VALUE!`,
  `#DIV/0!`, `#N/A`, `#NULL!`, `#NUM!`, `#SPILL!`, `#CALC!`, `#FIELD!`,
  `#BLOCKED!`, `#CONNECT!`, `#UNKNOWN!`, `#GETTING_DATA`, con `=` inicial
  opcional y hoja citada o sin citar (`'Hoja vieja'!#REF!`). El nombre
  oculto `_xlfn.*` con `#NAME?` entra por la misma vía.
- Las constantes: número (con signo, punto y exponente), texto entre
  comillas y `TRUE`/`FALSE`, cubriendo todo el texto.

Siguen rechazándose: `[otro.xlsx]…#REF!` (y con ruta) por vínculo externo —
la detección externa va antes—, y cualquier fórmula que apenas mencione un
error (`#REF!+1`, `Hoja!#REF!+1`) como fórmula en nombre definido. El caso
«constante» salió de la lista de fórmulas de la prueba de la 1d. Pruebas:
`h1a_nombres_rotos_de_excel_se_aceptan` y
`h1a_lo_externo_y_la_formula_con_error_se_siguen_rechazando` (rojas primero:
la segunda ya pasaba, la primera no).

## B. Confirmación (`confirmar.rs`, R15)

Orden según la firma: recibo con `solo_admin()` y huella = archivo +
opciones + versión (`If-Match`); pasada de lectura (`exigir_admin`, recibo
anterior —un reintento devuelve lo guardado—, vista 404 ajena/inexistente,
controles de consumida/versión/archivo/cliente → 409 y de errores o sin
nuevas → 400, `comprobar` cliente/plantilla); `analizar` fuera de la
transacción y comparación de `huella_seleccion` → 409; escritura con
`catalogos::abrir` (fase), `exigir_admin`, `recibo.reservar`, recibo
anterior otra vez, bloqueo asesor `lote:{id}`, los mismos controles,
`revalidar` con reintentos ante `Conflicto` (agotados → 409 del portal),
comparación de `huella_resultado` → 409, `aplicar`, recibo con 201 y
commit. Cualquier diferencia de huellas es `ConflictoDelPortal` (409) con
el mensaje de conflicto sin «viaje» de la 15.

Las 9 pruebas (`r15_*`) quedaron rojas contra los stubs y hoy pasan:

| Prueba | Qué afirma |
|---|---|
| `r15_confirmar_aplica_la_vista_y_responde_201` | 201, lote importado distinto, totales y viaje/tramo creados |
| `r15_archivo_u_opciones_distintos_409_sin_escribir` | Otro archivo u otras opciones → 409, cero viajes |
| `r15_cambios_en_la_base_desde_la_vista_409` | Operador de la unidad cambiado, y folio creado entre vista y confirmación → 409 sin escribir |
| `r15_vista_ajena_inexistente_o_con_otra_version` | Ajena e inexistente: mismo 404; versión vieja → 409 |
| `r15_reintento_con_la_misma_clave_devuelve_lo_mismo` | Misma clave → mismo 201 sin duplicar; otra clave sobre la consumida → 409 |
| `r15_dos_confirmaciones_a_la_vez_solo_una_aplica` | Concurrentes: una 201, la otra 409 o 429 de plaza, un solo viaje |
| `r15_rol_y_fase` | Monitorista → 403; fase apagada → 503 `solo_lectura` sin escribir |
| `r15_cancelar_a_media_peticion_suelta_la_plaza` | Abandono a los 50 ms: la plaza queda libre y la vista se puede confirmar |
| `r15_con_errores_o_sin_nuevas_no_se_confirma` | Con errores → 400 sin aplicar ni la fila buena; todo omitido → 400 |

Dos notas de las pruebas: en la concurrencia, el perdedor es 429 de la
plaza (uno por usuario) si la plaza lo frena antes de que el caso vea el
lote consumido; se aceptan 409 o 429, pero en ambos casos exactamente un
201 y un viaje. Y «sin nuevas» se prueba importando el libro de verdad
antes: un viaje insertado a mano sin tramos cuenta como ampliación, no
como omitida.

## Mutaciones (seis, todas en rojo y restauradas)

1. Quitar la comparación de `huella_seleccion` → cae
   `r15_archivo_u_opciones_distintos…`.
2. Quitar la comparación de `huella_resultado` → cae
   `r15_cambios_en_la_base…`.
3. Quitar el control de versión de la vista → cae
   `r15_vista_ajena…`.
4. `Recibo::anterior` siempre `None` → cae
   `r15_reintento_con_la_misma_clave…`.
5. Doble reserva de plaza en la ruta (siempre 429) → cae
   `r15_cancelar_a_media_peticion…`.
6. Quitar el guardián de errores/sin-nuevas de la vista → cae
   `r15_con_errores_o_sin_nuevas…`.

`db/recibos.rs` y `routes/importaciones.rs` quedaron byte a byte como
estaban antes de mutar (copia restaurada y verificada con `diff`).

## Verificación

- `importaciones_confirmar` 9/9, `importaciones_excel_huecos` 13/13,
  `importaciones_archivo` 10/10, `importaciones_alta` 6/6,
  `importaciones_diagnosticos` 2/2, `importaciones_plantillas` 3/3.
- `cargo clippy --lib --bins --test importaciones_confirmar --test
  importaciones_excel_huecos --test importaciones_archivo -- -D warnings`:
  limpio. `cargo clippy --all-targets` falla solo por un `unused import`
  ajeno en `api/tests/informes_huecos.rs:14` (no lo toqué).
- `cargo fmt --check`: limpio en lo mío; marca `api/src/pdf.rs` y
  `api/tests/informes_huecos.rs`, de otros agentes en curso.
- `importaciones_paridad` sigue roja, pero **antes** de R15: la vista
  previa del libro de paridad responde 400 «Revisa «mapeo.operador»:
  falta asignarle una columna» (`importaciones_paridad.rs:455`), así que
  la sección de commit ni se alcanza. No cambié sus expectativas; la
  parte de R15 (`commit` → 400 por errores) queda cubierta por
  `r15_con_errores_o_sin_nuevas_no_se_confirma`.
- Contención de la base de pruebas: con otros agentes en paralelo,
  una corrida completa falló por `PoolTimedOut` al crear bases
  efímeras; reintentando pasaron todas.

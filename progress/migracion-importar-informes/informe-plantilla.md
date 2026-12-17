# Informe — plantillas incompletas (16)

Sin commit. Enmienda aplicada de design §4 (2026-12-17): «Una plantilla se
puede guardar incompleta, con al menos una correspondencia, como las que ya
existen del PHP; los destinos obligatorios se exigen al usarla en la vista
previa». No se tocaron `analisis.rs`, `vista_previa.rs`, `confirmar.rs` ni
sus pruebas.

## Cambios

**Dominio** (`api/src/domain/importaciones/columnas.rs`): `revisar_mapeo`
se parte en dos. `revisar_correspondencias` valida cada correspondencia
(clave conocida y permitida, encabezado no vacío de ≤255 caracteres, ningún
destino dos veces) sin exigir completitud; `revisar_mapeo` la compone con
el chequeo de obligatorios (`SinColumna`), así que la vista previa y la
confirmación siguen exigiendo ambos, sin cambios de comportamiento.

**Caso** (`api/src/casos/importaciones/plantillas.rs`): al guardar se usa
`revisar_correspondencias` y se exige al menos una correspondencia
(`validar_entrada` responde 400 «mapeo: debe tener al menos una
correspondencia» si viene vacío). Reservado, desconocido, vacío, largo y
repetido siguen dando 400 como antes, con la misma forma de error.

**Web** (`ImportarExcel.tsx`): sin cambios. Al revisarla ya permitía
guardar sin completar obligatorios (el botón solo depende del nombre) y al
aplicar una plantilla incompleta cada campo obligatorio sin asignar
muestra «Falta asignar la columna.»; al validar, el 400 de la API nombra
el destino que falta. Se agregó la prueba de ese flujo al mock existente
(captura el cuerpo del PUT).

**Docs**: el punto 9 de `informe-paridad.md` quedó actualizado como
corregido, con la suite en verde, y `docs/api-v2.md`
(`imp-plantilla-guarda`) ahora dice que el guardado acepta incompletas y
que los obligatorios se exigen al usarlas.

## Pruebas

Rojas primero, contra el código anterior:

- `r7_mapeo_incompleto_se_guarda_el_invalido_da_400_y_reactivacion`
  (renombrada; la expectativa anterior con solo «unidad» esperaba 400 y
  ahora espera 201): guardar con un destino devuelve justo ese mapeo;
  guardar con cuatro (el de la foto de `plantilla_guardar`) devuelve justo
  esos cuatro; sin ninguno, reservado, desconocido, vacío, largo y
  repetido dan 400 `datos_invalidos`. La reactivación sigue como estaba.
- `r7_una_correspondencia_suelta_se_puede_guardar_pero_no_usar_sin_corregir`
  (dominio): una correspondencia suelta valida para guardar y
  `revisar_mapeo` la rechaza con `SinColumna` en «folio».
- `r7_plantilla_incompleta_usada_sin_corregir_da_400_con_el_destino_que_falta`:
  se guarda la incompleta (201), se usa en una vista previa con su id y
  versión sin corregir el mapeo, y responde 400 nombrando `mapeo.folio`.
- Web `r7_una_plantilla_incompleta_se_guarda_y_muestra_los_destinos_que_faltan`:
  al aplicar la plantilla parcial se ven los «Falta asignar la columna.»
  y Guardar manda justo el mapeo parcial; la pantalla anuncia
  «Plantilla guardada.».

En verde, en 5433: `importaciones_plantillas` 4/4,
`importaciones_paridad` 3/3 completa (incluido `plantilla_guardar` con el
mapeo parcial de la foto, contra la base), las pruebas `r10_*` de dominio,
y `ImportarExcel.test.tsx` 27/27. `cargo clippy` limpio en lib, binarios y
las pruebas tocadas; `cargo fmt --check` sin diferencias en estos archivos.

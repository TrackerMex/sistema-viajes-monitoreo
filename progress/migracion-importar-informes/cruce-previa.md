# Revisión cruzada de la vista previa y la confirmación (16, tracker-oc)

Solo lectura en el worktree. Copia de `6338bbd` (`git archive`) en
`/home/pakotako/.cache/tracker-copias/oc-16/`, base `tracker_dev_16g` en
5433. Corridas (una a la vez, sin otra corrida de las mismas pruebas):
`importaciones_vista_previa` 5/5 y `importaciones_confirmar` 9/9 en verde,
contra R10–R16 y el diseño. Sin commit.

## Hallazgos

### 1. Media — El empalme por operador al importar no tiene prueba que lo cuide (R11/R12)

`db/importaciones.rs:258` pasa los operadores del libro a `ocupados(...)` y
`revision.rs:857` (`revisar_empalmes`, con el código `empalme_operador` en
:929) sí los contrasta. Pero **ninguna** prueba de
`importaciones_vista_previa.rs` ni de `importaciones_confirmar.rs` menciona
empalmes (grep sin resultados). Mutación M5 (abajo): vaciar los operadores en
`contexto()` deja las dos suites en verde, así que un viaje que se empalma solo
por el operador se importaría sin aviso y hoy nada lo notaría.

### 2. Baja — La guarda `confirmada` de `vista_de` es redundante (R15)

Mutación M2 (abajo): quitar el chequeo `vista.confirmada` no cambia ningún
comportamiento observable, porque la huella de resultado de la revalidación
(`confirmar.rs:122`) ya rechaza con 409 una segunda confirmación con clave
nueva, y con la misma clave manda el recibo. No es un defecto: es defensa en
profundidad que hoy no distingue su propio efecto. Se deja anotado para que
nadie la quite creyendo que sobra sin más.

### 3. Baja — Orden de locks distinto entre importar y Planificar (R11/R15, regresión 13/15)

El cambio en `db/programacion.rs` agrega `bloquear_textos` (lote, en
orden de hash por el `ORDER BY clave` del SQL) y `bloquear_asesores`, y la
importación los usa en `contexto_bloqueado`; Planificar sigue con
`bloquear_texto` secuencial por texto. Dos transacciones cruzadas (importar vs.
programar el mismo económico/folio) pueden interbloquearse en órdenes
distintos: el detector de PostgreSQL aborta una (40P01), la importación lo
mapea a `Conflicto` y reintenta (`confirmar.rs`, `INTENTOS`), así que no hay
datos mal guardados; en el peor caso, un 409 evitable para el usuario. El
comentario de `bloquear_textos` («La lista ya va ordenada») no describe lo que
hace el SQL, que ordena por clave hash, no por la lista recibida.

## Comprobado sin falla

- **Regla de oro (R11):** el mapeo solo acepta claves del enum `Destino`
  (`columnas.rs:221`, `desde_clave` exacta); la detección automática excluye
  encabezados con «real»/«reales»/«monitoreo» (`columnas.rs:100` aprox.,
  `reconocer`). Sonda ejecutada en la copia: sustituir `salida_patio` por
  `salida_patio_real` en el mapeo responde **400** y no crea lote. La escritura
  va por `tracker_imp_insertar_tramo` con columnas programadas fijas
  (`db/importaciones_alta.rs:111`): ni con un nombre disfrazado se escribe una
  columna `*_real`, GPS o de monitoreo.
- **La vista es lo que se aplica (R14/R15):** la confirmación relee el archivo,
  compara huella de archivo, de selección y de resultado, y revalida con
  bloqueos en la misma transacción que escribe; el recibo con la clave hace
  idempotente el reintento tras perder la respuesta (pruebas existentes).
- **Datos mal guardados:** el serial 60 de 1900 se rechaza
  (`celdas.rs:118`, `dia_del_serial`), 1904 usa su propia base, las celdas
  numéricas enteras se leen sin decimal (`texto_de_numero`, `celdas.rs:99`),
  texto con espacios/mayúsculas se compara por hash `ci_ai` con `btrim`
  (`db/importaciones.rs:27`), y una hora sola cae en el día de inicio — si
  cruza medianoche en desorden, lo marca la revisión de horarios compartida
  con Planificar, no se importa callado.
- **Duplicados y pérdidas:** dos confirmaciones a la vez aplican una sola
  (lock advisory por lote + `reservar` del recibo dentro de la transacción);
  la vista vieja choca por versión/huella; el viaje en papelera y el tramo en
  papelera se omiten con aviso (`EN_PAPELERA`); el viaje ya iniciado se
  contrasta contra lo guardado al revalidar; la unidad dada de baja se marca
  (`unidad_inactiva`, `revision.rs:377`) y el operador inactivo igual (:279).
- **Contrato contra la web (R14–R16):** campo por campo contra
  `web/src/lib/ui/ImportarExcel.tsx` y `web/src/lib/api/importaciones.ts`:
  `lote_id`, `version`, `hoja`, `fila_encabezado`, `filas[].numero/estado/valores/diagnosticos`,
  `diagnosticos[].columna` nullable, `totales.{seleccionadas,nuevas,omitidas,con_errores,avisos,fuera_de_fecha,viajes}`
  y la confirmación (`lote_id` del lote importado, conteos, `desde`/`hasta`)
  coinciden; la web solo usa un subconjunto y trata `avisos` como opcional.
  Sin discrepancias.
- **Regresión (13/15):** `ocupados` cambió de firma (listas de unidades y
  operadores) y sus dos llamadores en `db/programacion.rs` quedaron
  actualizados; el crate compila y las suites de la 16 pasan. `INTENTOS` y
  `hoy()` solo cambiaron de visibilidad dentro de `casos`.

## Mutaciones (en la copia, revertidas tras cada una)

| # | Rotura | Resultado |
|---|---|---|
| M1 | Quitar el chequeo de `version` en `vista_de` (`confirmar.rs:162`) | **Muerta**: `r15_vista_ajena_inexistente_o_con_otra_version` falla |
| M2 | Quitar el chequeo `vista.confirmada` (`confirmar.rs:162`) | **Sobrevive**: la huella de resultado rechaza igual (hallazgo 2) |
| M3 | Quitar el chequeo de huella de archivo (`confirmar.rs:162`) | **Muerta**: `r15_archivo_u_opciones_distintos_409_sin_escribir` falla |
| M4 | Aceptar `salida_patio_real` como `SalidaPatio` en `desde_clave` | **Muerta** con la sonda corregida (sustituir, no agregar: agregando choca antes con «dos veces»): la sonda pide 400 y con la mutación la vista previa se crea |
| M5 | Pasar operadores vacíos a `ocupados` en `contexto()` (`db/importaciones.rs:258`) | **Sobrevive**: ninguna prueba de las dos suites ejercita el empalme por operador al importar (hallazgo 1) |

La sonda de la regla de oro quedó solo en la copia (no en este worktree):
sustituir `salida_patio` por `salida_patio_real` en el mapeo responde 400 en el
código sin mutar y deja de responder 400 con M4.

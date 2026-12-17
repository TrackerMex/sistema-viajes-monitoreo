# Auditoría previa a la revisión independiente (16, tracker-oc)

Solo lectura: no se compiló ni se corrió ninguna prueba. Método: cada requisito
partido en sus promesas, buscando la prueba que afirma eso (leyendo el cuerpo,
no solo el nombre), y comparando `traceability.md`, `tasks.md`, `design.md`,
el código y `docs/`. Lo que está bien va en una línea por requisito al final.

## Hallazgos por gravedad

| # | Gravedad | Requisito | Promesa sin prueba o dato equivocado | Archivo y línea | Qué falta |
|---|---|---|---|---|---|
| 1 | **Alta** | R14, R15 | La trazabilidad dice «pendiente» en ambas filas, pero la vista previa y la confirmación están implementadas y committeadas (`6338bbd`) con suites verdes al momento del cruce. La propia tabla dice que el reviewer no aprueba con una fila pendiente. | `specs/migracion-importar-informes/traceability.md:24-25` | Llenar R14/R15 con las pruebas reales (`importaciones_vista_previa.rs`, `importaciones_confirmar.rs`) y el hash `6338bbd`. |
| 2 | **Alta** | R14, R15 (+R3) | `tasks.md` deja sin marcar las casillas (1)(2)(3) de R14 y R15, y la (1) de R3, aunque están hechas (R3 tiene la prueba de fase a media petición de `f711adf`). El reviewer compara tasks contra el historial y lo devuelve. | `specs/migracion-importar-informes/tasks.md:28, 96-104` | Marcar lo hecho o anotar por qué quedó sin marcar. |
| 3 | **Media** | R3 | La fila de trazabilidad sigue diciendo «débil: una sola ruta con la fase afirmada», pero ya hay cobertura de fase apagada a media petición en las seis rutas (`f711adf`) y suite de guardas/RLS reciente (`93ea699`). Dato equivocado a favor, pero equivocado. | `traceability.md:13` | Actualizar la nota «débil» con las pruebas actuales (o acotar qué ruta sigue sin la afirmación de fase). |
| 4 | **Media** | R10–R13 (notas) | Las cuatro filas cierran con «(sin prueba de API hasta R14)», ya falso: `importaciones_vista_previa.rs` y `importaciones_confirmar.rs` ejercitan mapeo, normalización, revisión y duplicados por HTTP. | `traceability.md:20-23` | Quitar la coletilla o sustituirla por las pruebas de API concretas. |
| 5 | **Media** | R31 (trazabilidad) | La fila cita solo las pruebas de Importar; no cita las de Informes (`InformesPeriodoHuecos.test.tsx`, R31 al guardar y al retirar, commit `5fc19d7` y arreglos `0c51832`). No es hueco de prueba, es de trazabilidad. | `traceability.md:41` | Agregar las citas de huecos de Informes. |
| 6 | **Media** | R29, R30, R32, R33, R35, R38 (trazabilidad) | Las filas no citan `ImportarExcelHuecos.test.tsx` ni `InformesPeriodoHuecos.test.tsx` (commit `5fc19d7`), que cubren justo lo que `cobertura-web.md` marcó débil o sin prueba: orden completo del DOM y «Tramos omitidos» (R29), paginación, desglose y equivalente textual, descargar/retirar copias (R30), vacíos con botón (R32), foco durante la carga (R33), «Ver viajes» con periodo y «Sin validación GPS» con `gps` nulo (R35/R38). | `traceability.md:39-48` | Sumar las citas de huecos a cada fila. |
| 7 | **Media-baja** | R12 | El empalme **por operador** al importar no tiene prueba de API: la lógica existe (`revision.rs:857`, código `empalme_operador`) y hay unitarias de dominio, pero ninguna prueba de `importaciones_vista_previa.rs`/`importaciones_confirmar.rs` lo ejercita; mutar `contexto()` para no pasar operadores no rompe ninguna de las dos suites (verificado en el cruce previo). | `api/src/db/importaciones.rs:258` (sin prueba en `api/tests/importaciones_vista_previa.rs`) | Una prueba por HTTP de empalme por operador con unidad distinta del libro. |
| 8 | **Baja** | R6 | Cabeceras `Idempotency-Key`/`If-Match` repetidas o mal formadas no tienen prueba en las rutas de archivo de la 16; la cobertura citada es del extractor compartido probada en la 15 (`portal_cliente_cobertura.rs:234`). La propia trazabilidad ya lo marca débil. | `traceability.md:16` | Una prueba por `EnvioArchivo` con cabecera repetida (o citar el extractor común como evidencia). |
| 9 | **Baja** | Docs (arquitectura) | `docs/architecture.md` lista `web/src/routes/_cliente/informes.tsx`, que no existe; la ruta real es `mis-informes.tsx`. | `docs/architecture.md:94` | Corregir el nombre en el mapa. |
| 10 | **Baja** | R40 | El diseño habla de «las 20 fotografías» y en `api/tests/fixtures/paridad/` hay 29 archivos bajo `importaciones/importar_viajes` e `informe/*` (escenarios × roles). No pude confirmar el conteo exacto 20 sin correr la paridad; el reviewer puede pedir la lista cerrada. | `specs/migracion-importar-informes/design.md:135` | Aclarar si son 20 escenarios (con variantes por rol) o ajustar el número. |

## R10–R16 (separado, al final)

Lo que se ve hoy en el árbol, sin compilar (el detalle de comportamiento con
pruebas ejecutadas está en `cruce-previa.md`, sobre `6338bbd`):

- **R10**: la detección excluye encabezados de monitoreo (`real`, `reales`,
  `monitoreo`) y el mapeo solo admite el enum `Destino`
  (`api/src/domain/importaciones/columnas.rs`, `leer_destino`); la web
  distinguir «Solo esta fecha» con hoy CDMX está probada en unitarias. Sin
  hueco visible.
- **R11**: normalización (ceros iniciales, seriales, fechas imposibles) con
  unitarias de dominio y de API; el folio se agrupa por hash `ci_ai`.
- **R12**: reglas compartidas con la 13/15 invocadas desde la revisión; el único
  hueco es el empalme por operador a nivel API (hallazgo 7).
- **R13**: repetido en libro y contra base, papelera sin restaurar, ampliación
  solo planificada compatible: cubierto por las suites de vista previa y
  confirmación.
- **R14**: `validar` responde 200 con errores, guarda lote `preview` y
  diagnósticos en la tabla auxiliar, cuenta disjunto y no toca catálogo;
  0 o >2 000 filas rechaza antes de crear lote. Solo falta la fila de
  trazabilidad (hallazgo 1).
- **R15**: `confirmar` relee el archivo, compara huellas y revalida con
  bloqueos en la misma transacción que aplica; 409 ante cambios, 400 sin
  nuevas o con errores, reintento idempotente. Solo falta la fila (hallazgo 1).
- **R16**: `aplicar` crea unidad auxiliar sin tocar fichas, viaje, tramos
  pendientes y despacho por tramo con la función restringida; ante fallo no
  hay parciales (pruebas existentes); la vista previa anterior permanece.

## Restos (punto 5)

Sin `TODO`/`FIXME`/`console.log`/`dbg!` en los archivos de la feature, sin
`unwrap()` en `routes/importaciones.rs` ni `routes/informes.rs`, y sin
comentarios que contradigan al código en lo revisado. (No compilé: los
`unused` solo salen al compilar, pero el árbol estaba en verde de la 4i.)

## Lo que está bien (una línea por requisito)

- **R1**: extractores compartidos de la 4 con 401/403/MFA probados en las rutas de plantillas y en la matriz de roles de informes.
- **R2**: solo admin con segundo factor en importación; el alta de lote con rol perdido es 403 y las tablas de la 16 tienen prueba de RLS por rol/cliente/autor.
- **R3**: fase afirmada antes del cuerpo y al abrir la transacción en las seis rutas (`f711adf`), con la segunda comprobación sin efectos; las lecturas siguen.
- **R4**: alcance por cliente con RLS; ajeno e inexistente dan el mismo 404 y la lista sin coincidencias queda vacía (con la nota débil de la fila 3 en cuanto a trazabilidad, no a conducta).
- **R5**: eventos de plantilla, lote, viajes y tramos con rollback si falla el último evento (pruebas de alta existentes).
- **R6**: DTO cerrados, claves repetidas en JSON rechazadas por el extractor común, 413/422/429 del extractor de archivos probados en la suite de archivo.
- **R7**: activas ordenadas con desempate por id, crear/actualizar/reactivar por cliente+nombre con su evento.
- **R8**: un solo `.xlsx` ≤25 MiB (26 MiB de envío), 415/413/422 sin procesar lo ilegible, sin URL ni salidas externas.
- **R9**: presupuestos de expansión y estructura antes de `calamine`, fórmulas rechazadas con su coordenada, proceso hijo con memoria y tiempo acotados.
- **R17**: KPI por intersección de periodo, visibles y cancelados incluidos, papelera fuera.
- **R18**: cinco categorías que suman el total, con el empate exacto sin contar como retraso (unitarias de dominio y de periodo).
- **R19**: ejecutivo por salida de patio dentro del intervalo, medianoche exacta incluida y salida nula fuera.
- **R20**: incidencias una vez por id, anuladas fuera, alias normalizados y «Sin tipo» sin texto libre en «Otro».
- **R21**: matriz de roles con proyección de cliente sin identificadores internos ni título libre; históricos solo admin.
- **R22**: el servidor recalcula y compara versión (409 al variar), copia repetida con referencia, topes de copia sin sobrescribir.
- **R23**: filtros antes de paginar, orden por creación e id, detalle congelado aunque cambie el viaje.
- **R24**: histórico con encabezado y contadores originales; pertenencia incierta solo lo ve admin como resumen, sin inventar filas.
- **R25**: retiro lógico con versión (vieja 409, repetido 404), evento conservado y viajes intactos.
- **R26**: PDF de servidor con referencia y desglose, sin resultados da error sin archivo parcial y los topes (10 000 filas, 500 páginas, 25 MiB) están en `pdf.rs`.
- **R27**: CSV de detalle y de diagnósticos con escape y orden de la vista (la nota de trazabilidad sobre el CSV de diagnósticos quedó atrás: ya hay suite de diagnósticos).
- **R28**: marcado y fórmulas se tratan como texto en web/PDF y se neutralizan en CSV, sin rutas ni recursos externos controlados por el usuario.
- **R29**: orden de bloques y diálogo con cliente/hoja/nuevos/omitidos ya probados (incluidos los huecos de la 5fc19d7, solo falta citarlos: hallazgo 6).
- **R30**: vistas por rol, indicador que filtra y «Total» que restablece, guardar/descargar solo desde Total con filtros vigentes, paginación y desglose ya probados (hallazgo 6 es solo de cita).
- **R31**: aviso común de la 11 y bloqueo en solo lectura, con el 503 actualizando el estado en Informes e Importar (hallazgo 5 es solo de cita).
- **R32**: los cinco vacíos con su paso siguiente, ya probados en web (hallazgo 6 es solo de cita).
- **R33**: espacio reservado, carga anunciada, foco conservado y sin respuestas viejas ni dobles envíos (hallazgo 6 es solo de cita).
- **R34**: errores junto al campo con corrección y reintento sin duplicar; el 409 al confirmar con su texto está en las pruebas de huecos de tracker-agy.
- **R35**: anuncios con conteos reales, «Ver viajes» con el periodo afectado y refresco repetible sin repetir la escritura (huecos de tracker-agy).
- **R36**: sin permiso se ocultan controles y se limpia al perder sesión/asignación (403 borra resultados).
- **R37**: textos largos partidos sin truncar, tabla con desplazamiento propio y PDF que parte líneas y páginas.
- **R38**: validación GPS con sus tres textos según el caso y antigüedad contra la hora de cálculo, nunca como posición en vivo.
- **R39**: teclado, axe, 44 × 44, foco de 2 px, retorno de foco y movimiento reducido en la e2e de la feature.
- **R40**: paridad ejecutable de importaciones e informes contra las fotografías, con las divergencias escritas en `docs/api-v2.md` (queda el conteo del hallazgo 10).
- **R41**: el contrato OpenAPI publica operaciones, permisos, límites y errores de importación e informes, y la prueba de contrato de la web está al día.

## Docs (punto 4)

- `docs/api-v2.md`: operaciones, permisos y tabla de paridad de la 16 están.
- `docs/security.md`: el libro XLSX y el proceso vigilado están documentados con topes y roles.
- `docs/conventions.md` y `.env.example`: la feature no agrega variables de entorno (como dice el diseño); nada que anotar.
- `AGENTS.md` §9.3: rutas `importar`, `kpis`, `informes`, `mis-informes` y los módulos `api/` de importación e informes están en el mapa.
- `docs/architecture.md`: único detalle equivocado, el de la fila 9.

## Cierre de trazabilidad (encargo-trazabilidad-oc)

Solo documentos, por fila (R10–R16 intactas, del otro agente):

- **`traceability.md`** (R1–R9 y R17–R41): se agregaron las citas de
  `importaciones_guardas.rs` (`r1_r2_r3_la_matriz_de_cada_ruta_del_contrato`,
  `r3_la_fase_apagada_…`, `r6_cabeceras_de_envio`,
  `r6_cabecera_inventada_se_ignora_y_las_obligatorias_faltan_400`),
  `importaciones_rls.rs` (R4/R5, `93ea699`), los archivos de huecos de la web
  (`ImportarExcelHuecos.test.tsx`, `InformesPeriodoHuecos.test.tsx`) y el
  commit de memoria `c4d76f4` en R9. Se quitó «débil» solo donde la prueba sí
  cubre lo que faltaba y se leyó su cuerpo: R1 (la matriz recorre todas las
  rutas), R3 (fase a media petición en las seis rutas), R4 (RLS sola, sin el
  filtro de la aplicación), R6 (cabecera repetida 400 y misma clave con otro
  contenido 409 en `r6_cabeceras_de_envio`).
- **`tasks.md`**: marcada la casilla (1) de R3; R10–R16 sin tocar.
- **`docs/architecture.md:94`**: la ruta de informes del cliente es
  `mis-informes.tsx`.
- **`design.md` (§11)**: conteo correcto de `casos.json` para la 16 — 31
  casos: 20 de lectura (plantillas_listar 4, preview 4, obtener_informes 6,
  obtener_informe_detalle 6; un archivo por rol) + 7 de escritura
  (plantilla_guardar 1, commit 1, guardar_informe 3, eliminar_informe 2) +
  4 de `sheet_descargar` (que se retira). Cada caso es un escenario × rol,
  no un archivo: hay 193 archivos de foto en total en el árbol de paridad
  entre todas las features.
- **R6 (punto 5):** `EnvioArchivo` usa **el mismo extractor** de la 14/15, no
  lee la cabecera por su cuenta: `api/src/routes/archivo.rs:46,53` llama a
  `envio::clave`/`envio::version` (`api/src/routes/envio.rs:200,216`), que
  exigen una sola cabecera bien formada vía `unica`. Queda citado así en R6;
  no falta prueba aparte.

Verificación (punto 6), comando y resultado:

```
$ python3 (script): por cada cita `archivo::nombre` de las filas R1–R9 y
  R17–R41 de traceability.md, grep del nombre exacto en el árbol;
  por cada commit citado, `git cat-file -t <hash>`.
citas con :: revisadas: 70
no encontradas: las 5 con segmento intermedio `::pruebas::`
  (r18_los_cinco…, r20_los_tipos…, r26_pdf_determinista…,
   r27_csv_entrecomilla…, r26_h5_una_palabra…) — confirmadas una por una
  con grep en api/src/domain/informes.rs y api/src/pdf.rs: existen.
commits citados: 25 — inexistentes: ninguno
```

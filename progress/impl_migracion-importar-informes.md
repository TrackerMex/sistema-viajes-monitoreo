# Implementación — migracion-importar-informes (parte de informes)

El detalle de las vueltas de informes (periodo, PDF/CSV y descargas) está en
`progress/migracion-importar-informes/informe-2.md` (secciones 2, 2b, 2d, 2i y
2j) y en `informe-2g.md` (copias guardadas). La revisión cruzada que originó
la 2j está en `cruce-informes.md`. Este archivo resume la parte de informes
(R17–R28, R33, R34 y R40 en la API; R29–R39 en las pantallas de informes) al
cierre de la feature; la parte de importación de Excel la resume su propia
sección cuando se agregue.

## Qué quedó construido

- **Periodo (R17–R20).** Una sola pieza común
  (`api/src/casos/informes/periodo.rs::calcular_periodo`) calcula el KPI por
  viajes que cruzan el periodo inclusivo y el ejecutivo por la fecha local de
  `salida_patio`, con los cinco conteos de R18, el desglose por tipo de
  incidencia de R20 y la versión opaca de consulta. La vista es solo de
  monitoreo (403 a roles cliente, también sin `formato`); las opciones de
  cliente incluyen a quien solo tiene cancelados en el periodo.
- **Copias guardadas (R21–R25).** Alta que recalcula en el servidor y compara
  la versión, reemplazo solo de la copia nativa propia tras confirmación,
  retiro lógico con versión y evento, y la proyección de cliente sin autor,
  título libre, contactos, notas, instrucciones, texto libre de incidencias
  ni el JSON interno. La identidad de la copia es autor, cliente, periodo y
  filtros, con unicidad vigente (`0017`).
- **Descargas (R26–R28).** PDF y CSV del periodo consultado y de las copias
  guardadas, generados por completo antes de enviar cabeceras de éxito. El
  periodo exige `If-Match` con la versión vista; la copia conserva su hora
  de cálculo como referencia en el PDF. Límites: 10 000 filas, 500 páginas,
  25 MiB y 30 s, con una sola plaza de archivo compartida (429 sin cola).
  El nombre del archivo lleva tipo y fechas ISO, nunca el id interno. Un
  carácter que la fuente no tiene sale como «?» y el PDF lo declara al final
  (enmienda técnica del leader, 2026-12-17).
- **Paridad (R40).** `api/tests/informes_paridad.rs` contrasta los cálculos y
  el guardado/retiro contra las fotografías de escrituras y contra valores
  calculados a mano del JavaScript de Bitácora, incluida la P6 de la 17 (el
  seguimiento histórico coincidente y el despacho sin tramo no suman). Cada
  diferencia deliberada va por id en `docs/api-v2.md`.

## Decisiones

- **PDF con krilla 0.8.2 y skrifa 0.42.1** sobre la Inter 4.1 estática
  versionada en `api/assets/` (licencia OFL 1.1 al lado): solo texto y
  geometría de la biblioteca, glifos dibujados sin `simple-text`, sin
  operadores concatenados ni recursos remotos. El texto del usuario se trata
  como texto y el CSV neutraliza las fórmulas antes de entrecomillar.
  Detalle y motivo en `docs/stack.md` §5 y en la sonda
  `progress/migracion-importar-informes/sonda-pdf.md`.
- **Una sola pieza común de periodo** para la vista, el PDF, el CSV y el
  guardado: nadie recalcula por su cuenta, y la versión de consulta liga
  filtros, usuario, alcance y todos los valores proyectados.
- **La copia la calcula el servidor.** El PHP confiaba contadores, autor y
  filas al navegador; v2 solo acepta título, cliente, periodo, filtros y
  versión, y rechaza con 400 cualquier campo que imponga datos (R22).
- **Sin descarga desde Sheets ni por URL.** El archivo entra solo como
  `.xlsx` local; no hay peticiones salientes ni credenciales ajenas (R8/R9).
- **Bordes contra la consulta real.** Se borraron las funciones puras
  `cruza_periodo`/`salida_en_periodo`, que solo usaban sus propias pruebas;
  los bordes de periodo (medianoche exacta, un segundo antes, cancelado, sin
  salida de patio, sin fecha final) se afirman ahora sobre la SQL real.

## Resultados reales (al cierre de esta parte)

- `informes_archivos` 10/10, `informes_periodo` 5/5, `informes_paridad` 2/2
  e `informes_guardados` (suite de oc2) contra `tracker_dev_16`;
  `cargo test --lib` 138/138 (incluidos los 6 de `pdf.rs` y los de dominio).
- `cargo clippy --all-targets -- -D warnings` y `cargo fmt --check` limpios.
- Web: `InformesPeriodo` 13/13 en unitarias, `typecheck` y `lint` limpios, y
  `E2E_PUERTO=4186` sobre `importar-informes.spec.ts` 28/28 en los cuatro
  anchos. La trazabilidad R17–R41 está llena en
  `specs/migracion-importar-informes/traceability.md` (la columna del commit
  la completa el leader).
- Volumen medido en su vuelta: 2 000 filas de textos largos generaron el PDF
  en ~123 ms en release (264 698 B, 125 páginas) y `pdftotext` extrajo los
  2 000 folios exactamente una vez.
- Mutaciones verificadas en cada vuelta (rojas y revertidas): el borde del
  periodo en la SQL, la huella de versión sin las filas, el `If-Match`
  opcional, la versión vacía desde la web y la ruta del PDF en el contrato.
  Las salidas concretas están en las secciones 2d, 2i y 2j de `informe-2.md`
  y en la nota de la prueba R41 (`lectura_openapi.rs`).

## Riesgos y pendientes conocidos

- **La plaza de archivo de Excel sigue siendo de la parte 1.** La de PDF/CSV
  quedó preparada en `pdf.rs` (`adquirir_plaza_de_archivo`); cuando la
  importación exponga la suya hay que moverla a un módulo compartido y usar
  la misma instancia en los dos lados para que el 429 sea de verdad único.
- **R27 (diagnósticos) sin prueba de API en este árbol.** El CSV de detalle
  de informes sí está probado; el de errores de un lote de importación solo
  tiene la prueba de la web (`r34_descargar_diagnosticos_…`). Anotado en la
  trazabilidad para que no se lea como cubierto.
- **R39 (accesibilidad) parcial.** Axe, objetivos de 44 × 44, los cuatro
  anchos y el movimiento reducido están en el e2e; el foco visible de 2 px y
  el retorno de foco al cerrar estos diálogos no tienen aserción propia en
  este spec (los cubre el sistema de diseño en otros e2e).
- **Contrato versionado.** `r27_el_contrato_de_la_web_esta_al_dia` exige
  regenerar `web/src/lib/api/openapi.json`/`tipos.ts` tras cada cambio de
  contrato; al cerrar esta parte esa regeneración corresponde a tracker-oc2
  (encargo 2k), que también hace `viaje_id` opcional y usa el 409 de la
  copia repetida en la web.
- El servidor Postgres compartido de desarrollo (5433) se satura con tres
  agentes en paralelo: las suites de esta feature se corren con
  `--test-threads=1` y algún `PoolTimedOut` aislado puede repetirse sin
  cambio de código.

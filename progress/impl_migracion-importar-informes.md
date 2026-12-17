# Implementación — migracion-importar-informes (borrador para cierre)

> Borrador de la vuelta de trazabilidad (encargo-trazar): lo entregado por
> parte, las decisiones, lo que cambió fuera de la feature y lo que falta
> por probar. Los huecos de R14, R15 y las corridas finales van marcados
> como tales; se completan cuando tracker-oc cierre esas piezas.

## Qué se entregó, por parte

**Contrato, migración y plantillas (parte 1).** La migración 0017 con
lotes, diagnósticos, informes guardados y sus funciones restringidas
`tracker_imp_*` / `tracker_informe_*`, el contrato OpenAPI publicado y
las plantillas de mapeo por cliente con versión y evento (R7).

**Lectura del libro (R8–R10).** `calamine` 0.40.0 en un proceso aparte
con presupuestos de tiempo y memoria: un libro con fórmulas, macros,
vínculos externos u objetos se rechaza sin procesarlo; inspección de
hojas y encabezados por HTTP.

**Revisión de filas (R11–R13, dominio).** Normalización de celdas
(`celdas.rs`), correspondencias (`columnas.rs`) y la revisión completa
(`revision.rs`): obligatorios, agrupación por folio/unidad/día, reglas
de programación compartidas con la 13/15, empalmes, duplicados y
papelera clasificados por identidad completa.

**Alta del lote (R16) y diagnósticos (R27).** `aplicar()` en la
transacción del confirmador con las funciones de la 0017: unidades
auxiliares, viajes nuevos o ampliados, tramos pendientes, un despacho
por tramo sin aviso de planificación, firma de ruta sin sumar usos,
eventos y cierre del lote — todo o nada. El CSV de diagnósticos descarga
con el mismo escape que el de informes. Firma publicada en
`firma-aplicar.md`.

**Informes (R17–R28).** La pieza común del periodo (KPI por viajes que
cruzan, ejecutivo por salida de patio local), copias guardadas con
recalculo y versión, retiro lógico, proyección de cliente cerrada, y
PDF/CSV con límites (10 000 filas, 500 páginas, 25 MiB, 30 s) en
`pdf.rs`.

**Pantallas (R29–R39).** Importar con correspondencias y vista previa,
KPIs e Informes con filtros e indicadores, Mis informes del cliente, y
los estados (vacío, cargando, error, sin permiso, solo lectura) con
capturas en `progress/migracion-importar-informes/`.

**Paridad y contrato (R40–R41).** `informes_paridad.rs` contra las
fotografías de escrituras y los cálculos del JS de Bitácora, con las
diferencias deliberadas por id en `docs/api-v2.md`; el contrato
publicado se afirma en `lectura_openapi.rs` (R41).

## Decisiones

- La copia la calcula el servidor: el alta solo acepta título, cliente,
  periodo, filtros y versión; filas, contadores y autor impuestos por el
  cliente se rechazan (R22).
- La vista del periodo es solo de monitoreo (403 también sin formato);
  los clientes solo leen copias guardadas de sus clientes, con la
  proyección cerrada de design §8.
- El PDF se dibuja con `krilla` 0.8.2 + `skrifa` 0.42.1 sobre la Inter
  4.1 versionada (OFL 1.1): sin `simple-text`, sin recursos remotos; un
  carácter fuera de la fuente sale como «?» y el PDF lo declara al final
  (enmienda del leader, 2026-12-17).
- La firma de ruta y el alta usan las funciones restringidas de la 0017
  (`tracker_imp_*`, rol dueño `tracker_importacion`); el lector de Excel
  corre en un proceso aparte vigilado, con presupuestos de expansión,
  estructura, tiempo y memoria antes de analizar el libro.
- Bajo 768 px la tabla del informe se lee como tarjetas (folio y
  económico de título, resto con etiqueta); «En curso» va en `texto`,
  nunca en el verde de «A tiempo» (`docs/visual-direction.md`).

## Cambios fuera de la feature

- **Plaza común de archivos** (`api/src/plaza.rs`, de la parte 1): Excel,
  PDF y CSV comparten la misma reserva de concurrencia (429
  `limite` con `Retry-After`); la lectura del libro la toma por
  operación y usuario.
- **Diálogo aparte**: el diálogo de confirmación de importar se carga
  como chunk separado y se precarga con el marco (`29cdce9`), para no
  pesar en el bundle inicial.
- **`concordancia.ts`** (`web/src/lib/dominio/concordancia.ts`): una
  sola función para los conteos en texto («1 tramo nuevo», «0 tramos
  nuevos»), usada por todos los textos con contador de Importar.
- **Fuentes y dependencias nuevas**: `@fontsource-variable/inter` ya
  estaba en el sistema de diseño; de esta feature son `calamine`
  0.40.0 (lectura XLSX), `zip` 9.9.0 y `quick-xml` 0.42.0 (el paquete y
  el XML del libro, en las mismas versiones que trae calamine),
  `krilla` 0.8.2 + `skrifa` 0.42.1 y `sha1` 0.11 (etiqueta de la firma
  de ruta), con `BSD-2-Clause` agregada a `api/deny.toml` por
  `arrayref`, y los rasgos `multipart` de axum y `process` de tokio.
  La Inter estática 4.1 quedó versionada en `api/assets/` con su
  licencia OFL. Detalle y alternativas descartadas: `docs/stack.md` §5.

## Seguridad del lector

El libro nunca se procesa en el proceso de la API: una sonda separada
fija si `calamine` distingue fórmula de valor calculado (no distingue,
así que las fórmulas se rechazan al inspeccionar el XML); el proceso
tiene presupuestos de expansión del paquete, estructura, tiempo y
memoria, y un libro protegido, con macros, vínculos externos, objetos o
fórmulas se rechaza sin crear lote. El archivo entra solo como `.xlsx`
local de hasta 25 MiB; no se acepta URL ni se hace ninguna petición
saliente. Los diagnósticos nunca repiten el valor de la celda.

## Lo que no se probó (huecos marcados)

- **R14 (vista previa) y R15 (confirmación):** en curso en este árbol;
  sus pruebas existen pero sin commit al cierre de este borrador. La
  trazabilidad los deja «pendiente» hasta que tengan hash. **Hueco.**
- **Corrida final completa** (`./init.sh`, `cargo test` y `pnpm test`
  enteros con el lector en proceso aparte y la plaza común): pendiente
  de la integración de R14/R15. Las suites parciales corrieron por vuelta.
  **Hueco.**
- El defecto «error de consulta en Informes con el vacío visible»
  quedó corregido en `ddf1515` (la prueba de
  `InformesPeriodoError.test.tsx` está verde desde entonces).
- La paridad de la importación (R40) está roja a propósito
  (`d95dba7`) hasta que la vista previa exista sobre el libro versionado
  `preview-rows.xlsx`.

## Arreglos posteriores a `d916a6c`

Commits de código y pruebas entre `d916a6c` y el cierre de documentos
(2026-12-17), ya reflejados en la trazabilidad:

- `0c51832` (R31, R32): solo lectura al guardar o retirar, y salida en
  los vacíos.
- `48b3372` (R33, R35, R36): espera con su espacio, «Ver viajes» con
  el periodo, reintento del refresco y limpieza sin permiso.
- `c230801` (R8): acepta nombres de hoja rotos y constantes del libro,
  sin abrir vínculos externos.
- `ddf1515` (R30, R31, R32, R37): sin etiquetas repetidas en
  escritorio, vacíos ciertos, «Volver» por rol y solo lectura que se
  quita.
- `a41abf6` (R35, R36): marca como viejas las consultas afectadas al
  importar y limpia la caché sin permiso.
- `8c05299` (R17, R18, R21, R22, R25, R26): barreras por separado,
  cancelados, heredados y topes del PDF.
- `6e427d5` (R30, R37): ninguna hora se parte a la mitad y todas las
  tarjetas llevan borde.

Siguen abiertas R10–R16 (la vista previa R14 y la confirmación R15
sin commit) y la paridad de la importación (R40, roja en `d95dba7`
hasta la vista previa): no se marcan como cerradas.

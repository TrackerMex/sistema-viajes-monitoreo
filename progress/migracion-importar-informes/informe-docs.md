# Informe — documentos de la 16 (tracker-oc3, encargo-docs)

Solo documentos, sin tocar `api/` ni `web/`. Cada dato se comprobó en
el código o en `api/Cargo.toml` antes de escribirlo. Sin commit.

## 1. `docs/security.md`

- Dos filas nuevas en «Entradas externas»: el libro XLSX de
  importación (`POST /api/v2/importaciones/hojas`, `/vistas-previas` y
  `/vistas-previas/{id}/confirmaciones`: envío de hasta 26 MiB, libro
  `.xlsx` de hasta 25 MB, paquete revisado antes de leerlo —1 024
  entradas, 100 MiB descomprimidos, sin macros, vínculos externos ni
  objetos, hojas ocultas marcadas, sin fórmulas—, proceso lector
  aparte de 15 s y 512 MiB con el hijo autovigilado, una plaza por
  persona y dos por instancia) y las descargas de informes (PDF/CSV
  con `If-Match`, 10 000 filas, 500 páginas, 25 MiB, 30 s, misma
  plaza; fórmulas neutralizadas en el CSV y texto como texto en el
  PDF). Se quitó la fila genérica vieja «Importar programación
  (Excel)» que quedó sustituida.
- Un riesgo aceptado nuevo en «Riesgos aceptados», con el formato de
  las demás filas: el proceso que lee el libro corre con el mismo uid
  que la API y sin namespace de red (`informe-1d.md`, H8). Mitigación
  aplicada: sin entorno heredado, `stderr` nulo, en `/`, 15 s/512 MiB,
  `oom_score_adj = 1000` y autovigilancia. Revisión: 2027-03-17. La
  fila dice que la aprobó el leader por este encargo y que la
  aprobación del humano queda para esa revisión (no la inventé).

## 2. `docs/stack.md`

La fila de `krilla`/`skrifa` ya estaba completa; faltaban estas, que
se agregaron (comparadas con `main` en `git diff` de `api/Cargo.toml`):

- `calamine` 0.40.0 sin funciones por defecto, con la alternativa
  descartada (leer en el navegador o confiar en filas JSON; SheetJS).
- `zip` 9.9.0 (`deflate`) y `quick-xml` 0.42.0 (`encoding`): el
  paquete y el XML del libro, en las mismas versiones que ya trae
  calamine (no agregan crates).
- `sha1` 0.11.0: la huella de la firma de ruta, el mismo algoritmo
  que el PHP (por eso no SHA-256).
- Los rasgos `multipart` de axum y `process` de tokio: recibir el
  libro y lanzar el proceso lector, sobre crates existentes.

## 3. `docs/conventions.md`, `docs/despliegue.md` y `.env.example`

**Sin cambios, a propósito.** No hay variable de entorno nueva:
`git diff main` sobre `api/src/config.rs` y `.env.example` está vacío
y el design lo fijó («Sin variables de entorno nuevas», §Infraestructura).
Tampoco hay paso nuevo de despliegue ni cambio de Docker/Compose en
la rama. El límite de cuerpo nuevo (26 MiB de envío) y el tope de
memoria (512 MiB del proceso hijo, no del contenedor) quedaron
documentados en la fila de `docs/security.md`, que es donde van los
controles de entrada.

## 4. `AGENTS.md` §9.3

Dos líneas nuevas (`src/excel/`, `src/pdf.rs` + `src/plaza.rs`) y
`importaciones, informes` agregados a la lista de módulos de
`src/routes/`.

## 5. `docs/api-legacy.md`

Las nueve acciones ya traían `migracion-importar-informes` en la
columna Feature del índice; faltaba la nota en el detalle. Se agregó
«Ruta nueva» con la ruta v2 y el mapeo en `docs/api-v2.md` a:
`plantillas_listar`, `plantilla_guardar`, `preview`, `commit`,
`eliminar_informe`, `guardar_informe`, `obtener_informe_detalle` y
`obtener_informes`. `sheet_descargar` queda como «Sin ruta propia»:
el archivo entra como `.xlsx` local y su retiro se resuelve en
`migracion-corte` (pregunta 5, fila 28); hasta entonces no está
retirado, igual que hicieron las anteriores.

## 6. Trazabilidad, tareas e implementación

- `traceability.md`: hashes de los commits desde `d916a6c` en las
  filas que tocan —`c230801` (R8), `8c05299` (R17, R18, R21, R22, R25,
  R26), `0c51832`/`ddf1515` (R31, R32), `48b3372`/`a41abf6` (R33, R35,
  R36), `ddf1515`/`6e427d5` (R30, R37)— y la nota de R32 actualizada
  (los defectos de `InformesPeriodoHuecos.test.tsx` ya no están en
  rojo). R14 y R15 siguen «pendiente» y R10–R13 conservan su nota de
  «sin prueba de API hasta R14»: **R10–R16 y la paridad siguen
  abiertas**, como pide el encargo.
- `tasks.md`: las mismas referencias cortas en las líneas (2) de R8,
  R17, R26, R30–R32, R35–R37. No se marcó ninguna casilla nueva:
  siguen sin marcar R3(1), R14 y R15.
- `progress/impl_migracion-importar-informes.md`: dependencias
  completas (`zip`, `quick-xml`, rasgos), sección nueva «Arreglos
  posteriores a `d916a6c`» con los siete commits, y el hueco del
  vacío con error marcado como corregido en `ddf1515`. R14, R15, la
  corrida final y la paridad roja de `d95dba7` quedan como huecos.

## Verificación

- `./init.sh --harness-only`: pasa (aviso previo de mapas por cambios
  de código de otras vueltas, ajeno a esta).
- `bash scripts/format` sobre los siete archivos y `git diff --check`
  limpio. No se tocó nada de `api/` ni de `web/`.

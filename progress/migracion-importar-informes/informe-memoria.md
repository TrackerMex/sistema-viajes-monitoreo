# Informe — memoria del contenedor de producción (tracker-oc3, encargo-memoria)

**Conclusión (topes finales): el lector topa a 384 MiB y el contenedor
`servidor` lleva `mem_limit: 1g`** (`refresco` se queda en 256m). El
motivo: el libro permitido más pesado midió ~128 MiB de pico repetido
y una lectura aislada de 312 MiB sin explicar, así que 256 MiB habría
rechazado esa lectura válida; 384 MiB la cubre con margen. Y la suma
de topes (API ~37 MiB + dos envíos de 26 MiB + dos lectores a 384 MiB
+ un PDF ~25 MiB ≈ 882 MiB) solo cabe con el código cortando antes
que el cgroup si el contenedor es de 1g. Todo lo demás es el detalle
de las mediciones y de cómo se llegó ahí.

Antes: `compose.produccion.yml` daba **256m** a `servidor` y el lector
de libros podía usar **512 MiB** por trabajo, con dos trabajos a la
vez. Todo se midió en la copia de
`/home/pakotako/.cache/tracker-copias/importar16-memoria/` con el
binario `--release` (`CARGO_BUILD_JOBS=3`, `SQLX_OFFLINE=true`) y
picos `VmHWM`/`ru_maxrss` por proceso. No se construyó la imagen. Sin
commit. No se tocaron `casos/importaciones/` ni
`routes/importaciones.rs`.

## Cómo se armó cada carga

- **Libro pesado permitido**: `.xlsx` hecho a mano, partiendo del
  libro versionado `preview-rows.xlsx` como plantilla y reemplazando
  la hoja y las cadenas compartidas: 2 000 filas × 50 columnas, una
  cadena distinta por celda (~920 caracteres de sílabas
  pseudoaleatorias con semilla fija). Resultado: 23 584 613 bytes de
  archivo (< 25 MiB) y ~98 MB descomprimidos (hoja + cadenas), cerca
  del tope de 100 MiB del paquete. Una segunda variante con el mismo
  descomprimido salió en 886 647 bytes (texto muy repetitivo). El
  lector se midió invocando el hijo real (`tracker-api leer-libro`)
  con las órdenes `Hojas` y `Filas`, tal como lo lanza la API
  (`current_exe`, `env_clear`, cwd `/`).
- **Dos a la vez**: dos hijos simultáneos del libro pesado.
- **PDF cercano a 500 páginas**: ejemplo temporal en la copia que
  llama `pdf::generar_pdf` con el modelo de 9 columnas: 7 000 filas
  generó un PDF de 1 068 293 bytes (justo bajo el tope de páginas);
  con 9 000–10 000 filas el generador aborta por `DemasiadasPaginas`.
- **CSV de 10 000 filas**: el mismo ejemplo con `generar_csv`:
  1 860 118 bytes de salida.
- **API en reposo**: el servidor `--release` servido de verdad
  (`/api/v2/salud` respondió `ok`), `VmHWM` de `/proc/<pid>/status`.

## Lo medido (pico por proceso)

| Carga | Pico |
|---|---|
| API en reposo | 36 556 KiB (~36 MiB); RSS 20 380 KiB |
| Lector, libro pesado 23.6 MB (Hojas) | 126 572–128 540 KiB (~124–126 MiB), repetido |
| Lector, mismo descomprimido en 0.9 MB (Hojas) | ~104–107 MiB |
| Lector (Filas, mismo libro) | ~124–128 MiB en 8 corridas |
| Dos lectores a la vez | ~250 MiB sumados (253 408–256 384 KiB) |
| Padre tipo API con el libro en memoria (26 MiB) + dos lectores | grupo: 257M de pico bajo `systemd-run` (journal) |
| PDF 7 000 filas (OK) / 9 000–10 000 (aborta por páginas) | ~22 MiB / ~24–26 MiB |
| CSV 10 000 filas | ~13 MiB |

Notas honestas: en modo `Filas` la medición cayó en el error
`SinMapeo` después de leer el rango con calamine, que es donde se
paga el pico; el camino exitoso además arma los valores (tope de
16 MiB en la respuesta), así que es una cota inferior del pico real,
no una medición aparte. Una primera medición aislada de `Filas`
dio 319 136 KiB con el método de `RUSAGE_CHILDREN` y no se reprodujo
en 8 corridas directas por `wait4` (todas ~124–128 MiB); quedó
registrada y el tope elegido deja el doble del pico repetido como
margen (ver abajo).

## Reproducción con el límite actual (256M, sin Docker)

Con `systemd-run --user --scope -p MemoryMax=256M -p
MemorySwapMax=0` y un padre tipo API (dos `proceso::leer` concurrentes
del libro pesado, el camino real sin HTTP): el scope terminó
`oom-kill` (journal: «A process of this unit has been killed by the
OOM killer», pico 256M) y **no llegó ningún resultado a la persona**:
ni siquiera el mensaje de error del lector. Con el mismo grupo bajo
512M, las dos lecturas salieron bien (`OK hojas=1`) y el grupo
consumió 257M. En el contenedor, con 256m, un libro válido y grande
moría por memoria solo en producción; si el OOM caía sobre un lector,
la API hubiera podido contestar el error de lectura, pero si caía
sobre el servidor, Dokploy lo reinicia (`unless-stopped`) y corta
las peticiones en vuelo: no se puede prometer que la API sobrevive.

## Propuesta aplicada

Contra lo medido (no contra el supuesto de 512 MiB):

- **Tope del lector: 512 → 384 MiB** (`api/src/excel/proceso.rs`,
  `Limites::COMUNES.memoria`): el doble del pico repetido del libro
  permitido más pesado. Con su prueba: la expectativa en
  `api/tests/importaciones_archivo.rs::r9_tiempo_y_memoria_agotados_cierran_el_proceso`
  se cambió primero (roja: esperaba 512 MiB) y se verificó verde en
  la copia; la suite completa del archivo pasó 10/10. El `vigilar`
  existente corta al hijo al pasar el tope, y el hijo lleva
  `oom_score_adj = 1000`, así que en el extremo lo corta primero el
  código y después el cgroup, no el servidor.
- **`servidor`: `mem_limit: 256m` → `1g`** en
  `compose.produccion.yml` (solo ese servicio). La primera propuesta
  fue 512m; al sumar los topes (abajo) quedó corta, subió a 768m en
  la segunda vuelta y a 1g en la tercera (conclusión arriba).
  `refresco` se queda en 256m (no lee libros ni genera archivos).
- `docs/despliegue.md` (las dos menciones) y la fila «Memoria en
  reposo del servidor» de `docs/stack.md` quedaron con lo medido (1g); en
  `docs/security.md` el tope del lector quedó en 384 MiB en la fila del
  libro y en el riesgo aceptado.

## Contenedor de solo lectura (punto 4)

Leyendo el código: el hijo del lector solo habla por stdin/stdout
(orden en JSON + libro, respuesta en JSON), sin entorno heredado,
con `stderr` nulo y cwd `/`; la única escritura que hace es
`/proc/self/oom_score_adj` con error ignorado. El PDF genera un
`Vec<u8>` en memoria (`pdf.rs`) y la plaza es un `Mutex` en memoria:
ninguno escribe archivos ni usa `/tmp` (grep sin resultados en
`api/src/excel/`, `api/src/pdf.rs` y `api/src/plaza.rs`, salvo el
`/proc` citado). El hijo arranca de `std::env::current_exe()`, que en
la imagen es `/app/tracker-api` (el `COPY` del Dockerfile), así que
no necesita nada más que el binario ya presente. `read_only: true`,
`cap_drop: ALL` y `no-new-privileges` ya estaban en el compose.
Faltaba la prueba en `scripts/prueba-imagen`: se agregaron cuatro
comprobaciones R16 (mem_limit 1g del servidor y 256m del refresco,
sin escritura a disco ni `/tmp` en lector/PDF/plaza, e hijo desde el
ejecutable actual) y el script pasa entero. La imagen no se construyó.

## `docs/security.md` (punto 5)

- La fila de descargas que agregué en la vuelta de documentos
  repetía la preexistente («Descarga del periodo y de copias…»,
  más completa): quedó una sola, la preexistente.
- Las filas nuevas quedaron pegadas a la tabla, sin renglón vacío
  entre el detector de planificaciones, el libro XLSX y la fila de
  fase.
- El riesgo aceptado del lector ahora se aprobó como «el leader con
  la aprobación general del humano del 2026-12-16».

## Verificación

- Copia: `cargo test --release --locked --test importaciones_archivo`
  10/10 (con la expectativa nueva en verde) y los scopes de arriba.
- `bash scripts/prueba-imagen`: todo bien (incluidas las R16 nuevas).
- Formato y `git diff --check` limpios en lo tocado:
  `compose.produccion.yml`, `scripts/prueba-imagen`,
  `api/src/excel/proceso.rs`, `api/tests/importaciones_archivo.rs`,
  `docs/despliegue.md`, `docs/stack.md`, `docs/security.md`.

## Segunda medición (encargo-memoria-2)

Los topes deben sumar, y con casos peores que los de la primera
vuelta el contenedor propuesto de 512m quedó corto. Lo nuevo:

**Un millón de celdas** (tope del paquete: 1 000 000 de celdas,
20 hojas, 100 columnas; órdenes `Hojas` y `Filas`, `VmHWM` por
proceso):

| Libro | Pico |
|---|---|
| 1M números (20 hojas × 5 000 × 10), descomprimido ~33 MB | ~27 MiB |
| 1M textos cortos distintos (10 000 × 100), ~60 MB | ~71 MiB (Hojas) / ~75 MiB (Filas) |
| 1M textos repetidos (10 distintas), ~32 MB | ~27 MiB |
| Hoja enorme (9 000 × 100 distintos) + chica elegida | ~64–65 MiB en las tres órdenes |
| 1M distintas medianas (~48 caracteres, ~101 MB descomprimidos) | ~110 MiB (Hojas) / ~116 MiB (Filas) |
| El de la primera vuelta (100 000 celdas de texto largo, ~98 MB) | ~124–128 MiB — sigue siendo el peor repetido |

El lector recorre las celdas en flujo (`worksheet_cells_reader`); el
pico lo manda el material que calamine retiene (cadenas compartidas)
más el libro en memoria, no el número de celdas por sí solo.

**`Filas` con éxito cerca de 16 MiB**: libro con cabecera y mapeo
completo, 2 000 filas × 20 columnas de ~390 caracteres; la respuesta
salió en 16 729 325 bytes y el pico fue ~59 MiB. La medición anterior
de `Filas` terminó en error de mapeo después de leer el rango, así
que esta es la cifra del camino exitoso.

**Los 319 136 KiB aislados**: en esa corrida el proceso de medición
esperó a un solo hijo (el lector; `RUSAGE_CHILDREN` ahí no podía
acumular a otro), así que el dato era de ese lector en esa corrida.
No se reprodujo: las 8 corridas idénticas posteriores (y las de esta
vuelta) dieron ~124–128 MiB. Queda como una varianza real no
explicada (posible retención del asignador bajo presión tras las
corridas previas). Ese dato aislado mandó el ajuste final: con
256 MiB esa lectura válida se habría rechazado; el tope final es
384 MiB (tercera vuelta, abajo).

**La suma manda**: API en reposo ~37 MiB + dos envíos de 26 MiB +
dos lectores a su tope de 256 MiB entonces + un PDF (~25 MiB) ≈ 626
MiB. Con 512m el contenedor moría antes que el tope del código, al revés de
lo que decía la primera versión de este informe. Por eso el límite
final es la de la tercera vuelta: **1g** para `servidor` (es un techo, no memoria
reservada): cubre la suma con margen y deja que corte primero el
tope del lector. El tope del lector quedó en 384 MiB (sobre el doble
del peor pico repetido, 128 MiB).

**Reproducción con el límite nuevo**: padre tipo API con los dos
peores libros a la vez (el de textos largos y el mixto de 1M de
celdas), sin límite y bajo `systemd-run` con `MemoryMax=768M`: las
dos lecturas terminaron bien, el padre siguió vivo y el grupo
consumió 284.7M (journal). Con 256M el mismo grupo moría por OOM sin
resultado, como en la primera vuelta.

**`scripts/prueba-imagen`**: además de los chequeos de texto, quedó
una comprobación real para cuando haya imagen (`TRACKER_IMAGEN` en
el entorno y docker, que corre el coordinador): `tracker-api
leer-libro` dentro del contenedor con `--read-only`,
`--cap-drop=ALL` y `--memory=1g`, alimentado con la orden y el
libro chico versionado `preview-rows.xlsx` por stdin, y exige que la
respuesta traiga sus hojas (`"Ok"` y `Hoja1`). La sintaxis se validó
(`bash -n` y la corrida estática, que la omite sin imagen con aviso);
el mismo comando por stdin contra el binario local devolvió las
hojas de ese libro.

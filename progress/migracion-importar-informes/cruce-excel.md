# Revisión cruzada del lector de Excel (16) — solo lectura

Alcance: R8/R9 y design §4 (líneas 58–65) contra `api/src/excel/` (`mod`, `paquete`,
`lectura`, `proceso`, `hijo`), `api/src/plaza.rs`, `api/src/routes/archivo.rs`,
`api/src/casos/importaciones/inspeccion.rs` y `api/tests/importaciones_archivo.rs`.
Sin cambios de código ni commit; el árbol tiene trabajo sin commitear de otros agentes
(los archivos revisados están sin trackear), así que las líneas citadas son las del
momento de la revisión.

**Cómo se ejecutó.** Binario construido con `CARGO_TARGET_DIR=api/target/oc2
CARGO_BUILD_JOBS=3 cargo build --bin tracker-api`. Libros fabricados con Python
(`zipfile`) en `/tmp/opencode/cruce-excel/libros/` (guiones en
`/tmp/opencode/cruce-excel/crear*.py`), alimentados por el protocolo del hijo
(`tracker-api leer-libro`, orden JSON + bytes): eso ejercita `hijo::ejecutar` →
`paquete::revisar` → `calamine`, pero **sin** los límites de `proceso` (tiempo,
memoria, entorno), salvo donde se indica que la sonda midió `VmHWM` de forma externa
o que se corrió una prueba existente. Lo que no se corrió va marcado como *supuesto*
o *leído*.

## Resumen

| # | Hallazgo | Gravedad | ¿Reproduce? |
|---|---|---|---|
| H1 | Nombres definidos con fórmula/referencia externa se aceptan | Media (cumplimiento) | Sí, ejecutado |
| H2 | `sharedStrings` gigante sin referenciar: sin tope propio, se carga entera | Media-baja | Sí, ejecutado |
| H3 | Fórmula en tabla huérfana (no enlazada) se acepta | Baja | Sí, ejecutado |
| H4 | `<c:f>` de un gráfico a otro libro se acepta | Baja | Sí, ejecutado |
| H5 | El tope de 1 024 entradas se aplica tras parsear todo el directorio central | Baja | Sí, ejecutado |
| H6 | XML sin cerrar la raíz se acepta si los datos están completos | Baja | Sí, ejecutado |
| H7 | La reserva de plaza se toma después de leer el multipart entero | Baja | Supuesto (lectura de código) |
| H8 | Sin `PR_SET_PDEATHSIG` ni sandbox: huérfano acotado hoy, sin red/credenciales no forzado | Baja | Parcialmente ejecutado |
| H9 | Prueba de tiempo/memoria frágil bajo carga; subprueba de cancelación débil | Baja (pruebas) | Mixto |

Lo que está bien y se verificó ejecutando sondas: DTD/XXE rechazado, entidad suelta
rechazada, bandera de cifrado forzada rechazada como «protegido», ZIP64 aceptado,
fórmula compartida rechazada con coordenada, `=1+1` literal aceptado como texto,
hoja suelta con fórmula rechazada, tabla enlazada con `calculatedColumnFormula`
rechazada, dimensiones falsas rechazadas por las celdas reales, anidamiento de 60 000
niveles y texto de 5 MB en elementos ignorados procesados en milisegundos (sin
recursión), latín-1 crudo rechazado, y 200 000 entradas rechazadas por el tope de
entradas (aunque tras parsearlas: H5). Detalle en «Verificado sin hallazgo».

## Hallazgos

### H1 — Media (cumplimiento): los nombres definidos escapan a la revisión

- **Dónde.** `api/src/excel/paquete.rs`: `revisar_xml` (líneas 306–417) no tiene caso
  para `definedName`; solo recoge `<sheet>` del workbook (376–387). La fórmula solo se
  caza en `<f>` dentro de una celda (354–356) y en `calculatedColumnFormula` de tablas
  enlazadas (408–415). El texto de un `<definedName>` es un evento ignorado.
- **Reproducción (ejecutada).** Libro válido con
  `<definedName name="Externo">'C:\ext\[otro.xlsx]Hoja'!$A$1</definedName>` en
  `xl/workbook.xml` → **aceptado** (sonda `01-nombre-externo`). Igual con una fórmula
  interna sin usar: `Sheet1!$A$1+1` → aceptado (sonda `02-nombre-formula`).
- **Qué dice la spec.** R8: rechaza «referencias externas» con 422. R9: detiene el
  procesamiento si el libro «contiene fórmulas». Design §4 (línea 60) pide rechazar
  «relaciones externas» y la línea 61 rechazar las fórmulas «de celda normales,
  compartidas o matriciales» — los nombres definidos no se enumeran, pero un nombre
  definido *es* una fórmula almacenada y una referencia a otro libro es exactamente
  la referencia externa de R8.
- **Impacto acotado.** Nada ejecuta el nombre ni importa valores desde él (una celda
  que lo usara necesitaría un `<f>`, que sí se rechaza). Es un incumplimiento de la
  letra de R8/R9 y un agujero en el principio del módulo («revisar el paquete
  entero», `paquete.rs:1-5`): cualquier parte XML con texto tipo fórmula no mirada
  pasa. Corrección mínima: rechazar `definedName` cuyo texto contenga `[` de libro
  externo o cualquier fórmula (toda definición que no sea una referencia simple a
  rango propio), o rechazar todo `definedName` con operadores.

### H2 — Media-baja: cadena compartida gigante sin tope propio

- **Dónde.** `paquete.rs:21` solo capa el total descomprimido (100 MiB, contador en
  66–75) y `revisar_xml` ignora el texto de `<t>`; el tope de 4 000 caracteres por
  celda se aplica en `lectura.rs:67-79` (`convertir`), es decir **después** de que
  calamine cargó la tabla de cadenas compartidas. Una cadena no referenciada por
  ninguna celda ni siquiera pasa por `convertir`.
- **Reproducción (ejecutada).** `sharedStrings.xml` con una sola cadena de 80 MB sin
  que ninguna celda la use (las celdas son `inlineStr`) → **aceptado** en modo Hojas,
  1,95 s, `VmHWM` pico de **248,8 MiB** medido por polling de `/proc/<pid>/status`
  (sonda `29-shared-gigante`). El libro resultante pesa poco (texto repetitivo).
- **Qué dice la spec.** Design §4 (línea 60) enumera topes de expansión: 100 MiB
  descomprimidos y 4 000 caracteres por celda. Una cadena de 80 M caracteres
  **referenciada** sí se rechaza en `convertir` (tras cargarla); una **sin referenciar**
  no viola ningún tope enumerado, pero contradice el objetivo de la revisión previa:
  el coste lo decide calamine al cargar la tabla, no el contador de `paquete`. Con el
  tope total de 100 MiB, el peor caso ronda ~100 MB de texto → ~300 MiB de RSS
  observados por extrapolación (*supuesto*: factor ≈3× medido a 80 MB), por debajo
  del tope de 512 MiB del hijo, pero muy por encima de cualquier coste razonable.
  Vía HTTP el vigilante de memoria (20 ms, `proceso.rs:130-146`) es la
  red de seguridad; mi sonda corrió el hijo directo, sin vigilante.
- **Corrección mínima.** En `paquete.rs`, contar caracteres y número de `<si>` en
  `sharedStrings.xml` (o rechazar toda cadena de más de 4 000 caracteres en la
  revisión previa, referenciada o no).

### H3 — Baja: `calculatedColumnFormula` en tabla huérfana

- **Dónde.** `resolver` (`paquete.rs:542-552`) solo mira las tablas enlazadas desde
  las relaciones de cada hoja; el chequeo global de la línea 561-568 excluye
  expresamente las partes con raíz `table`.
- **Reproducción (ejecutada).** `xl/tables/table9.xml` no enlazada, con
  `calculatedColumnFormula` → **aceptado** (sonda `03-tabla-huerfana`). Control
  positivo: la misma tabla enlazada desde la hoja → rechazada con coordenada
  (sonda `28-tabla-enlazada`, «fórmula en la hoja Viajes, fila 2, columna 2»).
- **Spec.** Design §4: rechazar fórmulas aunque tengan resultado almacenado; inspección
  del paquete entero antes de leer valores. Impacto nulo en los valores importados
  (calamine no lee la tabla huérfana); es el mismo agujero de cobertura que H1 en
  otra forma: «lo no enlazado no se revisa».

### H4 — Baja: referencias externas dentro de gráficos

- **Dónde.** Un `<c:f>` de `xl/charts/chart1.xml` no está en estado `Celda`, así que
  `paquete.rs:354-356` no lo registra; los tipos de relación rechazados en
  `revisar_relacion` (463–469) no incluyen `chart`.
- **Reproducción (ejecutada).** Gráfico con serie apuntando a
  `'[otro.xlsx]Hoja'!$A$1` → **aceptado** (sonda `19-chart-externo`). Sin el gráfico,
  el mismo libro es válido.
- **Spec.** R8 (referencias externas) y design §4 («relaciones externas», «objetos
  incrustados»). Un gráfico no es un objeto incrustado y calamine lo ignora, así que
  el impacto es de cumplimiento, no de ejecución. Incluir `chart` solo ayudaría si
  también se escaneara su XML buscando `<c:f>` con `[`.

### H5 — Baja: el tope de entradas llega después de parsear el directorio

- **Dónde.** `paquete.rs:102-105`: `ZipArchive::new(...)` primero, chequeo
  `zip.len() > 1_024` después. El crate `zip` materializa el directorio central
  completo al construir el archivo.
- **Reproducción (ejecutada).** Libro de 23 MiB con 200 000 entradas diminutas →
  rechazado `Limite(Entradas)` en 0,42 s con `VmHWM` de 79,9 MiB (sonda
  `31-entradas-200k`). El rechazo es correcto; el coste de parsear precede al tope.
- **Spec.** Design §4 fija 1 024 entradas. Con el tope de 25 MiB de libro caben
  ~500 000 entradas de nombre corto (*supuesto* por aritmética de tamaños de
  directorio central): el trabajo previo al rechazo escala con el archivo, acotado
  por el vigilante de 512 MiB y los 15 s vía HTTP.

### H6 — Baja: XML sin cerrar la raíz se acepta

- **Dónde.** `revisar_xml` termina en `Event::Eof` y solo exige raíz no vacía
  (`paquete.rs:428-431`); no comprueba cierre ni documento bien formado. calamine
  tolera la misma ausencia.
- **Reproducción (ejecutada).** Hoja sin `</worksheet>` pero con todos los datos →
  **aceptado** (sonda `05-sin-cerrar-worksheet`). Truncado a media celda o sin cerrar
  `<row>` → rechazado (sondas `22`, `23`), así que no se importa un libro a medias:
  el corte tiene que caer exactamente tras el último dato completo. Basura tras la
  raíz, segunda raíz y etiqueta cruzada → rechazados (sondas `06`–`08`).
- **Spec.** Design §4 exige «estructura OOXML de libro de cálculo». Un documento sin
  cerrar no lo es, aunque Excel lo repararía. Severidad baja: no hay pérdida ni
  ganancia de datos frente a calamine, solo lenidad.

### H7 — Baja: partes relacionadas, sin ejecutar por HTTP

- **Plaza tras la lectura.** `Archivo` (el extractor multipart,
  `routes/archivo.rs:31-69`) lee el libro completo (25 MiB por parte, contando bytes
  reales en 85–94) **antes** de que el handler tome la reserva
  (`routes/importaciones.rs:494`). El diseño limita los *análisis* a dos concurrentes
  y uno por usuario, y eso se cumple en la fase de análisis; pero N subidas
  simultáneas (mismo usuario incluido) pueden buffearse en memoria antes de que la
  plaza diga que no. Solo admin autenticado puede llegar aquí. *Supuesto* por lectura
  de código; no se ejecutó por HTTP (requiere la base de pruebas).
- **Cancelación y plaza.** `Reserva::drop` libera siempre (`plaza.rs:49-53`, con
  recuperación de mutex envenenado en 44–46), incluido al soltar el futuro del
  handler por desconexión y durante un unwind por pánico: *leído*, no ejercitado con
  pánico real. La prueba unitaria de la plaza sí se ejecutó en esta revisión:
  `r9_caben_dos_trabajos_uno_por_usuario_y_soltarlos_hace_lugar … ok` (tras un error
  de compilación transitorio de trabajo ajeno en paralelo).
- **PDF.** Comparte la plaza (design §9, «misma reserva») y tiene tope de 30 s
  (`routes/informes.rs:596-602`, *leído*): un PDF puede recibir 429 mientras dos
  libros se analizan, que es lo que pide el diseño.
- **Carga.** `DefaultBodyLimit` de 26 MiB solo en la ruta de inspección
  (`importaciones.rs:45`); las partes repetidas, desconocidas o ausentes se rechazan
  al recibirlas (`archivo.rs:53-65`) y el conteo es sobre bytes reales, no sobre
  `Content-Length` declarado (85–94) — *leído*; la prueba existente
  `r6_r8_el_envío_se_revisa_mientras_llega` (líneas 734–880 de las pruebas) cubre
  orden inverso, repetida, desconocida, cortado y excesos, pero **no se ejecutó** en
  esta revisión y trabaja con `ServiceExt` en proceso, no con un `Content-Length`
  mentiroso a nivel de socket. El nombre de archivo solo se usa para exigir `.xlsx`
  (`archivo.rs:73-82`); nunca toca disco, así que una ruta maliciosa es inerte
  (*leído*). Las rutas `validar`/`confirmar` son stubs que devuelven 500 sin leer el
  archivo ni tomar plaza (`importaciones.rs:567-572, 589-595`, *leído*, estado actual
  del trabajo en curso): la revisión deberá repetir estas protecciones cuando se
  implementen.

### H8 — Proceso hijo: cancelación sí, muerte del padre con matices

- **Ejecutado.** Con el padre muerto tras entregar el libro completo (sonda
  `crear3.py`, `sharedStrings` de 80 MB), el hijo quedó huérfano (`PPid: 1`) y
  siguió ~2 s hasta terminar su cálculo y morir al escribir la respuesta. No hay
  mecanismo de muerte ligada: no existe `PR_SET_PDEATHSIG` ni `pre_exec` en `proceso.rs:76-85` (grep
  ejecutado); el hijo se salva porque al acabar de parsear escribe en un pipe sin
  lector. *Supuesto*: si el analizador se colgara en un bucle infinito, el huérfano
  no tendría quién lo mate (ni el vigilante de memoria, que vive en el padre).
- **Cancelación normal.** `kill_on_drop(true)` (línea 83) y `hijo.kill().await` tras
  el `select!` (94–98) cierran el hijo al cortar la petición o al vencer tiempo/
  memoria: *leído*; la prueba existente `r9_tiempo_...` lo ejercita pero ver H9.
- **Entorno y red.** `env_clear()` (78), `stderr` nulo (82) y `current_dir("/")` (79)
  están en el código (*leído*). Pero «sin red ni credenciales» (design §4, línea 61)
  no se fuerza: no hay namespace, seccomp ni cambio de uid en el código (grep
  ejecutado sobre `excel/`, `plaza.rs`, `pdf.rs`). El hijo corre con el mismo uid y
  podría leer `/proc/<ppid>/environ` de la API: premisa de sistema operativo, **no**
  verificada contra un hijo lanzado por `proceso`; haría falta además una fuga en el
  parser para que importara. Defensa en profundidad ausente, severidad baja.
- **Memoria.** El vigilante solo lee `VmHWM` cada 20 ms (`proceso.rs:130-146`):
  detecta el pico en la siguiente pasada porque `VmHWM` es histórico, pero entre
  pasadas el hijo puede asignar mucho (*supuesto*: ninguna sonda saturó ese hueco).
- **Errores sin fuga.** `stderr` del hijo va a null y los `Rechazo` no llevan valores
  de celdas (`excel/mod.rs:151-152`); el padre solo registra el tamaño ante un hijo
  que termina mal (`proceso.rs:120`). *Leído* y consistente con lo observado en las
  sondas (stderr vacío siempre).

### H9 — Pruebas que pasarían (o fallan) con el código mal

- **Ejecutado, dos veces:** `r9_tiempo_y_memoria_agotados_cierran_el_proceso` falló en
  `api/tests/importaciones_archivo.rs:634` — el paso con límites comunes esperó
  `Ok(Hojas)` y recibió el error de «tardó demasiado» (15 s). Causa probable
  (*supuesto*): binario de depuración sin optimizar bajo carga del sistema (load
  ≈15–18 con otros agentes compilando/probando en paralelo). Sea por carga o por
  lentitud real del camino de depuración, la prueba es frágil: mezcla un presupuesto
  de producción (15 s) con un libro de 10 000 filas y exige que el lector lo abra
  dentro del presupuesto en cualquier máquina.
- **Débil (*supuesto* por lectura, líneas 650–662):** la subprueba de cancelación
  espera hasta 2 s a que no queden lectores vivos; si `kill_on_drop` se rompiera, el
  hijo abandonado terminaría el libro por su cuenta — en una máquina rápida, dentro
  de ese plazo — y la prueba pasaría igual. Solo distingue «muerto» de «terminó solo»
  si el libro tarda más de 2 s en leerse.
- **Débil (*leído*, línea 549–560):** el caso de tamaño declarado mentiroso solo
  afirma `is_err()` genérico; pasaría también si el rechazo viniera de otra causa
  (CRC) sin que el contador real funcionara.
- **Cobertura por capas (*leído*):** casi todas las pruebas de paquete/XML llaman a
  `hijo::leer` en el mismo proceso (helper en líneas 63–71), sin pasar por
  `proceso::leer`: límites de tiempo/memoria/entorno/cancelación solo los ejercita
  la prueba de H9. Un pánico del parser en producción se convierte en 422
  (`proceso.rs:118-122`), comportamiento que ninguna prueba afirma sobre un libro
  concreto. Sin casos para: nombres definidos (H1), cadenas compartidas sin
  referenciar (H2), tablas/gráficos huérfanos (H3/H4), raíz sin cerrar (H6),
  espacio de nombres ajeno, ni `Content-Length` falso a nivel de socket.

## Verificado sin hallazgo (ejecutado con sondas, salvo nota)

- **DTD/XXE**: `<!DOCTYPE>` con `SYSTEM "file:///etc/passwd"` y con entidad interna
  rechazados (40, 41); entidad suelta sin definir rechazada (42). Coincide con
  `paquete.rs:289-294` y con la prueba existente (líneas 429–437, *leída*).
- **ZIP**: no-ZIP, cortado, prefijo antes del ZIP, duplicados (también con otra
  capitalización), `../`, ruta absoluta y separador Windows rechazados por las
  pruebas existentes (*leídas*, líneas 391–479, no reejecutadas en esta revisión).
- **Cifrado**: bandera de cifrado forzada en cabeceras → «protegido» (20).
  Bomba de expansión y tamaños falsos: cubiertos por pruebas existentes *leídas*
  (líneas 542–560).
- **Fórmulas**: compartida seguidora sin maestra rechazada con coordenada A2 (15);
  `=1+1` como texto literal aceptado (14); hoja no enlazada con fórmula rechazada
  (04, mensaje genérico de dañado vía el chequeo global de `paquete.rs:561-568`).
- **Dimensiones**: celda real lejana con dimensión declarada falsa y dimensión
  tras `</sheetData>` rechazadas por `Limite(Filas)` (09, 10). La condición de
  `paquete.rs:357` solo mira dimensiones anteriores a `sheetData`: una dimensión
  falsa *grande* colocada después no se comprobaría (*leído*; inofensivo, porque
  las celdas reales sí se cuentan siempre).
- **XML hostil**: 60 000 niveles de anidamiento y 5 MB de texto en elementos
  ignorados aceptados en ~0,3 s y ~0,04 s (11, 12); latín-1 crudo rechazado (16);
  espacio de nombres ajeno aceptado sin divergencia paquete/calamine (13, *lenidad
  anotada*, no hallazgo separado).
- **Épocas**: la conversión 1904 está cubierta por la prueba existente (*leída*,
  líneas 193–199); mi sonda `18b` fue aceptada. Los seriales extremos (60, negativo,
  enorme, 0) se aceptaron en modo Hojas porque la conversión a fecha no se dispara
  sin encabezados detectados: **no concluyente**, vive en el dominio
  (`domain/importaciones/celdas.rs`), no en `excel/`.
- **`workbookProtection` con solo `password`**: aceptado (17); sin `lock*` no
  protege nada en OOXML, así que es coherente con `paquete.rs:367-373`.

## No ejecutado en esta revisión

- Pruebas HTTP (`r8_la_inspección_por_http`, `r6_r8_el_envío...`): requieren base
  `#[sqlx::test]`; se leyeron, no se corrieron.
- Pruebas de paquete/excel existentes (`r8_*`, `r9_*` salvo la de tiempo/memoria):
  no reejecutadas; las sondas de arriba replican sus casos clave por el binario.
- Cancelación por desconexión real, pánico del handler, `Content-Length` mentiroso
  a nivel de socket y el hueco de 20 ms del vigilante de memoria: supuestos razonados
  desde el código, indicados como tales.

# Informe 1d — huecos del lector de Excel cerrados (H1–H6, H8, H9)

Sin commit. Archivos tocados: `api/src/excel/paquete.rs`, `api/src/excel/hijo.rs`,
`api/tests/importaciones_excel_huecos.rs` (nuevo) y, solo en la prueba de H9,
`api/tests/importaciones_archivo.rs`. Las pruebas se escribieron y se vieron en rojo
antes de que `api/src/excel/` tuviera commit (`a344ff4`); la edición del módulo
esperó a ese commit. H7 queda como estaba, por decisión del encargo.

Pruebas: `importaciones_archivo` 10/10 y `importaciones_excel_huecos` 11/11, dos
veces seguidas (la segunda corrida cazó un flake real, ver H9). `cargo clippy
--all-targets -- -D warnings` limpio en todo el crate, incluidos los archivos de
otros agentes. `cargo fmt --check`: limpio salvo `api/src/casos/importaciones/
diagnosticos.rs:21`, archivo en curso de otro agente que no toqué. Una mutación
por hallazgo, todas verificadas en rojo y restauradas (detalle al final).

## H1 — Nombres definidos (`paquete.rs`)

`revisar_xml` ahora recoge el texto de cada `<definedName>` (acotado a 8 KiB sin
guardar el resto) y lo clasifica al cerrar el elemento:

- Si apunta a otro libro → rechazo con el mensaje de vínculos externos. La
  detección distingue el segmento `[libro]` externo (al principio de la parte
  citada o tras `\`, `/`, `:` y con hoja detrás) de los corchetes que forman parte
  del nombre de una hoja propia («Hoja [1]», «[Hoja]»).
- Si es un rango simple del propio libro → se acepta: celda, columna o fila
  completa, con hoja citada o sin ella, y varias áreas separadas por comas fuera
  de comillas (área de impresión múltiple). Entran los tres que crea Excel solo
  (`_xlnm.Print_Area`, `_xlnm.Print_Titles`, `_xlnm._FilterDatabase`) con su forma
  habitual. Un número pelado sin hoja, `$` ni `:` es constante, no fila, y se
  rechaza como fórmula.
- Cualquier otra cosa (operadores, funciones, constantes, referencias
  estructuradas, rangos 3D) → «Hay una fórmula en un nombre definido…».

Pruebas en las dos caras, con hojas «Hoja Uno», «Hoja, Dos», «Hoja's»,
«Hoja [1]» y «[Hoja]» (`h1_*`, 4 pruebas).

## H2 — Cadenas compartidas (`paquete.rs`)

Dentro de un `<si>` de la tabla de cadenas se cuentan los caracteres de los
`<t>` (incluidos los tramos enriquecidos `<r><t>…`, sumados) conforme llegan los
eventos, sin acumular el texto. Al pasar de 4 000 → `Tope::Caracteres`, se use
o no la cadena; con 4 000 exactos o con varias cadenas cortas se acepta. El
conteo va sobre el texto ya desescapado, evento a evento; la única memoria que
crece es el búfer del propio lector XML por evento, como hasta ahora.

## H3 — Tablas huérfanas (`paquete.rs`)

`calculatedColumnFormula` se registra siempre (con la coordenada de la tabla si
se vio su `<table>`, o (1,1) si no), y el chequeo global de `resolver` ya no
excluye las partes `table`: una tabla huérfana con fórmula se rechaza igual que
una enlazada, que conserva su mensaje con la celda.

## H4 — Gráficos (`paquete.rs`)

El `<f>` de una parte con raíz `chartSpace` se recoge (acotado) y se clasifica
con el mismo criterio de referencia externa de H1: a otro libro → vínculos
externos; rangos del propio libro (con hoja con espacios incluida) → se acepta.

## H5 — Entradas antes de abrir (`paquete.rs`)

`entradas_declaradas` lee el cierre sin abrir el ZIP: busca el EOCD validando la
longitud del comentario, toma el contador del locator ZIP64 si está presente
(registro en su desplazamiento, contador de 64 bits) y además camina los
registros del directorio central por sus longitudes. Vale el mayor entre lo
declarado y lo caminado: si el cierre miente por lo bajo manda el recorrido, si
miente por lo alto manda lo declarado, y el chequeo existente sobre el ZIP
abierto sigue como respaldo en `revisar`. Pruebas: 1 024 acepta / 1 025 rechaza,
EOCD falso bajo y alto, ZIP64 válido (acepta), ZIP64 falso alto (rechaza sin
abrir) y ZIP64 falso bajo sobre paquete grande (rechaza por el recorrido).

## H6 — Raíz sin cerrar (`paquete.rs`)

`revisar_xml` lleva la profundidad de elementos; al llegar al fin tiene que
estar en cero (y ningún `<definedName>`/`<f>` de gráfico abiertos), o la parte
es archivo dañado con el mensaje habitual. Vale para cualquier parte XML
(hoja, workbook, estilos…), no solo para las que lee calamine.

## H8 — El hijo se vigila a sí mismo (`hijo.rs`)

`ejecutar()` lanza un hilo propio que duerme `Limites::COMUNES.tiempo` (15 s)
más `MARGEN_DE_TIEMPO` (2 s) y termina el proceso con el código 137, sin
`unsafe` ni dependencias nuevas. Si el padre está vivo, su plazo de 15 s mata
antes (sin cambios); si el padre murió, el hijo no queda huérfano eterno.
Pruebas: hijo bloqueado leyendo con la entrada abierta se termina solo a los
15 s + margen con código 137; y un huérfano de verdad (nace de una shell que
muere enseguida, bloqueado leyendo de un FIFO) también se termina solo
(`h8_*`, 2 pruebas, ~17 s cada una).

**Límite aceptado para `docs/security.md`:** la falta de aislamiento de red y
de usuario del hijo queda como límite aceptado. El hijo corre sin entorno
heredado, con `stderr` nulo y en `/`, acotado en tiempo/memoria y con
`oom_score_adj = 1000`, pero con el mismo uid que la API y sin namespace de
red: el «sin red ni credenciales» del diseño lo sostiene el código que nunca
abre sockets ni archivos, no una frontera del sistema operativo.

## H9 — Pruebas que no dependen de la carga (`importaciones_archivo.rs`)

- **Tiempo:** el plazo se prueba con 1 ms sobre el libro chico (ni arrancar el
  hijo cabe), no con 30 ms sobre el grande. El libro grande solo se usa donde
  basta que la lectura dure más que el primer muestreo de memoria (20 ms).
- **Cancelación:** distingue «lo mataron» de «terminó solo»: primero se mide
  cuánto tarda el mismo libro mediano leído hasta el final (con plazo holgado
  de prueba) y al cancelar se exige que el hijo muera antes de la mitad de ese
  tiempo. La primera versión de esta medición usaba el libro de 10 000 filas
  con plazo de 120 s y la segunda corrida la cazó: el libro tardaba >17 s bajo
  carga y el nuevo autovigilante de H8 lo cortaba a mitad de la medición. Con
  el mediano (3 000 filas) la medición queda muy por debajo de ese plazo en
  cualquier carga razonable.
- **Tamaño falso:** se parchean los campos de tamaño sin comprimir de la
  cabecera local (+22) y central (+24) de la entrada bomba —ya no al azar
  sobre los datos— y se exige el rechazo exacto: el mensaje de archivo dañado,
  no cualquier error.

## Mutaciones (una por hallazgo, todas en rojo y restauradas)

| Hallazgo | Mutación | Resultado |
|---|---|---|
| H1 | Quitar el rechazo por referencia externa en `revisar_nombre_definido` | `h1_nombre_definido_a_otro_libro…` cae (acepta) |
| H2 | Desactivar el conteo de caracteres de `<si>` | `h2_cadena_compartida…` cae |
| H3 | Volver a excluir las tablas del chequeo global | `h3_formula_calculada…` cae (huérfana aceptada) |
| H4 | Desactivar la clasificación del `<f>` de gráfico | `h4_grafico…` cae |
| H5 | Desactivar el rechazo previo por entradas declaradas | `h5_tope_de_entradas…` cae |
| H6 | Quitar la exigencia de profundidad cero al EOF | `h6_raiz_sin_cerrar…` cae |
| H8 | El hilo vigilante ya no termina el proceso | `h8_el_hijo_se_termina_solo…` cae a los 45 s |
| H9 | `kill_on_drop(false)` en `proceso.rs` | `r9_tiempo…` cae: «el hijo sobrevivió… no lo mataron al cancelar» |

`proceso.rs` quedó byte a byte como estaba (la mutación fue temporal y se
restauró desde copia; `git status` no lo marca).

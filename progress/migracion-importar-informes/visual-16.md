# Revisión visual — 16, importar e informes (solo lectura)

Fecha: 2026-12-17. Capturas en
`importar-16/progress/migracion-importar-informes/`. No hay captura de
referencia para esta feature en `docs/referencia/capturas/` (el README no
asigna ninguna a la 16): el contraste es contra `docs/visual-direction.md`,
la spec de la 16 y el código citado.

| Captura | Qué se ve | Veredicto | Archivo a corregir |
|---|---|---|---|
| `importar-1440.png` | Flujo completo y ordenado; el riel reaparece a media página (stitch de página completa). | Correcto; la reaparición del riel es **artefacto** de la captura. | — |
| `importar-errores-1440.png` | Diagnóstico por fila legible («Fila 12. La cita de carga debe ser posterior…»), botón de diagnósticos y confirmar deshabilitado con su motivo en rojo. El toast dice «1 tramos nuevos y 1 filas con errores». | **Error de texto**: concordancia («1 tramo nuevo y 1 fila con errores»); la plantilla no singulariza (`ImportarExcel.tsx:355`). El resto, correcto. | `web/src/lib/ui/ImportarExcel.tsx:355` (y revisar `:433` y `:929` con el mismo patrón) |
| `importar-390.png` | Todo se apila bien; el toast tapa «Confirmar importación» mientras está visible. | Correcto; el encime del toast es transitorio (**artefacto** pasajero). | — |
| `informes-1440.png` | La barra «En curso» va en el mismo verde (`bg-ok`) que «A tiempo» (`InformesPeriodo.tsx:45,52`, con comentario que lo asume en `:40`): dos estados distintos con el mismo color, y el verde es el tono de «En tiempo» según la dirección visual. Las barras llevan etiqueta y % en texto, así que no engaña a quien lee, pero contradice «el color comunica estado». La tabla muestra 2 filas con «Página 1 de 1» pese a «Total (5)» (filtro de categoría activo en la captura, sin que se vea cuál). | **Error** en el color de «En curso». Lo de la tabla es **artefacto** de estado de la captura (confuso: parece que faltan filas). | `web/src/lib/ui/InformesPeriodo.tsx:52` (otro tono para En curso, p. ej. el neutro/acento) |
| `kpis-1440.png` | Mismo color repetido en «En curso». «Guardar informe» se ve deshabilitado junto a un título vacío, sin texto que explique por qué (en Informes el mismo botón va habilitado con título). | **Error** el color (arriba). **Mejora**: el deshabilitado sin explicación confunde; falta el texto de ayuda o no ofrecer guardar en KPIs. | `InformesPeriodo.tsx` (modo KPIs) |
| `informes-390.png` | La tabla del detalle se aplasta desde la columna Ruta: se ven «L / C / c» en vertical (una letra por línea) y el resto de columnas fuera de pantalla sin scroll horizontal visible. | **Error**: columna aplastada a ~1 carácter; la tabla a 390 no se puede leer ni desplazar a simple vista. | `web/src/lib/ui/TablaDeInforme.tsx` (scroll horizontal propio o tarjetas en móvil) |
| `folio-largo-390.png` | El folio larguísimo envuelve sin truncarse (bien), pero parte cada ~6 caracteres y el encabezado «Económico» se parte en «Económic / o»; la columna Ruta repite el aplastamiento vertical. | **Mejora** (no se corta nada, R13/R37 cumplen en no truncar): la tabla necesita el mismo remedio; el folio al menos se lee completo. | `TablaDeInforme.tsx` (mismo arreglo) |
| `mis-informes-1440.png` | Lista del cliente limpia, solo «Ver copia» y «PDF» (sin CSV ni Retirar), como pide la proyección. | Correcto | — |

## Respuestas a las seis preguntas (solo lo que no cubre la tabla)

1. **Cortes y encimes.** Lo grave está solo en las tablas a 390
   (`informes-390.png`, `folio-largo-390.png`): columnas aplastadas a una
   letra. En 1440 nada se corta; los textos largos de diagnósticos y
   ayudas envuelven bien.
2. **Color y texto.** El problema es «En curso» en verde `bg-ok`, el
   tono de «En tiempo» (`InformesPeriodo.tsx:52`, asumido en el
   comentario de `:40`). Todo estado visible lleva además su texto y
   conteo, así que no es un código solo-color, pero sí un color que
   comunica el estado equivocado.
3. **Espacios y alturas.** En Importar y en Mis informes las tarjetas
   casan bien. En la tabla de Informes (1440) la columna de acciones de
   los guardados queda lejos del título, con un hueco grande entre
   «Tramos» y los botones (mejora menor).
4. **Español claro.** Bien en general («Vista previa lista», «Faltan
   horarios por capturar en el tramo 1» no sale aquí); la excepción es
   la concordancia del toast («1 tramos nuevos y 1 filas»).
5. **Estados que faltan.** No hay capturas de: vacío (sin filas tras
   validar, sin informes guardados), cargando, error de red en Informes
   o KPIs, sin permiso y el diálogo de confirmar importación/cancelar.
   Solo se fotografiaron los caminos con datos y el de errores de filas.
6. **Barra inferior a 390.** Se alcanza todo bajando: el contenido lleva
   `relleno-barra-inferior` (`MarcoApp.tsx:188` en todo-union;
   `tokens.css:184` = altura de la barra + safe-area). La barra a media
   página en las capturas completas es **artefacto** del stitch, no un
   encime. Ojo: en `informes-390.png` el problema no es la barra, es la
   tabla aplastada dentro del contenido.

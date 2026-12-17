# Encargo 3j: horas partidas y tarjetas sin borde (16, tracker-oc3)

Dos defectos que se ven en tus capturas de las 04:43:

1. **`informes-1440.png`: las horas se parten a la mitad de un número.** Dice «16/12/2026 0» y abajo «8:40»; «16/12/2026 1» y abajo «8:00». Se puede leer otra hora. Una fecha con hora solo se parte en el espacio: «16/12/2026» / «08:40». Ningún dato corto (fecha, hora, número, estado, folio normal) se parte por dentro en ninguna tabla de esta feature; solo lo hace un texto que no cabe entero en su celda. Revisa también KPIs, «Informes guardados», la copia y Mis informes.
2. **`informes-390.png` y `kpis-390.png`: la primera tarjeta lleva borde y la última no.** Lo quita la regla de la última fila de la tabla de shadcn. Todas iguales.

La prueba va en Playwright, con medidas y no a ojo: a 1440, 1024, 768 y 390, para cada fecha con hora, el texto de cada línea (`Range.getClientRects` por carácter) nunca corta un número; y el borde calculado de la primera y la última tarjeta es el mismo. Que falle antes del arreglo.

Después, unitarias, `typecheck`, `lint`, `build` y Playwright de informes e importar (4186). Abre las capturas **y lee los datos de cada celda**, no solo los encabezados. Sin commit. Informe: `informe-3j.md` y `listo-3j.md`.

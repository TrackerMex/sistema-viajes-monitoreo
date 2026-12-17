# Encargo: corregir la revisión cruzada de informes y PDF (16)

Mismas reglas que `encargo-2.md`. Fuente: `cruce.md`. Deja de esperar el contrato; lo retomas al final.

1. **H5.** Una palabra más ancha que la columna se parte también cuando va después de otra. Una sola función para los dos casos, con prueba roja primero que mida que ninguna línea pasa del ancho.
2. **R2.** Pruebas de los límites exactos de `cruza_periodo` y `salida_en_periodo`: inicio igual a «hasta», fin igual a «desde», y medianoche de Ciudad de México.
3. **R6.** Prueba con emoji y caracteres fuera de la fuente: salen como `?` y el resto del texto se conserva.
4. **Volumen.** Un PDF de 2 000 filas con textos largos: mide tiempo, tamaño y memoria, deja los números en el informe y una prueba que compruebe que están todas las filas al extraer el texto. Di si conviene generarlo en `spawn_blocking` y hazlo así donde se llame.
5. **Cero filas.** PDF y CSV válidos, con su mensaje.

Repite las roturas R2 y R6 de `cruce.md` y comprueba que ahora fallan. Después sigue con lo que quedaba del encargo 2 cuando exista `contrato-listo.md`, revisando cada dos minutos hasta 40. Informe: `informe-2.md`, con todo.

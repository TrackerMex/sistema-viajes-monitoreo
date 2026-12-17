# Encargo: huecos de prueba de la web del mapa (20, tracker-oc3)

Tu revisión encontró lo que faltaba; ya tiene commit. Cierra los huecos de la web. Otro agente edita `MapaTracker.tsx`, `MapaTracker.test.tsx`, `colocacionEtiquetas.*`, `fechas.*` y `e2e/seguimiento-integracion.spec.ts`: no los toques. Usa archivos de prueba nuevos.

1. **R9, líneas.** Recorrido, retraso y programado: color del token y trazo continuo o punteado, como los pide la spec, leídos de lo que se le pasa a `addLayer`. Comprueba también el orden de las capas y que la línea programada no tape el recorrido.
2. **R8, fuera de React.** Cincuenta actualizaciones de posiciones no vuelven a crear los marcadores ni a dibujar el árbol de React por cada una.
3. **R10.** La variante flotante de la ficha lleva su sombra; la normal no.
4. **R11.** El destino de Seguimiento cae bajo «Más» en el celular cuando no cabe, con los destinos reales de cada rol, no con una lista inventada.
5. **R13.** El `Aviso` de error con su botón «Reintentar»: aparece, vuelve a pedir una sola vez y, al recuperarse, desaparece sin perder la unidad elegida. Prueba también error con datos viejos en pantalla: los datos siguen visibles y se dice de cuándo son.
6. **R13, capturas.** No compares imágenes en la suite. Abre cada captura de la 20 junto a su referencia en `docs/referencia/capturas/` y escribe en `comparacion-visual.md` las diferencias: cuáles pide `docs/visual-direction.md` y cuáles son errores. Míralas de verdad; en esta feature las pruebas pasaron dos veces con la pantalla rota.

Si una prueba nueva sale roja, es un defecto: descríbelo con archivo y línea y no lo arregles en los archivos ajenos. Una mutación por punto en tu copia. `pnpm --dir web test`, `typecheck` y `lint`. Completa R8 a R13 en `traceability.md` y `cobertura.md`. Sin commit. Informe: `informe-11.md` y `listo-11.md`.

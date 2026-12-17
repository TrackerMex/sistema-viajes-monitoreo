# Encargo: cierre de informes (16)

Mismas reglas; prueba roja primero.

## tracker-oc2

1. **`viaje_id: 0` es un dato falso.** El campo pasa a ser opcional en el contrato: nulo para los roles de cliente y el id real para monitoreo. La web no arma enlaces con un valor nulo.
2. **La web usa el 409 de la copia repetida (R22, R33).** Si la respuesta trae `informe_id` y `version`, el diálogo ofrece «Reemplazar la copia guardada» y lo hace con esa versión, sin volver a escribir el título. Si vuelve a cambiar, explica qué pasó. Prueba unitaria y e2e (`E2E_PUERTO=4186`).
3. **Validación de `estado` repetida.** Está en la ruta y en el caso: deja una sola función de dominio y que las dos la usen.
4. Regenera el contrato (`pnpm --dir web generar:api`) y anótalo en «Cambios posteriores».

## tracker-oc3

1. **Trazabilidad.** Llena R17–R39 en `specs/migracion-importar-informes/traceability.md` con las pruebas que existen (`archivo::nombre`); la columna del commit la completo yo. Cada R-id se comprueba leyendo la prueba, no por el nombre. Si un R-id no tiene una prueba que falle al romperlo, escríbela o anótalo.
2. **Documentos (R41).** Lo de informes en `docs/api-v2.md`, `docs/security.md` (PDF y CSV, límites, datos que no salen) y la decisión de `krilla` y `skrifa` en `docs/stack.md`, con versión, licencia y motivo.
3. **`progress/impl_migracion-importar-informes.md`:** la parte de informes, con decisiones, resultados reales y riesgos.

Informe: sección «2k» en el archivo de cada quien y `listo-2k-oc2.md` o `listo-2k-oc3.md`.

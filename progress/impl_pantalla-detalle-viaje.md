# Detalle de viaje

16 de diciembre de 2026 · `feat/pantalla-detalle-viaje` · entrega `3f54c6b`

## Implementación

- `viajes.index.tsx` conserva el listado de la 8 en la misma URL. La ruta hermana
  `viajes.$viajeId.tsx` evita montar el listado al visitar un detalle. Solo admite
  identificadores decimales positivos representables sin pérdida. La guarda de
  monitoreo precede a la consulta con el cliente tipado.
- Un fallo de red conserva el botón durante el reintento. Un 404 y un parámetro
  inválido muestran el mismo mensaje sin confirmar que el viaje exista.
- El segmentado usa los controles de Base UI generados con el CLI de shadcn
  fijado en el repositorio. Un grupo de botones con `aria-pressed` mantiene
  navegación con flechas sin anunciar simultáneamente `aria-selected`. La URL
  guarda el tramo. Volver restaura la selección sin una segunda consulta.
- La tabla de horas reutiliza la base de shadcn de la 8. El componente `Tabla`
  de la 8 está especializado en viajes y sus seis columnas. Los hitos usan
  cuatro columnas, fechas de CDMX y diferencias con signo. El selector incluye
  los cancelados. La tarjeta en modo detalle enseña placas y económico junto
  al folio y cuenta los tramos visibles, aunque el agregado excluya cancelados.
  Si quedan huecos conserva el número de tramo y especifica cuántos son visibles.
- La bitácora presenta incidencias por tramo. La precisión E3 de lectura del
  16 de diciembre restringe cada incidencia para cliente a tipo, severidad y fecha.
  La vista de cliente excluye también GEO, dirección y notas si llegan por error.

## Comparación con las referencias 07 y 17

Se conservan encabezado, tarjeta con tracto, avance, comparación por tramo y
bitácora. A partir de 1024 px la bitácora va a la derecha. En celular queda al
final y la tabla desplaza sus columnas en su propio contenedor. Se guardan
vistas separadas en celular para que la barra inferior fija deje ver cada sección.
Las herramientas y la columna lateral admiten crecimiento sin controles vacíos.
El historial completo y las acciones esperan a la 13, las propuestas a la 18,
el enlace a la 19, el mapa y la ETA a la 20 y la conversación a la 23.
Una validación manual del GPS sigue sin acreditar una señal real.

## Verificación

Las pruebas precedieron al código en `73773d6` y `5e496ad`. La revisión
independiente motivó otras tres pruebas en rojo en `9f69022`. Después de
`4f1cee1` pasaron los 48 casos focalizados de Inicio, detalle y bitácora y se
repitió la compilación. Sesión y viajes de navegador son sintéticos.

Chromium pasó 136 casos en 4f1cee1. La suite integral detectó dos infracciones
del sistema visual. El ajuste 3f54c6b conserva la proporción 9 a 5 del detalle
con la cuadrícula del proyecto, usa espaciado de la escala y deja que las
celdas partan el texto. Los 16 casos focalizados de estilos, texto largo y
tabla pasaron sin excepciones a los controles.

En 3f54c6b, Playwright repitió los 20 escenarios del detalle en Chromium a
390, 768, 1024 y 1440 px. Pasaron contraste AA, atributos de accesibilidad,
interacción por teclado, regreso entre tramos, guardas, errores, ausencia de
desbordamiento de página y objetivos de al menos 44 px. Hay seis capturas en
`progress/pantalla-detalle-viaje/`, tres de ellas a 390 px.

El pase final de `./init.sh` en 3f54c6b confirmó compilación, 327 pruebas de Rust,
320 de Vitest, Clippy, lint, tipos, formato y auditorías de Cargo y pnpm.
Quedaron fuera la prueba de Clerk real y las cuatro grabaciones del PHP.
No se ejecutó la auditoría opcional de Composer. Gitleaks no encontró secretos en
los 338 commits examinados hasta 5b7e393.

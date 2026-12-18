# Encargo: dos ajustes cortos (20, tracker-oc)

Las etiquetas quedaron completas y la prueba de la coordenada es muy buena. Falta esto:

1. **Antigüedad.** Corregí el punto 3 de la 4h cuando ya lo habías leído. `antiguedadDeDatos` es de otra feature cerrada y su prueba no se cambia: deja `fechas.test.ts` como estaba en el último commit, con sus límites («hace 23 h», «hace 1 d») y su texto. `antiguedad` la usa por dentro; agrega pruebas solo para `antiguedad`.
2. **Orden de las líneas.** `MapaTrackerLineas.test.tsx`, que ya está en commit, falla: la línea programada se dibuja encima del recorrido real. Agrega primero la programada y después el recorrido (`MapaTracker.tsx`, las dos llamadas a `actualizarLinea`). Que el orden se conserve también cuando una de las dos llega más tarde que la otra; agrega esa prueba en ese mismo archivo.

`pnpm --dir web test` completa, `typecheck`, `lint` y los e2e de integración con `E2E_PUERTO=4189`. Sin commit. Informe: `informe-4i.md` y `listo-4i.md`.

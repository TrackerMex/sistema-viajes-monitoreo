# Encargo: sin atajos en el texto largo, y etiquetas de Bitácora (16 y 20, tracker-oc2)

## 1. `sin-partir` no se queda (16)

Es `white-space: nowrap` con otro nombre: la guardiana no lo ve, pero la regla de `docs/visual-direction.md` (líneas 241 y 271) sigue sin cumplirse. Cambiar la aserción de `whitespace-nowrap` a `sin-partir` tampoco prueba nada.

- Quita la utilidad de `tokens.css`, su nota en `visual-direction.md`, la propiedad `sinPartir` si ya no hace falta y las aserciones que la nombran.
- Fechas y horas: el texto va con espacio duro entre sus partes («16/12/2026 19:10», «118.0 km»), porque se escribe en código y no es un texto largo.
- Folio y económico: los escribe una persona y pueden ser largos. Se parten con `wrap-anywhere`; para que uno normal quepa en una línea, dale a la columna un ancho mínimo con nombre.
- Encabezados: se parten entre palabras.
- Prueba a 390 y 1440 con un folio de 40 caracteres: se lee completo, no se encima y la tabla no estira la página. Con un folio normal, una sola línea.
- La guardiana `texto-largo` debería notar este atajo: amplía su prueba para que ninguna utilidad de `tokens.css` use `white-space: nowrap`, `text-overflow` ni `line-clamp`.

`rejilla-plantilla` y `ancho-minimo-tabla` están bien.

## 2. Etiquetas de los eventos nuevos (16)

En `web/src/lib/dominio/bitacora.ts` y su prueba, una etiqueta en español para cada acción que escriben la 0017 y los casos de importación e informes. Saca la lista del código, no de memoria, y que una prueba falle si la API tiene una acción sin etiqueta.

## 3. Etiqueta del mapa (20)

Lo mismo en el worktree `mapa-20` para `ubicacion_actualizada`: «Ubicación actualizada». Solo `bitacora.ts` y su prueba: tracker-oc trabaja en las demás pantallas.

Al final, en la 16: `pnpm --dir web test`, `typecheck`, `lint` y el e2e de importar e informes con `E2E_PUERTO=4186`. Mira las capturas antes de entregar. Sin commit. Informe: `informe-3g.md` y `listo-3g.md`.

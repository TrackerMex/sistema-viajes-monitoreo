# Informe 3g — sin atajos en el texto largo y etiquetas de Bitácora (16 y 20)

Sin commit. Nada de API en esta vuelta salvo lo ya hecho en la 2k.

## 1. `sin-partir` no se queda (16)

Era `white-space: nowrap` con otro nombre y la guardiana no lo veía; la
regla de `docs/visual-direction.md` (241 y 271) seguía sin cumplirse y
cambiar la aserción a `sin-partir` no probaba nada. Ahora:

- Fuera la utilidad `sin-partir` de `tokens.css` y su nota en
  `visual-direction.md`; fuera la propiedad `sinPartir` de
  `ColumnaDeInforme` y las dos aserciones que la nombraban.
- **Folio y económico** (los escribe una persona): se parten con
  `wrap-anywhere` y su columna lleva el ancho mínimo con nombre
  `ancho-minimo-dato` (8 rem), para que un valor normal quepa en una
  línea. Encabezados sin clase especial: se parten entre palabras.
- **Fechas y horas**: van con espacio duro entre fecha y hora
  (`horaCorta` une con NBSP: «16/12/2026 19:10» no se parte entre sí).
- La guardiana `texto-largo` ahora también caza el atajo en CSS: una
  prueba nueva afirma que ninguna utilidad de `tokens.css` usa
  `white-space: nowrap`, `text-overflow` ni `line-clamp`.
- Prueba e2e nueva a los cuatro anchos
  (`importar-informes.spec.ts::R37: un folio de 40 caracteres se lee
  completo sin estirar la página`): el folio completo es visible, su
  caja no sale del ancho de pantalla y la página no se estira
  (`scrollWidth - innerWidth ≤ 1`). Captura 390 mirada
  (`folio-largo-390.png`): el folio se parte en líneas dentro de su
  celda, legible y completo, y la tabla se desplaza en su contenedor.
  `rejilla-plantilla` y `ancho-minimo-tabla` no se tocaron.

## 2. Etiquetas de los eventos de la 16 (en `bitacora.ts`)

Sacadas del código, no de memoria: literales de acción en
`casos/importaciones`, `casos/informes` y `db/informes_guardados.rs`, más
las listas `accion IN (...)` de la 0017. Son ocho:

| Acción | Etiqueta |
|---|---|
| `plantilla_creada` | Plantilla creada |
| `plantilla_cambiada` | Plantilla cambiada |
| `plantilla_reactivada` | Plantilla reactivada |
| `lote_validado` | Lote validado |
| `lote_importado` | Lote importado |
| `informe_guardado` | Informe guardado |
| `informe_reemplazado` | Informe reemplazado |
| `informe_retirado` | Informe retirado |

`ETIQUETAS_ACCION` quedó exportada y la prueba nueva
(`bitacora.test.ts::R8/R22: toda acción de importación e informes tiene
etiqueta en español`) escanea esos archivos y la migración: si la API
suma una acción de estas familias sin etiqueta, la prueba cae.

## 3. Etiqueta del mapa (20)

En el worktree `mapa-20`, solo `web/src/lib/dominio/bitacora.ts` y su
prueba: `ubicacion_actualizada: "Ubicación actualizada"`, afirmada en la
prueba de etiquetas existentes de ese archivo. Nada más de ese worktree
se tocó.

## Resultados

En la 16: unitarias de `TablaDeInforme`, `InformesPeriodo`,
`texto-largo` y `bitacora` en verde (26/26 en la última corrida del
archivo de bitácora); e2e nuevo del folio en verde a 1440/1024/768/390
con `E2E_PUERTO=4186`. En `mapa-20`: `bitacora.test.ts` 22/22. Formato
aplicado a lo tocado.

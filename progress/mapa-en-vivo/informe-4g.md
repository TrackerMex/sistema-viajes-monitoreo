# Informe 4g — Las paradas corridas (20)

2026-12-17. Worktree `.claude/worktrees/mapa-20`. Sin commit. Pruebas rojas
primero (unitarias de estructura y la e2e con el centro corrido).

## Causa y arreglo

`MapaTracker` centraba el elemento completo de la parada (círculo + etiqueta),
así que el círculo quedaba corrido la mitad del ancho del texto. Ahora:

1. **El ancla es el círculo.** El elemento del marcador de parada mide solo el
   círculo (`size-3`, `relative`) y la etiqueta cuelga absoluta a un lado
   (`left-full` o `right-full`, `w-max`), sin contar para el ancla.
2. **Volteo de la etiqueta.** Se coloca a la izquierda si el marcador de la
   unidad está cerca y a la derecha (la etiqueta no tapa el marcador, que se
   dibuja encima y además queda del lado contrario), o si se saldría del mapa
   por la derecha; la decisión se recalcula al terminar cada movimiento de
   cámara (`moveend`), porque al crear las paradas la proyección era la
   inicial, antes del encuadre.
3. **Marcador de la unidad.** Su elemento es el botón de 44 px con el círculo
   centrado por flex, así que su centro ya coincidía con la coordenada; queda
   afirmado por prueba.
4. **Contrato.** `contrato-listo.md` ya existe desde la 4e: `mapa.ts` y
   `VistaPublica.tsx` usan los tipos generados (hecho en la 4e).

## Pruebas

- Unitarias nuevas en `MapaTracker.test` (con `project`/`getContainer`
  deterministas en el mock): estructura anclada (círculo chico + etiqueta
  absoluta), volteo a la izquierda con marcador cercano a la derecha, volteo
  por salirse del borde, y centro del círculo del marcador contra el centro
  del botón.
- E2E en `seguimiento-integracion.spec.ts`: el centro del círculo de cada
  parada coincide con el centro de su elemento anclado (≤2 px, con etiqueta
  corta y con la de 80 caracteres a 390 px), el centro del círculo del
  marcador coincide con el del botón (≤2 px, con sondeo por la animación de
  cámara), la etiqueta de origen no tapa al marcador (queda del lado opuesto)
  y todo dentro del lienzo, a 390 y 1440.

## Capturas

Regeneradas y miradas: en `integracion-despacho-1440.png` y
`integracion-detalle-1440.png` la línea punteada termina exactamente en el
centro del círculo de «Patio Querétaro» (antes cortada unos 30 px antes) y la
etiqueta de «Patio León» cuelga a la izquierda del círculo sin tapar el
marcador rojo, que queda sobre la línea. En `integracion-mis-viajes-390.png`
las etiquetas se parten sin salirse y los centros coinciden con las
coordenadas.

## Verificación

| Comando | Resultado |
|---|---|
| Unitarias de los archivos tocados (`MapaTracker`, `FichaUnidad`, seguimiento, pública, integración) y suite completa | Suite completa: 93 archivos, 852 pruebas en verde |
| `pnpm --dir web typecheck` / `pnpm --dir web lint` | Sin errores ni avisos |
| `pnpm --dir web build` | Paquete principal 489.97 kB (< 495 000 B) |
| `E2E_PUERTO=4189` (seguimiento, integración y enlace público; y la corrida completa previa) | Integración 29/29; suite completa de Playwright 419 en verde en la corrida conjunta, con un timeout intermitente de `enlace-dialogo` a 390 px que al repetir en solitario pasó (13/13) |
| Capturas de otras features | Restauradas con `git restore` |

Sin commit. Datos sintéticos en la suite; ningún mosaico real en las pruebas.

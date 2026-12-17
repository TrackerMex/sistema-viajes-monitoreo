# Informe 11 — huecos de prueba de la web del mapa (tracker-oc3, R8–R13)

Origen: `encargo-11-oc3.md` (desde `cobertura.md` de la vuelta 9). Solo
archivos de prueba nuevos y documentos: no se tocaron `MapaTracker.tsx`,
`MapaTracker.test.tsx`, `colocacionEtiquetas.*`, `fechas.*` ni
`e2e/seguimiento-integracion.spec.ts`. Sin commit. Las mutaciones se
hicieron en la copia `/tmp/opencode/mapa20-copia` (con `node_modules`
enlazado del worktree), nunca en el árbol.

## Pruebas nuevas (4 archivos)

- `web/src/lib/ui/MapaTrackerLineas.test.tsx` (3): las líneas leídas de
  `addLayer` — recorrido en `--color-texto` continuo, con retraso en
  `--color-retraso`, programado en `--color-acento` con
  `line-dasharray [2,2]`, y el orden de capas; más 50 actualizaciones de
  posiciones sin recrear marcadores ni nodos del árbol (R8/R9).
- `web/src/lib/ui/FichaUnidadSombra.test.tsx` (2): la variante flotante
  lleva `shadow-flotante`, la fija no, y por omisión es flotante (R10).
- `web/src/lib/ui/MarcoSeguimiento.test.tsx` (2): con las listas reales
  de `destinosDeMonitoreo` (monitorista y admin), «Seguimiento en vivo»
  queda visible en la barra del celular y no aparece en el menú «Más»,
  porque cabe entre los primeros cuatro destinos (R11).
- `web/src/routes/_monitoreo/-seguimiento-error.test.tsx` (2): tras un
  sondeo fallido, el `Aviso` dice «Mostrando la última posición recibida
  (<fecha>)», los datos viejos siguen visibles y la ficha elegida se
  conserva; «Reintentar» pide exactamente una vez y al recuperarse el
  aviso desaparece. Y el error sin datos: aviso de carga con
  «Reintentar», recuperación con un solo pedido (R13).

Resultados en el worktree: `pnpm --dir web test` → 865 pasan y **1
falla**, la nueva del orden de capas (abajo). `typecheck` y `lint`
limpios.

## Defecto encontrado (no corregido: es el archivo de otro agente)

**Orden de capas invertido en `MapaTracker.tsx:422-423`.** Se agrega
primero `traza-real-capa` y después `tramo-programado-capa`; en MapLibre
lo último agregado se dibuja encima, así que la línea programada
punteada tapa el recorrido real en el tramo que comparten (el punto
común de ambas). La prueba
`MapaTrackerLineas.test.tsx::R9: recorrido en texto continuo…` afirma
color y trazo (pasan) y el orden esperado —programado debajo del
recorrido— y **queda roja**: `orden.indexOf("tramo-programado-capa")`
es 1 y el de `traza-real-capa` es 0. El arreglo es invertir las dos
llamadas a `actualizarLinea` en `MapaTracker.tsx:422-423`; no lo hice
porque ese archivo es del otro agente en este encargo.

## Comparación visual (punto 6)

En `comparacion-visual.md`: abrí cada captura de la feature junto a
`04-seguimiento-en-vivo.webp` y `05-seguimiento-panel-unidad.webp`.
Errores: los mosaicos no cargan en ninguna captura de la feature
(pantalla gris con marcadores flotando, y ninguna prueba lo nota porque
afirma cajas, no píxeles); a 390 px la barra inferior tapa «Ver viaje»
y oculta «Compartir seguimiento» en la ficha; y la línea de ruta de la
ficha parte dejando «rest.» huérfano. Diferencias que sí pide la spec:
sin botón de capas ni píldora «Red en vivo · 7 rutas», leyenda sin
«Riesgo» (llega con la 18) ni «Desvío» (fuera de alcance), avatares con
iniciales y «Compartir seguimiento» completo.

## Mutaciones (una por punto, en la copia)

| # | Punto | Qué se rompió en la copia | Prueba que cayó |
|---|---|---|---|
| 1 | R9 líneas | La traza siempre en `--color-texto` (sin la rama de retraso) | `MapaTrackerLineas…::R9: con retraso…` |
| 2 | R8 fuera de React | `previo` forzado a `undefined`: cada actualización recrea marcadores | `MapaTrackerLineas…::R8: 50 actualizaciones…` |
| 3 | R10 sombra | `shadow-flotante` quitado de la variante flotante | `FichaUnidadSombra…` (las dos) |
| 4 | R11 «Más» | «Seguimiento en vivo» movido al final de la lista real | `MarcoSeguimiento…` (las dos) |
| 5 | R13 reintento | «Reintentar» sin `refetch` en el aviso con datos viejos | `-seguimiento-error…::R13: con datos viejos…` |

Cada mutación se revirtió en la copia y la base quedó como en el
worktree (8 de 9 nuevas en verde; la del orden de capas ya roja por el
defecto descrito).

## Documentos actualizados

`traceability.md` (R8–R13 con las pruebas nuevas y sus commits) y
`cobertura.md` (las cláusulas de R8, R9, R10, R11 y R13 pasan de débiles
a cubiertas, salvo el orden de capas de R9, que queda rojo y anotado, y
la comparación de capturas, cubierta a mano en `comparacion-visual.md`).

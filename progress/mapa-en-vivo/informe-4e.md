# Informe 4e — Las tres pruebas de estilo en rojo (20)

2026-12-17. Worktree `.claude/worktrees/mapa-20`. Sin commit. No se tocaron las
pruebas guardianas, no se agregaron excepciones ni se partieron nombres.

## Los seis puntos

1. **Valores sueltos.** Espaciados de la escala (0, 1, 2, 3, 4, 5, 6, 8) en
   `MapaTracker`, `FichaUnidad`, `TablaUnidades` y `seguimiento`. Las medidas
   del mapa tienen nombre en `web/src/styles/tokens.css`, anotadas en
   `docs/visual-direction.md` («Medidas del mapa en vivo»): `--spacing-altura-mapa`
   (520 px), `--spacing-altura-lista` (460 px), `--spacing-ancho-buscador`
   (220 px) y `--container-leyenda-mapa` (`calc(100% - 16rem)`). Las rejillas de
   Seguimiento pasaron a 12 columnas con spans. `bg-fondo/95` → `bg-fondo`.
2. **Colores del mapa.** Los colores de línea salen solo de los tokens
   (`--color-texto`, `--color-retraso`, `--color-acento`) leídos con
   `leerTokenColor`, que ahora **lanza** si el token falta (sin respaldo
   escrito; `MapaTracker.test` siembra los tres tokens y la prueba de tokens
   cubre que existan). La conversión a grises se movió a
   `web/src/lib/ui/grisesDelEstiloMapa.ts`, módulo puro que siempre devuelve
   hexadecimal (hex corto/largo con alfa, `rgb`/`rgba`, `hsl`/`hsla`, `stops`
   y propiedades por capa), con su prueba `grisesDelEstiloMapa.test.ts`.
3. **Contraste.** El blanco (`text-blanco`) va ahora en la misma clase que el
   fondo de cada estado (`bg-ok text-blanco`, etc.) en el círculo del marcador
   y en el ícono de la leyenda, separados por componente. La guarda de contraste
   pasa sin tocarla.
4. **Texto largo.** Fuera todo `whitespace-nowrap` de `FichaUnidad`,
   `TablaUnidades` y `MapaTracker`: folio, económico, operador, chip y paradas
   se parten con `wrap-anywhere`. Comprobado a 390 px en la e2e nueva de
   integración (económico de 20 caracteres y parada de 80: sin desborde
   horizontal).
5. **Captura pública.** Las dos pruebas públicas de la integración calculan
   `ts` (hace 5 min) y ETA (dentro de 2 h) desde la hora de la prueba; la
   captura ya no dice una ETA pasada.
6. **«0» junto a Incidencias.** Salía de `MarcoApp`: pintaba la insignia del
   contador aunque valiera cero. Ahora solo se pinta si `valor > 0` (la campana
   ya lo hacía bien). La prueba `marco-incidencias` se actualizó a la conducta
   nueva: con cero no hay insignia visible y el nombre accesible conserva
   «0 activas». No era dato de la prueba: la API sintética devuelve
   `activas: 0` y el marco la mostraba.

Además, como el `contrato-listo.md` ya existe: `mapa.ts` usa los esquemas
generados (`SeguimientoEnVivo`, `UnidadEnVivo`, `MapaDelViaje` con las trazas
convertidas a pares) y `VistaPublica` usa `VistaDelEnlace.mapa`
(`MapaDelEnlace` generado), sin tipos locales.

## Verificación

| Comando | Resultado |
|---|---|
| `pnpm --dir web test` (suite completa) | **0 rojas**: 93 archivos, 849 pruebas en verde |
| `pnpm --dir web typecheck` / `pnpm --dir web lint` | Sin errores ni avisos |
| `pnpm --dir web build` | Paquete principal `index` 489.97 kB (< 495 000 B); `maplibre-gl` sigue en su chunk aparte |
| `E2E_PUERTO=4189 pnpm --dir web test:e2e` (todo Playwright, sin corrida ajena en este worktree) | 419 passed, 5 skipped en la corrida conjunta; las capturas `integracion-*.png` se regeneraron y se miraron (marcador, paradas, tramo y leyenda dibujados) |
| Capturas de otras features | Restauradas con `git restore` (solo quedan las de `mapa-en-vivo`) |

Sin commit. Datos sintéticos en todas las pruebas; ningún mosaico real.

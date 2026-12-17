# Informe Parte 3b — `mapa-en-vivo` (20)

## Correcciones realizadas (`encargo-3b.md`)

1. **Dirección y worker de MapLibre (R8)**: `MapaTracker.tsx` usa `https://tiles.openfreemap.org/styles/positron` (`ESTILO_OPENFREEMAP`), configura `setWorkerUrl` con `maplibre-gl/dist/maplibre-gl-worker.mjs?url` para que el worker cargue en Vite/dev/E2E sin entrar al paquete principal, y desatura capas raster al cargar.
2. **Altura explícita (R8)**: `resolverAlturaCss` aplica `height` directamente en `style` sobre `[data-testid="lienzo-mapa"]` (por defecto `"460px"`, y `"520px"` desde `seguimiento.tsx`).
3. **Atribución en español**: contenedor visible abajo a la derecha (`aria-label="Atribución del mapa"`, `© OpenStreetMap · OpenFreeMap`).
4. **Tolerancia a errores de mosaico + «Reintentar» (R9)**: los errores de mosaico tras `load` ya no apagan el mapa; solo si falla la inicialización o WebGL/estilo se muestra la lista equivalente con botón `Reintentar`.
5. **Encuadre inicial sin saltos cada 30 s (R7)**: `yaEncuadroRef` encuadra una sola vez al aparecer puntos y al pulsar `Centrar mapa`; al seleccionar una unidad nueva, `flyTo` acerca a esa unidad sin re-encuadrar en los sondeos siguientes.
6. **Marcadores estables por `id` (R8, R13)**: `marcadoresRef` (`Map<string, RegistroMarcador>`) actualiza posición, `aria-label`, tono y selección sin destruir el `<button>` ni perder el foco del teclado.
7. **Posición vieja > 30 min = «Sin GPS» (R4, N40)**: `estadoDeUnidad` en `seguimiento.tsx` evalúa la antigüedad respecto a `useAhora()`, marcando `sin_gps` si supera 30 minutos aunque no haya nuevas consultas.
8. **Consulta fallida con datos previos**: si `consulta.error && consulta.data`, se conservan los datos en pantalla y se muestra `Aviso` con `Reintentar` y la hora del último dato (`actualizado_at`).
9. **Modos con `Segmentado`**: `Segmentado.tsx` soporta tipos `string | number` y `etiqueta` opcional sin romper el uso previo con tramos numéricos; `seguimiento.tsx` usa `Segmentado` para `Mapa · Mixta · Lista`.
10. **Lista lateral en Mapa y Mixta (R11)**: columna lateral con `Unidades N`, `Filtros` (`Todas · En ruta · Alertas`) y tarjetas con `Avatar`, operador, velocidad, `economico · folio`, `ChipEstado`, porcentaje y barra de avance (`border-2 border-acento` al seleccionar). `TablaUnidades` queda solo en `Lista` (con `Filtros` encima).
11. **Encabezado**: buscador con atajo `Ctrl K` / `⌘K`, `Segmentado` (`Mapa · Mixta · Lista`) y `DialogoCompartir` («Compartir seguimiento») cuando hay una unidad con viaje seleccionada.
12. **Leyenda**: flotando dentro del mapa abajo a la izquierda (`bg-fondo/95`, `shadow-flotante`), sin tapar la atribución ni los botones.
13. **Ficha (`FichaUnidad.tsx`)**: muestra `folio · GPS hora, hace N min`, `economico`, `ChipEstado`, imagen grande `/tracto.webp`, `Avatar` + operador, pares de datos, ruta con barra y porcentaje, `Ver viaje`, `DialogoCompartir`, y `Esc` no cierra la ficha si hay un `[role="dialog"]` abierto. En modo `Mapa`, al flotar a la derecha, los botones `+`, `-` y centrar pasan a la izquierda (`controlesIzquierda`).
14. **Colores desde CSS y anillo blanco**: líneas de ruta leen `--color-texto`, `--color-retraso` y `--color-acento` vía `getComputedStyle`; marcadores mantienen `ring-2 ring-blanco`.
15. **Textos sin partir**: `whitespace-nowrap` en unidad, folio y `ChipEstado`.

## Verificación ejecutada

- `bash scripts/format && bash scripts/format --check`: **OK formato al día**.
- `pnpm --dir web exec vitest run src/lib/ui/MapaTracker.test.tsx src/lib/ui/FichaUnidad.test.tsx src/lib/navegacion.test.ts src/routes/_monitoreo/-seguimiento.test.ts src/salida-del-build.test.ts`: **5 archivos, 20 pruebas pasaron** (incluyendo presupuesto del paquete principal `<= 500 000` bytes).
- `pnpm --dir web typecheck`: **0 errores**.
- `pnpm --dir web lint`: **0 warnings, 0 errors**.
- `E2E_PUERTO=4188` Playwright `seguimiento.spec.ts` (con estilo mínimo local en `https://tiles.openfreemap.org/styles/positron`, sin mosaicos reales): **8/8 pasaron** (`1440`, `1024`, `768`, `390`), verificando `<canvas>` visible y con altura >= 500 px, marcadores dentro del lienzo, leyenda y atribución visibles, axe WCAG AA, objetivos 44×44 y capturas `seguimiento-1440.png`, `seguimiento-390.png` y `seguimiento-lista-1440.png`.


## Vuelta 3c

1. **Paradas (R5, R9)**: `MapaTracker.tsx` dibuja cada elemento de `paradas` con punto `border-2 border-texto bg-fondo`, etiqueta visible y `aria-label="${tipo}: ${etiqueta}"`, por debajo de los marcadores de unidad (`z-0`).
2. **Leyenda sin solapamiento**: `right-3 bottom-12 left-3` en pantallas < `xl` y `xl:right-auto xl:bottom-3 xl:max-w-[calc(100%-16rem)]` en escritorio ancho; validado por cajas en Playwright a `1440`, `1024`, `768` y `390` px.
3. **Íconos unificados**: `ICONO_ESTADO_MAPA` (`ok: Check`, `riesgo: TriangleAlert`, `retraso: Clock3`, `detenido: PauseCircle`, `neutro: WifiOff`) compartido entre `MapaTracker.tsx`, `FichaUnidad.tsx`, `TablaUnidades.tsx` y `seguimiento.tsx`.
4. **Estado y kilómetros compartidos**: `seguimiento.tsx` usa `estadoEnVivo` (`web/src/lib/dominio/estadoEnVivo.ts`) y `kilometros` (`web/src/lib/dominio/kilometros.ts`), eliminando `estadoDeUnidad` y `-seguimiento.test.ts`.
5. **Grises del estilo vectorial (R8)**: al cargar el estilo de MapLibre, `desaturarColor` convierte a escala de grises preservando luminancia las propiedades de color de capas `background`, `fill`, `line` y `symbol` (sin tocar `traza-real-capa` ni `tramo-programado-capa`).
6. **Buscador**: placeholder `"Buscar unidad o folio…"`, `aria-label="Buscar unidad, folio u operador"`, `sm:w-72` y atajo `Ctrl K` oculto en móvil (`hidden sm:inline-flex`).
7. **Modo Lista**: sin ficha abierta no hay columna derecha vacía (`min-w-0` a todo lo ancho).
8. **Ficha**: acciones `Ver viaje` y `Compartir seguimiento` en una fila con `[&>*]:flex-1 [&>*]:whitespace-nowrap`.
9. **Prop `sinEstadoSinGps`**: agregada a `PropsDeMapaTracker` y documentada en `mapa-listo.md`; oculta el renglón `Sin GPS` de la leyenda.
10. **Comprobación con OpenFreeMap real**: verificada en `1440` y `390` (`seguimiento-real-1440.png` y `seguimiento-real-390.png`) con `ERRORES: []`, calles en gris, marcadores y textos legibles.
11. **Verificación final tras el último cambio**: `bash scripts/format --check` OK; `vitest` (`MapaTracker.test.tsx`, `FichaUnidad.test.tsx`, `navegacion.test.ts`, `salida-del-build.test.ts`): **4 archivos, 21 pruebas pasaron**; `typecheck`: **0 errores**; `lint`: **0 warnings, 0 errors**; Playwright `seguimiento.spec.ts` (estilo mínimo local): **8/8 pasaron** (`1440`, `1024`, `768`, `390`, ejecutado justo antes del ajuste de ancho `sm:w-72` en el buscador).

# Revisión cruzada de la web del mapa (20) — solo lectura

Fecha: 2026-12-17. Worktree `mapa-20`. No se editó código, pruebas ni specs: este informe es el único archivo escrito. Alcance: R7–R13 de `specs/mapa-en-vivo/requirements.md`, `docs/DISENO.md` (Ficha de unidad, Mapa y marcadores, Segmentado) y las capturas 04 y 05, contra los archivos del encargo. No se repite lo de `encargo-4c.md` (marcadores en capturas, datos simulados coherentes, chip de la vista pública, `sinEstadoSinGps` y tipos generados).

El worktree se mueve: otros agentes están escribiendo la API y la integración. `web/src/lib/ui/VistaPublica.tsx` tiene cambios sin commit; lo revisado es el árbol de trabajo tal como estaba al leerlo. `MapaTracker.tsx`, `FichaUnidad.tsx` y `seguimiento.tsx` no tenían cambios pendientes.

## Cómo se revisó

- Lectura completa de `MapaTracker.tsx`, `FichaUnidad.tsx`, `TablaUnidades.tsx`, `RedEnVivo.tsx`, `SeccionMapaDelViaje.tsx`, `VistaPublica.tsx`, `seguimiento.tsx`, `api/mapa.ts`, `dominio/estadoEnVivo.ts`, `dominio/kilometros.ts`, `useAhora.ts` y los e2e de seguimiento y enlace público.
- Pruebas existentes corridas (sin modificar nada): `vitest run` de `MapaTracker.test.tsx`, `FichaUnidad.test.tsx`, `SeccionMapaDelViaje.test.tsx`, `-s.$token.test.tsx` y `estadoEnVivo.test.ts` → 5 archivos, 35 pruebas en verde.
- No corrí Playwright: los specs escriben capturas versionadas en `progress/` y esta revisión no puede ensuciar el worktree.

## Hallazgos

### 1. Media-baja — La ficha desaparece sin devolver el foco ni avisar cuando su unidad sale del filtro o de la respuesta (R10, R11, R13)

- **Dónde:** `web/src/routes/_monitoreo/seguimiento.tsx:161-164` deriva la ficha de `unidadesFiltradas` (`find(...) ?? null`), y `:457-479` la monta solo si existe. `web/src/lib/ui/FichaUnidad.tsx:59-69` solo devuelve el foco desde el cierre explícito (Esc o botón); no hay nada al desmontarse.
- **Cómo se reproduce:** en `/seguimiento`, elegir una unidad (Enter en «Ver ficha»), tabular hasta «Cerrar ficha» y luego escribir en el buscador un término que la excluya (o dejar que el sondeo traiga una respuesta sin ella). La ficha se desmonta sola, `document.activeElement` pasa a `body` y no se anuncia nada. Lo mismo al revés: si el botón que originó la ficha ya no está (el filtro lo quitó), `devolverFocoRef.current?.focus()` de `FichaUnidad.tsx:54-57` no hace nada porque el elemento está desprendido del documento.
- **Qué dice la spec:** R10 exige que Esc o el botón cerrar «devuelva el foco»; la dirección visual exige foco visible y operable con teclado. El encargo pide justamente este caso («también si la unidad desaparece del filtro o de la respuesta»). Que la unidad desaparezca de la respuesta de sondeo es normal; que la ficha se cierre sola está bien, lo que falta es devolver el foco a un lugar vivo y anunciarlo.
- **No lo ejecuté** (sin pruebas temporales en este encargo); sale de leer el camino completo.

### 2. Baja — La leyenda del mapa nombra estados que el mapa nunca produce; el enlace público solo oculta uno (R9, R12)

- **Dónde:** `web/src/lib/ui/MapaTracker.tsx:67-78` (`LEYENDA_MAPA` con En tiempo, En riesgo, Con retraso, Detenido, Sin GPS) y `:553-555` (`sinEstadoSinGps` solo quita `neutro`). En la vista pública, `web/src/lib/ui/VistaPublica.tsx:293-294` solo produce «En tiempo»/«Con retraso» (tonos `ok`/`retraso`), y `dominio/estadoEnVivo.ts:21-34` nunca devuelve `riesgo` en ninguna pantalla.
- **Cómo se reproduce:** abrir el enlace público con `mapa` y mirar la leyenda: dice «En riesgo» y «Detenido» aunque el marcador público jamás puede estar en esos estados (y «En riesgo» no lo produce ninguna pantalla de la web).
- **Qué dice la spec:** R12: el mapa público nunca muestra «Sin GPS», velocidad, rumbo, «Detenido» ni trayecto. La leyenda que nombra «Detenido» contradice esa intención aunque no filtre un dato. La prueba `-s.$token.test.tsx:366-380` solo afirma la ausencia de «Sin GPS», así que este cambio no la rompe.

### 3. Baja — `aviso_ruta` (y `avance_pct`) del contrato público no se muestran (R12)

- **Dónde:** `web/src/lib/ui/VistaPublica.tsx:35-43` declara `MapaPublico` con `aviso_ruta` y `avance_pct`; el bloque del mapa `:267-315` no usa ninguno de los dos.
- **Cómo se reproduce:** que la API devuelva `mapa.aviso_ruta` con un texto (por ejemplo, un aviso de ruta no georreferenciada): no aparece en la pantalla.
- **Qué dice la spec:** es el contrato del mapa público (`contrato-previo.md` §4). Si el aviso existe para que la persona lo lea, se está perdiendo; si es informativo para el servidor, no debería viajar. **Asumo** que es un mensaje para mostrar; no encontré su texto en la spec de la 19.

### 4. Baja — El mapa sin puntos no tiene estado vacío (R13)

- **Dónde:** `web/src/lib/ui/MapaTracker.tsx:584-674`: sin marcadores, paradas ni trazas dibuja el mapa base vacío; el `Vacio` solo existe para `geocodificado=false` (`:589-593`) y para la lista equivalente cuando el mapa falla (`:610-627`).
- **Cómo se reproduce:** `/seguimiento` con un filtro que deje unidades sin GPS (no se dibuja marcador), o «Red en vivo» de Inicio sin ninguna unidad con posición: queda un mapa vacío sin mensaje. En la columna lateral sí hay `Vacio`, pero el mapa no.
- **Qué dice la spec:** R13 pide `Esqueleto`, `Vacio` o `Aviso` con «Reintentar» mientras las vistas de mapa están cargando, vacías o con error.

### 5. Baja — Al abrir la ficha no se mueve ni se anuncia el foco (R10, R13)

- **Dónde:** `web/src/routes/_monitoreo/seguimiento.tsx:166-173` guarda el disparador en `devolverFocoRef` pero nada enfoca la ficha al abrirla; la ficha se pinta después del mapa o de la tabla en el orden del documento (`:417-479`), sin `aria-live` ni región que se anuncie.
- **Cómo se reproduce:** con teclado, Enter en «Ver ficha»: el foco se queda en el botón y la ficha nueva no se anuncia; para llegar a «Cerrar ficha» o «Compartir seguimiento» hay que tabular por todo lo que queda en medio.
- **Qué dice la spec:** R10 no prescribe a dónde va el foco al abrir, así que esto es una observación de accesibilidad (R13/R39), no una incumplida literal. El encargo pide revisarlo.

### 6. Baja — Cada sondeo y cada minuto se reescriben todos los marcadores (R7, R13)

- **Dónde:** `web/src/routes/_monitoreo/seguimiento.tsx:130-146` rehace el arreglo de `marcadores` cada vez que llega una respuesta (30 s) o cambia `ahora` (`useAhora.ts:1-9`, un tick por minuto); `web/src/lib/ui/MapaTracker.tsx:450-500` recorre los 200 y reescribe `setLngLat`, `aria-label`, `className` y `onclick` aunque nada haya cambiado. `MapaTracker.tsx:429-448` además quita y recrea los marcadores de paradas en cada ciclo.
- **Cómo se reproduce:** con 200 unidades, contar las llamadas a `setLngLat` en un sondeo: 200, y otras 200 en el tick del minuto.
- **Qué dice la spec:** no es una fuga (abajo lo comprobado) ni rompe R7; es trabajo repetido, que es uno de los puntos del encargo. Se podría evitar comparando la posición y el texto antes de escribir.

## Comprobado sin falla

- **Marcadores (R9):** objetivo de 44 × 44 (`min-h-11 min-w-11`), círculo en el tono del estado, aro `ring-2 ring-blanco`, un ícono Lucide distinto por estado y nombre accesible «TN-101, En tiempo» (`MapaTracker.tsx:479-488`). Botones Acercar/Alejar/Centrar de 44 px con nombre, y leyenda siempre visible (`:643-665`).
- **Fuera del estado de React (R8):** instancia, marcadores y paradas en `useRef`; `maplibre-gl` se importa dinámicamente (`:293-294`, `:377`) y el worker entra por URL, así que el paquete principal no lo carga.
- **Sondeo (R7):** 30 s por `useActualizacionMapa` (`mapa.ts:76-105`), con un solo punto de invalidación; `refetchOnWindowFocus` está apagado y `refetchIntervalInBackground` no se activa, así que la pestaña oculta no sondea (`router.ts:15`, `mapa.ts:91-104`). Una respuesta lenta no borra los datos (`data` se conserva), una fallida deja el último dato con `Aviso` y «Reintentar» (`seguimiento.tsx:337-349`), y ninguna mueve el mapa: el encuadre corre una sola vez (`yaEncuadroRef`, `MapaTracker.tsx:502-512`) y `flyTo` solo cuando cambia el id seleccionado (`:514-527`).
- **Datos que envejecen (R7, R13):** `estadoEnVivo` marca «Sin GPS» a los 30 min (decisión N40) y la pantalla envejece con `useAhora` aunque no llegue respuesta; la ficha pone «—» en velocidad, avance y ETA nulos y «Sin operador asignado» sin operador; una unidad sin GPS no se dibuja en el mapa pero sigue en lista y tabla; sin coordenadas de ruta se muestra «Falta georreferenciar esta ruta personalizada.».
- **Limpieza (R13):** al desmontarse se quitan marcadores, paradas y mapa (`MapaTracker.tsx:358-368`), y los marcadores que dejan de venir se retiran en cada ciclo (`:451-456`); no se acumulan entre sondeos.
- **Enlace público (R12):** no se pasa velocidad, rumbo, `detenido`, traza real ni tramo programado; el marcador solo dice «En tiempo»/«Con retraso»; `sinEstadoSinGps` quita «Sin GPS»; el mapa solo se dibuja con `mostrar_mapa` y viaje en curso (`VistaPublica.tsx:267-315`).

## Pruebas que pasarían aunque el código estuviera mal

- **`seguimiento.tsx` no tiene archivo de pruebas.** Guardar el disparador para devolver el foco (`:169-171`), derivar la selección de la lista filtrada (`:161-164`) o el sondeo de 30 s podrían romperse y todo seguiría en verde. El e2e `seguimiento.spec.ts` abre y cierra la ficha con Esc, pero no afirma a dónde vuelve el foco.
- **La prueba del mapa público** (`-s.$token.test.tsx:366-380`) solo afirma que no aparece «Sin GPS». Si se pasaran `detenido` o `velocidad` al marcador público, o si la leyenda siguiera con «Detenido», la prueba no lo notaría. Tampoco cubre `aviso_ruta`.
- **`FichaUnidad.test.tsx:81-120`** prueba el retorno de foco solo con un disparador que sigue en el documento; el caso desprendido (el que pasa cuando el filtro quita la unidad) no está.
- **`MapaTracker.test.tsx:217-236`** cubre que el foco se conserve al *actualizar* un marcador, pero no que se pierda al *retirarlo* (unidad que desaparece del filtro).
- El e2e `enlace-publico.spec.ts` no tiene ningún caso con `mapa` en la respuesta: el mapa público con datos solo lo cubre la prueba unitaria.

## Lo que supongo sin comprobar

- Que `aviso_ruta` está hecho para mostrarse al usuario (hallazgo 3).
- Que el foco al abrir la ficha deba moverse (hallazgo 5): la spec no lo dice.
- Que «En riesgo» sea un estado muerto en todo el mapa (hallazgo 2): lo deduzco de que ningún código de `web/src` produce ese tono para un marcador.
- No ejecuté navegador en esta revisión; los hallazgos 1, 2, 3, 4, 5 y 6 salen de leer el camino completo, salvo los conteos de pruebas existentes que sí corrí.

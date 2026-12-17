# Informe 4 — Mapas y ETA en las vistas existentes (`mapa-en-vivo`, R12–R13)

2026-12-16. Worktree `.claude/worktrees/mapa-20` (parte 4). Sin commit. No se
tocaron `MapaTracker.tsx`, `FichaUnidad.tsx`, `TablaUnidades.tsx`,
`seguimiento.tsx` ni `api/**` (parte 3 / tracker-agy y partes 1–2). Los detalles
A, B, D, E y F de la 19 ya venían hechos por otro agente y se conservaron.

## Qué se hizo (pruebas rojas primero, R12)

| Vista | Cambio |
|---|---|
| **Inicio** | Sección «Red en vivo» con `MapaTracker` diferido (leyenda siempre visible) y marcadores del sondeo de `seguimiento-vivo`. `TarjetaViajeDestacado` acepta `enVivo?` y pinta velocidad, «Detenido», ETA y km restantes cuando hay GPS; sin GPS conserva su bloque manual. `CronogramaOperadores` acepta `unidades?` y pinta ETA/km por viaje. |
| **Despacho** | El `Vacio` «El mapa de despacho llegará…» se sustituyó por la sección de mapa del viaje seleccionado. |
| **Viajes** | `Tabla` acepta `etas?` opcional (sin ella no hay columna y las llamadas actuales no cambian); `viajes.index` pasa las ETA de `seguimiento-vivo`. |
| **Detalle** y **Mis viajes** | Sección de mapa del trayecto con leyenda y línea ETA/km, compartida (`SeccionMapaDelViaje` en `ResumenMisViajes.tsx`, con `useMapaDeViaje` de la parte 3: esqueletos al cargar, `Aviso` con «Reintentar» al fallar). |
| **Enlace público** | `VistaPublica` dibuja el mapa solo si `mostrar_mapa && estado === "en_curso"` y viene `mapa` en la respuesta; pinta posición, paradas, ETA y km restantes (sin velocidad, rumbo, detenido ni trayecto). Sin permiso o con el viaje terminado no se dibuja ni el espacio. Sin `mapa` en el contrato conserva el `Vacio` anterior. Nunca se muestra «Sin GPS»: el ítem neutro de la leyenda va oculto solo en la vista pública (selector CSS sobre el último `li` de la leyenda), porque `MapaTracker` es de la parte 3. |

Todo `MapaTracker` se carga con `React.lazy` + `Suspense`/`Esqueleto`; la
prueba `src/salida-del-build.test.ts` sigue verde (paquete principal ≤ 500 000 B).

## Contrato

Al cerrar este informe **no existe** `progress/mapa-en-vivo/contrato-listo.md`
(la parte 2 aún no publica), así que se usan los tipos locales de
`contrato-previo.md`: los de `web/src/lib/api/mapa.ts` de la parte 3 y el tipo
local `MapaPublico` dentro de `VistaPublica.tsx`. Cuando se publique el
contrato, el cambio es mecánico: sustituir `MapaPublico` por el esquema
generado de `VistaDelEnlace` y los tipos de `mapa.ts` por los generados.

Nota para tracker-agy (3b): si la leyenda de `MapaTracker` cambia de orden o de
`aria-label`, hay que ajustar el ocultamiento del ítem «Sin GPS» de la vista
pública en `VistaPublica.tsx`.

## Pruebas

- Unitarias nuevas R12 en `VistaPublica` (`src/routes/-s.$token.test.tsx`),
  `inicio.test.tsx`, `detalleViaje.test.tsx`, `misViajes.test.tsx` y
  `Tabla.test.tsx` (columna ETA opcional), con `MapaTracker` simulado por
  módulo (sin red ni tiles). Se actualizaron solo las expectativas de rutas
  pedidas que suman `seguimiento-vivo`/`viajes/{id}/mapa`, sin relajar
  aserciones: en Inicio se retiraron del veto los datos que R12 ahora suma
  («Red en vivo», ETA, km/h, detenido) y quedaron «En riesgo», «Nuevo viaje»,
  «Desvío sugerido» y «vs.».
- E2E nuevo `web/e2e/seguimiento-integracion.spec.ts`: Inicio, Despacho,
  Viajes (columna ETA), Detalle, Mis viajes y público con y sin permiso,
  afirmando lienzo con tamaño en Chromium. Los mosaicos se interceptan con un
  estilo mínimo local; nunca se llamó a OpenFreeMap real.
- E2E afectadas (`inicio`, `despacho`, `detalle-viaje`, `mis-viajes`,
  `enlace-publico`, `viajes`) con sus interceptaciones locales del mapa.

## Verificación (E2E_PUERTO=4189)

| Comando | Resultado |
|---|---|
| `pnpm --dir web exec vitest run` (inicio, detalleViaje, misViajes, Tabla, -s.$token, salida-del-build) | 6 archivos, 111 pruebas en verde |
| `pnpm --dir web typecheck` / `pnpm --dir web lint` | Sin errores ni avisos |
| `E2E_PUERTO=4189 pnpm --dir web test:e2e seguimiento-integracion inicio despacho detalle-viaje mis-viajes enlace-publico viajes` | 232 en verde en la corrida conjunta; 3 fallos intermitentes de artefactos (`ENOENT` de trazas) que al repetirlos en solitario pasaron (despacho R4 1440, viajes R9 1440, inicio R19 768), más el arreglo del Inicio de integración (dataset por omisión) ya corregido y verde en los 4 anchos |
| `bash scripts/format --check` sobre los archivos tocados | «OK formato al día» (no se formateó todo el repo para no tocar archivos en curso de la parte 3) |

## Vuelta 4b

Los ocho ajustes de `encargo-4b.md`, con prueba roja primero:

1. **Kilómetros.** `kilometros()` vive en `web/src/lib/dominio/kilometros.ts` con `Intl.NumberFormat("es-MX")`: «184.2 km», «1,234.5 km». Se eliminó la versión local con coma decimal.
2. **Un solo estado en vivo.** Nueva función pura `estadoEnVivo(posicion, conRetraso, ahora)` en `web/src/lib/dominio/estadoEnVivo.ts` con la prioridad pedida (sin posición o >30 min → «Sin GPS»; retraso → «Con retraso»; detenido → «Detenido»; resto → «En tiempo»). La usan `RedEnVivo`, `SeccionMapaDelViaje` (Despacho, Detalle y Mis viajes), la tarjeta destacada y el cronograma. `/seguimiento` no se tocó.
3. **Posición vieja.** Con más de 30 minutos, la tarjeta destacada y el cronograma ya no pintan velocidad, «Detenido» ni ETA: dicen «Sin GPS» y cuándo fue el último reporte.
4. **ETA de otro día.** `textoEta()` en `dominio/fechas.ts`: hoy lleva solo la hora; otro día lleva «DD/MM/AAAA HH:MM». Se usa en todas las pantallas y en el enlace público.
5. **Refresco fallido.** `SeccionMapaDelViaje` y `RedEnVivo` conservan el mapa anterior con aviso y «Reintentar»; el error a pantalla completa queda solo para la primera carga.
6. **Columna ETA.** La columna ETA de `/viajes` está siempre; sin dato, cargando o conerror se pinta «—» y la tabla no se mueve.
7. **Enlace público.** El marcador dice «Con retraso» o «En tiempo» según el viaje. La prop `sinEstadoSinGps` en `MapaTracker` **no** se agregó: al cerrar esta vuelta aún no existe `informe-3b.md` en el worktree, así que sigue el ocultamiento por CSS del último `li` de la leyenda solo en la vista pública.
8. **Archivos.** `RedEnVivo` y `SeccionMapaDelViaje` tienen su propio archivo en `web/src/lib/ui/` con los `import` arriba; la vista pública dejó de arrastrar los hooks con sesión (los kilómetros salieron a `dominio/`).

Capturas nuevas con el mapa dibujado, miradas antes de entregar:
`integracion-{inicio,despacho,detalle,mis-viajes,publico}-{1440,390}.png`
(la leyenda pública se ve sin «Sin GPS» y la atribución se conserva).

Verificación de la vuelta (Playwright solo tras comprobar con `pgrep` que tracker-agy había terminado su corrida):

| Comando | Resultado |
|---|---|
| Unitarias (dominio `kilometros`/`estadoEnVivo`/`fechas`, `SeccionMapaDelViaje`, inicio, detalle, misViajes, Tabla, `-s.$token`, salida-del-build) | 10 archivos, 133 pruebas en verde |
| `pnpm --dir web typecheck` / `pnpm --dir web lint` | Sin errores ni avisos |
| `E2E_PUERTO=4189` (integración, inicio, despacho, detalle, mis-viajes, enlace-público, viajes) | 222 en verde en la corrida conjunta; los fallos iniciales fueron de datos (posición fija ya vieja al correr de madrugada, índices de celda y una firma `testInfo`) y se corrigieron; al repetir, integración 28/28 y viajes R7 4/4 en verde |
| `bash scripts/format --check` sobre los archivos tocados | «OK formato al día» |

## Vuelta 4c

Los cinco puntos de `encargo-4c.md`:

1. **Marcadores en las capturas.** Causa encontrada: era de la prueba, no del código. La captura se tomaba en cuanto el lienzo era visible, antes de que MapLibre disparara `load` y `MapaTracker` sincronizara marcadores y paradas. Ahora la e2e de integración afirma, antes de capturar, que el marcador de la unidad (y la parada origen/destino donde aplica) está **dentro** de la caja del lienzo (`marcadorDentroDelLienzo` / `paradaDentroDelLienzo` con `expect.poll`). Las diez capturas `integracion-{inicio,despacho,detalle,mis-viajes,publico}-{1440,390}.png` se regeneraron con el marcador, las paradas y el tramo programado dibujados, y se miraron antes de entregar.
2. **Datos simulados coherentes.** En la integración y en los helpers de `inicio`, `despacho`, `detalle-viaje` y `mis-viajes` e2e, la posición es de hace 5 minutos y la ETA de dentro de 2 horas, calculadas desde la hora de la prueba; la unidad detenida de «Red en vivo» quedó con velocidad 0 (nada de «73 km/h · Detenido» ni ETA de ayer).
3. **Encabezado público.** El chip de la vista pública dice lo mismo que el marcador: «En tiempo» sin retraso (antes «En curso»), «Con retraso» con retraso.
4. **`sinEstadoSinGps`.** Ya existe `listo-3c.md` y la prop en `MapaTracker`: la vista pública la usa y se quitó el selector de CSS sobre la leyenda; la leyenda pública ya no trae el ítem «Sin GPS» y las capturas se repitieron con las paradas dibujadas.
5. **Contrato.** Al cerrar esta vuelta aún no existe `contrato-listo.md`, así que `mapa.ts` y `VistaPublica.tsx` conservan los tipos locales de `contrato-previo.md`; el cambio a generados queda para cuando la parte 2 lo publique.

Verificación (con `pgrep` sin Playwright ajeno antes de correr):

| Comando | Resultado |
|---|---|
| Unitarias de las pantallas (inicio, detalleViaje, misViajes, Tabla, `-s.$token`, `SeccionMapaDelViaje`, dominio, salida-del-build) | 121–133 en verde según la corrida |
| `pnpm --dir web typecheck` / `pnpm --dir web lint` | Sin errores ni avisos |
| `E2E_PUERTO=4189` (integración, inicio, despacho, detalle, mis-viajes, enlace-público, viajes) | 239 en verde, 5 omitidas |
| `bash scripts/format --check` sobre los archivos tocados | «OK formato al día» |

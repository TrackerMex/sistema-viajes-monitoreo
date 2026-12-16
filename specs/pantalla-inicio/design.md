---
feature: "pantalla-inicio"
status: draft        # draft | approved
tags: [harness, spec]
---

# Diseño — [[pantalla-inicio]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Fuentes: [[../../docs/product|product]] (§4 T1, §5 y §6 con las decisiones del
> 2026-12-15), [[../../docs/visual-direction|visual-direction]] (§3 a §9),
> [[../../docs/DISENO|DISENO]] (fila de KPIs, tarjeta de viaje destacado, línea de
> avance, cronograma por operador, mapa y leyenda), `docs/referencia/capturas/01-inicio.webp`
> y `16-movil-inicio.webp`, el prototipo `docs/referencia/prototipo/web/` (`panel.js`
> `dashboard()`, `operacion.js`, `mapa.js`, `datos.js`, `app.js`), la skill
> `frontend-design` y las specs [[../sistema-de-diseno/requirements|sistema-de-diseno]]
> (MarcoApp, EncabezadoPagina, componentes de `web/src/lib/ui/`) y
> [[../migracion-lectura-viajes/requirements|migracion-lectura-viajes]] con su
> [[../migracion-lectura-viajes/design|design]] (rutas, filtros, orden, resumen, KPI,
> cliente `openapi-fetch`, paginación por número de página), más el reparto de piezas
> de `progress/pantallas-componentes.md` (orden 7 → 8 → 9 → 10; esta feature es dueña
> de `estados.ts`, `viajes.ts`, `Esqueleto`, `Vacio`, `Dialogo` y Playwright).

## Qué muestra la pantalla mientras las features 18 y 20 no existen

La captura trae seis KPIs con variaciones, una tarjeta con Cita contra ETA (+55 min),
velocidad y restantes, un panel lila con causas y propuestas, un mapa «Red en vivo»
y un cronograma con «+55 min» y «Detenido». De eso, esta feature solo puede dibujar
con datos reales lo que dan `GET /api/v2/kpis/hoy` y `GET /api/v2/viajes`:

- **KPIs (R4):** los cinco que salen de `kpis/hoy` (`viajes.activos`,
  `viajes.en_curso` + `tramos_en_curso`, `viajes.completados`,
  `viajes.en_curso_con_retraso`, `incidencias.total` + `incidencias.alta`).
  Sin «En riesgo» (lo calcula el motor), sin variaciones («+8.6 %», «vs. 197»,
  «+6 desde las 09:00»): prohibidas sin histórico real (`visual-direction` §7).
- **Tarjeta (R7):** Cita programada dicha así, chip de estado, ruta, cliente y tramo,
  operador con avatar de iniciales y último GPS real con su antigüedad. Sin ETA,
  sin «+55 min», sin velocidad, sin restantes y sin «Desvío sugerido»: la ETA y la
  velocidad llegan con `mapa-en-vivo`, los restantes son distancia (fuera de alcance
  en `product.md` §9) y el desvío también (§9).
- **Panel (R9):** «Resumen de hoy» con los conteos de R4 y el aviso «Las acciones
  propuestas llegan con el motor de reglas.» más «Abrir despacho». Sin causas
  («07 Salidas de carga tardías») ni propuestas: las inventaría.
- **Cronograma (R10):** tres viajes con sus programados y reales, etiquetas de estado
  en texto («Con retraso», «En tiempo»), sin minutos ni «Detenido» (necesitan ETA y GPS).
- **Mapa (R11):** no se dibuja. El nivel bajo es solo el cronograma a ancho completo.

## Decisiones técnicas

- **Solo lectura con el cliente tipado (R1, R21):** la pantalla usa
  `web/src/lib/api/cliente.ts` (`createClient<paths>` de `openapi-fetch` con
  `tipos.ts`) y TanStack Query. El middleware pone el `Bearer` de Clerk y ante un
  401 cierra la sesión una sola vez (R28 de `migracion-lectura-viajes`). Ningún `fetch`
  a mano. Sirve a R1, R3–R7, R10, R14, R15 y R21.
- **Tres consultas y nada más:** `kpisHoy({ clientes? })` para R4 y R9; `viajesListar`
  con `desde=<hoy>&hasta=<hoy>` para el destacado (R6, dos intentos como mucho),
  el cronograma (`limite=3`, R10) y el buscador (`q`, `limite=10`,
  `con_tramos=true`, R3). `hoy`, «mañana» y los formatos de hora salen de funciones
  que se agregan a `web/src/lib/dominio/fechas.ts` (ya existe por
  `migracion-preparacion` R12; no se crea otro archivo). Sin `incluir_resumen`
  (ya lo da `kpis/hoy`) y sin pedir `despachos`, `seguimiento` ni `origen-destino`.
  Sirve a R2–R7, R9 y R10.
- **Fila de KPIs como cinco botones (R4, R5):** un `FilaKpis` del dominio en
  `web/src/lib/ui/` sobre botones reales, no `div` clicables. Cinco columnas desde
  1024 px y 3 + 2 debajo (`visual-direction` §4 pide 6 y 3 × 2 para seis; con cinco
  se envuelve igual). Cada botón navega a `/despacho?desde=<hoy>&hasta=<hoy>&…`
  con el filtro de R5, con nombre accesible que dice el filtro
  («Viajes activos de hoy», «Viajes en curso de hoy»…). La variación no se dibuja:
  ni `delta-positiva` ni texto comparativo. Sirve a R4, R5, R18 y R19.
- **Viaje destacado por regla fija (R6–R8):** el componente `TarjetaViajeDestacado`
  recibe el viaje, su tramo en curso de `viajes.ts` (`tramoEnCurso`: el primer tramo
  visible `en_curso`; si no hay ninguno, el primero `pendiente`; si todos están
  `completado` o `cancelado`, el último por `tramo_numero`) y la prop
  `folioComoEnlace` (verdadera: folio como enlace «<folio> · Ver viaje»; falsa: folio
  como texto, lo que usa `pantalla-detalle-viaje`). El mapa de estado a texto, tono e
  ícono vive en `web/src/lib/dominio/estados.ts` y cubre el viaje **y** el tramo con
  la tabla de `visual-direction` §6 (viaje: `con_retraso` → «Con retraso» `retraso`
  `Clock3`, `en_curso` sin retraso con GPS y salida de patio → «En tiempo» `ok`
  `Check`, `en_curso` con GPS sin salida de patio → «En patio» `neutro` `Warehouse`,
  `en_curso` sin señal GPS → «Sin GPS» `neutro` `WifiOff`, `planificado` →
  «Programado» `programado` `CalendarDays`, `completado` → «Completado» `ok`
  `CircleCheck`, `cancelado` → «Cancelado» `neutro` `Ban`; tramo: `pendiente` →
  «Programado», `en_curso` → «En tiempo» salvo retraso, `completado` →
  «Completado», `cancelado` → «Cancelado», con la misma tabla). El umbral de «Sin
  GPS» es un parámetro y su valor lo fija `mapa-en-vivo` (20). Lo reusan las
  pantallas 8–10. `ChipEstado` recibe tono, ícono y texto (R19–R20 de
  `sistema-de-diseno`). `viajes.ts` también da `diferenciaMinutos(programada, real)`:
  resta de horas «HH:MM» en minutos con signo, con prueba de cruce de medianoche
  (23:50 → 00:10 = +20) y de viajes de varios días (la fecha del hito sale del tramo,
  no del reloj); `LineaAvance` la usa solo en hitos con hora real. La unidad es un
  círculo `negro` con ícono en `blanco` y nombre accesible
  («Unidad <económico>, <estado>»). La imagen `tracto.webp` (copiada a `web/public/`
  por esta feature, `alt=""`) va dentro del enlace «Ver ficha de la unidad
  <económico>». Sin «Desvío sugerido», sin ETA y sin restantes. Sirve a R6–R8, R16,
  R17 y R19.
- **Panel provisional y cronograma sin minutos (R9–R11):** `PanelOperativo` (tarjeta
  `acento`, sin degradado ni esfera) con los conteos de R4, el `Aviso` informativo
  del motor y `EnlaceBoton` «Abrir despacho». `CronogramaOperadores` (título y enlace
  configurables por props; aquí «Cronograma de viajes» y «Abrir despacho» hacia
  `/despacho`; `pantalla-despacho` lo reusa como «Turno de operadores» con «Ver
  viajes» hacia `/viajes`) con eje 06:00–18:00 y marca «ahora» en píldora `acento`;
  barras en `control` + tono oscuro del estado; etiquetas de estado en texto
  (también en celular, como etiqueta debajo si no cabe).
  Sin mapa: el `lowgrid` del prototipo queda en una columna con el cronograma a ancho
  completo. Sirve a R9–R11.
- **Buscador y `Dialogo` reutilizable (R3):** el buscador del encabezado y su diálogo
  llegan con `pantalla-inicio` (fuera de alcance de `sistema-de-diseno`). El diálogo
  va sobre el `Dialogo` de `web/src/lib/ui/` (nuevo, sobre el `dialog` de shadcn con
  primitivas de Base UI, con título obligatorio) con el velo que esta feature agrega
  primero en `visual-direction` §3 (regla de `sistema-de-diseno`: un token nuevo pasa
  por el documento). Lo reusan `motor-reglas` y `enlace-publico-seguimiento`. El
  buscador usa el `Campo` de búsqueda de `lib/ui/`; resultados como enlaces al detalle
  (`/viajes/<id>` lo decide `pantalla-detalle-viaje`; el buscador enlaza a la ruta
  que esa feature publique). `Ctrl K` / `⌘K` y `Esc` con foco devuelto. Sirve a R2, R3 y R19.
- **Encabezado sin «Nuevo viaje» (R2):** el prototipo trae «Nuevo viaje» y el
  selector «Monitoreo / Vista cliente». Ninguno se dibuja: monitoreo no crea viajes
  y el rol sale de PostgreSQL (decisiones del 2026-12-15, prohibido en
  `visual-direction` §9). Herramientas: buscador y campana (la campana la dibuja
  `migracion-notificaciones`; hasta entonces el encabezado lleva solo el buscador).
  El saludo usa el nombre de `GET /api/v2/auth/yo`. Sirve a R1, R2 y R18.
- **Estados y errores por bloque (R12–R17):** cada bloque (KPIs, destacada,
  cronograma) tiene su `Esqueleto` (nuevo, sobre `skeleton` de shadcn, reserva de
  espacio sin saltos), su `Vacio` (nuevo, sobre `empty` de shadcn, sin ícono de éxito)
  y su error con «Reintentar» que repite su query (`role="alert"` en el bloque). Los
  dos los reusan las pantallas 8–10. Sin toast para errores de carga. El vacío usa la
  voz de `product.md` §7 («No hay viajes programados para hoy. Cuando un cliente
  registre uno, aparecerá aquí.»). El texto largo se parte (`wrap-break-word`, sin
  `truncate`). El último GPS sin señal va en `neutro` con su antigüedad. Sirve a
  R12–R17 y a `visual-direction` §6.
- **Responsive y verificación de estructura (R18–R20):** desde 768 px riel de 80 px con
  «Inicio» activo e indicador de 3 px en `acento`; debajo barra inferior con los
  destinos de monitoreo que existan («Inicio» + los de `sistema-de-diseno` R33) y
  el avatar con el menú de la cuenta. Márgenes 32/24/16 y rellenos 24/16 de
  `visual-direction` §3. Playwright es infraestructura que estrena esta feature para
  las cuatro pantallas: `web/playwright.config.ts` (Chromium, 1440 y 390 px), el script
  `test:e2e` de `web/package.json` (hoy un placeholder que esta feature reemplaza por
  `playwright test`) y axe (`@axe-core/playwright`) para el contraste AA. La prueba
  revisa estructura (regiones presentes contra `01-inicio.webp` y `16-movil-inicio.webp`
  con las diferencias intencionales de R20), contraste con axe, sin desbordamiento
  horizontal y objetivos de 44 × 44; no compara píxeles. Las capturas quedan como
  artefacto y el resultado va a `progress/impl_pantalla-inicio.md`. Sirve a R18–R20 y
  a `verification.md` «Pantallas».
- **Seguridad (R1, R15):** sin entradas nuevas salvo `q` del buscador (texto de 1 a
  100 caracteres, se manda como parámetro a la API que lo valida en R2 de lectura;
  nada de SQL armado). Guardas de `_monitoreo.tsx` (roles `admin`/`monitorista`):
  la guarda impide a un rol cliente montar Inicio y ver el destino. Los errores no traen
  texto de la base. Fila nueva en `docs/security.md` «Entradas externas» para `q`
  del buscador si la tabla lo pide. Sirve a C8.

## Huecos de API (lo que la lectura aprobada no da)

- **H1 — «En riesgo»:** ningún endpoint dice qué viaje está en riesgo; lo calcula el
  motor (feature 18). Esta feature omite el KPI. Propuesta: agregarlo en
  `motor-reglas` (conteo + filtro `en_riesgo`), no aquí.
- **H2 — Variaciones e históricas:** «vs. 197», «+8.6 %», «+6 desde las 09:00» no tienen
  endpoint. Prohibidas sin histórico real. Propuesta: si se quieren, van a
  `migracion-importar-informes` (KPIs con histórico), no a esta pantalla.
- **H3 — ETA, velocidad y restantes:** la tarjeta y el cronograma los necesitan
  («ETA actual», «+55 min», «58 km/h», «86 km», «Detenido»). La lectura da
  `gps_estado` y `gps_timestamp` pero no posiciones ni ETA. Propuesta: llegan con
  `mapa-en-vivo` (posiciones, velocidad, ETA); esta feature muestra Cita y último GPS.
- **H4 — Causas y propuestas:** «Salidas de carga tardías», «Desviar por el
  libramiento» y «Revisar propuestas» son del motor. Propuesta: `motor-reglas`
  agrega el panel real y el diálogo; el «Resumen de hoy» de R9 se retira entonces.
- **H5 — Mapa «Red en vivo»:** los marcadores y la leyenda llegan con `mapa-en-vivo`.
  Propuesta: el mapa mini del Inicio se agrega en esa feature; el cronograma queda
  como está.
- **H6 — Minutos de retraso y «Detenido»:** sin ETA ni GPS no hay «+55 min» fiable
  ni «Detenido» (velocidad 0 fuera de geocerca). Propuesta: con `mapa-en-vivo`.

## Archivos afectados

Web (presentación y sesión). Ninguno de `api/`, `db/`, Docker ni `web/src/lib/api/`
(esa carpeta es de `migracion-lectura-viajes`, en paralelo).

- `web/src/routes/_monitoreo/inicio.tsx` — la pantalla: saludo y fecha, tres queries,
  composición de R4–R11 y estados R12–R17. Reusa `Esqueleto`, `Vacio` y `Dialogo`.
- `web/src/lib/ui/FilaKpis.tsx` (+ `FilaKpis.test.tsx`) — fila de cinco botones (R4, R5).
- `web/src/lib/ui/TarjetaViajeDestacado.tsx` (+ prueba) — tarjeta de R7 (usa
  `estados.ts` y `viajes.ts`).
- `web/src/lib/ui/LineaAvance.tsx` (+ prueba) — línea de R8 (usa `estados.ts` y
  `viajes.ts`; la reusa `pantalla-detalle-viaje`, la 9).
- `web/src/lib/ui/PanelOperativo.tsx` (+ prueba) — «Resumen de hoy» de R9.
- `web/src/lib/ui/CronogramaOperadores.tsx` (+ prueba) — cronograma de R10, con
  título y enlace configurables (aquí «Cronograma de viajes» y «Abrir despacho»;
  lo reusa `pantalla-despacho`, la 8, como «Turno de operadores» con «Ver viajes»).
- `web/src/lib/ui/BuscadorViajes.tsx` (+ prueba) — buscador de R3 sobre `Dialogo`.
- `web/src/lib/ui/Dialogo.tsx` (+ prueba) — diálogo reutilizable sobre el `dialog`
  de shadcn (R3; lo reusan `motor-reglas` y `enlace-publico-seguimiento`).
- `web/src/lib/ui/Esqueleto.tsx` y `web/src/lib/ui/Vacio.tsx` (+ pruebas) — sobre
  `skeleton` y `empty` de shadcn (R12, R13; los reusan las pantallas 8–10).
- `web/src/lib/dominio/estados.ts` (+ prueba) — estado del viaje **y** del tramo →
  texto, tono e ícono (R7, R8; lo reusan las pantallas 8–10). Incluye «Sin GPS»
  (umbral parametrizado, valor de `mapa-en-vivo`) y «En patio».
- `web/src/lib/dominio/viajes.ts` (+ prueba) — tramo en curso (primero `en_curso`,
  si no primero `pendiente`, si no último por `tramo_numero`) y diferencia en
  minutos, con cruce de medianoche y varios días (R7, R8; lo reusan las pantallas
  8–10).
- `web/src/lib/dominio/fechas.ts` (se agregan funciones + pruebas) — `hoyEnCdmx()`,
  «hace <n> min» y formatos de hora (R2, R7); ya existe por `migracion-preparacion` R12.
- `web/src/lib/ui/shadcn/` — `skeleton.tsx`, `empty.tsx` y `dialog.tsx` generados con
  el CLI fijado y adaptados a los tokens (R3, R12, R13).
- `web/src/lib/navegacion.ts` — el destino «Inicio» ya existe (`sistema-de-diseno`);
  esta feature no agrega destinos.
- `web/public/tracto.webp` (nuevo, copia de
  `docs/referencia/prototipo/web/assets/tracto.webp`, `alt=""`).
- Playwright para las cuatro pantallas (R20): `web/playwright.config.ts` (nuevo),
  `web/package.json` (el script `test:e2e`, hoy un placeholder, pasa a
  `playwright test`), `web/e2e/inicio.spec.ts` (nuevo, estructura + axe a 1440/390) y
  `@axe-core/playwright` como dependencia de desarrollo exacta (versión verificada en
  el registro al instalar, anotada en `docs/stack.md` §5).
- Documentos: `docs/visual-direction.md` (el velo del diálogo, primero ahí),
  `docs/security.md` (fila del buscador si aplica), `docs/stack.md` §5 (axe);
  `AGENTS.md` §9.4 lo edita el leader si hay comando nuevo.

## Alternativas descartadas

- **Seis KPIs con «En riesgo» calculado en la web:** la regla del retraso de lectura
  (R10 de `migracion-lectura-viajes`) no es «riesgo» (es retraso ya ocurrido) y el
  riesgo real lo define el motor con umbrales editables. Pintar «En riesgo» con
  `con_retraso` engañaría al monitorista y rompería T1.
- **ETA como `ahora − descarga_programada` y «+55 min» en la tarjeta:** sin posiciones
  ni velocidad no es una ETA; confunde un retraso ya acumulado con una predicción.
  Se muestra la Cita y el chip, sin minutos.
- **Mapa gris o con datos de mentira mientras llega `mapa-en-vivo`:** `product.md` §7
  y `visual-direction` §7 prohíben métricas inventadas; un mapa falso en un centro de
  monitoreo es peor que ningún mapa. Se omite (R11).
- **Panel lila con causas del prototipo:** «07 Salidas de carga tardías» sale de las
  reglas de `docs/PLAN.md` §6 con umbrales que nadie aprobó. Se reemplaza por el
  «Resumen de hoy» con conteos reales (R9).
- **«Desvío sugerido» en la tarjeta:** prohibido en `product.md` §9 (decisión del
  humano del 2026-12-15). No se dibuja aunque la captura lo traiga.
- **«Nuevo viaje» en el encabezado:** monitoreo no crea viajes (decisión del humano
  del 2026-12-15). La captura lo trae porque el prototipo no conoce roles; manda la
  decisión.
- **Velocidad y restantes en burbujas:** la velocidad es GPS en vivo y los restantes
  son distancia (fuera de alcance en `product.md` §9). Se muestran operador y último
  GPS; el resto llega con el mapa.
- **KPIs como tarjetas separadas:** `DISENO` pide fila de seis columnas separadas por
  `separador`, sin tarjetas. Se sigue el documento, no el sombreado del prototipo.
- **Navegar los KPIs a `/viajes`:** la lista paginada vive en `pantalla-despacho`
  (`/despacho`); duplicar la lista en otra ruta partiría los filtros en dos. Se
  navega a `/despacho` (decisión del 2026-12-16).
- **Comparar píxeles con la captura:** el prototipo tiene datos de ejemplo
  (folios, horas, personas) que la pantalla real nunca muestra. Se revisa estructura
  con Playwright + axe y las capturas quedan como artefacto (regla de
  `progress/pantallas-componentes.md` para las cuatro).

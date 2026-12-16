---
feature: "pantalla-detalle-viaje"
status: draft        # draft | approved
tags: [harness, spec]
---

# Diseño — [[pantalla-detalle-viaje]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Referencia de estructura: `docs/referencia/capturas/07-detalle-viaje.webp` y
> `17-movil-detalle-viaje.webp`, `docs/referencia/prototipo/web/operacion.js`
> (`detail()`, `schedule()`) y `panel.js` (`vehicle()`); reglas visuales en
> [[../../docs/visual-direction|visual-direction]] y detalle de componentes en
> [[../../docs/DISENO|DISENO]]. Datos: [[../migracion-lectura-viajes/requirements|migracion-lectura-viajes]]
> R13 y [[../migracion-lectura-viajes/design|su diseño]]. Componentes base:
> [[../sistema-de-diseno/requirements|sistema-de-diseno]] (solo
> `web/src/lib/ui/`, nunca `lib/ui/shadcn/` directamente). Reparto de piezas:
> `progress/pantallas-componentes.md` (orden 7 → 8 → 9 → 10).

## Cómo queda la pantalla sin los botones futuros (R14)

La pantalla se construye con **slots reservados con nombre**, no con huecos
ad hoc, para que las features 13, 18, 19 y 23 agreguen sin mover lo existente:

- **Herramientas del encabezado (slot `herramientas`).** `EncabezadoPagina` ya
  acepta `herramientas: ReactNode` a la derecha (debajo del título en < 1024 px).
  En esta feature se pasa vacío (solo «Volver», miga y título). Después entran
  ahí, sin tocar la cabecera: «Ver en mapa» (borde, `mapa-en-vivo`), «Registrar
  incidencia» (borde, 13), «Compartir seguimiento» (principal, 19). Una sola
  acción principal a la vez: cuando convivan, «Compartir seguimiento» sigue
  siendo la principal y las demás van en variante borde, como en la captura.
- **Columna lateral (slot `lateral`).** El layout es un grid con áreas
  `principal` y `lateral`; en esta feature `lateral` contiene la bitácora del
  viaje en solo lectura (R12). Después entran ahí, en este orden y sin mover
  `principal`: panel del motor de reglas + acción propuesta (18), historial
  completo de la bitácora (13, hueco H1) y conversación del viaje (23). En
  < 1024 px todo se apila en una columna en el orden: tarjeta, programado vs.
  real, bitácora, y después lo que agregue cada feature.
- **Acciones dentro de secciones.** La tabla de programado vs. real no lleva
  «Registrar horario real» (prototipo `schedule()`); la bitácora no lleva
  «Dar seguimiento/Resolver» (prototipo `issues()`) ni «Añadir nota». Cada botón
  futuro llega con su feature y su permiso (regla de oro: un rol cliente recibe
  403 al escribir reales o incidencias; lo impone la API, no solo la UI).
- **Nada de «desvío sugerido».** El chip «Desvío sugerido · −31 min» y el
  «Desvío aprobado» del prototipo no se dibujan ni se reservan: el humano lo
  descartó (product §9) y no vuelve con otro nombre.

## Decisiones técnicas

- **Una sola fuente de datos (R1):** `GET /api/v2/viajes/{id}` con el cliente
  tipado de `web/src/lib/api/cliente.ts` (openapi-fetch + `tipos.ts` de
  `migracion-lectura-viajes`) y TanStack Query (clave `["viaje", id]`,
  `?tramo` fuera de la clave). Nada de `fetch` a mano (R28 de
  `migracion-lectura-viajes`). Sesión y guardas: las que ya existen
  (`GET /api/v2/auth/yo`, layout `_monitoreo`); el 401 va a `/entrar` y cierra
  la sesión una sola vez, como el resto de la web.
- **Ruta por `id`, título por folio; sin ruta cliente aparte (R6):**
  la ruta es `web/src/routes/_monitoreo/viajes.$viajeId.tsx` (parámetro numérico
  validado en el cliente; inválido → R5). El título y la miga usan `folio` y
  `cliente_nombre`; el `id` no aparece en ningún texto (product §5: el folio es
  lo que usan cliente y monitoreo). `pantalla-mis-viajes` no crea ruta de
  detalle: muestra los compuestos dentro de `/mis-viajes?viaje=<id>`.
- **Lo que se reusa de `pantalla-inicio` (7), sin duplicar:**
  - `web/src/lib/dominio/estados.ts`: mapa estado → texto, tono e ícono
    (visual-direction §6) para el `ChipEstado` (R7), incluido el tramo
    `cancelado` (R11).
  - `web/src/lib/dominio/viajes.ts`: tramo activo del viaje y
    `diferenciaEnMinutos` (R9–R10).
  - `web/src/lib/dominio/fechas.ts` (ya existe desde `migracion-preparacion`;
    7 le agrega `hoyEnCdmx`, «hace <n> min» y formato `HH:MM`): toda hora
    mostrada (R7, R9–R10, R12).
  - `Esqueleto` y `Vacio` de `web/src/lib/ui/` (R3, R13).
  - `TarjetaViajeDestacado` con su `LineaAvance` (R7): la tarjeta del detalle
    con el folio como texto en vez de enlace (la prop la define 7); la línea
    marca por hito si la hora es real o programada, dicha en texto.
  - `tracto.webp`: la copia a `web/public/` la hace 7; aquí solo se referencia
    con `alt=""`.
  - Configuración de Playwright y helper de axe (`web/e2e/`,
    `web/playwright.config.ts`): esta feature solo agrega su spec (R20).
- **Lo que se reusa de `pantalla-despacho` (8):** `Tabla` de
  `web/src/lib/ui/` (sobre el `table` de shadcn que instala 8) para R9: encabezado
  en `tarjeta`, horas a la derecha con `tabular-nums`, scroll horizontal interno
  en celular.
- **Lo que crea esta feature (R9–R10, R12; lo reusa 10):**
  - `web/src/lib/ui/shadcn/tabs.tsx`: `tabs` generado con el CLI fijado y
    adaptado a tokens (alturas 44 px, foco, radios). Es el único componente de
    shadcn que agrega esta feature (`table`, `skeleton` y `empty` son de 7 y 8).
  - `web/src/lib/ui/Segmentado.tsx` (sobre `tabs`, 44 px, opción activa en
    `fondo` con indicador 3:1, `aria-pressed`, teclado con flechas): el
    segmentado de tramos, sincronizado con `?tramo=n` (deep-link; «Volver» del
    navegador funciona). Con un solo tramo visible no se dibuja.
  - `web/src/lib/ui/TablaProgramadoVsReal.tsx`: la hoja «Programado vs. real»
    (R9–R10): `Segmentado` + `Tabla` + diferencias + `Aviso` informativo con
    las `instrucciones` del tramo cuando no están vacías. Recibe el tramo y el
    rol (o la bandera `ocultarMonitorista`) para R8.
  - `web/src/lib/ui/BitacoraViaje.tsx`: la bitácora en solo lectura (R12): hoja
    con una fila por incidencia (hora, tipo, severidad, fecha, dirección,
    notas), marcada o agrupada por tramo. Sin estados y sin acciones.
- **Sin mapa en v1:** el mapa mini de la captura y el bloque «Ver recorrido»
  no se dibujan (hueco H2): sin posiciones serían un dibujo con datos
  simulados. La tarjeta muestra Cita + estado + último reporte; el mapa llega
  con `mapa-en-vivo` en el mismo sitio, sin mover la tabla ni la bitácora.

## Huecos de API (todo lo que la pantalla necesita y la API de lectura no da)

| # | Dato que falta | Por qué falta | Propuesta: a qué feature va |
|---|---|---|---|
| H1 | Historial del viaje (hora · título · actor · nota; quién, cuándo, antes, después, regla que lo propuso) | `GET /api/v2/viajes/{id}` no trae eventos; `bitacora_eventos` la escribe `migracion-escritura-monitoreo` | A 13 (dueña de `bitacora_eventos`): expone `GET /api/v2/viajes/{id}/eventos` o `GET /api/v2/bitacora?viaje=`; `BitacoraViaje` suma esas filas en el mismo slot (decisión del 2026-12-16) |
| H2 | Velocidad, restante, ETA y mapa | El detalle solo trae `gps_estado` y `gps_timestamp` por tramo; no hay posiciones | A `mapa-en-vivo` (20): con posiciones del proveedor —**dato pendiente antes del despliegue** de esa feature—; v1 muestra cita + último reporte (R7/R19) |
| H3 | Estado de incidencia (abierta / en seguimiento / resuelta) y conteo de abiertas | El detalle trae tipo, severidad, fecha, dirección y notas, sin estado | A 13 (dueña de incidencias): agrega `estado` al detalle; v1 no muestra estados ni «abiertas: N» (R12) |
| H4 | Visibilidad de `operador_monitoreo` para el cliente | El campo existe; es reparto interno | Decidido el 2026-12-16 (R8): se oculta al cliente; sin cambio de API |
| H5 | «Avisar al cliente» / conversación y sus avisos | No hay endpoint de mensajes | A 23; slot reservado, sin botón en v1 |

Nada de lo anterior se inventa en el cliente: sin el dato, la pantalla muestra
el estado neutro de R19, no un valor simulado.

## Archivos afectados

- **Web (presentación):**
  - `web/src/routes/_monitoreo/viajes.$viajeId.tsx` (nueva): `EncabezadoPagina`
    + tarjeta (de 7) + `TablaProgramadoVsReal` + `BitacoraViaje` + slots
    `herramientas` (vacío) y `lateral`. (El nombre con `$viajeId` reemplaza al
    `$folio` que anticipa `feature_list.json`; el folio sigue en el título.)
  - `web/src/lib/ui/Segmentado.tsx` (+ prueba, nuevo): segmentado de tramos.
  - `web/src/lib/ui/TablaProgramadoVsReal.tsx` (+ prueba, nuevo): hoja de R9–R10.
  - `web/src/lib/ui/BitacoraViaje.tsx` (+ prueba, nuevo): bitácora en solo lectura (R12–R13).
  - `web/src/lib/ui/shadcn/tabs.tsx` (nuevo, del CLI fijado, adaptado a tokens).
  - `web/e2e/detalle-viaje.spec.ts` (nuevo, Playwright 1440/390 sobre la config de 7, R20).
- **Docs:** `docs/architecture.md` (ruta y compuestos nuevos, si el mapa de
  rutas lo pide). Sin variables de entorno, sin cambios en `api/`, `db/` ni
  Docker.
- **No toca esta feature (son de 7 y 8):** `estados.ts`, `viajes.ts`,
  `fechas.ts`, `Esqueleto`, `Vacio`, `Tabla`, `TarjetaViajeDestacado`,
  `LineaAvance`, `web/public/tracto.webp`, `web/src/lib/ui/shadcn/` (salvo
  `tabs.tsx`), ni el grupo `_cliente` (es de 10).

## Alternativas descartadas

- **Ruta por folio (`viajes.$folio`):** el folio no es único entre clientes y
  unidades (decidido en `migracion-lectura-viajes`: el detalle va por `id`); la
  URL colisionaría y el 404 mentiría. El folio se busca en el listado (`q`).
- **Ruta de detalle aparte para el cliente:** duplicaría la pantalla por grupo;
  el reparto (10) embebe los compuestos en `/mis-viajes?viaje=<id>` y el rol
  (R8) ajusta lo visible. Una sola pantalla, dos superficies.
- **Crear `estados.ts`/`viajes.ts`/`fechas.ts`/`Tabla`/`Esqueleto` aquí:** ya
  tienen dueño (7 y 8, orden 7 → 8 → 9); duplicarlos partiría el mapeo de
  estados en dos. Se reusan.
- **Pedir `seguimiento` / `despachos` / `kpis` además del detalle:** el detalle
  ya trae tramos e incidencias; el resto son otros recursos con otra semántica
  (y `despacho_id`/catálogo no se muestran en v1). Una sola petición por vista.
- **Derivar la bitácora con actor a partir de reales e incidencias:** inventaría
  el «quién» y la regla que lo propuso; el historial tiene un solo dueño (13).
- **Dibujar ETA, velocidad, restante, mapa o línea con datos simulados:**
  serían cifras del prototipo, no del viaje (visual-direction §7 lo prohíbe).
- **Segmentado con estado local sin `?tramo`:** rompería el deep-link y el
  «Volver» del navegador. La URL manda.
- **Copiar estilos del prototipo o importar de `lib/ui/shadcn/` en la
  pantalla:** lo prohíben visual-direction (tokens) y sistema-de-diseno R37
  (solo `lib/ui` importa de `lib/ui/shadcn/`).
- **Diálogo/toast/interruptor en esta feature:** no hay ninguna acción que los
  pida; llegan con la primera que los use (sistema-de-diseno, fuera de alcance).

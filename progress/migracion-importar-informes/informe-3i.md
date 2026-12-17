# Informe 3i — cinco defectos de Informes (tracker-oc3)

Origen: `encargo-3i-oc3.md` (de `visual-16.md` y la regresión de la
vuelta 3h). `InformesPeriodo.tsx`, `TablaDeInforme.tsx` y sus pruebas
quedaron de esta parte; `ImportarExcel.tsx` no se tocó. Sin commit.
Copias y compilaciones en `/home/pakotako/.cache/tracker-copias/`
(copia web para mutaciones), no en `/tmp`. Prueba roja primero en cada
punto; una mutación por punto en la copia.

## Qué se corrigió

1. **`celda-con-etiqueta` solo bajo 768 px.** La utilidad de
   `tokens.css` ahora envuelve su `::before` en `@media (width < 48rem)`:
   a 1440 y 768 el contenido computado es `none` y la etiqueta ya no se
   repite en cada celda de escritorio. Prueba en Playwright
   (`importar-estados.spec.ts::R9/R30: la etiqueta de las tarjetas solo
   existe bajo 768 px`) leyendo `getComputedStyle(td, "::before").content`
   en los cuatro anchos.
2. **Encabezado y folio a 1440.** Sin `whitespace-nowrap` (el guardián
   R25 de `texto-largo.test.tsx` lo prohíbe también en `tokens.css`): se
   quitó el `wrap-anywhere` heredado de la raíz de la tabla, el folio y
   el económico usan `wrap-break-word` (un valor normal no se parte; uno
   largo sí, dentro de su celda, como en `folio-largo-390.png`) y el
   mínimo general de celda subió de `min-w-24` a `min-w-28` —con 96 px
   el folio `TN-48340` medía más que el contenido y se partía por el
   guion; medido en el navegador (ancho computado), no a ojo—. El
   encabezado «Económico» queda en una línea por la misma vía. Pruebas
   en `TablaDeInformeMovil.test.tsx` (encabezado) y
   `TablaDeInforme.test.tsx` (folio normal/largo).
3. **El vacío correcto en cada momento.** Sin consulta todavía:
   «Elige un periodo y consulta.» sin botón. Con error y sin datos: solo
   el aviso de error (la prueba roja de la vuelta anterior,
   `InformesPeriodoError.test.tsx`, ahora verde). Tras una consulta
   correcta con cero tramos: «No hay tramos para estos filtros.» con su
   botón «Cambiar filtros» (ya existía en la rama con informe). La
   condición quedó en un solo lugar: el vacío sin informe solo se
   muestra sin error, sin permiso y tras haber consultado.
4. **«Volver» según el rol.** El vacío de «No hay informes guardados.»
   enlaza a `/inicio` en monitoreo y a `/mis-viajes` en el portal (antes
   a `/informes`, la misma pantalla). Una prueba por rol en
   `InformesPeriodoHuecos.test.tsx` (monitorista; cliente_lector).
5. **`bloqueadaLocal` eliminada.** La pantalla depende de la prop
   `soloLectura`: el cliente real ya llama `bloquearEscritura` al
   responder `solo_lectura` (`con-clerk.tsx:107`) y la prop se habilita
   sola cuando la fase vuelve a permitir. Se quitaron el estado local,
   `alResponder503` y el `useContext(QueryClientContext)`. Las dos
   pruebas del 503 (guardar y retirar) ahora montan con
   `alResponderSoloLectura` como en la aplicación (el mock aplica la
   misma reacción que el cliente real) y se agregó la vuelta: 503 →
   aviso y botones deshabilitados → la fase responde que ya se puede
   escribir → botones habilitados sin recargar.

## Mutaciones (una por punto, en la copia)

| # | Punto | Qué se rompió en la copia | Prueba que cayó |
|---|---|---|---|
| 1 | `::before` | Quitar la media query de la utilidad | E2E `R9/R30: la etiqueta… solo existe bajo 768 px` a 1440 |
| 2 | Encabezado/folio | Volver a `wrap-anywhere` en folio/económico (quitar `wrap-break-word`) | `TablaDeInformeMovil…::R37: el encabezado no se parte…` y `TablaDeInforme…::R37: el folio lleva ancho mínimo…` |
| 3 | Vacío | Volver al vacío único tras el error y antes de consultar | `InformesPeriodoError…` (2 pruebas) |
| 4 | «Volver» | Enlace fijo a `/informes` | `R32: un cliente… vuelve a Mis viajes…` |
| 5 | Solo lectura pegada | `bloqueadaLocal` que nunca vuelve a `false` | `R31: la vuelta de solo lectura…` |

## Capturas (todas abiertas a 1440 y 390, con su hora)

Regeneradas con Playwright el 2026-12-17 entre 04:43:03 y 04:44:00 (segunda
corrida, tras el ajuste R25 del punto 2; las de 1440/390 clave se abrieron
de nuevo: `informes-1440.png`, `informes-390.png`, `kpis-1440.png` y
`folio-largo-390.png`) (`E2E_PUERTO=4186`; no había otra corrida en
este worktree):

| Captura (hora) | Qué se ve |
|---|---|
| `importar-1440.png` (04:43:17), `importar-390.png` (04:43:46) | Flujo de importación completo y legible; a 390 todo se apila y el toast no tapa acciones al terminar la transición. |
| `importar-errores-1440.png` (04:43:21), `importar-errores-390.png` (04:43:51) | Diagnóstico por fila en texto claro; botón de diagnósticos y confirmar deshabilitado con su motivo. |
| `importar-sin-filas-1440.png` (04:43:03), `importar-sin-filas-390.png` (04:43:29) | «No hay tramos nuevos por importar.» con «Ver viajes»; conteos en cero. |
| `importar-sin-permiso-1440.png` (04:43:11), `importar-sin-permiso-390.png` (04:43:37) | «Sin permiso — No tienes permiso para esta acción. Volver a Inicio». |
| `importar-confirmar-1440.png` (04:43:13), `importar-confirmar-390.png` (04:43:40) | Diálogo con cliente, hoja y conteos («Tramos nuevos: 2. Omitidos: 1.»), Cancelar y Confirmar a la vista. |
| `informes-1440.png` (04:43:22) | Encabezados en una línea («Económico» entero), folio `TN-48340` en una línea, barra «En curso» en negro y «A tiempo» en verde. |
| `informes-390.png` (04:43:57) | Tarjetas: folio y económico de título, cada valor con su etiqueta a la derecha; nada aplastado ni cortado. |
| `kpis-1440.png` (04:43:24), `kpis-390.png` (04:43:59) | La tabla de KPIs a 1440 con folio en una línea; a 390, tarjetas con folio/económico de título y «Escribe un título para guardar» junto al campo. |
| `informes-sin-guardados-1440.png` (04:43:05), `informes-sin-guardados-390.png` (04:43:31) | «Elige un periodo y consulta.» arriba y «No hay informes guardados.» con su botón «Volver» abajo. |
| `informes-cargando-1440.png` (04:43:06), `informes-cargando-390.png` (04:43:32) | Esqueleto en el área del detalle con la página en pausa (`aria-busy`); «Consultar» en carga. |
| `informes-error-red-1440.png` (04:43:09), `informes-error-red-390.png` (04:43:35) | Aviso «La base no está disponible.» con «Reintentar» y **sin** el texto de vacío debajo. |
| `mis-informes-1440.png` (04:43:25), `mis-informes-390.png` (04:44:00) | Portal del cliente: solo «Ver copia» y «PDF», como pide la proyección. |
| `folio-largo-390.png` (04:43:59) | El folio de 40 caracteres se parte dentro del título de su tarjeta, completo y legible. |

Al correr Playwright no se alteró ninguna captura de otra feature
(`git status` sin PNG fuera de esta carpeta).

## Resultados

- `pnpm --dir web test`: **1058 pasan, ninguna falla** (103 archivos).
  La roja deliberada de `InformesPeriodoError` quedó verde con el
  arreglo del punto 3, y los defectos conocidos de
  `InformesPeriodoHuecos` R31/R32 quedaron verdes con los puntos 4 y 5.
  Incluye el guardián R25 (`texto-largo.test.tsx`) tras mover el
  mecanismo del punto 2 a `wrap-break-word` + `min-w-28`.
- `typecheck` y `lint` limpios; `build` en verde (bundle principal
  456.70 kB sin comprimir).
- Playwright (`importar-informes.spec.ts` + `importar-estados.spec.ts`
  en 1440 y 390): 33 pasan, 3 se omiten por diseño, con las capturas de
  esta carpeta regeneradas en la segunda corrida (04:43–04:44) y sin
  tocar ninguna PNG de otra feature. La corrida completa de la feature
  (`./init.sh`) no se re-ejecutó en esta vuelta.

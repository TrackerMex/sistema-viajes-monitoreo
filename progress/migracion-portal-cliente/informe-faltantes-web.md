# Informe — Pruebas de la web que faltan en la 15 (R51–R54, R56–R58, R60–R63, R65–R67)

Fecha: 2026-12-16. Worktree: `.claude/worktrees/portal-15`. Encargo: `encargo-faltantes-web.md`
(puntos 12 a 24 de `informe-trazabilidad.md`). Sin commits. Solo se tocaron archivos de prueba
de la web; **no hizo falta corregir código de producción** (ver «Errores encontrados»). No se
tocaron `api/`, `db/`, `legacy/` ni `specs/migracion-portal-cliente/traceability.md`.

Método: cada prueba nueva se rompió a propósito en una copia del árbol dentro de la carpeta
temporal (`/tmp/opencode/portal15-mut/`, con `node_modules` enlazado al original), se corrió
contra esa copia y se restauró el archivo desde el original: **47 corridas de mutación, todas
en rojo**, incluidas las de navegador (foco/`Esc` de R60, miga de R51, geometría de R51/R63).
Tres mutaciones no mordieron a la primera porque la aserción era más débil que el requisito
(la ayuda de asignación solo se afirmaba en positivo, la espera de 300 ms no vaciaba las
promesas antes de afirmar y el tope de 20 se rompía en el guard al agregar y no en el botón);
las tres aserciones se reforzaron y volvieron a morder.

## Tabla requisito → prueba (`archivo::nombre`)

| Requisito | Prueba nueva o reforzada |
|---|---|
| R51 | `web/e2e/planificar.spec.ts::R51: con un cliente la miga es su nombre y no hay selector «Cliente»`; `web/e2e/planificar.spec.ts::R51: con varios clientes la miga es «PORTAL DEL CLIENTE» y hay selector «Cliente»`; `web/e2e/planificar.spec.ts::R51 R52 R53 R56 R63 R64: estructura de la captura 14, axe completo, 44 px y capturas` (reforzada: el resumen a la derecha desde 1024 px y debajo en celular, con geometría medida, no solo capturas) |
| R52 | `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R52: elegir otro operador muestra la ayuda de asignación a la unidad` (reforzada: sin ayuda con el operador asignado); `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R52: sin unidades ni operadores del cliente, el campo lo dice y enlaza a Unidades`; `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R52: con un solo cliente no hay selector «Cliente» en Datos generales` |
| R53 | `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R53: la casilla de regreso muestra su horario, la fecha se propone desde el horario anterior y hay tope de 20` (casilla con su fecha y hora, propuesta «Fecha de inicio» → salida y salida → cita, y «Agregar tramo» deshabilitado en 20) |
| R54 | `web/src/routes/_cliente/-planificar/BuscadorRutaFrecuente.test.tsx::R54: consulta tras 300 ms desde la última tecla, ni a los 299 ms` (con el reinicio entre teclas y el texto «No hay rutas guardadas que coincidan. Escribe la ruta a mano.»); `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R54: sin rutas que coincidan, el buscador dice que se escribe la ruta a mano` |
| R56 | `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R56: el empalme en vivo por operador nombra al operador y a su viaje`; `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R56: el empalme con ocupación estimada dice que ocupa el día completo`; `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R56: el resumen muestra folio, unidad, operador y cada tramo con su ruta y horarios`; `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R56: el cambio de cada validación se anuncia con aria-live`; `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R56: la disponibilidad se consulta a los 400 ms del último cambio, ni a los 399 ms` |
| R57 | `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R57: al enviar con errores propios, el foco va al primer campo con error` |
| R58 | `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R58: si la fase se apaga al enviar, el 503 se ve junto al botón y no se pierde lo capturado`; `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R58: si el permiso se pierde al enviar, el 403 se ve junto al botón y se conserva lo capturado` |
| R60 | `web/e2e/planificar.spec.ts::R60: Esc equivale a «Seguir capturando» y el foco empieza en ese botón` (foco real y `Esc` en navegador, como pide el encargo) |
| R61 | `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R61: al duplicar se precarga cada campo: tramos, regreso e instrucciones` (ruta, origen, lugar de carga, destino, instrucciones y regreso, tramo a tramo) |
| R62 | `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R62: el folio solo es editable si todos los tramos se pueden editar`; `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R62: al cambiar el día con el formulario abierto, el 409 se explica y al recargar vuelve el viaje guardado`; `web/src/lib/ui/misViajes.test.tsx::R62: con un tramo corregible hoy, «Corregir programación» aparece y apunta al modo corregir` |
| R63 | `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx::R63: textos largos de ruta e instrucciones se conservan completos en el resumen`; `web/e2e/planificar.spec.ts::R63: a 390 px los textos largos se parten sin desbordar ni truncarse en el resumen`; más la geometría de apilado en la prueba de estructura de R51 |
| R65 | `web/src/lib/ui/portal/PantallaUnidades.test.tsx::R65: al cargar se ve el Esqueleto de unidades y de operadores`; `web/src/lib/ui/portal/PantallaUnidades.test.tsx::R65: con más de un cliente, el selector «Cliente» cambia las unidades mostradas`; `web/src/lib/ui/portal/PantallaUnidades.test.tsx::R65: si la carga inicial falla, el Aviso ofrece «Reintentar» y al pulsar recarga` |
| R66 | `web/src/lib/ui/portal/PantallaUnidades.test.tsx::R66: guardar una unidad muestra el Toast «Unidad 101 guardada»`; `web/src/lib/ui/portal/PantallaUnidades.test.tsx::R66: dar de baja a un operador muestra el Toast «Operador Juan Pérez dado de baja»`; `web/src/lib/ui/portal/PantallaContactos.test.tsx::R66: guardar un contacto muestra el Toast «Contacto María Salas guardado»` |
| R67 | `web/src/lib/ui/portal/PantallaContactos.test.tsx::R67: al cargar se ve el Esqueleto «Cargando contactos»`; `web/src/lib/ui/portal/PantallaContactos.test.tsx::R67: sin contactos, el Vacio invita a agregar el primero`; `web/src/lib/ui/portal/PantallaContactos.test.tsx::R67: un error al recargar conserva la tabla y ofrece Reintentar`; `web/src/lib/ui/portal/PantallaContactos.test.tsx::R67: con más de un cliente, el selector «Cliente» cambia los contactos mostrados`; `web/src/lib/ui/portal/PantallaContactos.test.tsx::R67: el diálogo ofrece las opciones del PHP de área, prioridad y acciones` (listas exactas: áreas, Crítica/Relevante/Ordinaria y las tres acciones); `web/src/lib/ui/portal/PantallaContactos.test.tsx::R67: si la carga inicial falla, el Aviso ofrece «Reintentar» y al pulsar recarga` |

Además se reforzó la prueba preexistente de estructura de `/planificar` con la geometría del
resumen (arriba, R51).

## Errores encontrados

**Ninguno en el código de producción.** Las primeras corridas en rojo fueron errores míos de
prueba, no de la web, y quedaron corregidos en las pruebas:

1. **R52 (campo sin unidades):** el arnés monta el formulario sin `RouterProvider` y el aviso
   del campo vacío usa `EnlaceBoton` (un `Link` de TanStack), que revienta sin router:
   `useRouter must be used inside a <RouterProvider>`. En la app real sí hay router, así
   que no es un error de la pantalla. La prueba ahora dibuja «Datos generales» dentro de un
   router mínimo con memoria (con la ruta `/unidades`), que es justo la rama de R52.
2. **R53 (fecha propuesta):** supuse que cambiar «Fecha de inicio» movía siempre la salida de
   patio, pero al montar las fechas vienen propuestas con hoy y la propuesta solo actúa
   cuando el campo destino está vacío (`FormularioViaje.tsx`, `alCambiarFechaInicio` /
   `alCambiarHorario`). La prueba ahora vacía el campo antes de provocar la propuesta, y cada
   subparte tiene su mutación en rojo.
3. **`typecheck`:** dos llamadas `findByText(texto, { timeout })` de las pruebas de R56 ponían
   el timeout en la posición de opciones de texto (TS2769); corregidas a
   `findByText(texto, undefined, { timeout })`. Sin esto, esas pruebas se fiaban del timeout
   por defecto de 1000 ms en vez de los 4000 escritos.
4. **Archivo restaurado:** al crear la prueba de tiempos sobrescribí por error
   `BuscadorRutaFrecuente.test.tsx`, que ya tenía las pruebas de REV-H/8. Lo reconstruí
   fusionando aquellas (intactas, al final 3/3 en verde) con la prueba nueva de los 300 ms;
   el diff contra HEAD queda solo aditivo en ese archivo.

## Resultados reales

- `pnpm --dir web test` de las pantallas del portal (`FormularioViaje`, `BuscadorRutaFrecuente`,
  `misViajes`, `PantallaUnidades`, `PantallaContactos`, `salida-del-build`) → **141 passed**
  (incluye `src/salida-del-build.test.ts`: 8 passed). Una primera corrida combinada dio un
  fallo intermitente bajo carga paralela; las dos corridas completas siguientes dieron verde
  y `salida-del-build` aislada también.
- `pnpm --dir web test` de `planificar.test.tsx` y `envio.test.ts` → **8 passed**.
- `E2E_PUERTO=4178 pnpm --dir web test:e2e e2e/planificar.spec.ts e2e/portal-catalogos.spec.ts`
  → **37 passed, 27 skipped** (los saltados son los gated por ancho).
- `pnpm --dir web typecheck` → limpio. `pnpm --dir web lint` → limpio.
  `bash scripts/format` sobre los seis archivos tocados → aplicado.
- Mutaciones en la copia temporal: **47 corridas en rojo** (unidades, las de tiempos de
  300/400 ms y las cinco de navegador, incluida la geometría del resumen), cada una bajando
  exactamente la aserción que dice romper.
- Archivos tocados (solo pruebas): `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx`,
  `web/src/routes/_cliente/-planificar/BuscadorRutaFrecuente.test.tsx`,
  `web/src/lib/ui/misViajes.test.tsx`, `web/src/lib/ui/portal/PantallaUnidades.test.tsx`,
  `web/src/lib/ui/portal/PantallaContactos.test.tsx` y `web/e2e/planificar.spec.ts`.

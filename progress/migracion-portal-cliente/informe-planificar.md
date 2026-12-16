# Informe — Parte C · Pantalla «Planificar viaje» (15)

Fecha: 2026-12-16. Worktree: `.claude/worktrees/portal-15`. Sin commits (regla del encargo).

## Estado frente al encargo

- El paso 3 del encargo pide esperar `contrato-listo.md` de la parte A. **Ese archivo no existe todavía** (revisado al cierre; tampoco está `api/tests/fixtures/programacion/casos.json`). Se implementó todo —incluido el envío— contra las formas que fijan la spec (requirements R11/R23/R25/R28–R31/R36 y design §2), usando el adaptador existente `api(ruta, init)` de `lib/auth/api.ts`. Cuando A publique el contrato hay que confirmar esos nombres y pasar a las llamadas tipadas de `tipos.ts` (archivo de A; no se tocó).
- Nombres supuestos del cuerpo, a confirmar con el OpenAPI: `descarga_programada` y `regreso_origen_programado` en los tramos; `POST /viajes/{id}/tramos` con el tramo suelto como cuerpo; `PATCH /viajes/{id}` con `{ folio?, tramos: [{ id, …soloCambios }] }`; `GET /unidades?cliente=`, `GET /operadores?cliente=`, `GET /rutas-frecuentes?cliente=&q=&limite=`, `POST /rutas-frecuentes/ocultar`, `GET /empalmes?unidad=&operador=&inicio=&fin=&excluir_viaje=` y `dia_captura`/`version` en el detalle del viaje.

## Archivos creados

- `web/src/lib/dominio/programacion.ts` — esquema Zod + validador puro (R12–R16): obligatorios, orden estricto, tramos encadenados, regreso, fecha pasada solo donde aplica, límites; mover horarios por días (duplicar).
- `web/src/lib/dominio/programacion.test.ts` — casos espejo de `domain/horarios.rs` mientras no existe `casos.json` de la parte A.
- `web/src/routes/_cliente/-planificar/FormularioViaje.tsx` — TanStack Form: modos crear/duplicar/agregar-tramo/corregir, envío con `Idempotency-Key` por huella (reintento de red la reusa), mapa de errores del servidor (R58), empalmes en vivo con debounce de 400 ms por clave de consulta (R56) y diálogo de salida (R60, en el envoltorio `FormularioViaje` con `useBlocker`; el interno se prueba sin router).
- `web/src/routes/_cliente/-planificar/DatosGenerales.tsx` (R52), `TarjetaTramo.tsx` (R53), `BuscadorRutaFrecuente.tsx` (R54, espera de 300 ms, «Ocultar la ruta …» de 44 × 44), `ResumenViaje.tsx` (R56, `aria-live` en validaciones).
- `web/src/routes/_cliente/-planificar/envio.ts` — payloads, `cuerpoCorregir` solo-cambios, `datosDesdeViaje` y `matrizDeCorreccion` (R61/R62).
- `web/src/routes/_cliente/-planificar/apiPlanificar.ts` — lecturas/ocultar sobre `api(ruta, init)`.
- `web/src/routes/_cliente/-planificar/*test.tsx` — pruebas de componente, de envío y de ruta por rol.
- `web/src/routes/_cliente/planificar.tsx` — ruta delgada: búsqueda validada a mano, `useFase()`, precarga del viaje y estado sin permiso del lector sin montar consultas (R42/R50/R51).
- `web/e2e/planificar.spec.ts` — Playwright a 1440/1024/768/390, axe completo, controles ≥ 44 px, `min` de fecha en CDMX con el navegador en UTC, y capturas.
- `progress/migracion-portal-cliente/planificar-{1440,1024,768,390}.png` — capturas (la de 390 va desplazada al resumen a propósito: muestra el apilado R63).

## Archivos modificados

- `web/package.json` + `pnpm-lock.yaml` — solo `@tanstack/react-form@1.33.6` y `zod@4.6.7` exactas (encargo, paso 1).
- `web/src/lib/dominio/fechas.ts` — `aRfc3339`/`desplazamientoCdmx` con `Intl` (`longOffset`) por fecha, `partesEnCdmx`, `sumarDias`, `diferenciaDias`, `esFechaValida`; «hoy» sigue saliendo de CDMX.
- `web/src/lib/ui/Campo.tsx` — tipo `multilinea` (textarea con los tokens de `Input`); `error`/`ayuda` admiten `undefined` explícito y la hora puede ocultar su etiqueta (lo usa el grupo fecha+hora de cada horario).
- `web/src/lib/navegacion.ts` — `destinosDeCliente(esEditor)` con «Planificar viaje» (`CalendarPlus`), «Unidades» (`Truck`) y «Contactos» (`Contact`) solo para el editor (R50). Ver «Lo que falta»: el marco aún no lo usa.
- `web/src/routes/_cliente/mis-viajes.tsx` — acción «Planificar viaje» en el encabezado y, en el viaje seleccionado del editor, «Duplicar viaje», «Agregar tramo» y «Corregir programación» (solo si algún tramo es corregible hoy, R61/R62).
- `web/src/routeTree.gen.ts` — regenerado por el plugin de Vite al compilar (incluye también las rutas de la parte D, en curso en el mismo worktree).
- `progress/current.md` — nota de la parte C.

### Pruebas aprobadas actualizadas (motivo: R50/R61/R62, entregables de la spec)

- `web/src/lib/ui/misViajes.test.tsx` y `web/e2e/mis-viajes.spec.ts`: afirmaban que no existe «Planificar viaje»; ahora afirman su presencia solo para `cliente_editor` (y `Duplicar viaje`/`Agregar tramo` en el seleccionado). Son las pruebas de la pantalla cuyo archivo sí es de la parte C.

## Requisitos y su prueba

| R | Prueba (`archivo::test`) |
|---|---|
| R42 | `planificar.test.tsx::R51/R42 cliente_editor ve … con la escritura encendida`; `FormularioViaje.test.tsx::R59` |
| R50 | `planificar.test.tsx::R50 cliente_lector ve «Sin permiso»…`; `FormularioViaje.test.tsx` (sin permiso no aplica: la ruta no monta el formulario); `misViajes.test.tsx` actualizado; e2e `R50: cliente_lector…` y `R50 R61: Mis viajes ofrece…` |
| R51 | `FormularioViaje.test.tsx::R51/R52/R53 muestra datos generales…`; e2e estructura |
| R52 | mismo; `R52: al elegir la unidad se toma su operador asignado`; `programacion.test.ts` (R12 en el esquema) |
| R53 | `R51/R52/R53 muestra…`; `R53: Agregar tramo suma…`; `Campo.test.tsx::R53 Campo multilínea` (2) |
| R54 | `FormularioViaje.test.tsx::R54 al escribir busca rutas, al elegir llena el tramo…` (300 ms reales) |
| R55 | `programacion.test.ts` (8 casos R12–R16 + Zod); `FormularioViaje.test.tsx::R55 la cita igual…` |
| R56 | `FormularioViaje.test.tsx::R56 con un empalme en vivo…`; `ResumenViaje` en la prueba de estructura |
| R57 | `FormularioViaje.test.tsx::R57 con errores no envía…`, `::R57 un formulario válido manda POST…`, `::R57/R58 al reintentar… se reusa la Idempotency-Key…`; e2e `R57: enviar un viaje válido…` |
| R58 | `::R58 el 409 de empalme…`; en código, `tratarErrorDeEnvio` (folio_repetido→Folio, 400→campo nombrado, 409/404→`Aviso` con «Volver a cargar», red/5xx→«Reintentar», 503 `solo_lectura`→refresca fase e invalida el portal) |
| R59 | `FormularioViaje.test.tsx::R59 sin escritura nativa…` |
| R60 | e2e `R60: salir con cambios sin enviar pregunta con el diálogo` (Esc/cerrar = seguir: `blocker.reset` en `FormularioViaje`) |
| R61 | `envio.test.ts::R61`; `FormularioViaje.test.tsx::R61 avisa la copia… y al mover la fecha…`; e2e `R50 R61` |
| R62 | `envio.test.ts::R62 matriz…` y `::R62 cuerpo de corrección solo con lo que cambió` (2); `FormularioViaje.test.tsx::R62 al agregar…` y `::R62 al corregir…` |
| R63 | e2e a 390 px (apilado formulario→resumen, sin desbordamiento, 44 px) |
| R64 | e2e `R51…R64` a 1440 y 390 (y 1024/768) contra la captura 14, sin «Vista cliente»/«Guardar borrador»/«Carretera»/«Distancia»; capturas en `progress/migracion-portal-cliente/` |

R12–R16 quedan probados en `programacion.test.ts` (mismo resultado que Rust en los casos espejo). Cuando la parte A cree `api/tests/fixtures/programacion/casos.json`, hay que correr esos casos contra `validarProgramacion`/`esquemaProgramacion` y ajustar el formato de entrada si el archivo trae otra forma.

## Comandos corridos (resultado real)

- `pnpm --dir web add @tanstack/react-form@1.33.6 zod@4.6.7` → OK (4 paquetes).
- TDD paso 1: `pnpm --dir web test fechas/programacion/Campo` → rojo inicial (6 fallos) y verde tras implementar: **43 passed**.
- `pnpm --dir web test src/routes/_cliente/-planificar/envio.test.ts` → **5 passed**.
- `pnpm --dir web test src/routes/_cliente/-planificar/FormularioViaje.test.tsx …` (con `fechas`, `programacion`, `Campo`, `envio`, `misViajes`) → **95 passed**; tras el último ajuste de tipos, la tanda de la parte C: **100 passed** (8 archivos).
- `pnpm --dir web test src/routes/_cliente/-planificar/planificar.test.tsx` → **2 passed** (lector sin consultas de catálogo; editor con encabezado).
- `bash scripts/format <mis archivos>` y `--check` → «OK formato al día».
- `pnpm --dir web lint` → limpio. `pnpm --dir web typecheck` → limpio (exit 0). `bash scripts/stack-check` → sin avisos.
- `pnpm --dir web test src/styles/valores-sueltos.test.ts …limites-shadcn/tokens` → **15 passed** (tras cambiar un `mt-0.5` fuera de escala por `mt-1`).
- `E2E_PUERTO=4176 pnpm --dir web test:e2e e2e/planificar.spec.ts` → **11 passed, 9 skipped** (los de flujo completo corren solo a 1440 por diseño). Capturas generadas en los 4 anchos.
- Regresión vecina: `e2e/mis-viajes.spec.ts --project=1440` → **4 passed** tras actualizar su aserción (ver arriba).
- No se corrió `./init.sh` completo: la parte A/B/D siguen en el mismo worktree y la suite completa la corre quien integra (encargo común).

## Decisiones y límites a revisar

- **R50 en el riel/barra:** resuelto en la sección «Menú por rol» de abajo (el encargo-marco autorizó tocar `marco.tsx` y `_cliente.tsx`).
- **Axe completo:** hay una violación preexistente ajena (`label-content-name-mismatch` en el botón «Menú de la cuenta» del marco, iniciales visibles contra nombre accesible). La prueba e2e la excluye **solo ese nodo** con comentario; dueña: la feature del marco.
- **R56, texto extra:** con horarios incompletos la validación dice «Faltan horarios por capturar en el tramo N» (la spec solo enumera en orden/fuera de orden). «Unidad y operador disponibles» se muestra también sin datos suficientes para consultar (tercer estado de la enumeración).
- **Corregir:** «Quitar tramo» no se ofrece en ese modo (el `PATCH` no borra tramos; quitarlo del formulario no cambiaría nada en el servidor). El folio se exige en el envío aunque el esquema por tramos no lo incluye (chequeo manual en `intentarEnviar`).
- **Duplicar sin `operador_id` en el detalle:** se resuelve desde la unidad precargada y, si no, por nombre contra el catálogo.
- **Medianoche (R62):** el «hoy» de la matriz sale de `hoyEnCdmx(new Date())` en cada render de la ruta; si la pestaña queda abierta sin re-render tras medianoche, el 409 del servidor manda «Volver a cargar» y la pantalla se recarga.
- **`trato` de errores 400 del servidor:** se extrae el campo de «Revisa «…»» del mensaje; si el contrato de A nombra distinto, hay que ajustar `claveDesdeCampoApi`.

## Menú por rol

Encargo `encargo-marco.md` (2026-12-16): cablear el rol en el marco (R50), corregir los destinos del lector (R65/R67) y comprobar la barra inferior a 390 px (R63). Sin mover archivos de `-planificar/` y sin tocar procesos ajenos.

### Cambios

- `web/src/routes/_cliente.tsx`: pasa `esEditor={sesion.rol === "cliente_editor"}` al marco.
- `web/src/lib/auth/marco.tsx` (cambio mínimo, por la campana de la 12): nueva prop opcional `esEditor` en `PropsDeMarco` y la rama de cliente usa `destinosDeCliente(esEditor)` en vez de `DESTINOS_DE_CLIENTE`. Monitoreo no cambia (la prop tiene default `false` y esa rama no la lee).
- `web/src/lib/navegacion.ts`: `destinosDeCliente(false)` ya no devuelve solo Mis viajes/Mis solicitudes; el lector ve **Mis viajes, Mis solicitudes, Unidades y Contactos** (modo consulta, R65/R67) y **nunca** «Planificar viaje». El editor ve los cinco, con «Planificar viaje» tras Mis viajes. `DESTINOS_DE_CLIENTE` se conserva exportado para compatibilidad.
- Pruebas actualizadas por el nuevo menú: `web/src/lib/auth/pantallas-existentes.test.tsx` (lista de destinos del lector del layout R33) y `web/src/lib/ui/misViajes.test.tsx` (el editor ahora tiene dos enlaces «Planificar viaje»: navegación y encabezado); `.first()` en los selectores e2e de `planificar.spec.ts` y `mis-viajes.spec.ts` por el mismo motivo.

### Pruebas (TDD: rojo → verde)

| R | Prueba (`archivo::nombre`) | Resultado |
|---|---|---|
| R50 | `web/src/lib/navegacion.test.ts::R50 cliente_lector ve Mis viajes, Mis solicitudes, Unidades y Contactos, sin Planificar viaje` | rojo inicial (faltaban Unidades/Contactos) → verde |
| R50 | `web/src/lib/navegacion.test.ts::R50 cliente_editor ve además Planificar viaje, en este orden` | verde |
| R50/R65/R67 | `web/src/routes/_cliente/-planificar/planificar.test.tsx::R50 cliente_lector ve «Sin permiso»…` (navegación con Unidades/Contactos, sin Planificar en ningún lado) y `::R51/R42 cliente_editor ve el encabezado…` (navegación con Planificar/Unidades/Contactos) | rojo inicial (el marco no recibía el rol) → verde |
| R50/R63 | `web/e2e/planificar.spec.ts::R50 a 390 px la barra inferior de cliente_editor cabe con sus destinos y el menú de la cuenta` y la gemela de `cliente_lector` | verde a 390 px |

Comandos corridos, con su resultado real:

- `pnpm --dir web test src/lib/navegacion.test.ts src/routes/_cliente/-planificar/planificar.test.tsx` → rojo: 3 fallos (los dos roles en la app montada y la lista del lector); tras el cambio, **4 passed**.
- `pnpm --dir web test src/lib/navegacion.test.ts …/planificar.test.tsx src/lib/auth/pantallas-existentes.test.tsx src/lib/ui/misViajes.test.tsx src/lib/auth/grupos.test.tsx src/lib/auth/inicio-por-rol.test.tsx src/lib/ui/MarcoApp.test.tsx` → **71 passed** (7 archivos). En una corrida previa en paralelo, `grupos` e `inicio-por-rol` fallaron por tiempos de búsqueda y pasaron en esta tanda; no dependen de este cambio.
- `pnpm --dir web lint` → limpio. `pnpm --dir web typecheck` → sin errores en los archivos de este encargo; queda **un error ajeno** en `web/src/routes/_cliente/-planificar/revision-web-repro.test.tsx:267` (archivo del agente revisor, en curso; no se tocó).
- `bash scripts/format <archivos de este encargo>` → aplicado.
- `E2E_PUERTO=4176 pnpm --dir web test:e2e e2e/planificar.spec.ts --project=390` → las dos pruebas nuevas de la barra **pasaron** (editor: 5 destinos + Menú de la cuenta; lector: 4 + cuenta; cada objetivo ≥ 44 × 44 px, dentro de los 390 px, sin desbordamiento horizontal y sin botón «Más» porque el marco muestra «Más» solo con más de 5). En esa misma corrida, la prueba preexistente del lector falló al cerrar el contexto por un artefacto `.trace` borrado en paralelo (otro agente corría e2e a la vez en el mismo `test-results/`); al repetirla sola **pasó**. Un primer intento ni siquiera arrancó: el Vite e2e del agente revisor (puerto 4178) tenía el lock del proyecto; se esperó a que terminara sin tocar su proceso.
- `E2E_PUERTO=4176 pnpm --dir web test:e2e e2e/mis-viajes.spec.ts --project=1440` → **4 passed** (con el selector `.first()`).
- `E2E_PUERTO=4176 pnpm --dir web test:e2e e2e/planificar.spec.ts --project=1440 -g "Mis viajes ofrece Planificar"` → **1 passed**.

### Contrato de la API (punto 4 del encargo)

Sigue **sin existir** `progress/migracion-portal-cliente/contrato-listo.md` ni `api/tests/fixtures/programacion/casos.json` (revisado al cierre de esta sección; la parte A sí dejó ya su migración `0015`, pero no el aviso). Por tanto `-planificar/` se queda como estaba: llamadas sueltas por `api(ruta, init)` contra las formas de la spec, y los casos de `casos.json` quedan pendientes de correr cuando A los publique. Queda anotado para quien integre.

## Correcciones

Encargo `encargo-correcciones-c.md` sobre `revision-web.md` (hallazgos 1, 3, 5–12; el 2 y el 13 no se corrigen por instrucción expresa). Causa común de 1/3/5/6: ahora hay **una sola** validación —`validarProgramacion(datos, hoy, opcionesValidacion)` en `web/src/lib/dominio/programacion.ts`, con `indices`, `vecinos`, `camposGenerales` e `instantesOriginales`— y la comparten el esquema de Zod, los errores visibles y el portón de `procesar` (envío y «Reintentar»); con errores no sale ninguna petición. Cada hallazgo tuvo su prueba roja primero (15 casos nuevos en rojo: 41 verdes previos intactos).

- **1 (Alta, R55/R57/R23/R62):** `intentarEnviar` ya no llama `form.handleSubmit()` antes de mirar los errores: calcula la única validación y, si hay errores, avisa cuántos, lleva el foco al primer campo inválido y no envía; el folio en corregir entra en esa misma validación (`camposGenerales: ["folio"]` solo si es editable, y el campo quedó habilitado en ese caso en `DatosGenerales`). Prueba: `FormularioViaje.test.tsx::REV-C/1` (agregar con cadena R14 rota: sin POST) y `::REV-D/1` (corregir con folio vacío y todos los tramos editables: sin PATCH).
- **3 (R57/R58):** «Reintentar» pasa por el mismo portón de `procesar`; si el dato corregido tras el fallo quedó inválido, no sale la segunda petición y se muestra el aviso de errores. Prueba: `FormularioViaje.test.tsx::REV-E/3` (1 solo POST tras borrar el folio y reintentar).
- **5 (R16/R27/R55):** desaparecen las dos copias de «revisar contra hoy»; la única compara el instante capturado contra `instantesOriginales` (la descarga guardada sin cambiar no se revisa, y ya no hay lectura de `descarga_programada` sobre el formulario). Pruebas: `programacion.test.ts::R16/REV-K …` (sin cambio no hay error; cambiada a otra hora pasada, sí) y `FormularioViaje.test.tsx::REV-K/5` (corregir solo la ruta de un tramo con descarga de ayer manda el PATCH, sin `TypeError`).
- **6 (R14/R27):** los tramos no editables (no cancelados) cuentan como vecinos en la cadena: `validarProgramacion` recorre el contexto `indices ∪ vecinos` y apunta el error solo en el tramo validado; en agregar-tramo el vecino es el último tramo no cancelado. Prueba: `programacion.test.ts::R14/REV-A el tramo no editable cuenta como vecino (R27)`.
- **7 (R56):** mientras la captura no coincida con los parámetros confirmados (debounce de 400 ms o consulta en vuelo), la validación muestra «Comprobando disponibilidad…» y nunca el resultado anterior. Prueba: `FormularioViaje.test.tsx::REV-G/7 …` (al cambiar la descarga, «Unidad y operador disponibles» desaparece al instante).
- **8 (R54/R52):** en el buscador, si el texto aún no coincide con la búsqueda confirmada (300 ms) la lista entra en «Buscando rutas…» en vez de ofrecer el resultado anterior; al cambiar `clienteId` se reinician texto, búsqueda confirmada, lista abierta y rutas ocultas. Pruebas: `BuscadorRutaFrecuente.test.tsx::R54 al teclear otra búsqueda…` y `::R52/REV-H al cambiar de cliente se limpia el texto y las rutas ocultas`.
- **9 (R30/R42/R59):** con la escritura apagada, «Ocultar la ruta …» queda deshabilitado (la búsqueda, que es lectura, sigue disponible) y el buscador muestra el texto de R59. Prueba: `FormularioViaje.test.tsx::REV-I/9 …` (botón deshabilitado, texto visible, cero POST de ocultar).
- **10 (R56):** sin datos para consultar, «Validaciones» ya no afirma disponibilidad: dice qué falta («Falta la unidad, el operador y los horarios completos para comprobar la disponibilidad.», según el caso) y sin palomita de éxito. Prueba: `FormularioViaje.test.tsx::REV-J/10 …`; «Unidad y operador disponibles» quedó solo para la consulta confirmada sin empalmes.
- **11 (R13/R55):** la hora válida es de 00:00 a 23:59 (`esHoraValida` en `fechas.ts`, usada por `aRfc3339` y por `completo` en `programacion.ts`); `24:00`/`99:99` no arman instante ni pasan como horario completo. Pruebas: `fechas.test.ts::R55/REV-B una hora fuera de 00:00–23:59 no arma un instante válido` y `programacion.test.ts::R55/REV-B una hora fuera de rango…`.
- **12 (R9):** `If-Match` usa el mismo armado que `entreComillas` de la parte D (conserva las comillas si la versión ya viene citada). Prueba: `FormularioViaje.test.tsx::REV-F/12 …` (versión `'"v7"'` → cabecera `"v7"`). **Pedido a la parte D (cumplido):** `entreComillas` no estaba exportada en `web/src/lib/api/portal.tsx` (era local, línea 48) y se replicó el algoritmo exacto en `FormularioViaje.tsx`. La parte D ya la exporta (verificado en el código) y la parte C la importa de `lib/api/portal.tsx`, con la réplica local borrada; la misma prueba `REV-F/12` sigue en verde sobre la función compartida. Resultado real al hacer el cambio: `pnpm --dir web test src/routes/_cliente/-planificar` → **31 passed** (4 archivos; una primera corrida bajo carga paralela tuvo 1 fallo por tiempo de espera y la repetición inmediata pasó completa), `pnpm --dir web typecheck` → sin errores, `pnpm --dir web lint` → limpio y formato de `FormularioViaje.tsx` aplicado («OK formato al día»).

Resultados reales de la verificación (2026-12-16, tras las correcciones):

- Rojo inicial por hallazgo: **15 casos nuevos en rojo** y los 41 previos en verde (`programacion`, `fechas`, `FormularioViaje`, `BuscadorRutaFrecuente`).
- `pnpm --dir web test src/lib/dominio/programacion.test.ts src/lib/dominio/fechas.test.ts src/routes/_cliente/-planificar/FormularioViaje.test.tsx src/routes/_cliente/-planificar/BuscadorRutaFrecuente.test.tsx` → **56 passed**.
- Tanda completa de la parte C y vecinos (`programacion`, `fechas`, `Campo`, `-planificar/`, `misViajes`, `navegacion`, `pantallas-existentes`) → **122 passed** (10 archivos).
- `pnpm --dir web lint` → limpio. `pnpm --dir web typecheck` → **sin errores** (incluido el que tenía el archivo de la revisión, ya resuelto por su autor). `bash scripts/format` sobre los archivos tocados → «OK formato al día».
- `E2E_PUERTO=4176 pnpm --dir web test:e2e e2e/planificar.spec.ts --project=390` → **4 passed, 3 skipped**; `--project=1440` → **5 passed, 2 skipped**. En el camino se corrigió un selector del helper e2e (`getByLabel(/Unidad/)` quedó ambiguo con el enlace «Unidades» del menú ya cableado; ahora apunta al combobox). Las capturas `planificar-{1440,390}.png` se regeneraron con el texto nuevo de Validaciones.
- Sigue sin existir `contrato-listo.md` ni `casos.json` al cierre de esta sección, así que `-planificar/` conserva las llamadas por `api(ruta, init)` asumidas en la sección anterior. (Superado por la sección siguiente.)

## Contrato real

Encargo `encargo-contrato-c.md` (2026-12-16): con `contrato-listo.md` publicado y `tipos.ts` regenerado, cambiar las formas supuestas por los tipos generados y el cliente tipado, sin editar `openapi.json` ni `tipos.ts`.

### Qué cambió

- `-planificar/envio.ts` ya no declara formas propias: usa `components["schemas"]` —`ViajeDetallado`, `Tramo`, `ViajeNuevo`, `TramoNuevo`, `CorreccionDeViaje`/`TramoCorregido`—; los horarios del cuerpo salen con segundos y zona (`2026-12-16T08:40:00-06:00`, `aRfc3339`), y el detalle ya no trae `operador_id` (se resuelve desde la unidad, como ya hacía el formulario al duplicar).
- `-planificar/apiPlanificar.ts` usa el cliente tipado (`api.GET` en unidades, operadores, rutas frecuentes, empalmes y detalle; `api.POST` en ocultar) con los tipos `Unidad`, `Operador`, `RutaFrecuente` y `Empalme` del contrato.
- El envío en `FormularioViaje.tsx` usa `api.POST`/`api.PATCH` tipados con cabeceras del contrato; `If-Match` se arma con `entreComillas` importado de `lib/api/portal.tsx` (la versión del contrato viene sin comillas). Si un viaje de agregar/corregir llegara sin `version`, se avisa con «Volver a cargar» en vez de enviar una cabecera vacía.
- Errores 400 (punto 2): el campo del contrato se lleva a su campo visible según el modo —en crear/duplicar, `tramos[N]` es la posición; en agregar-tramo llega sin prefijo y cae en el tramo nuevo; en PATCH, si falla una regla de horarios el número es el `tramo_numero` del viaje y si falla el formato es la posición en la lista enviada (se resuelve por el `id` de esa lista), distinguiendo formato por el texto de la regla.
- 409 (punto 3): las tres escrituras conservan su salida —`empalme` en Unidad u Operador y en Validaciones, `folio_repetido` en Folio, y `conflicto`/`estado_no_permite`/`sin_despacho`/`fuera_de_ventana`/404 en un `Aviso` con el mensaje de la API y «Volver a cargar», sin terminar y conservando lo capturado— ahora con prueba por código en PATCH y casos en agregar y crear.
- `mis-viajes.tsx`: `dia_captura` se lee del tipo generado (fuera el cast provisional).
- E2E (punto 5): las respuestas de `web/e2e/planificar.spec.ts` ahora tienen la forma del contrato (`Unidad.version`, `Operador` del catálogo con `version`/`created_at`/`updated_at`, `RutaFrecuente` completa); no se tocó `api-sintetica.ts`.

### Tabla final R-id → prueba

| R-id | Prueba |
|---|---|
| R42 | `planificar.test (ruta)::R51/R42 cliente_editor ve el encabezado y el formulario con la escritura encendida`; `FormularioViaje.test::R59 sin escritura nativa…` |
| R50 | `navegacion.test::R50 (lector y editor)`; `planificar.test (ruta)::R50 cliente_lector ve «Sin permiso»…`; e2e `R50: cliente_lector…`, `R50 R61: Mis viajes ofrece…` y `R50: a 390 px la barra inferior…` (×2 roles) |
| R51 | `FormularioViaje.test::R51/R52/R53 muestra datos generales…`; e2e `R51…R64` |
| R52 | `FormularioViaje.test::R52 al elegir la unidad se toma su operador asignado`; `BuscadorRutaFrecuente.test::R52/REV-H…` |
| R53 | `FormularioViaje.test::R53 Agregar tramo suma…`; `Campo.test::R53 Campo multilínea` |
| R54 | `BuscadorRutaFrecuente.test::R54 al teclear otra búsqueda…`; `FormularioViaje.test::R54 al escribir busca rutas…` |
| R55 | `programacion.test` (casos propios + **casos compartidos** de abajo); `FormularioViaje.test::R55 la cita igual…` |
| R56 | `FormularioViaje.test::R56 con un empalme en vivo…`, `::REV-G/7…`, `::REV-J/10…` |
| R57 | `FormularioViaje.test::R57 con errores no envía…`, `::R57 un formulario válido manda POST…`, `::R57/R58 al reintentar…` |
| R58 | `FormularioViaje.test::REV-C/1`, `::REV-D/1`, `::REV-E/3`, `::REV-K/5`; contrato: `::400 PATCH por regla de horarios…`, `::400 PATCH por formato…`, `::400 al agregar un tramo…`, `::409 PATCH %s…` (conflicto, estado_no_permite, sin_despacho, fuera_de_ventana), `::409 al agregar: estado_no_permite…`, `::409 al crear: folio_repetido…`, `::REV-F/12…` (If-Match con la función compartida) |
| R59 | `FormularioViaje.test::R59 sin escritura nativa…`, `::REV-I/9…` |
| R60 | e2e `R60: salir con cambios sin enviar pregunta con el diálogo` |
| R61 | `envio.test::R61`; `FormularioViaje.test::R61 avisa la copia…`; e2e `R50 R61…` |
| R62 | `envio.test::R62 matriz…` y `::R62 cuerpo de corrección solo con lo que cambió`; `FormularioViaje.test::R62 al agregar…` y `::R62 al corregir…` |
| R63 | e2e a 390 px (apilado, 44 px, sin desbordamiento) en `planificar.spec` |
| R64 | e2e `R51…R64` a 1440/1024/768/390 contra la captura 14; capturas `planificar-<ancho>.png` |
| R12–R16 (casos compartidos) | `programacion.test::Casos compartidos con Rust (api/tests/fixtures/programacion/casos.json)` — recorre cada caso del archivo: convierte los tramos del contrato (RFC 3339 en cualquier zona) a fecha/hora de CDMX, pasa `guardados` como instantes originales y exige cero errores o exactamente el campo esperado (`tramos[N]` con `descarga_programada`/`regreso_origen_programado` normalizados) |

### Casos compartidos (punto 6)

`api/tests/fixtures/programacion/casos.json` **llegó durante esta misma sesión** (no existía al leer el encargo) y `programacion.test.ts` ya lo recorre completo: los 31 casos pasan contra `validarProgramacion` (incluidos los de otra zona horaria, medianoche y los de corregir con `guardados`). No quedó nada pendiente por este punto.

### Resultados reales

- `pnpm --dir web test src/lib/dominio/programacion.test.ts src/lib/dominio/fechas.test.ts src/lib/ui/Campo.test.tsx src/routes/_cliente/-planificar src/lib/ui/misViajes.test.tsx src/lib/navegacion.test.ts src/lib/auth/pantallas-existentes.test.tsx src/styles/valores-sueltos.test.ts` → **168 passed** (11 archivos). En una corrida previa bajo carga paralela fallaron por tiempo de búsqueda dos pruebas de app montada (`planificar.test` del lector y `misViajes.test` R6); repetidas solas pasaron (**33 passed** entre ambas): es el flake ya conocido, no de este cambio.
- `pnpm --dir web test src/routes/_cliente/-planificar` → **31 passed** (4 archivos) tras la migración tipada, y `programacion.test.ts` solo → **45 passed** con los casos compartidos.
- `pnpm --dir web typecheck` → sin errores. `pnpm --dir web lint` → limpio. `bash scripts/format --check` sobre lo tocado → «OK formato al día».
- `E2E_PUERTO=4176 pnpm --dir web test:e2e e2e/planificar.spec.ts e2e/mis-viajes.spec.ts` (cuatro anchos) → **29 passed, 15 skipped** (los de flujo completo corren solo a 1440 por diseño). En el camino se corrigió el doble `If-Match`/selector del helper e2e ya cableado en la sección del menú.

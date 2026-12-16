# Informe — parte D: «Unidades» y «Contactos» (R42, R59, R65–R67)

Fecha: 2026-12-16. Worktree: `.claude/worktrees/portal-15` (sin commits, como pide el reparto).

## Archivos creados

- `web/src/lib/api/portal.tsx` — `useOperacionPortal` sobre `operacion.tsx` sin modificarlo: `Idempotency-Key` nueva por operación y reintento idéntico (mismo cuerpo y cabeceras) tras fallo incierto; `If-Match` solo en PATCH/DELETE; `cancelar()` aborta el intento (tope de 20 s) y resuelve el envío original; 409 `conflicto` sin reintento, con `actualizar()` que solo limpia el aviso si la recarga de las consultas del portal termina bien; los demás errores conservan su código en `fallo`; 503 `solo_lectura` definitivo. Expone `soloLectura` de `useFase()`.
- `web/src/lib/api/portal.test.tsx` — 9 pruebas del hook.
- `web/src/lib/ui/portal/tipos.ts` — formas locales de unidad, operador y contacto (R31, R36, R38).
- `web/src/lib/ui/portal/validacion.ts` — validación de teléfonos/correos de contacto con mensajes de corrección, campo que nombra un 400 y texto para enviar.
- `web/src/lib/ui/portal/TablaCatalogo.tsx` — tabla de catálogo sobre `shadcn/table` (las pantallas no importan shadcn directo).
- `web/src/lib/ui/portal/DialogoCatalogo.tsx` — cascarón con un solo `<form>` (`noValidate`, Enter guarda, botón `type="submit"`), «Cancelar» siempre activo y aviso de reintento/recarga.
- `web/src/lib/ui/portal/DialogoUnidad.tsx`, `DialogoOperador.tsx`, `DialogoContacto.tsx`, `DialogoBaja.tsx` — diálogos de alta, cambio y baja; PATCH solo con campos cambiados; errores 409 bajo su campo; el diálogo de unidad avisa si el catálogo de operadores falla y conserva el operador asignado.
- `web/src/lib/ui/portal/PantallaUnidades.tsx` y `PantallaContactos.tsx` — pantallas completas (tablas, selección de cliente si hay más de uno, esqueleto, vacío, recarga con error que conserva la tabla, solo lectura con texto neutro junto a las acciones).
- `web/src/routes/_cliente/unidades.tsx` y `contactos.tsx` — rutas delgadas.
- `web/e2e/portal-catalogos.spec.ts` — 5 pruebas × 4 anchos.
- `progress/migracion-portal-cliente/capturas/` — `portal-unidades-1440.png`, `portal-unidades-390.png`, `portal-contactos-dialogo-1440.png`, `portal-contactos-dialogo-390.png`.

`web/src/routeTree.gen.ts` se regeneró solo al correr Vitest/Playwright (incluye también la ruta de la parte C, que trabaja en este mismo worktree).

## Requisitos cubiertos (TDD, rojo → verde)

- **R42**: `portal.tsx::bloquea mientras la fase no confirma escritura…`; `PantallaUnidades.test.tsx::con la fase en solo lectura… (R59)`.
- **R59**: ambas pantallas deshabilitan alta/cambio/baja con «No se pueden guardar cambios: la aplicación está en modo de solo lectura.» junto a las acciones; e2e `R59: con la fase en solo lectura…`.
- **R65**: `PantallaUnidades.test.tsx::muestra las tablas…`, `::para cliente_lector no hay botones…`, `::sin unidades ni operadores invita…`, `::un error al recargar conserva la tabla…`.
- **R66**: `portal.test.tsx::el alta lleva Idempotency-Key sin If-Match…`, `::reintenta exactamente el mismo envío…`, `::cancelar durante el envío aborta…`, `::cancelar con un reintento pendiente…`, `::un 409 de versión marca conflicto y actualizar solo lo limpia si la recarga funciona`, `::un 409 de negocio conserva su código…`; `PantallaUnidades.test.tsx::si el catálogo de operadores falla…`, `::guardar una unidad manda solo los campos que cambiaron…`, `::Enter guarda…`, `::un 409 unidad_repetida se muestra bajo Económico…`, `::con la red caída el diálogo se puede cancelar…`, `::un conflicto ofrece recargar; si la recarga falla, conserva lo capturado`, `::dar de baja un operador asignado muestra el 409…`.
- **R67**: `PantallaContactos.test.tsx::muestra el directorio con teléfonos y correos como enlaces, tal cual vinieron`, `::para cliente_lector no hay botones…`, `::el diálogo muestra los formatos importados y, al guardar sin corregirlos, explica qué corregir`, `::al corregir el teléfono, el PATCH manda solo ese campo cambiado`, `::sin nombre o sin ningún medio de contacto no envía`, `::un 400 de la API se muestra bajo el campo que nombra`; validación pura en `PantallaContactos.test.tsx::acepta los formatos del diseño y rechaza los importados raros…` (`validacion.ts::errorTelefono/errorCorreo`).
- **Playwright** (`E2E_PUERTO=4177 pnpm playwright test e2e/portal-catalogos.spec.ts`): 20/20 en 1440, 1024, 768 y 390 — estructura, objetivos ≥44×44, axe completo sobre `main` y sobre el diálogo abierto, Enter guarda con `Idempotency-Key` y sin `If-Match` en el alta, cancelación con la red caída.

## Comandos corridos (resultados reales)

- `pnpm vitest run src/lib/api/portal.test.tsx src/lib/ui/portal/` → **3 archivos, 29 pruebas, todas pasan** (09:37, última corrida).
- `E2E_PUERTO=4177 pnpm playwright test e2e/portal-catalogos.spec.ts` → **20/20 pasan** (52,5 s).
- `pnpm typecheck` filtrado a mis archivos → sin errores. (Durante la sesión hubo errores de tipos y lint solo en `web/src/routes/_cliente/-planificar/`, de la parte C en paralelo; no son de esta parte.)
- `pnpm lint` filtrado a mis archivos → sin avisos.
- `bash scripts/format --check <mis archivos>` → «OK formato al día».
- `./init.sh` completo: **no corrí** — el encargo común dice correr solo las pruebas de lo propio; la suite completa la corre quien integra.

## Decisiones y notas

- **Contrato aún no publicado**: al terminar no existía `progress/migracion-portal-cliente/contrato-listo.md`, así que (paso 3 del encargo) quedan tipos locales en `web/src/lib/ui/portal/tipos.ts` y las lecturas salen por la ruta construida (`api("/api/v2/operadores?cliente=…")`). Cuando la parte A publique el contrato, hay que cambiar a `api.GET` tipado y a `web/src/lib/api/tipos.ts`. El envío ya usa el cliente de la sesión (`api(ruta, init)`), igual que `operacion.tsx`.
- **La feature 14 no está en `main`** (`spec_ready` en `feature_list.json`), así que no existe `useOperacionAdmin` que mirar; se siguió solo `operacion.tsx`, sin modificarlo.
- **409 de versión**: el diálogo ofrece «Recargar datos»; si la recarga falla el aviso dice que la captura se conserva y el diálogo no se cierra. Si la recarga funciona, el diálogo se cierra sin guardar (el aviso ya advirtió que los datos cambiaron) y nadie pisa el cambio ajeno en silencio. Al editar solo se manda lo que cambió frente a la fila abierta.
- **Axe**: completo sobre el contenido de la pantalla y sobre el diálogo. La página entera trae una violación ajena preexistente `label-content-name-mismatch` en el botón «Menú de la cuenta» del marco de sesión (`lib/ui/MenuCuenta`/`MarcoApp`, de otra feature); por eso el análisis se acota a `main` y al diálogo, sin quitar ninguna regla. Iguales precedentes: `inicio.spec.ts` ya filtraba reglas por el marco.
- **Destinos del riel** («Unidades»/«Contactos»): son de la parte C (`web/src/lib/navegacion.ts`), no los toqué; hasta que C los agregue se entra por URL directa.
- `DialogoUnidad`: si el catálogo de operadores falla, el campo «Operador» se deshabilita (con el asignado conservado como opción) y el aviso ofrece «Reintentar»; el formulario nunca afirma que no hay operadores.
- Los teléfonos/correos importados con formato raro se muestran tal cual en tabla (enlaces `tel:`/`mailto:`) y en el diálogo; al guardar, cada medio inválido muestra bajo su campo qué corregir y no se envía nada. Área, prioridad y acciones conservan valores importados fuera de las opciones del PHP.

## Lo que falta

- El cambio a tipos del contrato cuando exista `contrato-listo.md` (ver arriba).
- La suite completa e `./init.sh`, que corre quien integra.
- Nada de la parte D queda pendiente de código: la API aún no tiene estas rutas en esta rama, por lo que las pruebas usan la API simulada (Vitest) y `page.route` (Playwright), como el resto de pantallas.

## Correcciones

2026-12-16, según `encargo-correcciones-d.md` (de `revision-web.md`, hallazgos 4 y 12). Sin commits; no se tocaron archivos de la parte C.

1. **Hallazgo 4 — reintento pendiente (R66).** En `web/src/lib/api/portal.tsx`, `useOperacionPortal` expone ahora `reintentoPendiente` y `seguirEditando()`:
   - Mientras hay un reintento en espera (o una recarga pendiente tras descartarlo), `reintentoPendiente` es verdadero y los campos de `DialogoUnidad`, `DialogoOperador` y `DialogoContacto` quedan deshabilitados (`Campo`, `Casilla` y botones de agregar/quitar medios). Ya no se puede editar algo que «Reintentar» no va a enviar.
   - El aviso de `DialogoCatalogo` ofrece dos salidas: «Reintentar» (la misma foto, misma `Idempotency-Key`, como ya hacía) y «Seguir editando»: descarta el intento (su promesa se resuelve en falso), recarga las consultas del portal y solo si la recarga anda desbloquea los campos; el siguiente guardado genera una clave nueva. Si la recarga falla, los campos siguen bloqueados y el aviso ofrece «Reintentar la recarga».
   - Pruebas rojas primero (5 fallos nuevos, 29 verdes): `portal.test.tsx::R66 hallazgo 4: seguir editando descarta el intento, recarga y el siguiente envío usa una clave nueva`, `portal.test.tsx::R66 hallazgo 4: si la recarga de seguir editando falla, los campos siguen bloqueados hasta que ande`, `PantallaUnidades.test.tsx::hallazgo 4: con reintento pendiente los campos se bloquean; «Seguir editando» recarga y guarda lo editado con clave nueva`, `PantallaContactos.test.tsx::hallazgo 4: con reintento pendiente los medios se bloquean hasta «Seguir editando»`.
2. **Hallazgo 12 — `If-Match` compartido (R9).** `entreComillas` quedó exportada desde `web/src/lib/api/portal.tsx` (conserva las comillas si la versión ya viene citada y entrecomilla si viene cruda), para que la parte C use la misma. No edité los archivos de C: su adopción queda para su encargo de correcciones. Prueba: `portal.test.tsx::R66 hallazgo 12: entreComillas cita una versión cruda y conserva una ya citada`.
3. **Contrato (punto 3 del encargo).** Al revisar no existe `progress/migracion-portal-cliente/contrato-listo.md`, así que **no** se cambiaron `tipos.ts` ni las lecturas tipadas: siguen los tipos locales y la ruta construida de la entrega anterior.

Verificación (resultados reales):

- `pnpm vitest run src/lib/api/portal.test.tsx src/lib/ui/portal/` → **3 archivos, 34 pruebas, todas pasan** (antes: 5 rojas nuevas y 29 verdes).
- `E2E_PUERTO=4177 pnpm playwright test e2e/portal-catalogos.spec.ts` → **20/20 pasan** en 1440, 1024, 768 y 390 px.
- `pnpm typecheck` y `pnpm lint` filtrados a `lib/api/portal*` y `lib/ui/portal/*` → sin errores ni avisos.
- `bash scripts/format` sobre los archivos tocados → aplicado; `--check` posterior sin pendientes en la corrida de tipos.
- `./init.sh` completo: no corrí (encargo común: solo las pruebas de lo propio).

## Contrato real

2026-12-16, según `encargo-contrato-d.md`. Ya existe `contrato-listo.md` y `tipos.ts` regenerado (no edité `openapi.json` ni `tipos.ts` de la API). Sin commits.

1. **Tipos generados y lecturas tipadas.** Borrado `web/src/lib/ui/portal/tipos.ts`: pantallas y diálogos usan `components["schemas"]` (`Unidad`, `Operador`, `Contacto`, `ClienteDeSesion`) y los cuerpos de alta/cambio están anotados con `UnidadNueva`/`CambioDeUnidad`, `OperadorNuevo`/`CambioDeOperador` y `ContactoNuevo`/`CambioDeContacto`, así que el contrato se comprueba al compilar. Las lecturas usan `api.GET` tipado (`/unidades?cliente=`, `/operadores?cliente=`, `/contactos[?cliente=]`); las escrituras siguen por `useOperacionPortal` con las cabeceras del contrato.
2. **Cada 409 con su texto y su salida** (antes: rojo en el 400 de «cargo»; el resto ya mapeaba y quedó cubierto con pruebas): `unidad_repetida` bajo «Económico»; `operador_repetido` bajo «Nombre»; `operador_asignado` en el diálogo de baja, que se queda abierto; `operador_requerido` y `empalme` bajo «Operador» al editar la unidad; `conflicto` con «Recargar datos» sin pisar lo capturado.
3. **DELETE y PATCH.** En `portal.tsx` el `DELETE` ya va sin cuerpo ni `Content-Type` (la cabecera solo se pone cuando hay cuerpo). En PATCH, una lista de teléfonos/correos sustituye a la guardada (se manda la lista completa nueva) y `operador_id: null` quita el operador: hay prueba de ambos (`operador_id` en la edición de unidad; listas en la de contacto).
4. **400 a su campo.** El formato del contrato («Revisa «campo»: regla.») se reparte por campo en los tres diálogos, incluidos los grupos: en contacto también `cargo`, `area`, `prioridad`, `acciones` y `observaciones` (antes caían en el aviso general).
5. **Respuestas simuladas con la forma del contrato:** `Operador` con `created_at`/`updated_at` y sin `cliente_id`; `Unidad` sin `cliente_id` y con `version`; `Contacto` como el esquema. Aplica a Vitest y al E2E.

| R-id | Prueba (`archivo::nombre`) |
|---|---|
| R42 | `portal.test.tsx::bloquea mientras la fase no confirma escritura…`; `PantallaUnidades.test.tsx::con la fase en solo lectura… (R59)` y su par en Contactos |
| R59 | `PantallaUnidades.test.tsx::con la fase en solo lectura deshabilita…`; `PantallaContactos.test.tsx::con la fase en solo lectura…`; e2e `R59: con la fase en solo lectura…` |
| R65 | `PantallaUnidades.test.tsx::muestra las tablas de unidades y operadores…`, `::para cliente_lector no hay botones…`, `::sin unidades ni operadores invita…`, `::un error al recargar conserva la tabla…`; e2e `R65 R66: Unidades y Operadores…` y `R65: con cliente_lector…` |
| R66 | `portal.test.tsx::el alta lleva Idempotency-Key sin If-Match…`, `::R66: el DELETE va sin cuerpo ni Content-Type`, `::reintenta exactamente el mismo envío…`, `::cancelar durante el envío aborta…`, `::un 409 de versión marca conflicto…`, `::un 409 de negocio conserva su código…`; `PantallaUnidades.test.tsx::si el catálogo de operadores falla…`, `::guardar una unidad manda solo los campos que cambiaron…`, `::quitar el operador manda operador_id nulo…`, `::un 409 unidad_repetida…`, `::un 409 operador_repetido…`, `::un 409 operador_requerido…`, `::un 409 empalme…`, `::un conflicto ofrece recargar…`, `::dar de baja un operador asignado…`, `::con la red caída el diálogo se puede cancelar…`; e2e `R66: con la red caída…` |
| R67 | `PantallaContactos.test.tsx::muestra el directorio con teléfonos y correos como enlaces…`, `::para cliente_lector no hay botones…`, `::el diálogo muestra los formatos importados…`, `::al corregir el teléfono, el PATCH manda solo ese campo cambiado` (lista sustituye a la guardada), `::sin nombre o sin ningún medio de contacto no envía`, `::un 400 de la API se muestra bajo el campo que nombra`, `::un 400 en «cargo» va a su campo…`; e2e `R67: Contactos de monitoreo…` |

Resultados reales de esta pasada:

- `pnpm vitest run src/lib/api/portal.test.tsx src/lib/ui/portal/` → **3 archivos, 40 pruebas, todas pasan** (rojo previo: 2 fallos nuevos, DELETE con `Content-Type` y 400 de «cargo» solo en aviso general).
- `E2E_PUERTO=4177 pnpm --dir web test:e2e e2e/portal-catalogos.spec.ts` → **20/20 pasan** en 1440, 1024, 768 y 390 px.
- `pnpm typecheck` y `pnpm lint` filtrados a `lib/api/portal*`, `lib/ui/portal/*` y el spec e2e → sin errores ni avisos.
- `bash scripts/format --check` sobre lo tocado → «OK formato al día».
- `./init.sh` completo: no corrí (encargo común).

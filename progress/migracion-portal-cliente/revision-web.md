# Revisión cruzada web — portal del cliente (15, partes C y D)

Fecha: 2026-12-16. Worktree: `.claude/worktrees/portal-15`. **Solo lectura**: no se
modificó código, pruebas ni specs de C/D. Cada hallazgo se reproduce con una batería
temporal (Vitest + Playwright, puerto `E2E_PUERTO=4178`) creada solo para esta
revisión y **borrada al terminar**; las aserciones de esa batería codificaban el
comportamiento defectuoso observado, así que «pasa» significa «reproducido». Que
falten los tipos del contrato de la parte A no se cuenta como falla, como pide el
encargo.

Comandos corridos (resultado real):

- `TZ=Pacific/Kiritimati pnpm --dir web exec vitest run src/routes/_cliente/-planificar/revision-web-repro.test.tsx`
  → **13 passed** (caracterizaciones REV-A a REV-L); el proceso salió con errores no
  capturados (3), que son la evidencia del hallazgo 5.
- `E2E_PUERTO=4178 pnpm --dir web exec playwright test e2e/revision-web-repro.spec.ts --project=1440`
  → **4 passed** (REV-P1, REV-P1b, REV-P2, REV-P3).
- Suites existentes de C/D: `pnpm --dir web exec vitest run src/routes/_cliente/-planificar/ src/lib/api/portal.test.tsx src/lib/ui/portal/ src/lib/dominio/programacion.test.ts src/lib/dominio/fechas.test.ts src/lib/navegacion.test.ts`
  → **9 archivos, 79 passed**.

Alcance contra la spec: R42 y R50–R67, con R12–R16 para las validaciones. Los
informes revisados son `informe-planificar.md` (C) e `informe-catalogos-web.md` (D).

---

## Hallazgos

### 1. Alta — C envía la petición antes de comprobar los errores que solo ve la validación visible (R55, R57, R23, R62)

- `web/src/routes/_cliente/-planificar/FormularioViaje.tsx:619-622`: `intentarEnviar`
  calcula `folioInvalido` y llama `await form.handleSubmit()` **antes** de mirar
  `erroresPuros`. Si el esquema Zod aprueba, `onSubmit → procesar` ya mandó el
  envío cuando el aviso de errores se muestra.
- El esquema no cubre dos casos que la validación visible (`erroresPuros`) sí marca:
  en `agregar-tramo`, el esquema valida solo el tramo nuevo
  (`FormularioViaje.tsx:133-140,149`) pero la cadena R14 contra el tramo anterior
  solo está en `opcionesMuestra` (`:325-326`); en `corregir`, el esquema no valida
  datos generales (`:150`), así que un folio vacío tampoco lo detiene.

Reproducción (REV-C, REV-D): en `agregar-tramo` con el tramo anterior descargando a
las 19:00 y el nuevo saliendo a las 18:00, el error R14 es visible y aun así se
mandó `POST /api/v2/viajes/201/tramos` y la pantalla terminó como si hubiera salido
bien (la API simulada aceptó). En `corregir` con el folio borrado se mandó
`PATCH /api/v2/viajes/{id}` con `{"folio": "", …}` pese al aviso «Revisa el
formulario: hay N errores».

En producción el servidor rechaza esos cuerpos (R14/R12), pero se viola R57 («si
hay errores, no envía») y el usuario ve dos avisos contradictorios: el de errores
de captura y el de error del servidor.

### 2. Alta — Un cambio de copia desmonta todo el portal y pierde lo capturado sin pasar por R60 (R42, R60; transversal a C y D)

- `web/src/lib/api/fase.ts:111-117`: si `ultimo_refresco` cambia, llama
  `alCambiarCopia()`; la consulta se repite cada 60 s (`refetchInterval`).
- `web/src/lib/auth/con-clerk.tsx:131-144,164`: eso pone `revisandoSesion`, y
  `web/src/lib/auth/marco.tsx:29,59` responde `<CargandoSesion />` **desmontando a
  los hijos** (el formulario de Planificar y los diálogos de catálogos pierden su
  estado). El mismo desmontaje ocurre al cambiar de sesión:
  `web/src/routes/_cliente.tsx:23` remonta el `Outlet` con `key={auth.idSesion}`
  (esa segunda vía no se reprodujo por separado en el navegador; comparte el
  mecanismo reproducido abajo).

Reproducción (REV-P3, Playwright): en `/planificar` como `cliente_editor` se
escribió el folio `TN-REVISION-2` y, al cambiar `ultimo_refresco` en `GET /fase`
y disparar `visibilitychange`, el formulario se remontó vacío (folio `""`) y el
diálogo «¿Salir sin enviar el viaje?» nunca apareció (conteo 0). El desmontaje es
intencional para revalidar permisos con una copia nueva (así lo prueba
`web/e2e/cambio-de-copia.spec.ts`), pero ningún borrador de formulario sobrevive ni
se avisa: capturar un viaje largo durante la convivencia puede perderse en silencio
cada refresco de copia. R60 no protege esta salida porque no pasa por el router.

### 3. Media-alta — C: «Reintentar» reenvía sin validar el formulario (R57, R58)

- `FormularioViaje.tsx:736`: el botón llama directo a `procesar(form.state.values)`,
  y `procesar` (`:473-536`) no valida nada. La huella cambia si el cuerpo cambió,
  así que la `Idempotency-Key` es nueva —correcto—, pero el cuerpo editado nunca
  pasa por Zod ni por `validarProgramacion`.

Reproducción (REV-E): tras un error de red en el primer `POST /viajes`, se borró el
folio y se pulsó «Reintentar»: salió un segundo POST con `folio: ""` y la pantalla
terminó como éxito. Contrasta con D (hallazgo 4), que reintenta una foto exacta del
cuerpo: son dos soluciones distintas para el mismo reintento, y la de C es la que
puede mandar datos inválidos que la propia pantalla marcaba como error.

### 4. Media — D: «Reintentar» manda la foto anterior e ignora lo editado tras el fallo; al confirmar, la edición se pierde (R66, R58 por analogía)

- `web/src/lib/api/portal.tsx:195-215,260`: ante un fallo incierto guarda la
  operación (`cuerpo` ya serializado y su clave) y `reintentar` vuelve a procesar
  esa foto. Correcto en clave y cuerpo, pero los campos del diálogo **no se
  deshabilitan** mientras hay un reintento pendiente: solo se deshabilita el botón
  de envío (`web/src/lib/ui/portal/DialogoCatalogo.tsx:109`).

Reproducción (REV-L): al editar una unidad se puso Placas `PRIMERO`, el PATCH falló
por red, se cambió el campo a `EDITADO-DESPUES` y se pulsó «Reintentar»: el segundo
PATCH mandó `{"placas":"PRIMERO"}` con la **misma** `Idempotency-Key`, tuvo éxito
y el diálogo se cerró, perdiendo la edición posterior sin aviso. La clave repetida
con el mismo cuerpo es lo correcto (R8); el defecto es que la pantalla deja editar
algo que el reintento no va a enviar.

### 5. Media — C: corregir un tramo con descarga en fecha pasada rompe la validación y el guardado no sale (R16, R27, R55)

- `FormularioViaje.tsx:151-164` (el `revisarPasado` del esquema Zod): para
  `descarga` busca el horario capturado en `actual["descarga_programada"]`, campo
  que no existe en el formulario (se llama `descarga`), así que
  `instanteDe(undefined)` revienta en `:76-78`. La otra implementación del mismo
  criterio (`:328-345`, la visible) sí maneja `descarga` bien: hay dos copias de la
  misma regla y una está rota.

Reproducción (REV-K): en `corregir` con un tramo editable (día de captura hoy)
cuya descarga guardada es de ayer, al editar la cita el validador lanzó
`TypeError: Cannot read properties of undefined (reading 'fecha')`
(`FormularioViaje.tsx:164 → programacion.ts:238`), visible como rechazo no
capturado, y al pulsar «Guardar correcciones» **no salió ningún PATCH** (0
llamadas), aunque el error puro «día anterior a hoy» sí se veía en pantalla. El
usuario queda sin poder guardar sin una explicación accionable en el botón.

### 6. Media-baja — C: R14 al corregir no compara contra los tramos vecinos no editables (R14, R27, R55)

- `web/src/lib/dominio/programacion.ts:252-266`: la cadena de tramos solo compara
  entre los índices validados (`indices`). En `corregir`, los índices son solo los
  editables (`FormularioViaje.tsx:133-140`), así que mover la salida del tramo 2
  antes de la descarga del tramo 1 (no editable hoy) no produce error en la web.

Reproducción (REV-A, función pura): con el tramo 1 descargando 18:00 y el tramo 2
saliendo 07:00, `validarProgramacion(…, {indices:[1], validarGenerales:false})`
no marcó `salida_patio` del tramo 2, mientras que validando todos los tramos sí
marcó R14. El servidor responde 400 (R27), pero la web muestra «Horarios en orden»
y deja enviar contra su propia validación.

### 7. Media-baja — C: durante el debounce de empalmes se muestra el resultado anterior como vigente (R56)

- `FormularioViaje.tsx:271-319`: la disponibilidad se calcula de
  `parametrosConfirmados` (los parámetros de hace 400 ms), no de la captura actual.
  La clave de la consulta sí cambia por parámetros —una respuesta vieja no pisa a
  la nueva cuando llega—, pero en la ventana del debounce la validación afirma el
  empalme (o la disponibilidad) de los horarios **anteriores**.

Reproducción (REV-G): con un empalme en vivo visible («La unidad 101 ya tiene el
viaje TN-48340…»), al cambiar la hora de descarga el texto del empalme anterior
seguía en pantalla de inmediato, antes de cumplirse los 400 ms. Debería mostrar
«Comprobando disponibilidad…» en cuanto la captura deja de coincidir con lo
consultado.

### 8. Media-baja — C: rutas frecuentes — resultados viejos tras teclear y estado que sobrevive al cambio de cliente (R54, R52)

- `BuscadorRutaFrecuente.tsx:38-52`: la consulta usa la búsqueda confirmada de hace
  300 ms; al teclear otra cosa, la lista anterior sigue visible y clicable.
- `BuscadorRutaFrecuente.tsx:40`: el conjunto de rutas «ocultas» local es estado del
  componente y no se reinicia al cambiar `clienteId`. El cambio de cliente en
  `FormularioViaje.tsx:765-769` sí limpia unidad y operador (correcto), pero no el
  texto buscado ni las ocultas de cada buscador.

Reproducción (REV-H): tras buscar «León» y ver el resultado, al escribir «Silao» el
resultado anterior seguía visible al instante. Tras ocultar una ruta y cambiar de
cliente (2 → 3), el buscador conservó el texto y la ruta siguió oculta en la lista
aunque nunca se ocultó para el cliente 3.

### 9. Baja-media — C: «Ocultar la ruta» es una escritura activa en modo solo lectura (R30, R42, R59)

- `FormularioViaje.tsx:820`: el buscador solo se deshabilita al enviar
  (`deshabilitado={enviando}`), sin mirar `escrituraHabilitada`; el alta de ocultar
  (`:826-836`, `POST /rutas-frecuentes/ocultar`) queda disponible con la fase
  apagada. R59 enumera los botones de envío/alta/cambio/baja; ocultar no está en la
  lista, pero es una ruta de escritura de R30 y R42 manda tratar la escritura como
  apagada mientras la fase no confirme.

Reproducción (REV-I): con `escrituraHabilitada={false}` se buscó una ruta y se
pulsó «Ocultar la ruta…»: salió el POST a `/rutas-frecuentes/ocultar`. Cada clic
además genera una `Idempotency-Key` nueva (`:834`); como el efecto de ocultar es
idempotente en el servidor (R30, 204 sin eventos si ya estaba oculta), el daño es
mostrar un error genérico en solo lectura, no duplicar datos.

### 10. Baja — C: «Validaciones» afirma disponibilidad sin tener datos (R56)

- `ResumenViaje.tsx:153-155,174`: el estado `sin_datos` cuenta como válido y el
  texto es «Unidad y operador disponibles» con palomita, aunque no se haya podido
  consultar nada (sin unidad, operador u horarios completos).

Reproducción (REV-J): renderizando `ListaValidaciones` con
`disponibilidad={{estado:"sin_datos"}}` se mostró «Unidad y operador disponibles».
El informe de C ya lo notaba como «tercer estado»; sigue siendo una afirmación sin
comprobar en la pantalla.

### 11. Baja — C: una hora fuera de rango pasa la validación y produce un RFC 3339 inválido (R13, R55)

- `programacion.ts:126-128` (`completo`: solo `^\d{2}:\d{2}`) y
  `fechas.ts:113,162-165` (`RE_HORA` sin rangos) aceptan `99:99` o `24:00`.

Reproducción (REV-B): un tramo con cita `99:99` no produjo error de validación y
`aRfc3339("2026-12-16","99:99")` devolvió `"2026-12-16T99:99:00-06:00"`, que se
mandaría tal cual en el cuerpo. El `<input type="time">` limita la captura manual
en el navegador, así que la vía realista es pegar/valores fuera del control o
pruebas; aun así la regla compartida no espeja al servidor.

### 12. Baja — Divergencia C/D en `If-Match`: C entrecomilla con `JSON.stringify`, D conserva las comillas si ya vienen (R9)

- `FormularioViaje.tsx:501`: `JSON.stringify(xIfMatch)`. Con una versión cruda
  (`v7`) manda `"v7"`, igual que D; pero si la versión del contrato ya viene
  citada (`"v7"`), C manda `"\"v7\""` (comillas escapadas).
- `web/src/lib/api/portal.tsx:48-50,159` (`entreComillas`): si ya viene citada la
  conserva (`"v7"`).

Reproducción (REV-F y REV-L): el mismo `version: '"v7"'` produjo en C la cabecera
`"\"v7\""` y en D `"v7"`. Es una divergencia condicionada al formato opaco que fije
el contrato de la parte A; hoy no se puede saber cuál de los dos rompe, pero C y D
no pueden tener razón a la vez con el mismo formato de versión.

### 13. Baja — C: recargar o cerrar no pasa por el diálogo de R60, sino por el prompt nativo `beforeunload` (R60)

- `FormularioViaje.tsx:898-906` usa `useBlocker` para la navegación del router; no
  hay un `beforeunload` propio en `web/src` (el que corta la recarga viene de la
  librería). El diálogo de la spec («¿Salir sin enviar el viaje?», «Seguir
  capturando» con foco inicial, Esc = seguir) no aplica a recarga/cierre.

Reproducción (REV-P2): con captura sin enviar, `page.reload()` disparó un diálogo
del navegador de tipo `beforeunload` con mensaje `""` y el conteo del diálogo de
R60 en pantalla fue 0. Descartarlo conserva la captura; aceptarlo recarga y la
pierde. Hay protección del navegador, pero sin los textos ni los botones de la spec.

---

## Comprobado sin falla

- **Riel/barra por rol (R50, R65, R67).** El informe de C lo daba por faltante en
  `marco.tsx`; al momento de esta revisión ya quedó integrado por otro agente
  (`marco.tsx:78` usa `destinosDeCliente(esEditor)` y `_cliente.tsx:19` pasa el
  rol). REV-P1/P1b lo confirman en el navegador: el editor ve en `nav`
  `/planificar`, `/unidades` y `/contactos`; el lector ve `/unidades` y
  `/contactos` **sin** `/planificar`.
- **`Idempotency-Key` en C (R8, R57, R58).** Reúsa la clave si la huella
  (ruta+método+cuerpo+`If-Match`) no cambia y crea una nueva si cambia
  (`FormularioViaje.tsx:466-471,496-500`); la prueba existente
  `FormularioViaje.test.tsx` «al reintentar tras un error de red se reusa…; al
  corregir un dato cambia» pasa en la corrida de suites anterior (79 pruebas). El
  defecto del reintento en C es la validación que falta (hallazgo 3), no la clave.
- **`Idempotency-Key` en D (R8, R66).** El reintento manda el mismo cuerpo
  serializado y la misma clave (REV-L: ambas mutaciones con la misma cabecera);
  un 409 `conflicto` no ofrece reintentar y `actualizar()` conserva lo capturado
  si la recarga falla (pruebas existentes de `portal.tsx` y `PantallaUnidades` en
  verde). El defecto de D es ignorar ediciones posteriores (hallazgo 4).
- **Empalmes/rutas: sin pisado entre respuestas de red.** La clave de consulta lleva
  los parámetros (`FormularioViaje.tsx:287-310`; `BuscadorRutaFrecuente.tsx:50`),
  así que una respuesta vieja no reemplaza a la nueva cuando llega. Lo encontrado
  es la ventana de debounce (hallazgos 7 y 8), no una carrera de red.
- **Cambio de cliente en C (R52).** Cambiar el cliente limpia unidad y operador
  (`FormularioViaje.tsx:765-769`) y por tanto la consulta de empalmes deja de tener
  unidad; el rastro que sobrevive es solo el del buscador de rutas (hallazgo 8).
- **`cliente_lector` (R42, R50, R65–R67).** En `/planificar` el lector no monta el
  editor ni sus consultas (`planificar.tsx:69-84`); en Unidades/Contactos no hay
  botones de alta/cambio/baja para el lector (pruebas existentes en verde). No se
  encontró acción de escritura visible para el lector fuera del hallazgo 9 (que es
  del editor en solo lectura).
- **Huso horario, medianoche y cambio de año (R16, R53, R61).** Con
  `TZ=Pacific/Kiritimati` (UTC+14), `aRfc3339` siguió produciendo el desplazamiento
  `-06:00` de CDMX (REV-B) y `hoyEnCdmx`/`partesEnCdmx` usan `Intl` con
  `America/Mexico_City`. Comparar horarios como texto `fechaT` ordena bien al
  cruzar medianoche, y duplicar del 2026-12-31 al 2027-01-01 mueve el día civil
  conservando la hora (control REV-A). Sin hallazgo ahí.
- **409 y errores en C (R58), salvo los hallazgos 1 y 3.** Empalme y folio repetido
  se conservan junto a su campo, 400 nombra su campo, y la captura no se pierde
  ante un 409 cuando el usuario pulsa «Volver a cargar» solo si la versión cambió;
  el reinicio automático al cambiar la versión precargada
  (`FormularioViaje.tsx:641-660`) es el comportamiento que R62 describe para
  corregir, así que no se cuenta como hallazgo.

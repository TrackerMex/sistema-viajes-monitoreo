# Informe: correcciones de «Planificar viaje» tras la revisión (15)

Fecha: 2026-12-16. Worktree `.claude/worktrees/portal-15`. Sin commits. Corrige los hallazgos
1, 2, 3, 6, 7, 11, 12, 13, 15 y 16 de `review_migracion-portal-cliente.md` y dos puntos del 17:
errores al quitar un tramo y tope de 20 s.

Rutas de este informe, desde `web/`: `P/` es `src/routes/_cliente/-planificar/`.

## Qué cambió

| Archivo | Cambio |
|---|---|
| `P/FormularioViaje.tsx` | Fechas, otra versión del viaje, avisos, errores por tramo, tope del envío, salida |
| `P/captura.ts` (nuevo) | Reglas puras: qué fechas se mueven y qué se conserva con otra versión |
| `P/busqueda.ts` (nuevo) | Búsqueda de la ruta (estaba en `planificar.tsx`) y clave de cada formulario |
| `P/textos.ts` (nuevo) | «16 dic. 08:40» |
| `P/ResumenViaje.tsx`, `P/DatosGenerales.tsx` | Fechas en el resumen, aviso de la primera salida, fallos con «Reintentar» |
| `src/routes/_cliente/planificar.tsx` | `key` por modo y viaje; no desmonta el formulario si ya hay viaje |
| `P/TarjetaTramo.tsx` | **No estaba en mi lista.** Solo el `h2`: acepta foco (hallazgo 15) |

## Hallazgos que bloquean

### 1. La fecha de inicio no movía los horarios (R53, R56, R57)

- **Causa:** solo «duplicar» movía las fechas. En «crear», los horarios nacían con la fecha de hoy
  y ahí se quedaban. El resumen mostraba horas sin fecha, así que no se notaba.
- **Arreglo:** al cambiar la fecha de inicio se mueven, los mismos días, todas las fechas de horario
  que la persona no cambió a mano, con las de regreso y en todos los tramos. Las horas y los cruces
  de medianoche quedan igual. El resumen muestra la fecha junto a cada hora. «Validaciones» avisa
  «La salida de patio es el 16 dic. y la fecha de inicio es el 18 dic.»; no impide enviar.
- **Pruebas** (`P/captura.test.tsx`):
  - `R53/R56/R57: con otra fecha de inicio el viaje se envía para ese día, sin tocar fechas a mano`
  - `R53: conserva horas y días de diferencia en todos los tramos, y no toca una fecha cambiada a mano`
  - `R53: borrar la fecha de inicio y escribir otra mueve los horarios igual`
  - `R53/R61: al duplicar, los cruces de medianoche y el regreso se mueven los mismos días`
  - `R56: el resumen muestra la fecha junto a cada hora, también la del regreso`
  - `R56: avisa si la primera salida no cae en la fecha de inicio, sin impedir el envío`
  - `R56/R62: al corregir la primera salida a otro día también avisa, y la corrección se guarda`
- **Navegador** (`e2e/planificar.spec.ts`):
  `R53 R56 R57: con otra fecha de inicio el viaje sale para ese día sin tocar los horarios`

### 2. Se perdía lo capturado (R58, R9, R59, R62)

- **Causa común:** el formulario se trataba como copia del viaje guardado. Cualquier versión nueva
  lo reiniciaba: «Volver a cargar», la recarga tras el 503 o volver a la pestaña. Y una recarga
  fallida lo desmontaba aunque ya tuviera datos.
- **Defecto que la revisión no vio:** tras el reinicio, TanStack Form volvía a poner los datos
  viejos en pantalla, pero el envío usaba la versión nueva. Corregir después de «Volver a cargar»
  podía pisar el cambio ajeno sin aviso.
- **Arreglo:** el formulario ya no se reinicia. Con otra versión conserva lo que cambió la persona y
  toma lo demás; el envío siguiente usa la versión nueva. Si un cambio ya no se puede enviar porque
  su tramo terminó, lo nombra: «Tramo 1: cita de carga 16 dic. 12:30». Si la recarga falla, el
  formulario sigue ahí y lo dice. Con un «Reintentar» pendiente no mezcla nada, para repetir la
  misma petición.
- **Pruebas** (`P/captura.test.tsx`):
  - 2a: `R58/R62: al agregar, «Volver a cargar» conserva el tramo nuevo y el envío usa la versión nueva`
  - 2b: `R58: si la recarga falla, el formulario sigue ahí, se dice y se puede volver a intentar`
  - 2c: `R58/R59: un 503 de solo lectura conserva la captura y el aviso aunque el viaje haya cambiado`
  - `R58/R62: al corregir, la recarga conserva lo cambiado, refresca lo demás y manda solo el cambio`
  - `R58/R62: si el tramo corregido ya no se puede corregir, dice qué cambio no se enviará y no lo manda`
  - `R62: si el día cambió, al volver a cargar el tramo queda sin editar con su causa`
  - `R58/R61: al duplicar, que cambie el viaje copiado no borra la copia`
  - `R58: con un envío incierto, «Reintentar» repite la misma petición aunque llegue otra versión`
- **Reglas puras:** `P/refrescarCaptura.test.ts`.

## Los demás

| # | Causa | Arreglo | Prueba |
|---|---|---|---|
| 3 | El aviso salía arriba del formulario, sin foco ni desplazamiento | Recibe el foco y queda a la vista | `captura.test.tsx::R58: el aviso del envío fallido recibe el foco`; e2e `R58: el aviso del envío fallido queda a la vista y con el foco` (1440×900 y 390×844: completo en la ventana y sin nada encima) |
| 6 | Sin datos se afirmaba catálogo vacío | «No se pudieron cargar las unidades ni los operadores.» con «Reintentar» | `captura.test.tsx::R52: si fallan unidades y operadores lo dice con «Reintentar», sin afirmar que no hay` |
| 7 | Un solo formulario para todos los modos | `key` por modo y viaje | `captura.test.tsx::R51: de «Corregir» a «Planificar viaje» el formulario empieza limpio`, `::R51/R60: tras «Salir sin enviar» empieza limpio y la siguiente salida vuelve a preguntar`, `::R60: elegir «Planificar viaje» estando ahí no pregunta ni borra lo capturado` |
| 11 | Se recargaba un viaje que no existe | Al crear refresca unidades y operadores; si lo elegido ya no está, pide elegir otra vez | `captura.test.tsx::R58: al crear, «Volver a cargar» refresca unidades y operadores, no un viaje inexistente` |
| 12 | El error no dependía de lo que lo causó | Vale solo para esa unidad, operador y horarios | `captura.test.tsx::R58: el 409 de empalme del operador cae en «Operador» y se quita al cambiar de unidad` |
| 13 | Faltaba el estado de error | «No se pudo comprobar la disponibilidad.» con «Reintentar» | `captura.test.tsx::R56: si falla la consulta de empalmes, deja de decir «Comprobando…» y ofrece «Reintentar»` |
| 15 | El botón con foco desaparecía | El foco va al encabezado del tramo anterior, o al nuevo Tramo 1 | `captura.test.tsx::R53/R63: el foco va al tramo anterior, y al quitar el primero, al que queda primero`; e2e `R53 R63: al quitar un tramo, el foco va al encabezado del anterior` |
| 16 | El aviso del navegador estaba siempre activo | Solo con cambios sin enviar | e2e `R60: recargar la página solo pregunta si hay cambios sin enviar` |
| 17 | Errores guardados por número de tramo | Cada tramo tiene su clave | `captura.test.tsx::R55/R58: los errores y los campos tocados siguen a su tramo al quitar uno intermedio` |
| 17 | Envío sin tope | 20 s en crear, agregar y corregir; vencido, es error de red y «Reintentar» usa la misma `Idempotency-Key` | `FormularioViaje.test.tsx::R58: <modo> sin respuesta a los 20 s es un error de red: conserva lo capturado y reintenta con la misma clave` (una por modo) |

Además, al corregir, un empalme lleva el foco a un aviso, porque ahí «Unidad» no se puede editar:
`captura.test.tsx::R58: al corregir, un empalme lleva el foco a un aviso: «Unidad» no se puede editar ahí`.

## Prueba anterior que cambié

`FormularioViaje.test.tsx::R62: al cambiar el día con el formulario abierto, el 409 se explica y al
recargar vuelve el viaje guardado`. Esperaba que la recarga borrara lo capturado **sin** que cambiara
el día, lo contrario de la enmienda de R58. Ahora el día sí cambia, el tramo vuelve a lo guardado y
se comprueba que el cambio descartado se nombra.

## Comandos y resultados

| Comando | Resultado |
|---|---|
| Antes de cambiar: `pnpm vitest run` de las pruebas de Planificar | 63 de 63 |
| `captura.test.tsx` contra el código sin corregir | 21 fallan, 5 pasan |
| `pnpm --dir web typecheck` | sin errores |
| `pnpm --dir web lint` | sin avisos |
| `pnpm --dir web test` | 91 archivos, 976 de 976 |
| `E2E_PUERTO=4178 pnpm exec playwright test e2e/planificar.spec.ts` | 26 pasan, 38 omitidas por ancho |
| `bash scripts/format --check` de mis archivos | al día |

De las 5 que pasaban sin corregir, 2 lo hacían solo por tiempo («al duplicar, que cambie el viaje…» y
«con un envío incierto…»): ahora esperan a que llegue la otra versión.

## Roturas a propósito

Cada una se aplicó sola y se revirtió; los archivos quedaron idénticos (sha256 o `cmp`).

| Rotura | Pruebas en rojo |
|---|---|
| 1: los horarios no siguen a la fecha de inicio | 7 |
| 1: mueve también las fechas cambiadas a mano | 2 |
| 1: el resumen sin fecha | 1 |
| 1: sin aviso de la primera salida | 2 |
| 2: la otra versión pisa lo capturado | 5 |
| 2: la recarga fallida desmonta el formulario | 1 |
| 2: sigue con la versión anterior | 3 |
| 2: mezcla con un envío incierto pendiente | 1 |
| 2: no nombra los cambios descartados | 3 |
| 3: el aviso sin foco | 1 unitaria y 2 e2e (1440 y 390) |
| 15 y 16: sin foco al quitar; aviso del navegador siempre activo | 1 e2e cada una |
| 17: sin tope de 20 s | 3 |

Los hallazgos 6, 7, 11, 12, 13 y el de errores por tramo no los rompí después: sus pruebas fallaron
contra el código sin corregir.

## Dudas y pendientes

1. **Queda un camino que puede borrar la captura, fuera de mis archivos.** Al llegar otra copia de
   datos (`ultimo_refresco` distinto), el marco de la feature 11 vuelve a montar la pantalla. Lo vi
   leyendo el código; lo reproduje en la segunda vuelta (abajo). Importa durante la convivencia, si el portal ya escribe
   mientras se sigue refrescando la copia.
2. **Duplicar toma el viaje como una foto.** Si el original cambia mientras se edita la copia, la
   copia no cambia. Me pareció lo correcto porque será un viaje aparte.
3. **Al corregir, el día se fija al abrir** y se actualiza con «Volver a cargar». Si pasa la
   medianoche, la API rechaza el envío y el aviso ofrece recargar, en vez de retirar lo que se
   estaba escribiendo.
4. **Una fecha de inicio anterior a hoy no mueve los horarios.** Es inválida de todos modos, y evita
   saltos mientras se teclea el año.
5. **Consultas con un solo reintento** en viaje, unidades, operadores y empalmes, para que un fallo
   se diga pronto.
6. `traceability.md` no lo toqué: le faltan las pruebas nuevas de este informe.
7. Los `planificar-<ancho>.png` se regeneraron con el e2e y ya muestran el resumen con fechas.

# Segunda vuelta: horarios alineados y revisión cruzada

Parte del commit `d42c0a4`. Sin commits. `Campo.tsx` no se tocó.

## Campos alineados y con etiqueta (R52, R53, R63)

- **Causa:** no era `Campo`, que solo oculta la etiqueta si se lo piden. `TarjetaTramo` se lo pedía en
  las horas, y sin etiqueta la hora subía 28 px. Los demás que usan `tipo="hora"` la muestran.
- **Horarios y «Regreso a origen»:** las dos etiquetas se ven. Lado a lado, fecha y hora comparten
  filas (subgrid), así que quedan a la misma altura aunque solo una etiqueta se parta o solo la hora
  tenga error. Sin eso, con una barra de desplazamiento de 15 px a 1024, «Salida de carga» quedaba
  20 px desalineada.
- **Celular:** cada campo ocupa el ancho completo, uno bajo el otro, como pide R63. Antes iban de dos
  en dos. El formulario queda más alto.
- **«Horarios programados»:** 16 px de separación con la primera etiqueta.
- **Folio y «Fecha de inicio»:** la ayuda «Horarios en hora de Ciudad de México» pasó bajo «Datos
  generales», como en la captura 14.
- **Pruebas:** e2e `R52 R53 R63: los campos de una misma línea quedan alineados y con etiqueta
  visible`, en los cuatro anchos, con error bajo la hora y con 0 a 40 px menos de ancho;
  `captura.test.tsx::R52/R53: fecha y hora de cada horario, también el regreso, muestran su etiqueta`
  y `::R52: la hora de Ciudad de México se dice una vez y describe a «Datos generales»`. Fallaron
  antes del arreglo.

## Revisión cruzada (`cruce-planificar.md`)

| # | ¿Se reproduce? | Arreglo | Prueba (`captura.test.tsx`) |
|---|---|---|---|
| H1 | Sí | Elegir una ruta quita los errores de la API en los cinco campos que rellena | `R54/R58: elegir una ruta frecuente quita los errores de la API en lo que rellena` |
| H2, error en unidad u operador | Sí | Cambiar de cliente los quita | `R52/R58: cambiar de cliente quita el error de la API en «unidad_id»` y `«operador_id»` |
| H2, empalme del envío anterior | **No** | Ninguno: ya dependía de la unidad, y al cambiar de cliente se vacía | `R52/R58: cambiar de cliente quita el empalme del envío anterior` (pasaba sin cambios) |
| H3 | Sí | Ver abajo | `R50/R58: si pierde el permiso al enviar, consulta la sesión, lo explica y conserva la captura`; `R58: un 403 con el rol de editor vigente, o sin poder consultar la sesión, muestra el mensaje de la API` |

**H3.** Hay dos códigos y cada uno sigue el patrón que ya existe:

- `sin_permiso` (cambió el rol): nadie volvía a consultar la sesión. Ahora el formulario la consulta y,
  si la persona ya solo puede ver viajes, usa el texto de R50 y agrega «Lo que capturaste sigue aquí.».
  Al salir, el portal ya muestra los destinos del rol nuevo. No oculto el formulario en ese momento
  porque se perdería la captura. El botón de enviar sigue activo: si le devuelven el permiso, puede
  enviar sin volver a capturar.
- `sin_acceso` (cuenta sin acceso): el cliente de la API ya lleva a «Sin acceso», como en las demás
  pantallas. Pero «¿Salir sin enviar el viaje?» lo frenaba y dejaba la pantalla a la vista. Ya no
  pregunta cuando quien sale es la aplicación. Ahí la captura sí se pierde. Prueba: `R58/R60: con un
  403 sin_acceso al enviar, la aplicación va a /sin-acceso sin preguntar` (y la del 401).

**Pruebas que faltaban**, también en `captura.test.tsx`:

- P3: `R42/R59: con la escritura apagada, ni Enter ni «Reintentar» mandan nada`
- P5: `R53: dos pulsaciones seguidas con 19 tramos dejan 20, no 21`
- P10: `R56: el resumen nombra cada tramo con su número y su ruta`

## Roturas repetidas

Cada una se aplicó sola sobre `FormularioViaje.tsx` o `ResumenViaje.tsx` y se revirtió. El lote se
cortó a la vista, pero terminó: las sumas sha256 coinciden con la versión buena.

| Rotura | Resultado |
|---|---|
| P3: `procesar()` sin revisar la escritura | Detectada |
| P3, la otra guarda: `intentarEnviar()` sin revisarla | No se detecta: `procesar()` la respalda y no sale nada |
| P3, sin ninguna de las dos | Detectada |
| P5: sin tope de 20 | Detectada |
| P10: resumen sin «Tramo N:» | Detectada |
| H1 | Detectada |
| H2, error en unidad y operador | Detectada (2 pruebas) |
| H3: sin consultar la sesión | Detectada |
| H3: la pregunta frena la salida por `sin_acceso` | Detectada |
| Fecha y hora sin filas comunes (e2e a 1024) | Detectada: 20 px |

## Comandos y resultados

| Comando | Resultado |
|---|---|
| `pnpm --dir web typecheck` y `lint` | sin errores ni avisos |
| `pnpm --dir web test` | 91 archivos, 989 de 989 |
| `E2E_PUERTO=4178 pnpm exec playwright test e2e/planificar.spec.ts` | 30 pasan, 38 omitidas por ancho |
| `bash scripts/format --check` de mis archivos | al día |

Las dos pruebas que dibujan 20 tramos tienen ahora 20 s de margen: la que ya existía tarda 2 s sola,
pero venció una vez (tope de 5 s) con el equipo cargado.

Miré las capturas regeneradas de 1440 y 768, y dos temporales: 1440 con errores y 390 completa.

## Pendientes de esta vuelta

1. **Otra copia de datos borra la captura: ya reproducido.** Con el formulario a medias, si
   `GET /api/v2/fase` responde otro `ultimo_refresco`, el folio queda vacío. Lo causa el marco de la
   11, fuera de mis archivos. Contradice R58 mientras el portal escriba y la copia se siga refrescando.
2. Al elegir un operador que no es el de la unidad, su ayuda («Se asignará a la unidad…») baja ese
   campo respecto a «Unidad». Es el mismo efecto que tenía «Fecha de inicio»; no lo cambié.
3. El resumen no muestra «Regreso a origen» hasta que tiene hora; los demás horarios sí salen con «—».
4. A 390 px el texto de ejemplo de «Ruta frecuente» se corta («Escribe para buscar una ruta g…»).
   Es de `BuscadorRutaFrecuente.tsx`.

# review: migracion-notificaciones

Fecha: 2026-12-16 (America/Mexico_City)
Versión revisada: `041fc960e4b4b9a57c656918673efb05144cb063` (cuarta revisión)
Veredicto: **APROBADO**

## Cuarta revisión

Arreglo `51b989b` y unión `fba8008` con la versión final de la 24. **No queda nada que bloquee.** B1 a B9
están corregidos, y `./init.sh`, Vitest y Playwright completos pasan sobre esta versión.

### Resultados reales

| Comando | Resultado |
|---|---|
| `DATABASE_URL=…/tracker_dev_12 CARGO_BUILD_JOBS=4 ./init.sh` | **código 0**, 19:38–19:48. 616 pruebas de Rust (6 ignoradas) y 739 de la web en 81 archivos. Formato, lint, tipos y auditoría en verde |
| `E2E_PUERTO=4175 playwright test`, en una copia igual al worktree | **código 0**, 280 pasan en 6.4 min. Las 4 de B6 pasan en los cuatro anchos |
| Contrato regenerado sin base (`SQLX_OFFLINE=true`) | `openapi.json` y `tipos.ts` idénticos a los de la rama |
| B1, 24 momentos de llegada en cuatro combinaciones de latencia | 96 de 96 con aviso, una sola vez cada uno |
| Mis reproducciones de B1 a B8 y mis 12 casos de desfase | pasan todos, incluidos los tres de B9 y el de N14 |

### El diseño nuevo

El error vive en un solo estado y lo visible se calcula al dibujar. Busqué lo que eso podía romper:

| Caso | Resultado |
|---|---|
| Una marca buena cambia `dataUpdatedAt` con `setQueryData` | Bien: retira el error anterior y «Reintentar» solo consulta |
| Dos marcas que se cruzan | Si «Marcar todas» sale bien y el lote falla después, el error se ve y se reintenta el lote. Si falla «Marcar todas» y el lote sale bien después, su error se pierde, pero la interfaz no lo permite: deshabilita los botones mientras hay una marca pendiente |
| Error en el mismo milisegundo que un sondeo bueno | El error se ve. Cambiar `<=` por `<` hace fallar las pruebas |
| `StrictMode` | Bien: la aplicación completa pasa igual y mis 5 pruebas con estado de servidor también. Nueve pruebas del hook fallan si se activa `StrictMode`, pero porque cuentan llamadas y el doble montaje añade un `GET` |
| Cambio de sesión durante el dibujo | Ningún dibujo confirmado de la sesión 2 muestra el error de la 1, ni siquiera si la marca de la 1 falla después |
| Reintentar una consulta con una marca pendiente | No repite la marca ni la pisa |
| Dibujos sin fin | No hay |

### Mutaciones

24 intentadas en la copia: sus pruebas detectan 14, entre ellas las cuatro de N13 por separado, N14 en un
lote y N15. Con mis pruebas caen 4 de las 10 que sobreviven. Otras 2 son las mismas en la marca de un lote,
que mis pruebas no ejercen; las seis están en N17. Las 4 restantes no cambian nada que se pueda ver: la
limpieza repetida en los dos `onSuccess` y `activoRef` en los dos `onError`, con el componente ya desmontado.

### La unión

- El árbol de `fba8008` es idéntico al que produce git al unir los dos padres: no hubo edición a mano ni se
  perdió nada. Solo tres archivos venían cambiados de los dos lados: `docs/api-v2.md`, `openapi.json` y
  `tipos.ts`.
- De la 24 entran cambios en `eventos.rs`, `bitacora.rs`, la pantalla y sus pruebas. No toca migraciones.
  `tracker_dev_12` tiene las 14 aplicadas.
- Trazabilidad: 78 pruebas citadas, todas existen. Sin commits pendientes.

### Hallazgos que no bloquean

| # | Dónde | Qué pasa | Gravedad |
|---|---|---|---|
| N16 | `notificaciones.ts:219`, `:242` | Queda un resto de N14. Si la persona vuelve a la ventana **durante** la marca, sale un sondeo. Si responde justo después de que la marca falla, retira el error al momento. El lote sigue sin leer. Se cierra con `cancelQueries` también en `onError`. | baja |
| N17 | pruebas | Sin prueba: `cancelQueries` al empezar «Marcar todas», quitar el error mientras se reintenta, y limpiar o descartar el error al cambiar de sesión sin desmontar (eso último no ocurre en la aplicación). El código es correcto en los cuatro. | baja |
| N18 | `CampanaNotificaciones.test.tsx:1077-1078`, `:1158-1159`, `notificaciones.test.tsx:929`, `:966` | Restos en las pruebas: variables sin uso silenciadas con `void` y un comentario que se responde a sí mismo. | baja |

N2 y N9 siguen como estaban, aceptados. N13, N14 y N15 quedaron corregidos, salvo lo que dicen N16 y N17.

### Checklist

- [x] C1 y C2: `./init.sh` en 0 y una sola feature `in_progress` en la rama. La 24 figura como `spec_ready` a propósito
- [x] C4: cada requisito tiene pruebas que lo nombran, y las de B3, B4, B5, B7, B8 y B9 fallan si se rompe lo que protegen
- [x] C5: trazabilidad sin filas pendientes
- [x] C8, C9 y C10: auditoría, dependencias y formato sin cambios ni avisos
- [x] C11: campana y panel revisados en los cuatro anchos y en la captura de 390
- [x] C3, C6 y C7: sin cambios desde la primera revisión

Al cerrar, conviene poner al día la cabecera de `progress/impl_migracion-notificaciones.md`, que todavía
dice versión `a01c996`.

**Sin comprobar:** el aviso nativo en un navegador real (que suene y cómo se agrupa) y la web contra la API
con una sesión de Clerk. Las pruebas de navegador usan una API sintética.

No cambié código, specs, pruebas ni capturas, y no hice commits.

## Tercera revisión

Versión revisada: `356563f`. Veredicto: CAMBIOS. Los números de línea de esta sección son de esa versión.

**Paso 1, el diff `00432a5..356563f` (solo `web/`): CAMBIOS.** B8, N11 y N12 quedaron corregidos. B7 se
corrigió en los dos casos que describí, pero vuelve cuando fallan dos acciones distintas. El paso 2 (la
unión con la 24, que trae B6, y las corridas completas) está pendiente.

### Hallazgos que bloquean

#### B9. Tras un primer fallo, el de la otra acción no se ve, y vuelve B7 (R14) · gravedad media

- **Dónde:** `web/src/lib/api/notificaciones.ts:317-336`. `errorDeAccionEn` guarda la hora del primer
  fallo y solo se borra si ninguna de las dos mutaciones está en error. Un sondeo bueno oculta el error,
  pero la mutación sigue en error. Cuando falla la **otra**, se compara con la hora vieja y el error nace
  oculto.
- **Cómo se reproduce**, con la aplicación completa, 10 ms por consulta y 25 ms por marca:
  1. Falla marcar un lote, se ve el error y un sondeo bueno lo retira.
  2. Falla «Marcar todas». **No se ve ningún error.** Al revés pasa lo mismo: falla «Marcar todas», un
     sondeo lo retira, falla un lote y la persona ni navega ni recibe aviso.
  3. Llega «Recién llegado», después falla una consulta y la persona pulsa «Reintentar».
  4. Sale otro `POST /marcar-todas`, que es B7. El efecto que olvida la acción no corre, porque
     `errorDeAccionVisible` se quedó en falso todo el tiempo.
- **De dónde viene:** lo primero ya estaba en `e01d147`, con el arreglo de N3, y no lo vi en la segunda
  revisión.
- **Cómo arreglarlo:** fijar la hora en el `onError` de cada acción y borrarla en `onMutate`, en lugar de
  deducirla del estado de las dos mutaciones. Lo ensayé en mi copia: pasan los 12 casos de abajo y las 44
  pruebas de la campana.

### Las preguntas del encargo

| Pregunta | Resultado |
|---|---|
| B7 con varios lotes y con uno solo | Corregido. «Reintentar» solo vuelve a consultar |
| Dos acciones que fallan seguidas, sin sondeo entre medias | Bien: se ve el error y se repite la última |
| Dos acciones distintas, con un sondeo bueno entre medias | **Falla: B9** |
| La misma acción dos veces, con un sondeo entre medias | Bien: se ve el segundo error |
| Falla la consulta y también la marca | Bien: repite la marca. Si la consulta se recupera y vuelve a fallar, solo consulta |
| Cerrar y abrir el panel | Bien: el error y su reintento siguen juntos. Si con el panel cerrado pasa un sondeo bueno, la acción se olvida |
| B8, `activoRef` y contexto, uno por uno | Las pruebas fallan al quitar cualquiera de los dos en la marca de un lote. En «Marcar todas», N13 |
| `cancelQueries` fuera de `onMutate` | No afecta a las marcas que salen bien: el sondeo en curso puede responder antes o después y la marca queda. Sí protegía otra cosa: N14 |
| N10, varios avisos juntos | No me parece un problema: salen solo con la pestaña oculta, hay como mucho uno por cliente, creador y día, y cada uno dice algo distinto. El problema del `tag` es otro: N15 |

### Hallazgos que no bloquean

| # | Dónde | Qué pasa | Gravedad |
|---|---|---|---|
| N13 | `notificaciones.ts:226-227` | Quitar `activoRef` o el contexto solo en «Marcar todas» no hace fallar ninguna prueba. El código es correcto: al cerrar sesión o cambiar de cuenta no repinta ni confirma, y sin `activoRef` sí reaparece la lista. | baja |
| N14 | `notificaciones.ts:187`, `:222` | Regresión por quitar `cancelQueries` de `onMutate`. Si un sondeo empezó antes del clic y responde justo después de que la marca falla, retira el error al momento y la persona casi no lo ve. Con `cancelQueries` de vuelta, el error se queda. La ventana dura lo que tarda una consulta. | baja |
| N15 | `notificaciones.ts:155` | N10 a medias. Un lote junta los viajes de un cliente, creador y día, así que lo normal es que **crezca**. Cada crecimiento usa el mismo `tag` (`planificaciones-9`) sin `renotify`. Según el estándar, reemplaza al aviso anterior sin volver a sonar. Con `id` y `total_viajes` en el `tag`, cada crecimiento avisa y dos pestañas siguen coincidiendo. El `tag` repetido está comprobado; que no suene, no. | baja |

Conviene corregir N14 y N15 junto con B9: son las mismas líneas.

### Resultados reales del paso 1

| Comando | Resultado |
|---|---|
| Vitest completo, en una copia igual al worktree | **código 0**, 724 pruebas en 81 archivos |
| `E2E_PUERTO=4175 playwright test e2e/notificaciones.spec.ts`, en la copia | **código 0**, 16 pasan |
| `tsc --noEmit` | código 0 |
| Mutaciones | 11 intentadas, 9 detectadas. Las 2 que sobreviven son N13 |
| Mis 12 casos de desfase | 8 pasan. Fallan tres por B9 y uno por N14 |
| Mis reproducciones anteriores de B1 a B5, B7 y B8 | pasan todas |

No corrí `./init.sh` ni Playwright completo: son del paso 2. La medición de B1 con 24 momentos tampoco la
repetí; sus dos casos con el marco real pasan.

## Segunda revisión

Versión revisada: `e01d147de1c54da9626abbf1e61c9c9ac052324a`. Veredicto: CAMBIOS. Los números de línea de
esta sección son de esa versión.

B1 a B5, N1 y N3 a N8 quedaron corregidos: repetí cada reproducción y ya no falla ninguna. La API y la
base no tienen nada pendiente. Quedan tres puntos nuevos, los tres de cambio corto. `./init.sh` pasa,
pero **Playwright completo termina con código 1**: 4 fallan y 272 pasan.

### Hallazgos que bloquean

#### B6. La unión con la 24 deja Playwright en rojo · gravedad alta, arreglo de una línea

- **Dónde:** `web/e2e/bitacora.spec.ts:93`.
- **Qué pasa:** `getByLabel("Cliente")` busca por fragmento. Con la campana en la pantalla también
  encuentra «Planificaciones registradas por **cliente**s: 1 sin leer» y Playwright se detiene por
  encontrar dos elementos. Falla en 1440, 1024, 768 y 390.
- **Es la prueba, no la pantalla.** Con `getByLabel("Cliente", { exact: true })` en mi copia pasan las
  20 pruebas de Bitácora en los cuatro anchos, incluido el resto de esa prueba, que hoy no llega a
  ejecutarse.

#### B7. «Reintentar» puede marcar todo como leído sin que nadie lo pida (R14) · gravedad media, regresión de N3

- **Dónde:** `web/src/lib/api/notificaciones.ts:295-305` y `:325-326`. El arreglo de N3 oculta el error
  de una marca cuando un sondeo posterior sale bien, pero `ultimaAccionFallidaRef` sigue guardando esa
  marca.
- **Cómo se reproduce**, con la aplicación completa:
  1. «Marcar todas» falla con 500.
  2. Un sondeo sale bien, el error desaparece y llega el lote «Recién llegado».
  3. Más tarde falla una consulta y aparece «No se pudieron cargar las planificaciones».
  4. La persona pulsa «Reintentar». Sale un segundo `POST /marcar-todas`, la campana queda en cero y se
     anuncia «Planificaciones marcadas como leídas.».
- **Consecuencia:** el lote nuevo queda leído sin que nadie lo abriera y la interfaz no permite
  deshacerlo. Con un solo lote pasa lo mismo: se repite la marca vieja en lugar de la consulta.
- **Cómo arreglarlo:** olvidar la acción fallida en el momento en que su error deja de mostrarse. Lo
  ensayé en mi copia: la reproducción pasa y las pruebas de la campana siguen en verde.

#### B8. Las pruebas de B5 no comprueban la parte de la caché (R15, C4) · gravedad media

El código se comporta bien en la aplicación. Lo que falta es una prueba que lo proteja.

- **`web/src/lib/ui/CampanaNotificaciones.test.tsx`, los dos casos «ni repinta la sesión anterior».**
  Después de `responderMarca()` usan `waitFor` para exigir cero claves, y eso ya se cumple antes de que
  la respuesta se procese. Al quitar `if (!activoRef.current) return;` de los dos `onSuccess`, siguen en
  verde. Mi prueba espera 200 ms y sí falla: al cerrar sesión reaparece la lista en la caché.
- **`web/src/lib/api/notificaciones.test.tsx`, `R15/B5 (hook)`.** Revisa la caché de la sesión 1, pero
  la respuesta tardía cae en la de la **sesión 2**: en ese mismo escenario la lista pasa de «Cuenta Dos»
  a «Norte». La guarda por sesión de `notificaciones.ts:187-191` no lo evita, porque al redibujar el
  hook TanStack Query cambia el `onSuccess` pendiente por el de la sesión nueva. En la aplicación no
  ocurre, porque el marco desmonta la campana al cambiar de cuenta (comprobado).
- **Cómo arreglarlo:** esperar a que la respuesta se procese antes de afirmar, revisar también la lista
  de la sesión activa y fijar la sesión al pulsar (por ejemplo, en el contexto de `onMutate`) o quitar
  esa guarda.

### Hallazgos que no bloquean

| # | Dónde | Qué pasa | Gravedad |
|---|---|---|---|
| N10 | `notificaciones.ts:149` | El `tag` es fijo. Según el estándar, un aviso con el mismo `tag` reemplaza al anterior sin volver a sonar, así que con la pestaña oculta un segundo lote puede pasar inadvertido. Un `tag` que incluya los ids de los lotes evita el duplicado entre pestañas y conserva cada aviso. Leído, no comprobado en un navegador real. | baja |
| N11 | pruebas | Sin prueba: `cancelQueries` al terminar «Marcar todas» y el ícono de éxito en las confirmaciones de las otras pantallas (poner la campana en todas no hace fallar las pruebas de la campana). | baja |
| N12 | `notificaciones.ts:88-93` | El comentario dice que hay un `QueryClient` por sesión. Hay uno para toda la aplicación, y por eso la entrada guarda `idSesion`. | baja |

N2 y N9 siguen como estaban. N2 lo resolvió el coordinador: R11 pide conservar esa lectura.

### Hallazgos anteriores, vueltos a probar

| Hallazgo | Resultado | Cómo lo comprobé |
|---|---|---|
| B1 | Corregido | 24 momentos de llegada con sondeos reales, en las mismas cuatro combinaciones de latencia: **96 de 96** con aviso (antes 61). Sale una sola vez y dura 6 s |
| B2 | Corregido | El lote 2 que llega en la respuesta avisa |
| B3 | Corregido para un lote | Su prueba ya exige el segundo `GET` y falla al quitar `cancelQueries` |
| B4 | Corregido | `focus` solo produce un `GET`; `focus` y `visibilitychange` juntos, también uno. No pisa una marca pendiente |
| B5 | Corregido en la aplicación | Cerrar con Escape e ir a otra pantalla, pasar a `cliente_editor`, cerrar sesión, y pasar a otra cuenta de monitoreo y volver. Pruebas incompletas: B8 |
| N1 | Corregido | 901 de 901 notificados (antes 500). Margen 500 y 9 999 hacen fallar sus pruebas |
| N3 | Corregido, con la regresión B7 | El error se retira con el siguiente sondeo bueno |
| N4 a N7 | Corregidos | Lectura y capturas. N5, N6 y N7, también con mutaciones |
| N8 | Corregido | Las seis mutaciones que antes sobrevivían ahora se detectan |

**Mutaciones sobre los arreglos**, en una copia:

- API: 5 de 5 detectadas. Son el margen 500, el margen 9 999, el rol en los dos casos de uso y la fase en
  la política `INSERT`.
- Web: 25 intentadas, 18 detectadas y 7 sobreviven. `activoRef` y la guarda de sesión del hook son B8;
  `cancelQueries` de «Marcar todas» y el ícono de éxito son N11. Las otras tres son barreras repetidas:
  `cancelQueries` en `onMutate`, la sesión en el componente y `cancelRefetch`.

### Regresiones y unión

| Punto | Resultado |
|---|---|
| `Toast.tsx` con segundo argumento | Los otros tres usos (`operacion.tsx:49`, `administracion.tsx:88`, `guardarMonitoreo.ts:236`) pasan solo el texto y conservan el ícono de éxito |
| `WeakMap` con un solo `QueryClient` | Pasar a otra cuenta de monitoreo y volver no mezcla listas ni repite avisos. 20 redibujos con los mismos datos dan un solo aviso |
| Campana en Bitácora, Administración (resumen, usuarios y clientes) y Viajes | Prueba propia en los cuatro anchos, 20 pasan: una sola campana, sin encimarse con otros controles, panel dentro de la pantalla y sin violaciones de axe, Escape devuelve el foco y una sola consulta |
| Menú | Bitácora y Administración conservan su destino y su marca de página activa |
| Migraciones | 0001 a 0014 aplicadas en orden sobre una base vacía propia. El esquema es igual al de `tracker_dev_12`, salvo las tablas internas de las pruebas |
| Contrato | `openapi.json` y `tipos.ts` iguales a lo que genera la API (42 rutas) |
| Choques de la unión | Solo suman lo de cada rama. Los archivos propios de la 12 no cambiaron desde `0bba00d` |
| Trazabilidad | 70 pruebas citadas, todas existen. Los 5 commits están en la rama |

### Checklist: lo que cambia respecto de la primera revisión

- [x] C2: una sola `in_progress` en la rama. La 24 figura como `spec_ready` a propósito
- [ ] C4: B4 ya tiene prueba y la de B3 prueba su nombre. Falta B8
- [x] C5: sin filas pendientes
- [x] C8, C9 y C10: auditoría, `stack-check` y formato en verde
- [x] C11: N4 y N5 corregidos
- [ ] Suite de navegador en verde: B6

### Resultados reales

| Comando | Resultado |
|---|---|
| `DATABASE_URL=…/tracker_dev_12 CARGO_BUILD_JOBS=4 ./init.sh` | **código 0**, 17:48–17:57. 615 pruebas de Rust (6 ignoradas) y 720 de la web en 81 archivos |
| `E2E_PUERTO=4175 playwright test`, en una copia | **código 1**, 18:02–18:10. 272 pasan y 4 fallan (B6) |
| Solo `e2e/bitacora.spec.ts` con el selector exacto, en la copia | código 0, 20 pasan |
| Mis pruebas de la API | 4 pasan |
| Mis pruebas de la web | pasan todas menos las que reproducen B7 y B8 |

En la copia arranqué Vite directamente en vez de con `pnpm vite`, para que pnpm no intentara instalar
dependencias. El resto de la configuración es la del repositorio.

Sigue sin comprobarse el aviso nativo en un navegador real y la web contra la API con una sesión de Clerk.

No cambié código, specs, pruebas ni capturas, y no hice commits. Creé y borré la base `rev12_union`.

## Primera revisión

Versión revisada: `b11827de663aff6426f6fd8732d2b99a720c5c73`, `git diff main...HEAD`. Veredicto: CAMBIOS.
Los números de línea de esta sección son de esa versión.

La base y la API cumplen: no encontré nada que corregir ahí. Lo que falta está en la web. R16 no se
cumple en la convivencia, una prueba citada en la trazabilidad no prueba lo que dice y una marca
pendiente puede mover a otra pantalla a quien ya no la pidió. `./init.sh` y Playwright están en verde,
así que ninguna prueba actual detecta estos fallos.

### Hallazgos que bloquean

#### B1. Con una copia nueva, los lotes que trae pueden no avisar (R16) · gravedad alta

- **Dónde:** `web/src/lib/api/notificaciones.ts:103`, `:112-115` y `:179-182`. Lo ya visto vive en el
  componente, no en la sesión. `web/src/lib/auth/marco.tsx:51` desmonta la campana mientras se revisa
  la sesión, y `web/src/lib/auth/con-clerk.tsx:136` borra la consulta.
- **Qué pasa:** en convivencia los lotes solo llegan con el importador. Cada copia cambia
  `ultimo_refresco`. Si el sondeo de la fase responde antes que el de los lotes, la campana se monta de
  nuevo, toma los lotes nuevos como ya vistos y no sale el aviso. El contador sí sube. R16 pide avisar
  cuando hay más viajes nuevos que «los ya vistos en la sesión», y la sesión no cambió.
- **Cómo se reproduce:** aplicación completa en `/despacho` con un lote. Se cambia `ultimo_refresco`,
  se agrega un lote y se recarga la fase. El botón dice «2 sin leer» y «Planificación de Nuevo: 3 viajes
  nuevos» no aparece. Si se recargan primero los lotes, sí aparece.
- **Medido:** con los sondeos reales (30 s y 60 s) y la copia llegando en 24 momentos distintos:

  | Latencia de la fase / de los lotes | Momentos con aviso |
  |---|---|
  | 30 ms / 40 ms | 12 de 24 |
  | 40 ms / 30 ms | 12 de 24 |
  | 30 ms / 400 ms | 13 de 24 |
  | 400 ms / 30 ms | 24 de 24 |

- Tras el corte no ocurre, porque `ultimo_refresco` deja de cambiar.

#### B2. Un lote que llega en la respuesta de una marca nunca avisa (R16) · gravedad media

- **Dónde:** `web/src/lib/api/notificaciones.ts:139` y `:155`. La respuesta de la marca se guarda
  completa como «ya vista» antes de compararla.
- **Cómo se reproduce:** hay un lote 1 sin leer. El servidor ya tiene un lote 2 que ningún sondeo ha
  traído. La persona marca el 1. La respuesta trae el 2 con 5 viajes nuevos: el contador queda en 1 y,
  120 s después, no hubo ningún aviso.

#### B3. La prueba del sondeo que empieza durante una marca no prueba nada (R16, C4) · gravedad media

- **Dónde:** `web/src/lib/api/notificaciones.test.tsx:325-388`, citada en `traceability.md` como
  «R16 (corr 1): si un sondeo empieza mientras el marcado sigue pendiente, no lo pisa».
- **Qué pasa:** la línea 368 lanza `focus`, pero TanStack Query solo escucha `visibilitychange`. El
  segundo `GET` nunca sale y el `if (resolverSondeoDuranteMarcado)` de la línea 381 se salta la
  comprobación.
- **Cómo se reproduce:** al quitar `cancelQueries` de los dos `onSuccess`, las pruebas de la campana,
  del hook y de «Mis viajes» siguen en verde.
- **El código sí es correcto hoy:** con una prueba que lanza `visibilitychange` y exige el segundo
  `GET`, la marca se conserva. Con la misma mutación, esa prueba falla (`expected 1 to be 0`).

#### B4. El refresco «al recuperar el foco de la ventana» está incompleto y sin prueba (R16, C4) · gravedad media

- **Dónde:** `web/src/lib/api/notificaciones.ts:172`.
- **Qué pasa:** `refetchOnWindowFocus` solo responde a `visibilitychange`. Al volver desde otra ventana
  sin haber ocultado la pestaña, algo normal con varios monitores, no se refresca. El proyecto ya conoce
  el caso: `web/src/lib/api/fase.ts` lo explica en un comentario y lo resuelve para la fase.
- **Cómo se reproduce:** `window.dispatchEvent(new Event("focus"))` deja un solo `GET`. Además, con
  `refetchOnWindowFocus: false` las pruebas siguen en verde: nada cubre esa parte de R16.
- **Alcance:** el retraso es de 30 s como máximo, porque el sondeo sigue.

#### B5. Una marca pendiente navega aunque la persona ya se fue o cambió de cuenta (R15) · gravedad media

- **Dónde:** `web/src/lib/ui/CampanaNotificaciones.tsx:73-91`. Después de `await marcarLeida` siempre
  cierra y navega.
- **Cómo se reproduce:**
  1. Pulsar un lote con el `POST` pendiente, cerrar con Escape e ir a `/incidencias`. Al responder, la
     persona termina en `/despacho`.
  2. Pulsar un lote con el `POST` pendiente y cambiar en la misma pestaña a una cuenta
     `cliente_editor`, que va a `/mis-viajes`. Al responder, la cuenta nueva termina en
     `/despacho?cliente_id=77&desde=2026-12…`, con el cliente de la cuenta anterior en la URL. La caché,
     ya vaciada, vuelve a tener la lista de la sesión anterior (`["notificaciones","planificaciones","sess_prueba_1"]`).
- **Alcance:** la segunda cuenta no ve esa lista (la clave lleva la sesión) y la guarda le impide ver
  Despacho.

### Hallazgos que no bloquean

| # | Dónde | Qué pasa | Gravedad |
|---|---|---|---|
| N1 | `0014_notificaciones.sql:49` | **Viajes perdidos por el margen de 500 ids.** Un alta de 900 viajes que confirma después de que se notificó el id 901 deja 500 notificados de 901. El código sigue la fórmula de R1 al pie de la letra, así que es un límite de la spec. Importa antes de `migracion-portal-cliente` (15) e `migracion-importar-informes` (16), que pueden crear altas grandes. | media, decisión del leader |
| N2 | `0004_auth_roles.sql:284-325` | **Un rol cliente sí puede leer por SQL directo** como `tracker_app` los lotes de sus clientes y las lecturas de monitoreo sobre esos lotes. Es la política anterior, y R11 pide conservar ese `SELECT`. No puede escribir, y la API responde 403. El encargo pedía que tampoco leyera por SQL: hace falta decidir si se cierra. | baja, decisión del leader |
| N3 | `notificaciones.ts:249` | Tras fallar una marca, el aviso «No se pudieron cargar las planificaciones» sigue aunque los sondeos siguientes salgan bien (comprobado a los 90 s). Solo se va con «Reintentar» u otra marca. | baja |
| N4 | `CampanaNotificaciones.tsx:283` | `text-ok` (verde) en «Avisos de escritorio activados». `docs/visual-direction.md` §9 reserva el verde para estados de la operación. Las capturas no lo muestran porque salen con el permiso bloqueado. | baja |
| N5 | `Toast.tsx:40`, `CampanaNotificaciones.tsx:253` | El aviso de lotes nuevos lleva el ícono `CircleCheck` de éxito, y el chip «N nuevos» usa el tono «programado» sin ícono. | baja |
| N6 | `notificaciones.ts:202` | El aviso de escritorio no lleva `tag`. Con dos pestañas abiertas salen dos iguales; el PHP sí usaba `tag`. Leído en el código, no reproducido. | baja |
| N7 | `CampanaNotificaciones.tsx:185-196` | Tres esqueletos con la misma etiqueta: un lector de pantalla repite «Cargando planificaciones» tres veces. | baja |
| N8 | pruebas | Cambios que ninguna prueba detecta: repetir avisos de lotes ya vistos, aviso de escritorio con la pestaña visible, navegar aunque falle la marca, `99+` desde 99, la condición de fase en la política `INSERT` y la comprobación de rol dentro del caso de uso. Las dos últimas son segundas barreras. | baja |
| N9 | commits `fdf17c5`, `05d8117` | Pruebas e implementación van en el mismo commit. El orden prueba-primero no se puede comprobar en el historial. Las demás features cerradas mezclan los dos estilos. | baja |

### Lo que pedía el encargo

| Punto | Resultado | Cómo lo comprobé |
|---|---|---|
| Nada se cuenta dos veces ni se pierde con procesos simultáneos | Cumple | Prueba propia: 3 procesos creando 360 viajes que confirman fuera de orden, 3 detectores y 2 personas marcando a la vez. 360 vínculos, suma de lotes 360, cada lote igual a sus vínculos, sin interbloqueos |
| Pasada que falla a medias | Cumple | Prueba existente y servidor real: con la tabla de vínculos ausente la pasada falla, la salud sigue en 200 y la siguiente recupera el viaje |
| Referencia inicial | Cumple | Al encender la fase queda en 1 (el viaje histórico) y no lo notifica |
| Ids fuera de orden y margen | Cumple la spec, con el límite de N1 | Prueba propia |
| Día del lote cerca de medianoche | Cumple | 05:59:59.999999Z va al 16 y 06:00:00Z al 17. Si la pasada corre a las 23:59:59, un `created_at` futuro se recorta al 16 |
| El `GET` no escribe | Cumple | Transacción `READ ONLY`. La mutación «el GET detecta» hace fallar su prueba |
| Rol cliente por la API | Cumple | 403 en las cuatro rutas, en las dos fases |
| Rol cliente por SQL directo | No escribe, sí lee (N2) | Prueba propia como `tracker_app` |
| `tracker_servicio` solo ejecuta la pasada | Cumple | Mutaciones de `EXECUTE` y pasada completa con una conexión que es `tracker_servicio` |
| Escritura nativa apagada | Cumple | Servidor real: sin referencia ni lotes. Las marcas dan 503 y el `INSERT` directo da `42501` |
| Cada persona guarda solo su avance | Cumple | RLS: las filas ajenas no se actualizan. Quitar la condición de usuario propio hace fallar R11 |
| Un sondeo viejo no deshace una marca | Cumple el código, falta la prueba (B3) | Prueba propia |
| Avisos repetidos | No los vi en una sola pestaña. Sin prueba (N8) y con N6 | Lectura y mutación |
| Permiso del navegador solo por acción | Cumple | Pedirlo al montar hace fallar su prueba |
| Cambio de cuenta | Lotes y vistos no pasan. Falla B5 | Prueba propia |
| Foco y 390 px | Cumple | Playwright en 4 anchos, axe y captura de 390 |
| Textos y tokens | Cumple salvo N4 y N5 | Búsqueda de valores sueltos sin resultados reales |
| Espera en `entorno.tsx` | Cumple, no tapa una falla real | Si la lista nunca se pide, las pruebas fallan a los 4 s con el mensaje de la aserción. Con un reintento automático añadido fallan 3. Sin el cambio, las 115 pruebas de los cuatro archivos pasaron dos veces aquí: la falla original solo aparece con la máquina cargada |
| Pruebas de `traceability.md` | 57 citas, todas existen. B3 no prueba su nombre | Búsqueda de cada nombre y mutaciones |

**Mutaciones**, en una copia fuera del worktree:

- API: 17 intentadas, 13 detectadas y 3 sobreviven. La otra no compiló.
- Web: 19 intentadas, 11 detectadas y 8 sobreviven. Entre ellas están B3 y B4.

### Checklist C2 — Estado coherente

- [x] Solo 1 feature `in_progress`
- [x] `progress/current.md` describe la sesión activa

### Checklist C3 — Arquitectura

- [x] `domain/notificaciones.rs` no importa SQLx ni Axum
- [x] Casos de uso, consultas y rutas en sus capas, igual que los demás recursos
- [x] La agrupación vive en SQL y no en `domain` como planeaba el design §3. Está explicada en el informe: el servicio no puede elegir viajes

### Checklist C4 — TDD

- [ ] Cada requisito tiene pruebas que lo nombran, pero el foco de R16 no tiene ninguna (B4) y una prueba no comprueba su nombre (B3)
- [ ] Orden prueba-primero no comprobable en el historial (N9)

### Checklist C5 — Trazabilidad

- [x] Sin filas pendientes. La palabra aparece solo en nombres de prueba y en la regla
- [x] Commits con el formato del proyecto y sus R-ids

### Checklist C6 — Spec aprobada

- [x] `status: approved`, casilla marcada y enmiendas técnicas reaprobadas por delegación

### Checklist C7 — Sin código huérfano

- [x] N/A: no reemplaza nada de la app nueva

### Checklist C8 — Seguridad

- [x] `audit-deps` en 0. No auditó los `composer.lock` de `legacy/` porque falta composer
- [x] Sin secretos en el diff (búsqueda por patrones; `gitleaks` no está instalado)
- [x] Entradas nuevas validadas, con pruebas de rechazo y anotadas en `docs/security.md`
- [x] Autorización con pruebas de acceso denegado
- [x] Ningún control desactivado

### Checklist C9 — Stack y dependencias

- [x] Sin cambios en manifiestos ni lockfiles. `stack-check` sin avisos

### Checklist C10 — Formato

- [x] `scripts/format --check` sobre los archivos de la feature: OK formato al día
- [x] El SQL, sin formateador, está ordenado y legible

### Checklist C11 — Producto y diseño

- [x] Vocabulario y reglas de `docs/product.md`
- [ ] Solo tokens del sistema: sí. Uso del verde y del ícono de éxito fuera de su significado (N4, N5)
- [x] Estados vacío, cargando, error, solo lectura y contenido largo cubiertos
- [x] 44 × 44 px, foco de vuelta al botón, Escape y axe sin violaciones en el panel
- [x] La campana va en una fila propia sobre el encabezado. `docs/visual-direction.md` §4 la pone entre las herramientas del título, pero la enmienda del design lo decidió así

### Resultados reales

| Comando | Resultado |
|---|---|
| `DATABASE_URL=…/tracker_dev_12 CARGO_BUILD_JOBS=4 ./init.sh` | **código 0**, 16:05–16:10. 508 pruebas de Rust (6 ignoradas) y 605 de la web en 71 archivos |
| `E2E_PUERTO=4175 pnpm --dir web test:e2e` | **código 0**, 224 pasan en 7.0 min |
| `bash scripts/audit-deps` | código 0 |
| Mis pruebas de la API (concurrencia, margen, RLS, medianoche) | 4 pasan |
| Mis pruebas de la web | fallan las que reproducen B1, B2, B4, B5 y N3 |
| Servidor real con el detector, rol `tracker_servicio`, base desechable | fase apagada, encendido, altas, fallo, recuperación y apagado con código 0 |

Final de `./init.sh`:

```
✅ Tests pasados (300 s)
✅ Lint sin errores
✅ Código con formato
✅ Typecheck sin errores
✅ Sin vulnerabilidades sobre el umbral (o solo riesgos aceptados y vigentes)
✅ Todo verde. Listo para trabajar.
  Features: 13/24 completadas | 0 pendientes
CODIGO_INIT=0
```

### Lo que no pude comprobar

- El aviso nativo de escritorio en un navegador real: en Playwright el permiso sale bloqueado.
- La web contra la API real con una sesión de Clerk. Las pruebas e2e usan una API sintética.
- N6 en dos pestañas reales.

### Estado en que dejo el worktree

No cambié código, specs ni pruebas, ni hice commits. Playwright reescribió
`campana-1440.png` y `campana-390.png`, que quedan sin commit. Borré la base que creé para el servidor.
Leí `prerevision.md` después de mi propia lectura: no menciona B1 a B5.

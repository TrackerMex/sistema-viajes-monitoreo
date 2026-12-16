# review: migracion-notificaciones

Fecha: 2026-12-16 (America/Mexico_City)
Versión revisada: `b11827de663aff6426f6fd8732d2b99a720c5c73`, `git diff main...HEAD`
Veredicto: **CAMBIOS** (rechazado)

La base y la API cumplen: no encontré nada que corregir ahí. Lo que falta está en la web. R16 no se
cumple en la convivencia, una prueba citada en la trazabilidad no prueba lo que dice y una marca
pendiente puede mover a otra pantalla a quien ya no la pidió. `./init.sh` y Playwright están en verde,
así que ninguna prueba actual detecta estos fallos.

## Hallazgos que bloquean

### B1. Con una copia nueva, los lotes que trae pueden no avisar (R16) · gravedad alta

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

### B2. Un lote que llega en la respuesta de una marca nunca avisa (R16) · gravedad media

- **Dónde:** `web/src/lib/api/notificaciones.ts:139` y `:155`. La respuesta de la marca se guarda
  completa como «ya vista» antes de compararla.
- **Cómo se reproduce:** hay un lote 1 sin leer. El servidor ya tiene un lote 2 que ningún sondeo ha
  traído. La persona marca el 1. La respuesta trae el 2 con 5 viajes nuevos: el contador queda en 1 y,
  120 s después, no hubo ningún aviso.

### B3. La prueba del sondeo que empieza durante una marca no prueba nada (R16, C4) · gravedad media

- **Dónde:** `web/src/lib/api/notificaciones.test.tsx:325-388`, citada en `traceability.md` como
  «R16 (corr 1): si un sondeo empieza mientras el marcado sigue pendiente, no lo pisa».
- **Qué pasa:** la línea 368 lanza `focus`, pero TanStack Query solo escucha `visibilitychange`. El
  segundo `GET` nunca sale y el `if (resolverSondeoDuranteMarcado)` de la línea 381 se salta la
  comprobación.
- **Cómo se reproduce:** al quitar `cancelQueries` de los dos `onSuccess`, las pruebas de la campana,
  del hook y de «Mis viajes» siguen en verde.
- **El código sí es correcto hoy:** con una prueba que lanza `visibilitychange` y exige el segundo
  `GET`, la marca se conserva. Con la misma mutación, esa prueba falla (`expected 1 to be 0`).

### B4. El refresco «al recuperar el foco de la ventana» está incompleto y sin prueba (R16, C4) · gravedad media

- **Dónde:** `web/src/lib/api/notificaciones.ts:172`.
- **Qué pasa:** `refetchOnWindowFocus` solo responde a `visibilitychange`. Al volver desde otra ventana
  sin haber ocultado la pestaña, algo normal con varios monitores, no se refresca. El proyecto ya conoce
  el caso: `web/src/lib/api/fase.ts` lo explica en un comentario y lo resuelve para la fase.
- **Cómo se reproduce:** `window.dispatchEvent(new Event("focus"))` deja un solo `GET`. Además, con
  `refetchOnWindowFocus: false` las pruebas siguen en verde: nada cubre esa parte de R16.
- **Alcance:** el retraso es de 30 s como máximo, porque el sondeo sigue.

### B5. Una marca pendiente navega aunque la persona ya se fue o cambió de cuenta (R15) · gravedad media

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

## Hallazgos que no bloquean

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

## Lo que pedía el encargo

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

## Checklist C2 — Estado coherente

- [x] Solo 1 feature `in_progress`
- [x] `progress/current.md` describe la sesión activa

## Checklist C3 — Arquitectura

- [x] `domain/notificaciones.rs` no importa SQLx ni Axum
- [x] Casos de uso, consultas y rutas en sus capas, igual que los demás recursos
- [x] La agrupación vive en SQL y no en `domain` como planeaba el design §3. Está explicada en el informe: el servicio no puede elegir viajes

## Checklist C4 — TDD

- [ ] Cada requisito tiene pruebas que lo nombran, pero el foco de R16 no tiene ninguna (B4) y una prueba no comprueba su nombre (B3)
- [ ] Orden prueba-primero no comprobable en el historial (N9)

## Checklist C5 — Trazabilidad

- [x] Sin filas pendientes. La palabra aparece solo en nombres de prueba y en la regla
- [x] Commits con el formato del proyecto y sus R-ids

## Checklist C6 — Spec aprobada

- [x] `status: approved`, casilla marcada y enmiendas técnicas reaprobadas por delegación

## Checklist C7 — Sin código huérfano

- [x] N/A: no reemplaza nada de la app nueva

## Checklist C8 — Seguridad

- [x] `audit-deps` en 0. No auditó los `composer.lock` de `legacy/` porque falta composer
- [x] Sin secretos en el diff (búsqueda por patrones; `gitleaks` no está instalado)
- [x] Entradas nuevas validadas, con pruebas de rechazo y anotadas en `docs/security.md`
- [x] Autorización con pruebas de acceso denegado
- [x] Ningún control desactivado

## Checklist C9 — Stack y dependencias

- [x] Sin cambios en manifiestos ni lockfiles. `stack-check` sin avisos

## Checklist C10 — Formato

- [x] `scripts/format --check` sobre los archivos de la feature: OK formato al día
- [x] El SQL, sin formateador, está ordenado y legible

## Checklist C11 — Producto y diseño

- [x] Vocabulario y reglas de `docs/product.md`
- [ ] Solo tokens del sistema: sí. Uso del verde y del ícono de éxito fuera de su significado (N4, N5)
- [x] Estados vacío, cargando, error, solo lectura y contenido largo cubiertos
- [x] 44 × 44 px, foco de vuelta al botón, Escape y axe sin violaciones en el panel
- [x] La campana va en una fila propia sobre el encabezado. `docs/visual-direction.md` §4 la pone entre las herramientas del título, pero la enmienda del design lo decidió así

## Resultados reales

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

## Lo que no pude comprobar

- El aviso nativo de escritorio en un navegador real: en Playwright el permiso sale bloqueado.
- La web contra la API real con una sesión de Clerk. Las pruebas e2e usan una API sintética.
- N6 en dos pestañas reales.

## Estado en que dejo el worktree

No cambié código, specs ni pruebas, ni hice commits. Playwright reescribió
`campana-1440.png` y `campana-390.png`, que quedan sin commit. Borré la base que creé para el servidor.
Leí `prerevision.md` después de mi propia lectura: no menciona B1 a B5.

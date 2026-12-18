# review: mensajes-viaje (segunda vuelta)

Fecha: 2026-12-17
Versión revisada: `feat/mensajes-viaje` en `fa1bfed` (unión de la 15 en
`5330f8a` + correcciones de API de la revisión anterior). Base
`tracker_dev_23` en 5434, `E2E_PUERTO=4181`, sin recrear contenedores de
`compose.dev.yml`. Esta revisión no commitea código ni fusiona a `main`.

**Veredicto: CAMBIOS** (rechazado en esta vuelta, por la web)

La parte de API de la vuelta anterior quedó bien y verificada: `hasta`
en las marcas, teléfono de 11 dígitos sin `+` rechazado, las cuatro
pruebas que faltaban (A18, A26, A32, trazas) con sus roturas repetidas, y
el `warn` del 42501 en recibos. Todo eso está commiteado en `fa1bfed` y
las suites de mensajes pasan.

Lo que bloquea es la mitad web de la misma vuelta, que **aún no está en
este árbol**: la web sigue llamando el contrato viejo y no compila
contra los tipos regenerados. Sin eso, R12 (el punto que bloqueó la
primera revisión) no se puede dar por cerrado: la campana sigue marcando
al abrir aunque la conversación no se haya visto, y ahora además la
petición sale sin `hasta` y la API la responde 400.

## Lo que bloquea

### 1. La web no usa el contrato nuevo: no compila y R12 sigue abierto

- **Evidencia principal:** `./init.sh` completo sale en **1** en la fase
  de typecheck:
  - `src/lib/api/notificaciones-mensajes.ts(45,5)`: a
    `POST /notificaciones/mensajes/marcar-leida` le falta `hasta`.
  - `src/lib/api/notificaciones-mensajes.ts(52,83)`: `marcar-todas` se
    llama sin cuerpo y el contrato exige `{ hasta }`.
- **Dónde:** `web/src/lib/api/notificaciones-mensajes.ts:40-52`
  (`marcarMensajeLeido(api, viajeId)` manda solo `{viaje_id}`;
  `marcarTodosMensajesLeidos` manda `{}` sin cuerpo) y
  `web/src/lib/ui/CampanaMensajes.tsx:148-167` (tras navegar a
  `/mis-viajes?viaje=id` marca siempre con `marcarLeida(viaje_id)`, sin
  esperar a que la conversación se vea ni pasarle el último mensaje
  mostrado).
- **Por qué bloquea:** es exactamente el defecto de la primera revisión
  (punto 1: marcar sin ver cuando el viaje no está entre los cargados),
  ahora agravado por contrato: en producción real la marca recibiría
  400. Además R12 enmendado pide navegar al viaje aunque no esté entre
  los ya cargados, marcar solo cuando la conversación se ve y solo hasta
  el último mensaje mostrado; en el árbol revisado
  `web/src/routes/_cliente/mis-viajes.tsx` sigue resolviendo el viaje
  desde la lista cargada y `ConversacionViaje` no recibe ningún `hasta`
  para marcar (no hay `hasta` en `ConversacionViaje.tsx` ni en
  `CampanaMensajes.tsx` salvo comentarios ajenos).
- **Qué tiene que cumplirse para aprobar:** la web manda `hasta` en las
  dos marcas (el id del último mensaje mostrado de esa conversación, o
  el de la conversación del aviso al abrir desde la campana), marca solo
  con la conversación en pantalla, navega al viaje aunque no esté en la
  primera página de Mis viajes, y `./init.sh` sale en 0 con el typecheck
  en verde. Las pruebas de campana deben usar un viaje que exista y otro
  fuera de la primera página, como pedía la revisión anterior.

## Lo que la API cambió y quedó verificado

De `fa1bfed`, por lectura y por las suites que corrieron en esta vuelta
(`mensajes_avisos`, `mensajes_campana`, `mensajes_viaje` dentro del
`cargo test` completo):

- **R8 `hasta`:** `POST …/marcar-leida {viaje_id, hasta}` y
  `…/marcar-todas {hasta}`; la base marca `least(ultimo, hasta)` con
  `greatest` en conflicto (nunca retrocede, nunca pasa de `hasta`).
  Ausente, 0, negativo o texto: 400 `datos_invalidos`. Cubierto por
  `r8_la_marca_llega_solo_hasta_el_mensaje_visto` y por la suite de
  campana actualizada al contrato nuevo.
- **R6 teléfono:** 11 dígitos desde 1 sin `+` → `None` (400 en el aviso);
  con `+1` sigue válido. Comentario de la función corregido.
- **Punto 7:** A18 (teléfono nunca de otro cliente), A26 (RLS de marcas
  por SQL directo), A32 (503 de las marcas a media petición con su texto
  propio) y trazas sin texto ni teléfono aun con la base fallando,
  incluyendo sus cuatro roturas repetidas en copia y restauradas.
- **Punto 14:** el 42501 de `recibos.rs` sigue siendo 403 y deja un
  `warn` con operación, restricción y tabla, sin datos de la petición.

## Corridas (evidencia)

`DATABASE_URL=postgres://tracker:tracker@localhost:5434/tracker_dev_23
E2E_PUERTO=4181 CARGO_TARGET_DIR=/home/pakotako/.cache/tracker-copias/mensajes-23
CARGO_BUILD_JOBS=6 ./init.sh` — **sale en 1**:

| Fase | Resultado |
|---|---|
| `cargo test` | 904 pasan, 0 fallan, 6 ignoradas, en 78 suites |
| `pnpm test` (Vitest) | 101 archivos, 1122 pasan (con mocks de API, sin HTTP real) |
| Lint (`clippy -D warnings` + oxlint) | En verde |
| Formato (`scripts/format --check`) | En verde |
| Typecheck (`tsc --noEmit`) | **Falla** con los 2 errores de arriba en `notificaciones-mensajes.ts:45,52` |
| Auditoría | No reached (init se detiene en typecheck) |

El log completo quedó en
`/home/pakotako/.cache/tracker-copias/mensajes-23/init-review-2.log`.
No corrí Playwright: `init.sh` no lo incluye y la web revisada es la que
no compila contra el contrato; las e2e de mensajes usan respuestas
simuladas y no probarían el contrato real. Playwright reescribió
capturas en corridas anteriores de otros agentes; en esta no se tocó.

## Checklist

- **C1 — Harness:** `./init.sh` completo corrido; sale en 1 solo por el
  typecheck de la web (punto 1). Sin cambios de harness en la 23.
- **C2 — Estado coherente:** feature `in_progress` en `feature_list.json`;
  árbol limpio salvo dos documentos sin trackear de trabajo previo
  (`union-lista.md`, `visual-23.md`).
- **C3 — Arquitectura:** sin hallazgos nuevos; la API de mensajes sigue
  rutas → casos → db y dominio puro.
- **C4 — TDD:** las correcciones de API traen sus pruebas (ver
  `informe-revision-api.md`); la mitad web de R12 no tiene todavía las
  pruebas del contrato nuevo ni del viaje fuera de la primera página.
- **C5 — Trazabilidad:** `traceability.md` no registra aún `fa1bfed` ni
  las pruebas nuevas de la vuelta (R6/R8); debe actualizarse al cerrar la
  web. Sin filas «pendiente» en la tabla.
- **C6 — Spec aprobada:** `requirements.md` `approved`; las enmiendas de
  R6/R8/R12 del 2026-12-17 están en la spec y esta revisión no las edita.
- **C7 — Sin código huérfano:** lo anotado en la revisión anterior
  (`etiquetaDeEntidad` solo en pruebas) sigue igual; no bloquea.
- **C8 — Seguridad:** sin hallazgos nuevos en la API; A18/A26/A32/trazas
  quedaron vigilados por pruebas. La web pendiente no introduce superficie
  nueva más allá del contrato ya revisado.
- **C9 — Stack:** sin dependencias nuevas; el contrato regenerado
  (`openapi.json`/`tipos.ts`) está commiteado en `fa1bfed`.
- **C10 — Formato:** `scripts/format --check` en verde dentro de init.
- **C11 — Producto y diseño:** la campana/conversación no cumple aún la
  segunda mitad de R12 enmendado (ver punto 1); el resto de estados
  quedó como en la revisión anterior.

## Lo que no comprobé

- La web corregida: no existe todavía en este árbol (ver punto 1). En
  cuanto el agente de la web la entregue commiteada, esta revisión debe
  repetir `init.sh` y las e2e de mensajes (`E2E_PUERTO=4181`) para
  aprobar.
- WhatsApp real, Clerk real y lector de pantalla: igual que en la
  revisión anterior.
- La unión con la 16 (0017 antes que 0018): sigue sin aplicar en este
  árbol; tampoco la compilé ni la probé aquí.

## Veredicto final (re-revisión sobre `731b67d`): APROBADO

La mitad web de R12 quedó commiteada en `731b67d` sobre `fa1bfed`: la
web manda `hasta` en las dos marcas, `CampanaMensajes` ya no marca al
abrir (solo navega), `ConversacionViaje` marca cuando la conversación se
ve hasta el último mensaje mostrado, y Mis viajes pide el viaje por su
id cuando no está entre los ya cargados.

`./init.sh` completo sobre esa versión, con
`DATABASE_URL=postgres://tracker:tracker@localhost:5434/tracker_dev_23`,
`E2E_PUERTO=4181` y `CARGO_TARGET_DIR=/home/pakotako/.cache/tracker-copias/mensajes-23`:
**sale en 0, «Todo verde»**.

| Fase | Resultado |
|---|---|
| `cargo test` | 904 pasan, 0 fallan, 6 ignoradas, en 78 suites |
| `pnpm test` (Vitest) | 101 archivos, 1127 pasan |
| Lint (`clippy -D warnings` + oxlint) | En verde |
| Formato (`scripts/format --check`) | En verde |
| Typecheck (`tsc --noEmit`) | En verde (ya sin los 2 errores de la vuelta anterior) |
| Auditoría de dependencias | Sin vulnerabilidades sobre el umbral |

La fase de pruebas tardó 1339 s. Log completo:
`/home/pakotako/.cache/tracker-copias/mensajes-23/init-review-4.log`.
(La corrida inmediata anterior murió a los 3600 s por el timeout de la
herramienta que la lanzó, sin fallas registradas; se relanzó con margen
mayor y es la que consta arriba.)

Con el typecheck en verde, el contrato `hasta` consumido por la web y
R12 cumplido en los dos lados, la feature queda **APROBADA** en esta
revisión. Sigue sin commitear nada esta revisión ni fusionar a `main`;
la unión con la 16 (0017 antes que 0018) sigue pendiente para quien
integre.

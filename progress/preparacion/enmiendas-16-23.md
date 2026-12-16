# Enmiendas técnicas 16 y 23 — salida

2026-12-16. Solo se editaron `specs/migracion-importar-informes/` y `specs/mensajes-viaje/` (requirements, design y tasks de cada una; `traceability.md` sin cambios). Sin código, sin commits, sin tocar casillas de aprobación ni reglas de negocio. Cada decisión lleva la nota «enmienda técnica del leader, 2026-12-16». Formato aplicado con `bash scripts/format`; `git diff --check` limpio.

Piezas verificadas con `git show` antes de citarlas: en la rama 14 (`feat/migracion-administracion`), `EnvioDeAlta` y el formato de versión de `envio.rs`, y el patrón 405 de `administracion.rs`/`respuestas.rs`; en la rama 12 (`feat/migracion-notificaciones`), `EscrituraDeNotificaciones`, el mensaje `SoloLecturaNotificaciones` y el patrón 405 de `notificaciones.rs`/`respuestas.rs`. Lo de la 15 y la 19 se cita como «de la 15» / «de la 19».

## 16 · importar e informes

- **C16-1** — `requirements.md:28`, `design.md:37,61`, `tasks.md:46`: la 16 agrega a `AppError` `limite_excedido` (413) y `archivo_invalido` (422); el 429 con `Retry-After` es la variante `Limite` de la 19 (citada de la 19; la 16 la crea solo si al empezar no existe).
- **C16-2** — `requirements.md:28`, `design.md:38,58`, `tasks.md:47`: altas en JSON con `EnvioDeAlta` de la 14 (verificado: `api/src/routes/envio.rs` en su rama); archivos con extractor nuevo `EnvioArchivo` (sesión, rol, escritura nativa, clave, multipart acotado); versión con el formato que ya valida `envio.rs` (entrecomillada, ≤128 `[A-Za-z0-9_-]`); recibo sin versión lleva la cadena vacía.
- **C16-3** — `requirements.md:40`, `design.md:37`, `tasks.md:46`: el 409 usa el mensaje sin «viaje» que agrega la 15 («Alguien cambió estos datos mientras los editabas. Vuelve a cargarlos y revisa tus cambios.», citado de la 15); la acción para recuperar la vista la pone la web.
- **C16-4** — `design.md:93`, `tasks.md:127`: dos fases — lectura repetible para calcular y mostrar; guardado en transacción de escritura que confirma la fase, bloquea la identidad, recalcula y compara la versión (como R22); sin instantánea única entre ambas.
- **C16-5** — `requirements.md:46`, `design.md:90`, `tasks.md:121`: el diseño da la expresión de cada categoría (completado a tiempo/con retraso solo por descarga y regreso requerido; cancelado, en curso, pendiente por estado); la regla de retraso de la 5 solo divide los completados; los cinco conteos suman el total.
- **C16-6** — `requirements.md:27`, `design.md:83,145`, `tasks.md:41`: los eventos sin viaje (plantilla, lote, informe, unidad nueva) reutilizan el escritor de eventos sin viaje de la 15 (citado de la 15); la migración prevista `0017` agrega las políticas de plantilla, lote e informe.
- **C16-7** — `requirements.md:39`, `design.md:76,84`, `tasks.md:97`: los diagnósticos de la vista previa viven en una tabla auxiliar nativa fuera del catálogo del importador, que el importador no toca.
- **C16-8** — `design.md:16`: el extractor usa el pool de la API; no hay otro pool.
- **C16-9** — `requirements.md:37`, `design.md:73`, `tasks.md:85`: «horarios anteriores a hoy» y el tope de 20 tramos vienen del alta de la 15, no de la 13.
- **C16-10** — `design.md:61` (nota en §4), `tasks.md:58,66`: la primera tarea de R8 es una comprobación previa con prueba de si calamine distingue una fórmula de un valor; si no, la fórmula se rechaza al inspeccionar el XML del libro. El resultado de esa comprobación queda pendiente de ejecutarla al implementar.
- **C16-11** — `design.md:135`, `tasks.md:252`: R40 nombra el libro versionado `api/tests/fixtures/importaciones/preview-rows.xlsx` y el programa que lo genera, `scripts/generar-libro-preview`, que crea esta feature.
- **Migración prevista `0017`** — `design.md:83,145`.

## 23 · mensajes del viaje

- **C23-1** — `requirements.md:42,53,64`, `design.md:27`, `tasks.md:27,45`: enviar y avisar usan `EnvioDeAlta` de la 14 (sin `If-Match`); marcar como leído no lleva clave ni recibo, igual que en la 12.
- **C23-2** — `requirements.md:64`, `design.md:24`, `tasks.md:56`: las dos marcas usan `EscrituraDeNotificaciones` de la 12 (verificado en su rama: alias en `api/src/routes/escritura.rs`, mensaje en `api/src/error.rs`), con el mensaje de las marcas de la 12.
- **C23-3** — `requirements.md:48,52`, `design.md:25`, `tasks.md:32`: el 405 sale en JSON con `Allow` siguiendo el patrón de la 12 y la 14, verificado en sus ramas (`method_not_allowed_fallback` con `AppError::MetodoNoPermitido`; `solo_get` con `Allow: GET` en rutas de lectura; `sin_head` de la 14 con `Allow: GET,POST`).
- **C23-4** — `requirements.md:65`, `design.md:28,33`, `tasks.md:62`: el evento de una regla lleva `actor_id` nulo y `regla_proponente` con valor; la 23 crea su escritor y su política, solo para `tracker_servicio`; cómo abre la transacción el motor es de la 18.
- **C23-5** — `requirements.md:71`, `design.md:35`, `tasks.md:69`: el área de texto es de la 23, salvo la variante multilínea que la 15 ya haya dejado en `Campo.tsx`, que se reutiliza si está al empezar.
- **C23-6** — `requirements.md:58`, `design.md:31`: teléfono por `viajes.unidad_id` → `unidades.operador_id` → `operadores.telefonos`; sin operador o sin teléfono, respaldo en `unidades.telefonos`; si tampoco hay, lo que R6 ya dice (400 `datos_invalidos`).
- **C23-7** — `requirements.md:64`, `design.md:27`, `tasks.md:56`: `marcar-todas` admite cuerpo vacío o `{}`; un campo de más es 400 `datos_invalidos`.
- **Migración prevista `0018`** — `design.md:53`.

## Lo que quedó sin aplicar o no se pudo forzar tal cual

- **C16-6 (escritor sin viaje de la 15): no existe hoy.** Verificado con `git show feat/migracion-portal-cliente:api/src/db/eventos.rs` y en el worktree de la 15: solo hay `registrar` y `registrar_en_seguimiento`, ambos con viaje. La spec lo cita como «de la 15» según la decisión, y la migración 0017 agrega las políticas; si al empezar la 16 ese escritor sigue sin existir, la 16 tendrá que crearlo (anotado aquí, no forzado en la spec más allá de la cita).
- **C16-3 (mensaje de conflicto de la 15): existe solo sin commitear.** En la rama `feat/migracion-portal-cliente` el mensaje sigue siendo «El viaje cambió. Revisa los datos antes de guardar.»; la variante sin «viaje» (`ConflictoDelPortal`: «Alguien cambió estos datos mientras los editabas…») está en el worktree de la 15, aún sin commit. Citada como «de la 15» según la decisión.
- **C23-3 (`Allow` en rutas solo-POST): ni la 12 ni la 14 lo resuelven.** Ambos routers de escritura usan `method_not_allowed_fallback` con `AppError::MetodoNoPermitido` (JSON 405 sin `Allow`); el `Allow` explícito solo aparece en `solo_get` (`GET`) y en `sin_head` de la 14 (`GET,POST`). Por eso la spec deja el `Allow: POST` de las rutas solo-POST como pieza de la 23, citando el patrón común para el resto.
- **C23-5 (multilínea de la 15): existe solo sin commitear.** La rama `feat/migracion-portal-cliente` no trae la variante en `Campo.tsx` (verificado con `git show`), pero el worktree de la 15 sí la trae en `web/src/lib/ui/Campo.tsx` (tipo `multilinea`), aún sin commit. La redacción condicional de la decisión cubre ambos casos.
- **C16-10 queda como tarea previa**, no como hecho: si calamine no distingue fórmulas, el diseño ya prevé la inspección del XML.

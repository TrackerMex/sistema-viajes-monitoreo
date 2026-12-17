# Encargo: correcciones de la API (23, tracker-oc2)

Lee `encargo-revision-comun.md`. **No edites nada hasta que exista `progress/mensajes-viaje/union-lista.md`**: otro agente está uniendo la 15 en este worktree. Mientras, lee la revisión y el código.

Archivos tuyos: `api/src/{domain,casos,db,routes}/…mensajes…`, `api/src/db/recibos.rs`, `api/tests/mensajes_*.rs`, `db/migrations/0018_mensajes_viaje.sql` solo si hace falta, `docs/{api-v2,security}.md` en lo de mensajes, y `web/src/lib/api/{openapi.json,tipos.ts}` regenerados con `pnpm generar:api` (hazlo primero, para no frenar a la web, y deja `contrato-marcas-listo.md`).

1. **`hasta` en las marcas (R8).** Pruebas: un mensaje posterior a `hasta` sigue sin leer; `hasta` viejo no hace retroceder; `hasta` mayor que todo marca hasta el último que exista, no más allá (el que llegue después sigue sin leer); `hasta` de un mensaje de otro viaje no marca nada que no toque; ausente, 0, negativo o texto da 400; `marcar-todas` respeta el aislamiento entre clientes.
2. **Teléfono (R6).** 11 dígitos que empiezan con 1 y sin `+`: 400. Con `+1` siguen valiendo. Corrige el comentario de la función.
3. **Pruebas que faltan (punto 7 de la revisión).** El teléfono nunca sale de un operador de otro cliente (A18); la base no deja leer las marcas de otra persona (A26); el 503 de las marcas lleva su texto propio si la fase se apaga a media petición (A32); ni el texto del mensaje ni el teléfono llegan a las trazas, tampoco cuando falla la base. Repite esas roturas en una copia y comprueba que ahora caen.
4. **`recibos.rs` (punto 14).** Un permiso negado por la base sigue dando 403, pero deja una línea `warn` con la operación y la restricción o tabla, sin datos de la petición.

Corre las suites `mensajes_*`, las que usan `recibos.rs` y clippy. Sin commit. Informe `informe-revision-api.md` con prueba, resultado y roturas. Deja `listo-revision-api.md`.

# Encargo: los mensajes en la Bitácora general (23)

Rol: implementer. Trabajas en el worktree `mensajes-23`, a la vez que otras dos personas: no toques `ConversacionViaje*`, `DialogoAvisoOperador*`, `Campana*`, `notificaciones*` ni nada de `api/` o `db/`.

Lee `contrato-listo.md` (último punto), R9 de `specs/mensajes-viaje/requirements.md`, `db/migrations/0018_mensajes_viaje.sql` y cómo etiqueta hoy `web/src/lib/dominio/bitacora.ts` los eventos de la 12, la 14 y la 24.

1. Las entidades `mensaje` y `aviso_operador`, y las acciones `mensaje_enviado` y `aviso_operador_whatsapp`, salen con nombre en español de México en la línea, en los filtros y en el detalle. Lo mismo los valores de `origen`. Usa las palabras de `docs/product.md`.
2. Un evento sin persona pero con regla muestra la regla como autor, no un hueco.
3. Ningún evento muestra el texto del mensaje, el teléfono ni la dirección de WhatsApp. Si el dato llegara por error, la pantalla no lo enseña: pruébalo.
4. Un código que la web no conoce se sigue mostrando sin romper la pantalla.

Archivos: `web/src/lib/dominio/bitacora.ts` y su prueba; si hace falta, la prueba de la pantalla de Bitácora. Prueba roja primero, con R9 en el nombre. Corre `typecheck`, `lint` y las pruebas de bitácora. Informe: `informe-bitacora.md`. Cumple `AGENTS.md` §4, incluida la de secretos. Sin commit. Responde solo `done`.

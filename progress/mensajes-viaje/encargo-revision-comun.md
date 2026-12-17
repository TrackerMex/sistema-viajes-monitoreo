# Correcciones de la revisión independiente (23): lo común

Lee `progress/review_mensajes-viaje.md` completo. Las enmiendas ya están en `specs/mensajes-viaje/requirements.md` (R6, R8 y R12); no edites la spec.

**Contrato nuevo de las marcas** (la web y la API lo hacen a la vez):

- `POST /api/v2/notificaciones/mensajes/marcar-leida` con `{ "viaje_id": n, "hasta": id }`
- `POST /api/v2/notificaciones/mensajes/marcar-todas` con `{ "hasta": id }`
- `hasta`: entero mayor que 0, obligatorio. Es el `id` del mensaje más nuevo que la persona tenía en pantalla. La marca queda en el último mensaje de cada viaje que no lo pase; nunca retrocede. Responde lo mismo que hoy.

Reglas: prueba en rojo primero. Quien une las ramas hace la unión antes de que nadie edite (aviso: `union-lista.md`). Cada parte toca solo sus archivos. Nada de `/tmp` para copias o compilaciones: `/home/pakotako/.cache/tracker-copias/`. Base: `tracker_dev_23` en 5434.

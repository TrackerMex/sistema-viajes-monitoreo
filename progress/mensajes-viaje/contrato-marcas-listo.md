# Contrato de marcas regenerado (23, revisión)

`pnpm generar:api` corrido tras el cambio de la API. `web/src/lib/api/openapi.json`
y `web/src/lib/api/tipos.ts` ya traen:

- `POST /api/v2/notificaciones/mensajes/marcar-leida` con `{ viaje_id, hasta }`.
- `POST /api/v2/notificaciones/mensajes/marcar-todas` con `{ hasta }` (esquema nuevo `MarcaDeTodasMensajes`).
- `hasta`: entero obligatorio, mínimo 1; ausente, 0, negativo o texto es 400 `datos_invalidos`.

La web puede consumir esos tipos ya.

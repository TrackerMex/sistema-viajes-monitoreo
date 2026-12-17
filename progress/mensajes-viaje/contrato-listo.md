# Contrato de la API de mensajes (23, parte 1): listo

Tipos en `web/src/lib/api/tipos.ts` (`components["schemas"]`). Las rutas existen; los casos se
terminan después de este archivo, sin cambiar el contrato.

| Ruta | Entrada | Respuesta |
|---|---|---|
| `GET /api/v2/viajes/{id}/mensajes` | `?limite` (1–100, 50) `&antes_de` (id de un mensaje del viaje) | 200 `ConversacionDeViaje` |
| `POST /api/v2/viajes/{id}/mensajes` | `Idempotency-Key`, `MensajeNuevo` `{ cuerpo }` | 201 `MensajeDeViaje` (el mensaje, sin envoltura) |
| `POST /api/v2/viajes/{id}/avisos-operador` | `Idempotency-Key`, `AvisoNuevo` `{ mensaje, tramo_id? }` | 201 `RespuestaDeAviso` `{ aviso, wa_me_url }` |
| `GET /api/v2/notificaciones/mensajes` | — | 200 `MensajesSinLeer` |
| `POST /api/v2/notificaciones/mensajes/marcar-leida` | `MarcaDeMensajes` `{ viaje_id }`, sin clave | 200 `MensajesSinLeer` ya actualizado |
| `POST /api/v2/notificaciones/mensajes/marcar-todas` | vacío o `{}`, sin clave | 200 `MensajesSinLeer` ya actualizado |

- `ConversacionDeViaje`: `{ mensajes, total, hay_anteriores, limite }`, los más recientes en orden
  cronológico. Para ver más atrás, `antes_de` = `id` del primero de la respuesta.
- `MensajeDeViaje`: `id, viaje_id, autor_nombre, origen, cuerpo, regla_proponente, created_at`.
  `origen` es `OrigenDeMensaje`: `monitoreo | cliente | regla`.
- `MensajesSinLeer`: `{ conversaciones, no_leidos, solo_lectura }`. Cada `ConversacionSinLeer` trae
  `viaje_id, folio, cliente, ultimo_mensaje, no_leidos`; `UltimoMensaje` trae
  `id, autor_nombre, origen, cuerpo, created_at` y es el último **de la otra parte**.
- `AvisoAlOperador`: `id, viaje_id, tramo_id, operador, mensaje, created_at`. Sin teléfono: solo va
  en `wa_me_url`.

## Lo que la spec no fijaba

- La campana trae hasta **50** conversaciones; `no_leidos` cuenta también las que no caben.
- `tramo_id` se omite si no aplica: `null` responde 400.
- Un `{id}` mal formado responde 404, como el detalle del viaje.
- Los eventos usan las entidades `mensaje` y `aviso_operador`, no `viaje`: así un mensaje del
  cliente no vence la versión de un formulario abierto en monitoreo. Salen en la Bitácora general y
  no en la bitácora del detalle, igual que los enlaces. `web/src/lib/dominio/bitacora.ts` aún no
  tiene etiqueta para esas entidades, para `mensaje_enviado` y `aviso_operador_whatsapp`, ni para
  los valores de `origen`.

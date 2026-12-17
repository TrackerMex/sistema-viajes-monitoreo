# Contrato listo (19, parte 1)

La migración `0016_enlaces.sql` y el contrato de las cinco rutas están en el mismo commit que este archivo. `openapi.json` y `tipos.ts` ya están regenerados. Los manejadores de las cuatro rutas con sesión son provisionales (responden 404) hasta el siguiente commit de la parte 1; la forma no cambia.

## Con sesión: `/api/v2/viajes/{id}/enlaces`

| Método | operationId | Cabeceras | Cuerpo | Éxito |
|---|---|---|---|---|
| `POST` | `crear_enlace` | `Idempotency-Key` (UUID) | `EnlaceNuevo`: todo opcional, `{}` vale | 201 `RespuestaDeEnlace` |
| `GET` | `ver_enlace` | — | — | 200 `RespuestaDeEnlace` |
| `PATCH` | `actualizar_enlace` | `Idempotency-Key` (UUID) | `CambioDeEnlace`: al menos un campo | 200 `RespuestaDeEnlace` |
| `DELETE` | `revocar_enlace` | — (si llega `Idempotency-Key`, se ignora) | — | 204 sin cuerpo |

- `RespuestaDeEnlace` es `{ "enlace": { "url", "mostrar_mapa", "mostrar_horarios", "mostrar_operador", "vence_el" } }`. `url` es la ruta relativa `/s/<token>`.
- Ninguna pide `If-Match`. `null` en un campo es 400: para conservarlo, omítelo.
- Errores: 400 `datos_invalidos`, 401 `sin_sesion`, 403 `sin_permiso` (`cliente_lector`), 404 `no_encontrado`, 409 `conflicto`, 413, 415, 503 `solo_lectura` (no en `GET`).

**Para el diálogo (parte 3), importante:** la vigencia cuenta desde que se creó el enlace, también en `PATCH` (R3 y Términos). Envía `vigencia` **solo si la persona la cambió**. Hoy `vigenciaDesde()` la deduce del tiempo que falta y `guardar` la manda siempre: con un enlace de 30 días creado hace 25, prender un permiso mandaría `7d`, un plazo que ya pasó. La API responde 400 y no cambia nada en ese caso, para que el enlace no muera en silencio.

## Sin sesión: `GET /api/v2/s/{token}`

- `ver_seguimiento_publico` → 200 `VistaDelEnlace`, 404 y 429 con `ErrorDeLaApi`. En el contrato va con `security: []`.
- Sus esquemas se llaman `TramoDelEnlace` y `HorariosDelEnlace`. Con su nombre de Rust (`Tramo`) pisaban el `Tramo` del detalle del viaje y la web dejaba de compilar. Solo cambió la anotación en `routes/seguimiento_publico.rs`.
- `CodigoDeError` suma `limite`.

## Base

`tracker_enlace_publico(p_huella text)` tiene las ocho columnas que espera `db/seguimiento_publico.rs` y la ejecuta solo `tracker_servicio`. Ya recorta dentro de la base: sin permiso, `operador_nombre` llega `NULL` y los tramos no traen horarios. Cada enlace revocado pierde su `token` (la fila y la huella quedan). Detalle en el encabezado de la migración.

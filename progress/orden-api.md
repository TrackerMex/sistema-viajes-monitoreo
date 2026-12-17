# API: orden de implementación y dueño de cada pieza compartida

> Decisión del leader del 2026-12-16 (técnica), tomada sobre la propuesta de Codex en
> `progress/revision-cruzada-api.md` (§1 y §2) y la exploración de Antigravity en
> `progress/explore_api-12-14.md`. Es el equivalente, del lado de la API, de
> `progress/pantallas-componentes.md`.

## Orden

- **API, una feature a la vez:** 5 → 11 → 13 → 14 → 12 → 15 → 16 → 17 → 19 → 23 → 18 → 20 → 24 → 21.
- **Web, una feature a la vez y en paralelo con la API:** 6 → 7 → 8 → 9 → 10. Las pantallas de 13, 15, 16, 19, 23 y 18 van
  con su feature.

Motivo: la 11 instala la capacidad de escritura nativa (apagada) antes del primer escritor, y la 13 crea
`bitacora_eventos`, los recibos de idempotencia, la versión del viaje y las reglas de horarios que usan
14, 12, 15 y 16. La 12 y la 14 ya están aprobadas, pero implementarlas antes obligaría a cada una a
crear piezas que luego cambian.

## Dueños

Manda la tabla de `progress/revision-cruzada-api.md` §2. Lo esencial:

| Pieza | La crea | La reusan |
|---|---|---|
| Capacidad de escritura nativa: migración apagada, guarda común, `AppError::SoloLectura` (503 `solo_lectura`) y el estado de fase para la web | 11 | 12–19, 23 |
| `bitacora_eventos` (tabla, política base, escritor `db/eventos.rs`, columnas `instante`, `actor_id`, `actor_nombre`, `accion`, `entidad`, `entidad_id`, …) | 13 | 14–16, 18, 19, 23 (la 24 la consulta) |
| Recibos de idempotencia (`Idempotency-Key`), `version` del viaje e `If-Match` | 13 | 14–16, 18, 19, 23 |
| `domain/horarios.rs`, `db/programacion.rs` (empalmes por unidad y operador, orden entre tramos) | 13 | 15, 16, 17 |
| Funciones `tracker_prog_*` del editor | 15 | 16 |
| `GET /api/v2/unidades` con `version` y `operador_id` | 15 | 16, 23 |
| Identidad nativa y administración | 14 | 17, 18 |
| Detector, campana y panel de planificaciones | 12 | 15–18, 23 |
| Conversación, aviso por WhatsApp y `publicar_aviso_regla` | 23 | 18 |
| SSE | 18 | 12, 23 |

Ninguna spec dice «la crea la primera que se implemente»: cada una nombra al dueño de esta tabla y lo
pone como dependencia.

## Migraciones

Reserva fija (enmienda técnica del leader, 2026-12-16): cada feature tiene su número asignado
y **nadie toma el número de otra aunque llegue primero**; el orden de merge no cambia la
reserva ni renumera nada. Las specs citan su número reservado.

| Migración | Feature |
|---|---|
| `0013_bitacora_global` | 24 (pantalla-bitacora) |
| `0014_notificaciones` | 12 (migracion-notificaciones) |
| `0015_portal_cliente` | 15 (migracion-portal-cliente) |
| `0016_enlaces` | 19 (enlace-publico-seguimiento) |
| `0017_importar_informes` | 16 (migracion-importar-informes) |
| `0018_mensajes_viaje` | 23 (mensajes-viaje) |
| `0019` (motor-reglas) | 18 |
| `0020` (migracion-corte) | 17 |
| `0021` (mapa-en-vivo) | 20 |
| `0022` (migracion-limpieza) | 21 |

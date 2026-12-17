# Informe 7 — receptor GPS y retención (tracker-oc3, R2 y R3)

Origen: `encargo-7-oc3.md`. Sin commit. Base `tracker_dev_20_oc3` en
127.0.0.1:5437; corridas con `CARGO_TARGET_DIR=api/target/oc3`,
`CARGO_BUILD_JOBS=3` y `--test-threads=1`. No se tocaron
`domain/mapa.rs`, `routes/mapa.rs`, `db/` de lecturas,
`casos/mapa/{seguimiento_vivo,viaje_mapa}.rs` ni `casos/seguimiento_publico/`:
en `main.rs`, `routes/mod.rs` y `openapi.rs` solo van mis líneas (el
`openapi.rs` ya traía la ruta y el esquema, no hizo falta tocarlo).

## Qué quedó construido

- **Dominio (`api/src/domain/gps.rs`).** `ReporteGpsCrudo` →
  `ReporteGps::validar(crudo, ahora)`: recorta el identificador (vacío es
  error), exige latitud `-90..90`, longitud `-180..180`, velocidad finita
  `>= 0` y rumbo finito `0..=360`, y acota el instante a 5 minutos en el
  futuro y 30 días atrás contra el reloj del servidor. El RFC 3339 se
  convierte a segundos Unix reutilizando la forma de
  `estados::instante_valido` (Z o desfase `±HH:MM`). Pruebas unitarias de
  los bordes en el mismo archivo.
- **Adaptador (`api/src/gps/`).** El trait `ProveedorGps::siguiente()` con
  `ProveedorGpsFalso` (cola en memoria, solo pruebas) y `ProveedorGpsHttp`
  preparado: no consulta nada porque el protocolo del proveedor real aún
  no se confirma — los reportes entran por el webhook, no se inventó
  ninguno. La configuración va en `config.rs`: `GPS_PROVEEDOR`
  (`apagado` por omisión, `http`, `falso`; otro valor no arranca) y
  `GPS_INGESTA_SECRETO` (opcional; sin ella el receptor responde 401).
  El servidor se niega a arrancar con `GPS_PROVEEDOR=falso`.
- **Receptor (`routes/gps.rs`).** `POST /api/v2/gps/ingesta` sin sesión:
  primero el límite de 600 intentos/minuto por IP en memoria (429
  `limite_excedido` con `Retry-After`, contando también los intentos sin
  secreto); después el secreto en tiempo constante (cabecera
  `X-Tracker-Gps-Token` o `Bearer`), 401 `gps_no_autorizado` si falta, no
  coincide, no hay secreto configurado o el proveedor está apagado —
  el mismo error para todo. Solo `application/json` (415), cuerpo de
  hasta 64 KiB (413), JSON con campos desconocidos rechazado (400).
  El registro va como `tracker_servicio` a la función de la 0021:
  `guardada` y `repetida` responden **202** siempre; `ambigua` y
  `sin_unidad` dan el mismo 400 con el mismo mensaje; el `22023` de la
  base se mapea a 400, nunca 500. Ni el secreto ni el identificador
  completo van a las trazas (solo el código `gps_no_autorizado`).
- **Retención (`gps/retencion.rs`, R3).** Tarea cada hora que purga lo
  anterior a 90 días por lotes de 1000 como `tracker_servicio`, cada lote
  en su transacción (sin bloquear lecturas en vivo). Una llave advisory
  de sesión (`pg_try_advisory_lock`) impide dos pasadas a la vez, también
  entre procesos: si está ocupada, la pasada devuelve 0 sin borrar. No
  usa la capacidad de escritura ni se detiene en convivencia. Arranca en
  `main.rs` junto al detector de planificaciones y se aborta al apagar.
- **Documentos.** `GPS_PROVEEDOR` y `GPS_INGESTA_SECRETO` en la tabla de
  `docs/conventions.md` y comentadas en `.env.example` (sin valores). El
  receptor y la retención, en `docs/security.md` (sustituye la fila
  «por definir» de posiciones del proveedor).

## Mutaciones (6, en rojo y revertidas)

1. Secreto: la comparación siempre verdadera → `r2_ingesta_sin_secreto…` cae.
2. Rango: latitud `-90..90` → `-91..91` → la prueba de bordes del dominio cae.
3. Instante: futuro permitido de 5 minutos → 50 días → `r2_bordes_del_instante` cae.
4. Repetición: quitar `repetida` del 202 → `r2_ingesta_acepta_repetida…` cae.
5. Ambigüedad: mensajes distintos para ambigua y desconocida →
   `r2_ingesta_ambigua_y_desconocida…` cae (la respuesta ya no es la misma).
6. Purga: salir tras el primer lote lleno (`<=` en vez de `<`) →
   `r3_retencion…` cae (una pasada ya no vacía lo vencido).

## Resultados

En `tracker_dev_20_oc3`: `mapa_gps` 8/8, unitarias de dominio/adaptador
5/5 (`cargo test --lib gps`), y sin regresión en `mapa_funciones` 9/9,
`mapa_ingesta` 5/5, `mapa_ubicaciones` 5/5, `salud` y
`bitacora_global` (16). `clippy --test mapa_gps --lib -D warnings` limpio.
El `cargo fmt --check` de todo el árbol solo marca
`api/tests/mapa_ubicaciones.rs`, archivo en curso de otro agente que no
toqué. `git diff --check` limpio en lo de esta parte.

## Pendiente que no es de esta parte

- **Proveedor real:** nombre, credenciales y protocolo siguen pendientes
  (spec §«Dato pendiente»). El modo `http` es el webhook receptor; cuando
  el proveedor solo exponga consulta periódica, `ProveedorGpsHttp` es el
  lugar de esa consulta — hoy devuelve nada a propósito.
- **R5/R12 y el mapa público** siguen en el otro agente: sus casos
  devuelven 500 hasta que los implemente; esta vuelta no los tocó.
- El límite de peticiones del receptor es en memoria por proceso
  (600/min por IP): con una sola instancia de la API es el límite real;
  con varias, cada una cuenta por su lado. Queda anotado por si el
  despliegue escala a más de un proceso.

# Encargo: PostGIS, GPS y cálculo ETA (20, parte 1)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. **No dependes de la 18: puedes empezar desde el día 1.** Puedes hacer commit de tus archivos (por nombre, nunca `-A`) al publicar la migración y las capas de dominio/DB.

- **Publica primero la migración, el registro en `api/src/lib.rs` (`pub mod gps;`), `api/src/casos/mod.rs` (`pub mod gps;`), `api/src/main.rs` y los tipos de dominio/DB** para destrabar a la parte 2.
- **Migración `db/migrations/0021_mapa_en_vivo.sql`** (y su sección en `db/migrations/README.md`):
  - `ubicaciones`: `id`, `texto_normalizado` (único), `etiqueta`, `punto geography(Point, 4326) NOT NULL`, `geocerca geography(Polygon, 4326) NULL`, `fuente`, `verificado`, `created_at`, `updated_at`; índices GIST en `punto` y `geocerca`.
  - `posiciones_gps`: `id`, `unidad_id`, `cliente_id`, `ts`, `punto geography(Point, 4326) NOT NULL`, `velocidad`, `rumbo`, `created_at`; `UNIQUE (unidad_id, ts)`, índice `(unidad_id, ts DESC)`, índice GIST en `punto` e índice `(ts)` para purga.
  - RLS: `posiciones_gps` con `SELECT` filtrado por `tracker_es_monitoreo()` (`db/migrations/0004_auth_roles.sql:238`) o `cliente_id` en `usuario_clientes` (`0001_base.sql:122`); `ubicaciones` solo accesible para monitoreo (`tracker_es_monitoreo()`). Actualiza `api/tests/auth_rls.rs` para cubrir estas dos tablas.
- **Adaptador GPS y cálculo ETA:**
  - `api/src/domain/gps.rs`: trait `ProveedorGps` y tipo validado `ReporteGps` (`lat` en `-90..90`, `lng` en `-180..180`, `velocidad >= 0`, `rumbo` en `0..360`, `ts`, `economico_o_equipo`).
  - `api/src/gps/{mod,falso}.rs`, `api/src/casos/gps/{mod,ingesta,purga}.rs` y arranque de la tarea periódica en `api/src/main.rs` (como el detector de la `12`): `ProveedorGpsFalso`, receptor HTTP/tarea configurable e idempotencia sobre `(unidad_id, ts)` + purga de > 90 días sin bloquear lecturas en vivo.
  - El receptor HTTP se autentica con un secreto compartido del proveedor en una cabecera dedicada, leído de una variable de entorno documentada en `docs/conventions.md` y `.env.example` (nunca un secreto en el repo): sin esa variable configurada no acepta reportes. Un reporte cuyo `economico_o_equipo` no corresponda a una unidad conocida se rechaza sin insertar.
  - `api/src/domain/eta.rs` + `api/src/db/{ubicaciones,posiciones_gps}.rs`: `FACTOR_SINUOSIDAD = 1.25`, `ST_Distance` sobre `geography`, `avance_pct` en `[0, 100]`, `detenido = velocidad <= 2` (con GPS reciente < 30 min), y **un solo umbral** para `eta`: velocidad reciente si `> 10 km/h`, o `60 km/h` si `<= 10 km/h` (`enmienda 20-C6`). Si falta posición o geocodificación, `eta` y `km_restantes` son `None`.

## Pruebas exigidas por requisito (TDD: roja primero)

- **R1** (`api/tests/mapa_en_vivo_datos.rs::r1_migracion_postgis_indices_y_rls` y `api/tests/auth_rls.rs`): falla si faltan índices GIST/`(unidad_id, ts DESC)`, clave `UNIQUE (unidad_id, ts)`, o si un rol cliente lee `ubicaciones` o `posiciones_gps` de otro cliente.
- **R2** (`api/tests/mapa_en_vivo_datos.rs::r2_ingesta_idempotente_rangos_y_convivencia`): falla si acepta lat/lng/velocidad/rumbo inválidos, si acepta reportes sin la cabecera de secreto compartido o sin la variable de entorno configurada, si inserta un `economico_o_equipo` desconocido, si duplica `(unidad_id, ts)` o si falla cuando la capacidad de escritura nativa está apagada.
- **R3** (`api/tests/mapa_en_vivo_datos.rs::r3_purga_noventa_dias_sin_bloquear_y_en_convivencia`): falla si borra posiciones `<= 90` días, si se detiene con la capacidad nativa apagada, o si una lectura de última posición no responde mientras la purga está en curso (pruébalo con la purga corriendo en paralelo o con su transacción abierta a la vez que la lectura).
- **R4** (`api/tests/mapa_en_vivo_datos.rs::r4_calculo_eta_sinuosidad_umbral_10_y_nulos`): falla si no aplica `FACTOR_SINUOSIDAD = 1.25`, si usa `<= 10 km/h` directo causando división por cero, si marca `detenido` con `> 2 km/h` o si inventa ETA cuando falta geocodificación.

## Trampas

- **Convivencia (`20-C4`):** ni la ingesta ni la purga usan `EscrituraNativa` ni `db::fase::confirmar_escritura`, porque `posiciones_gps` y `ubicaciones` no existen en MariaDB ni en `catalogo::TABLAS`.
- **No confundir columnas:** `gps_estado` y `gps_timestamp` en `viajes`/`tramos` (`0001_base.sql:215-216`) son la validación manual de la `13`, no la ingesta de la `20`.

Informe: `progress/mapa-en-vivo/informe-1.md`.

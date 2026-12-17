# Encargo 1 — Datos GPS, migración 0021, ingesta y purga (`mapa-en-vivo`, R1–R3)

Lee primero `progress/mapa-en-vivo/encargo-comun.md`, `specs/mapa-en-vivo/requirements.md` (R1–R3) y `specs/mapa-en-vivo/design.md`.

## R-ids

- **R1:** migración `db/migrations/0021_mapa_en_vivo.sql` con `ubicaciones`, `posiciones_gps` (`geography(Point, 4326)`, `geocerca geography(Polygon, 4326)`), índices GIST, `(unidad_id, ts DESC)`, `UNIQUE (unidad_id, ts)`, índice `(ts)` para purga y políticas RLS.
- **R2:** trait `ProveedorGps`, `ReporteGps` validado, `ProveedorGpsFalso` y receptor HTTP externo (`POST /api/v2/gps/ingesta`) con ingesta idempotente (sin `EscrituraNativa` ni `confirmar_escritura`, corre también en convivencia).
- **R3:** tarea de retención que purga `posiciones_gps` > 90 días sin bloquear lecturas en vivo (corre también en convivencia).

## Archivos permitidos

- `db/migrations/0021_mapa_en_vivo.sql` (nuevo)
- `db/migrations/README.md`
- `api/src/domain/gps.rs` (nuevo) y `api/src/domain/mod.rs`
- `api/src/gps/mod.rs` y `api/src/gps/falso.rs` (nuevos)
- `api/src/db/ubicaciones.rs` y `api/src/db/posiciones_gps.rs` (nuevos) y `api/src/db/mod.rs`
- `api/src/casos/mapa/ingestar_gps.rs`, `api/src/casos/mapa/purgar_gps.rs` y `api/src/casos/mapa/mod.rs` (nuevos)
- `api/src/routes/gps.rs` (nuevo) y registro mínimo de la ruta `/api/v2/gps/ingesta` en `api/src/routes/mod.rs`
- `api/src/main.rs` o `api/src/lib.rs` (solo si declara `mod gps;` y la configuración de entorno del receptor)
- `api/tests/mapa_ingesta.rs` (nuevo)
- `docs/conventions.md`, `docs/security.md`, `.env.example` (documentar `GPS_INGESTA_SECRETO` y `GPS_PROVEEDOR`, sin valores reales)

## Archivos prohibidos

- Todo `web/**`
- `api/src/domain/eta.rs`, `api/src/routes/mapa.rs`, `api/src/routes/ubicaciones.rs`, `api/src/routes/seguimiento_publico.rs`, `api/src/routes/openapi.rs` (son de la Parte 2)

## Orden de trabajo (TDD)

1. **Prueba roja R1:** en `api/tests/mapa_ingesta.rs`, comprueba que `ubicaciones` y `posiciones_gps` existen con índices GIST, `UNIQUE (unidad_id, ts)` y RLS: un usuario cliente solo lee `posiciones_gps` de sus `usuario_clientes` y no puede leer `ubicaciones` directamente.
2. **Implementación R1:** crea `db/migrations/0021_mapa_en_vivo.sql`. Toda función `SECURITY DEFINER` (si se requiere escritor de servicio para ingesta/purga) lleva `SET search_path = pg_catalog, public, pg_temp` y `REVOKE ALL ... FROM PUBLIC; GRANT EXECUTE ... TO tracker_servicio`.
3. **Prueba roja R2:** valida rechazo `401 gps_no_autorizado` sin token o con token incorrecto, `400 datos_invalidos` por latitud fuera de `-90..90`, longitud fuera de `-180..180`, velocidad `< 0`, rumbo fuera de `0..360`, fecha futura (`> ahora + 5 min`) o muy vieja (`< ahora - 30 días`), `413` / límite de tamaño (`64 KiB`), `429 limite_excedido`, idempotencia en `(unidad_id, ts)` repetido, y que funciona incluso con `escritura_nativa = false`.
4. **Implementación R2:** `domain/gps.rs`, `gps/falso.rs`, `db/posiciones_gps.rs`, `casos/mapa/ingestar_gps.rs`, `routes/gps.rs`.
5. **Prueba roja y verde R3:** inserta posiciones de hace 91 días y de hace 10 días, ejecuta `purgar_gps` (por lotes si aplica) incluso en convivencia (`escritura_nativa = false`), verifica que solo borra las `> 90 días` sin bloquear lecturas.

## Trampas conocidas

- **Receptor externo (`POST /api/v2/gps/ingesta`):** nunca uses `Usuario` (Clerk) ni `EscrituraNativa` / `confirmar_escritura`. Autentica por secreto compartido (`GPS_INGESTA_SECRETO`) con comparación en tiempo constante, limita tamaño (`64 KiB`) y frecuencia, rechaza fechas futuras o muy viejas, y **nunca** registres el secreto en `tracing` ni en mensajes de error.
- **RLS y `tracker_app`:** perder el rol o fallar la consulta de rol en mitad de una petición debe devolver `403`, no `500`, y el cuerpo de error sigue `{ "error": { "code", "message" } }`.
- **Aislamiento:** al resolver `economico_o_equipo` a `(unidad_id, cliente_id)`, nunca devuelvas datos de otra empresa en errores ni en la respuesta del webhook.

## Comprobación y entrega

- `cargo test --manifest-path api/Cargo.toml --test mapa_ingesta`
- `cargo clippy --manifest-path api/Cargo.toml --all-targets -- -D warnings`
- `bash scripts/format && bash scripts/format --check`
- Escribe tu informe en `progress/mapa-en-vivo/informe-1.md`.

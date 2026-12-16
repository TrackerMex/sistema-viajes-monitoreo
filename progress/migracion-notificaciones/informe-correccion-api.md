# Informe: correcciones de la revisión, parte de la API (12)

Worktree: `.claude/worktrees/notificaciones-12`. Base: `DATABASE_URL=postgres://tracker:tracker@localhost:5433/tracker_dev_12` (no modificada; la base temporal `tracker_medicion_n1` usada para medir se creó y se borró al terminar). Sin commit.

## Archivos modificados

- `db/migrations/0014_notificaciones.sql`: en `tracker_detectar_planificaciones`, el margen de `MAX(viaje_id)` pasa de `500` a `10000` (línea 49).
- `db/migrations/README.md`: sección `## 0014_notificaciones.sql` actualizada con el margen de `10,000` y el tiempo medido (`49.480 ms`, `shared hit=30149`).
- `specs/migracion-notificaciones/requirements.md`: enmienda técnica del 2026-12-16 (revisión independiente) en R1 y R2 sustituyendo el margen de `500` por `10,000`.
- `api/tests/notificaciones_planificaciones.rs`:
  - Nueva prueba roja→verde **N1**: `r1_r2_margen_diez_mil_cubre_lote_grande_confirmado_tarde` (una transacción reserva 2,000 ids `1..=2000` sin confirmar, otra inserta `2001` y se notifica, la primera confirma y la siguiente pasada notifica los 2,000; con margen 500 fallaba notificando `499`).
  - Ajuste de límite en `r1_r2_tope_margen_y_sin_doble_conteo` para probar el borde del margen de 10,000 (`10001..=12001`, con `2000` fuera del margen y `2001` dentro).
  - Nuevas pruebas **N8**:
    - `r11_insert_en_notificacion_lecturas_exige_capacidad_encendida` (SQL directo como `tracker_app` sin encender capacidad falla con `42501`).
    - `r11_casos_de_uso_rechazan_clientes_antes_de_abrir_transaccion` (`listar_planificaciones` y `marcar_lectura` rechazan `ClienteEditor` y `ClienteLector` con `AppError::SinPermiso` antes de abrir transacción, con pool cerrado).
- **N2:** sin cambios, conforme al encargo.

## Medición (N1: 100,000 viajes y 100,000 vínculos, sin viajes nuevos, margen 10,000)

Medido en `tracker_medicion_n1` (creada desde `tracker_dev_12`, con `VACUUM ANALYZE`, y borrada tras la corrida):

- 1.ª ejecución (calentamiento): `53.790 ms`, `Buffers: shared hit=30149`
- 2.ª ejecución (caché): **`49.480 ms`** (`<= 50 ms`), `Buffers: shared hit=30149`, `0` filas devueltas (`Index Scan` sobre `viajes_pkey` + `Nested Loop Anti Join` sobre `notificacion_viajes_pkey`).

## Comandos ejecutados y resultados reales

- `CARGO_BUILD_JOBS=4 DATABASE_URL=postgres://tracker:tracker@localhost:5433/tracker_dev_12 cargo test --manifest-path api/Cargo.toml --test notificaciones_planificaciones --test notificaciones_paridad --test auth_rls --test esquema_indices`:
  - `auth_rls`: **16 passed**
  - `esquema_indices`: **4 passed**
  - `notificaciones_paridad`: **1 passed**
  - `notificaciones_planificaciones`: **22 passed** (incluye N1 y N8)
- `CARGO_BUILD_JOBS=4 cargo clippy --manifest-path api/Cargo.toml --all-targets -- -D warnings`: **limpio** (0 advertencias, 0 errores).
- `bash scripts/format api/tests/notificaciones_planificaciones.rs db/migrations/README.md specs/migracion-notificaciones/requirements.md`: **OK formato aplicado** (`oxfmt`: 1 archivo, `rustfmt`: 1 archivo).

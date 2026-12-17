# Informe: correcciones de la revisión, parte de la API (24)

Worktree: `.claude/worktrees/bitacora-24`. Base: `DATABASE_URL=postgres://tracker:tracker@localhost:5433/tracker_dev_24`. Sin commit.

## Archivos modificados

- `api/src/db/eventos.rs`: `construir_pagina_global` convierte ambos límites de fecha a `timestamptz` en `America/Mexico_City` (`$1::date::timestamp AT TIME ZONE 'America/Mexico_City'` y `(($2::date + 1)::timestamp AT TIME ZONE 'America/Mexico_City')`) para usar operadores *leakproof* (`timestamptz_ge`, `timestamptz_lt`) que entran en `idx_bitacora_eventos_instante` bajo RLS; se añade `#[doc(hidden)] pub async fn plan_pagina_global` compartiendo la misma consulta para probar el plan real.
- `api/tests/bitacora_global.rs`:
  - Nueva prueba roja→verde `r4_r14_filtro_de_fecha_en_index_cond_bajo_rls` (con `SET LOCAL ROLE tracker_app`, `tracker_es_monitoreo()` y `SET LOCAL enable_seqscan = off`).
  - Nueva prueba de bordes `r4_dia_23_horas_y_microsegundos_junto_a_medianoche` (día de 23 h `2022-04-03` y microsegundos junto a la medianoche).
  - Ajuste N1 en `r4_facetas_acotadas_y_ultimo_nombre_por_actor`: `entidad = 'tramo'` en lugar de `'cliente'` y `'usuario'`.
- `db/migrations/README.md`: tabla de `0013_bitacora_global.sql` y ejemplo SQL actualizados con mediciones reales bajo `SET LOCAL ROLE tracker_app` (`tracker.usuario_id = '1'`, RLS activo, 100 000 eventos, `VACUUM ANALYZE`, 2.ª ejecución) en una base desechable ya eliminada. La migración `0013_bitacora_global.sql` no cambió.

## Plan antes y después (B1, bajo `tracker_app` y RLS)

### Antes (`instante >= $1::date AND instante < ($2::date + 1)`)

```text
Bitmap Heap Scan on bitacora_eventos
  Filter: ((InitPlan 2).col1 AND (instante >= ('2026-12-15'::cstring)::date) AND (instante < (('2026-12-16'::cstring)::date + 1)))
  ->  Bitmap Index Scan on idx_bitacora_eventos_accion
```

El filtro de fecha no entraba en `idx_bitacora_eventos_instante`; la prueba `r4_r14_filtro_de_fecha_en_index_cond_bajo_rls` falló en rojo.

### Después (`timestamptz` en `America/Mexico_City`, medición con 100 000 eventos)

```text
Index Only Scan using idx_bitacora_eventos_instante on bitacora_eventos
  Index Cond: ((instante >= '2026-12-10 06:00:00+00'::timestamp with time zone) AND (instante < '2026-12-11 06:00:00+00'::timestamp with time zone))
  Filter: (InitPlan 2).col1
  Heap Fetches: 0
```

## Otras comparaciones `timestamptz` vs. fecha en `api/src/db/` (solo mirar)

Se revisaron los usos de `::date` y `AT TIME ZONE` en `api/src/db/` sin modificar ninguno:

- `api/src/db/seguimiento.rs:100-108` y `api/src/db/despachos.rs:61-69`: comparan `s.fecha_programada` y `d.fecha_programada` (columnas `date`, no `timestamptz`).
- `api/src/db/viajes.rs:259-269`: compara `v.fecha_fin` y `v.fecha_inicio` (columnas `date`, no `timestamptz`).
- `api/src/db/solicitudes.rs:34` y `181`: `coalesce(d.planificador_creado_at::date, d.fecha_programada) < to_timestamp($3)::date AS fuera_de_ventana` (proyección `SELECT` en listado, no filtro de índice en `WHERE`) y comprobación escalar fuera de tablas.
- `api/src/db/accesos.rs:41`, `api/src/db/programacion.rs:168`, `api/src/db/version.rs:27`, `api/src/db/papelera.rs:164,170`, `api/src/db/viajes.rs:550,617`: formateo o igualdad con `fecha_programada` / `fecha_inicio` usando `AT TIME ZONE 'America/Mexico_City'::date`, no filtros de rango sobre un índice de `timestamptz`.

## Comandos ejecutados y resultados reales

- `CARGO_BUILD_JOBS=4 DATABASE_URL=postgres://tracker:tracker@localhost:5433/tracker_dev_24 cargo test --manifest-path api/Cargo.toml --test bitacora_global --test lectura_openapi --test esquema_indices --test auth_rls`:
  - `auth_rls`: **16 passed**
  - `bitacora_global`: **15 passed** (incluye `r4_r14_filtro_de_fecha_en_index_cond_bajo_rls`, `r4_dia_23_horas_y_microsegundos_junto_a_medianoche` y `r4_facetas_acotadas_y_ultimo_nombre_por_actor`)
  - `esquema_indices`: **4 passed**
  - `lectura_openapi`: **5 passed**
- `CARGO_BUILD_JOBS=4 cargo clippy --manifest-path api/Cargo.toml --all-targets -- -D warnings`: **limpio** (0 advertencias, 0 errores).
- `bash scripts/format api/src/db/eventos.rs api/tests/bitacora_global.rs db/migrations/README.md`: **OK formato aplicado** (`oxfmt`: 1 archivo, `rustfmt`: 2 archivos).

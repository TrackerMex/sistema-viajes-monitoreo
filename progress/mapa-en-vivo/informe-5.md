# Informe Parte 5 — ETA y ubicaciones en la API (`mapa-en-vivo`, R4 y R6)

## Qué se implementó

1. **Cálculo puro de ETA y avance (`api/src/domain/eta.rs`, registrado en `api/src/domain/mod.rs`)**:
   - `FACTOR_SINUOSIDAD = 1.25`, `VELOCIDAD_OPERATIVA_KMH = 60.0`, `UMBRAL_VELOCIDAD_RECIENTE_KMH = 10.0`, `UMBRAL_DETENIDO_KMH = 2.0`, `UMBRAL_SIN_GPS_SEG = 1800`.
   - `calcular_eta(EntradaEta)` devuelve `km_restantes`, `avance_pct` (`0..=100`), `detenido` y `eta_epoch_seg`.
   - Sin posición o sin coordenadas válidas devuelve `None`; con posición > 30 minutos (`> 1800 s`) devuelve `detenido: None` y `eta_epoch_seg: None`; valores no finitos o `metros_totales <= 0` no producen resultados inventados.
   - 5 pruebas unitarias con bordes exactos (`10 km/h`, `2 km/h`, `30 min`, `total = 0`, `restante > total`, `NaN`/`INFINITY` y sin posición).
2. **Ubicaciones fijas (`api/src/db/ubicaciones.rs`, `api/src/casos/mapa/{mod.rs,ubicaciones.rs}`, `api/src/routes/ubicaciones.rs`, registrado en `db/mod.rs`, `casos/mod.rs`, `routes/mod.rs` y `routes/openapi.rs`)**:
   - `GET /api/v2/ubicaciones`: lista ordenada con no verificadas primero (`ORDER BY verificado ASC, id ASC`), con `Cache-Control: no-store`.
   - `PATCH /api/v2/ubicaciones/{id}`: valida rango de `lat` (`-90..=90`), `lng` (`-180..=180`), `etiqueta` no vacía (`<= 150`), `#[serde(deny_unknown_fields)]` para rechazar campos desconocidos con `400 datos_invalidos`, valores no finitos, actualización en PostgreSQL y evento `ubicacion_actualizada` en `bitacora_eventos` dentro de la misma `TransaccionDeUsuario`.
   - Solo monitoreo (`SoloMonitoreo`, 401 sin token, 403 `doble_factor_requerido`, 403 `sin_permiso` para `cliente_editor` y `cliente_lector`, RLS `tracker_es_monitoreo()` si el rol se pierde a media petición).
   - `405 metodo_no_permitido` con cabecera `Allow` (`GET` en colección, `PATCH` en recurso) y `Cache-Control: no-store`.
   - Funciona durante la convivencia sin usar `EscrituraNativa`.

## Mutaciones intencionales probadas

1. **Borde de 10 km/h** (`v >= UMBRAL_VELOCIDAD_RECIENTE_KMH` en `api/src/domain/eta.rs`): detectada por `domain::eta::tests::r4_borde_exactamente_10_kmh_usa_velocidad_operativa_60`.
2. **Posición vieja > 30 min** (`let vigente = true;` en `api/src/domain/eta.rs`): detectada por `domain::eta::tests::r4_borde_antiguedad_exactamente_30_minutos_y_mas_de_30`.
3. **Rol de monitoreo** (quitar guarda de rol en `SoloMonitoreo` y `casos::mapa::ubicaciones::listar`): detectada por `r6_solo_monitoreo_401_403_mfa_403_clientes_y_perdida_de_rol_y_405` (devolvió `200` en lugar de `403`).
4. **Rango de coordenadas** (omitir validación `-90..=90` / `-180..=180` en `validar_cambio`): detectada por `r6_validaciones_rango_campo_desconocido_no_finito_y_404` (devolvió `200` en lugar de `400`).
5. **Evento de bitácora** (omitir `db::registrar_evento` al actualizar): detectada por `r6_patch_ubicaciones_actualiza_y_registra_evento_en_misma_tx` (`RowNotFound` al consultar `bitacora_eventos`).

## Verificación final ejecutada

- `bash scripts/format && bash scripts/format --check`: **OK formato al día**.
- `CARGO_TARGET_DIR=target/agy CARGO_BUILD_JOBS=4 cargo test --lib domain::eta -- --test-threads=2`: **5/5 pasaron**.
- `DATABASE_URL="postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20" CARGO_TARGET_DIR=target/agy CARGO_BUILD_JOBS=4 cargo test --test mapa_ubicaciones -- --test-threads=2`: **5/5 pasaron**.
- `DATABASE_URL="postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20" CARGO_TARGET_DIR=target/agy CARGO_BUILD_JOBS=4 cargo clippy --lib --test mapa_ubicaciones -- -D warnings`: **0 warnings, 0 errors**.

# Revisión cruzada de las lecturas del mapa (`mapa-20`, `tracker-agy`, commits `eea54a6` y `df1ae06`)

Revisión de solo lectura en el worktree; toda ejecución se realizó en copia limpia (`git archive HEAD`) en `/home/pakotako/.cache/tracker-copias/agy-20` sobre PostgreSQL (`tracker-pruebas-19`, base temporal `tracker_dev_20_agy`).

---

## 1. Hallazgos (por gravedad)

### H1 (Alto) — Reloj y ventana en `tracker_enlace_mapa` divergen de `/seguimiento-vivo` y `/viajes/{id}/mapa`
- **Archivo y línea**: `db/migrations/0021_mapa_en_vivo.sql:282-283` (`tracker_enlace_mapa`), comparado con `api/src/db/mapa.rs:134` (`ULTIMA_POSICION`) y `api/src/domain/mapa.rs:59-66`.
- **Qué pasa**:
  1. `tracker_enlace_mapa` filtra `g.ts <= now() + interval '5 minutes'` usando el reloj de PostgreSQL (`now()`), mientras que `mapa::unidades` y `mapa::viaje` usan `r.ahora` (el reloj inyectado `estado.reloj.ahora()` de la API). Si `estado.reloj.ahora()` difiere de `now()`, el enlace público puede devolver otra posición que Seguimiento o el detalle.
  2. `tracker_enlace_mapa` exige `g.ts >= w.inicio`. Si un viaje `en_curso` aún no tiene ningún horario real (`w.inicio IS NULL`) o recibió un reporte reciente (< 30 min) antes del primer real, `tracker_enlace_mapa` devuelve `gps = NULL` (y sin ETA/km), mientras que `/seguimiento-vivo` y `/viajes/{id}/mapa` sí muestran esa posición reciente y calculan ETA/km (`Medidas::calcular` en `api/src/domain/mapa.rs:59-71`).
- **Qué dice la spec**: El mismo viaje en curso debe ser coherente en Seguimiento, detalle y enlace público (incluyendo el corte de 30 min y el margen de 5 min en el futuro).

### H2 (Medio) — Fallo intermitente `403` vs `404` en `r5_el_mapa_de_un_viaje_que_no_se_ve_es_404` bajo ejecución paralela
- **Archivo y línea**: `api/tests/mapa_en_vivo.rs:451-458` y `api/src/casos/mapa/viaje_mapa.rs:42-45`.
- **Reproducción (ejecutada)**: En la corrida paralela `cargo test --test mapa_en_vivo --test enlaces_publico -- --test-threads=2`, `r5_el_mapa_de_un_viaje_que_no_se_ve_es_404` falló en el primer caso (`viaje = 5`, `EN_CURSO` con `LECTOR_NORTE`) recibiendo `403` en lugar de `404` (`tests/mapa_en_vivo.rs:458`). Al reejecutar `r5_el_mapa_de_un_viaje_que_no_se_ve_es_404` en solitario, pasó (`1 passed; 0 failed`).
- **Qué dice la spec**: Un viaje ajeno, inexistente o en papelera debe devolver siempre `404 no_encontrado`. Conviene revisar si `rol_vigente(&mut tx)` dentro de `exigir_acceso` o el setup de `Api::nueva` tiene alguna condición de carrera o dependencia compartida en paralelo.

### H3 (Medio) — Mutación en umbral de 30 min sin reales sobrevive en `domain/mapa.rs:60`
- **Archivo y línea**: `api/src/domain/mapa.rs:59-66` y `api/src/domain/mapa.rs:209-220` (`r4_a_los_30_minutos_justos_es_reciente_y_un_instante_despues_ya_no`).
- **Reproducción (ejecutada)**: Al mutar `segundos <= UMBRAL_SIN_GPS_SEG` a `segundos <= UMBRAL_SIN_GPS_SEG + 10` en `domain/mapa.rs:60`, `r4_a_los_30_minutos_justos_es_reciente_y_un_instante_despues_ya_no` siguió pasando porque en esa prueba `inicio_segundos` es `Some(7_200.0)` y la rama `|| posicion.segundos >= inicio` absorbe el caso de 1800.9 s. No hay prueba del límite de 30 min con `inicio_segundos: None` (viaje sin reales).

### H4 (Bajo) — `VistaPublica.tsx` calcula el texto de ETA con `new Date()` en vez de `useAhora()`
- **Archivo y línea**: `web/src/lib/ui/VistaPublica.tsx:256`, frente a `web/src/lib/ui/SeccionMapaDelViaje.tsx:46,69`.
- **Qué pasa**: `VistaPublica` pasa `new Date()` en cada render a `textoEta(mapa.eta, new Date())`, mientras que `SeccionMapaDelViaje` usa el reloj compartido `useAhora()` que refresca periódicamente.

---

## 2. Verificación punto por punto

### 2.1 Contrato contra la web (revisado por lectura de DTOs y consumidores)
- `GET /api/v2/seguimiento-vivo` (`api/src/routes/mapa.rs:53-105`) vs `web/src/lib/api/mapa.ts`, `FichaUnidad.tsx`, `TablaUnidades.tsx`:
  - Campos coinciden 1:1 (`unidad_id`, `economico`, `viaje_id`, `folio`, `cliente_id`, `cliente`, `operador`, `estado_viaje`, `con_retraso`, `gps { lat, lng, velocidad, rumbo, detenido, ts }`, `eta`, `km_restantes`, `avance_pct`, `actualizado_at`).
  - Unidades consistentes: `velocidad` en km/h, `km_restantes` en km (`metros_restantes / 1000` con factor carretera), `avance_pct` en `0..100`, `ts`/`eta`/`actualizado_at` en RFC 3339 (`America/Mexico_City`).
- `GET /api/v2/viajes/{id}/mapa` (`api/src/routes/mapa.rs:146-192`) vs `SeccionMapaDelViaje.tsx` y `MapaTracker.tsx`:
  - `traza_real` y `tramo_programado` llegan como `[lng, lat]` (`aPares` en `web/src/lib/api/mapa.ts:26-30`); `traza_real` ordenada de más antigua a más nueva (`ORDER BY t.ts` en `api/src/db/mapa.rs:276`).
  - Viaje sin posición (`gps: null`), sin coordenadas (`geocodificado: false`, `aviso_ruta`, `paradas` parciales, `tramo_programado: []`) y con todos los tramos cancelados (`tracker_tramo_en_curso` / `este_viaje`) devuelven estructuras válidas sin pánicos.
- `GET /api/v2/s/{token}` (`api/src/routes/seguimiento_publico.rs:99-157`) vs `VistaPublica.tsx:250-300`:
  - `MapaDelEnlace` omite intencionalmente `velocidad`, `rumbo`, `detenido`, `traza_real`, `tramo_programado` y etiquetas internas de `ubicaciones` (`Lugar::como_parada` usa `t.origen`/`t.lugar_carga`/`t.destino`).

### 2.2 Quién ve qué (ejecutado en tests + lectura SQL)
- `enlaces_publico`: **11/11 pasaron** (permisos `mostrar_mapa`, fuera de `en_curso`, 404 unificado en los 4 casos de enlace no disponible, sin filtración de posiciones de otro viaje/cliente).
- `mapa_en_vivo`: **13/14 pasaron en corrida paralela** (1 fallo intermitente en `r5_el_mapa_de_un_viaje_que_no_se_ve_es_404` que pasó **1/1** al ejecutarse aislado).
- Como `tracker_app`, la RLS filtra `unidades`, `viajes` y `posiciones_gps` por `cliente_id`, y `tracker_lugares_de_tramos` (`SECURITY DEFINER`) vuelve a comprobar `tracker_es_monitoreo()` o `tracker_clientes_del_usuario()`.

### 2.3 Rendimiento e índices (`EXPLAIN ANALYZE` como `tracker_app`)
- Ejecutado `EXPLAIN (ANALYZE, BUFFERS)` en `tracker_dev_20_agy` dentro de transacción revertida (`ROLLBACK`) con 1 cliente, 300 unidades activas y 3 000 posiciones:
  - El plan usa `Index Scan using idx_posiciones_gps_ultima on posiciones_gps g` con `Memoize` por `(u.id, u.cliente_id, r.ahora)` y `Index Scan using uq_unidades_cliente_economico on unidades u` / `Index Scan using idx_viajes_fin on viajes v_1` (`Execution Time: 6.522 ms`, `Planning Time: 3.517 ms`).
  - Nota: la consulta usa `LIMIT 1` lateral con `idx_posiciones_gps_ultima`, evitando barridos secuenciales sobre el historial (confirmado también por `r5_leer_la_ultima_posicion_y_la_traza_no_recorre_el_historial` con 30 000 posiciones/unidad).
  - Tamaño estimado de respuesta para 300 unidades (supuesto a partir del esquema DTO `UnidadEnVivo` con ~220 bytes/unidad): ~66 KB sin comprimir (~10–15 KB con gzip/brotli de `CompressionLayer`).

---

## 3. Cinco roturas en copia (`/home/pakotako/.cache/tracker-copias/agy-20`)

1. **R1 (`api/src/db/mapa.rs:153`)**: quitar `v.eliminado_at IS NULL AND` en el CTE `en_curso` de `mapa::unidades` → **CAYÓ** (`r5_seguimiento_vivo_da_las_unidades_activas_con_su_ultima_posicion` `FAILED`).
2. **R2 (`api/src/db/mapa.rs:133`)**: quitar `AND g.cliente_id = u.cliente_id` en `ULTIMA_POSICION` → **CAYÓ** (`r5_cada_cliente_ve_solo_sus_unidades_y_sus_posiciones` `FAILED`).
3. **R3 (`api/src/domain/mapa.rs:60`)**: ampliar `UMBRAL_SIN_GPS_SEG` en `+ 10` s en `Medidas::calcular` → **SOBREVIVIÓ** (`r4_a_los_30_minutos_justos_es_reciente_y_un_instante_despues_ya_no` pasó — ver H3).
4. **R4 (`api/src/casos/seguimiento_publico/ver_publico.rs:203`)**: quitar `&& vista.estado == EstadoViaje::EnCurso.como_texto()` en `lleva_mapa` → **SOBREVIVIÓ** (`r12_sin_permiso_o_fuera_de_curso_no_hay_mapa` pasó porque `tracker_enlace_mapa` vuelve a filtrar `v.estado = 'en_curso'` en SQL).
5. **R5 (`api/src/db/mapa.rs:276`)**: cambiar `ORDER BY t.ts` a `ORDER BY t.ts DESC` en `mapa::traza` → **CAYÓ** (`r5_el_mapa_del_viaje_trae_posicion_paradas_y_recorrido` `FAILED`).

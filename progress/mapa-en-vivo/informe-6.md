# Informe 6 — correcciones de la 0021 y pruebas de sus funciones (tracker-oc3)

Origen: `cruce-migracion.md` (hallazgos 1–9) y `encargo-6-oc3.md`. La
0021 es de esta parte desde este encargo; se corrigió en el mismo archivo
(no está en `main`). Sin commit. Base propia `tracker_dev_20_oc3` en
127.0.0.1:5437; corridas con `CARGO_TARGET_DIR=api/target/oc3` y
`CARGO_BUILD_JOBS=3`, `--test-threads=1`.

## Qué cambió

1. **Coordenadas (hallazgo 1).** `tracker_registrar_posicion` valida antes
   de construir el punto: latitud fuera de `-90..90`, longitud fuera de
   `-180..180`, o cualquiera no finita (NaN la detecta `x <> x`) lanzan
   `22023`. Ya no se guarda la coordenada coercida por el cast a
   `geography` (lat 91 → 89, lng 181 → −179, verificado en la revisión).
2. **Instante (hallazgo 2).** La misma función rechaza con `22023` un
   `ts` a más de 5 minutos en el futuro o con más de 30 días de
   antigüedad (los bordes exactos entran). `tracker_enlace_mapa` solo
   mira posiciones con `ts <= now() + 5 minutos`, aunque se hayan
   insertado por fuera del registro.
3. **Identificador (hallazgos 4 y 5).** Se recorta con `btrim` al entrar;
   vacío o solo espacios devuelve `sin_unidad` sin buscar, y un token de
   `equipos` vacío nunca casa (`btrim(e) <> ''`).
4. **Índices (hallazgo 3).** El GIST de `posiciones_gps.punto` **se queda**:
   el design (§Esquema) lo lista explícitamente para esta tabla, así que
   la spec lo pide. La prueba de índices de `mapa_ingesta.rs` ahora exige
   además `idx_posiciones_gps_ultima (unidad_id, cliente_id, ts DESC)`.
5. **Pruebas de comportamiento (hallazgo 7).** Archivo nuevo
   `api/tests/mapa_funciones.rs` (9 pruebas): guardada/repetida/ambigua/
   sin unidad (por económico, por equipo, inactiva y cliente inactivo);
   coordenadas en el borde y no finitas con código 22023; instante en el
   borde (5 min y 30 días exactos entran, un segundo más allá no);
   identificador recortado y vacío; matriz del mapa del enlace
   (`mostrar_mapa` falso, vencido, revocado, viaje no en curso, token
   inexistente, posición fuera de la ventana y futura lejana insertada a
   mano); purga en el borde de 90 días con `p_ahora` fijo y por lotes;
   `tracker_lugares_de_tramos` por rol y con tramo en papelera;
   `tracker_tramo_en_curso` (orden y cancelados) y
   `tracker_ventana_del_viaje` (mínimos, cierre y viaje inexistente).
   Primero en rojo (5 verdes de comportamiento ya correcto y 4 rojas: las
   tres de la función y la matriz del enlace), después en verde.
6. **ETA (hallazgo 8).** En `domain/eta.rs` la prueba del borde afirma el
   valor exacto (`AHORA + 21_386` a 10.1 km/h, no solo `> AHORA + 3600`) y
   se agregó `r4_redondeo_con_medios_hacia_arriba`: 1000 m → 1.25 km →
   **1.3 km** y avance 62.5 % → **63 %**, con fracciones exactas en binario.
7. **Decisiones en el design.** Dos notas con «enmienda técnica del
   leader, 2026-12-17» en `specs/mapa-en-vivo/design.md`: al reasignar una
   unidad, cada cliente conserva solo el historial de cuando fue suya
   (hallazgo 6); un viaje con todos los tramos cancelados no tiene mapa
   en el enlace (hallazgo 9). El comportamiento no cambió; quedó escrito.

No se tocaron `domain/mapa.rs`, `domain/gps.rs`, `casos/mapa/`,
`routes/gps.rs` ni ningún `mod.rs`.

## Mutaciones (5, en rojo y revertidas)

1. Rango de latitud `> 90` → `> 91`: `r2_registrar_coordenadas…` cae.
2. Futuro permitido `5 minutes` → `50 days`: `r2_registrar_instante…` cae.
3. Quitar el `btrim` del identificador: `r2_registrar_identificador…` cae.
4. Quitar la cota `ts <= now() + 5 minutes` del lateral del enlace:
   `r12_enlace_mapa…` cae (la futura lejana insertada a mano tapaba a la útil).
5. Redondeo de km `round()` → `floor()`: `r4_redondeo_con_medios…` cae.

## Resultados

En `tracker_dev_20_oc3`: `mapa_funciones` 9/9, `mapa_ingesta` 5/5,
`mapa_ubicaciones` 5/5 y las 8 unitarias de `eta` en verde. `clippy
-D warnings` limpio en `mapa_funciones` y la lib; queda un error previo en
`mapa_ingesta.rs:187` (`expect_err`, ya estaba en HEAD antes de esta
vuelta) que no toqué por ser de la parte 1. `git diff --check` limpio en
los archivos de esta parte.

## Pendiente que no es de esta parte

- El receptor HTTP sigue siendo un stub (`routes/gps.rs` siempre 401) y
  los casos `seguimiento_vivo`/`viaje_mapa` siguen devolviendo 500: la
  validación de la función ya está en la base, pero falta que el receptor
  la exponga como 400 con su secreto y límite de 64 KiB (contrato previo
  §5). Es del agente de la parte 2, que no debía tocar en este encargo.
- La forma `DISTINCT ON` para la última posición de muchas unidades
  escanea la tabla entera (hallazgo 3 de la revisión, medido en la base
  `tracker_dev_20_rev`): sigue abierta hasta que exista la consulta del
  caso; la alternativa lateral por unidad midió 78 ms contra 655–933 ms.

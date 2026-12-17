# Encargo: correcciones de la 0021 y pruebas de sus funciones (20, tracker-oc3)

Origen: `cruce-migracion.md`. Desde ahora `db/migrations/0021_mapa_en_vivo.sql` es **tuya**: nadie más la edita. Sigue sin unirse a `main`, así que se corrige en el mismo archivo. Prueba roja primero, con su R-id en el nombre.

1. **Coordenadas (1).** `tracker_registrar_posicion` rechaza lo que salga de -90..90 y -180..180 y lo no finito, con error 22023, antes de construir el punto.
2. **Instante (2).** La función rechaza, también con 22023, un `ts` más de 5 minutos en el futuro o con más de 30 días. `tracker_enlace_mapa` solo mira posiciones con `ts` de hasta 5 minutos en el futuro.
3. **Identificador (4 y 5).** Se recorta al entrar y uno vacío da `sin_unidad`. Un `equipos` vacío nunca casa.
4. **Índices (3).** Quita el GIST de `punto` si ni la spec ni una consulta lo usan. Si la spec lo pide, déjalo y dilo. La prueba de índices exige `idx_posiciones_gps_ultima`.
5. **Pruebas de comportamiento (7)** en un archivo nuevo, `api/tests/mapa_funciones.rs`: guardada, repetida, ambigua y sin unidad; coordenadas e instantes en el borde; matriz del enlace (`mostrar_mapa`, vencido, revocado, no en curso, posición fuera de la ventana); purga en el borde de 90 días y por lotes; `tracker_lugares_de_tramos`, `tracker_tramo_en_curso` y `tracker_ventana_del_viaje`.
6. **ETA (8).** En `domain/eta.rs`, la prueba del borde de velocidad afirma el valor exacto, y se agrega el redondeo con medio.
7. **Decisiones mías**, escríbelas en `design.md` como «enmienda técnica del leader, 2026-12-17»: al reasignar una unidad, cada cliente conserva solo el historial de cuando fue suya (6); un viaje cuyos tramos están todos cancelados no tiene mapa en el enlace (9).

No toques `domain/mapa.rs`, `domain/gps.rs`, `casos/mapa/`, `routes/gps.rs` ni los `mod.rs`: los escribe otro agente. Base propia `tracker_dev_20_oc3` en `127.0.0.1:5437`, `CARGO_TARGET_DIR=api/target/oc3`, `CARGO_BUILD_JOBS=3`. Cinco mutaciones. Sin commit. Informe: `informe-6.md` y `listo-6.md`.

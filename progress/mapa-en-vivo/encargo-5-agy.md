# Encargo: ETA y ubicaciones en la API (20, R4 y R6, tracker-agy)

Mismas reglas. Lee `arranque.md`, `encargo-2.md`, `contrato-previo.md`, `design.md` y la migración `0021_mapa_en_vivo.sql` (es de otro agente: no la edites; si te estorba algo, anótalo). TDD, con el R-id en el nombre de cada prueba.

1. **R4, `api/src/domain/eta.rs`.** Función pura: recibe metros restantes y totales, velocidad reciente, antigüedad de la posición y `ahora`; devuelve `km_restantes`, `avance_pct`, `detenido` y `eta`. `FACTOR_SINUOSIDAD = 1.25`; más de 10 km/h usa la velocidad reciente y 10 o menos usa 60 km/h; `detenido` es 2 km/h o menos con reporte de 30 minutos o menos; avance de 0 a 100. Sin posición o sin coordenadas, `null`: nunca un valor inventado. Una posición de más de 30 minutos no da ETA. Prueba cada borde (exactamente 10, 2 y 30; total 0; restante mayor que el total; valores no finitos).
2. **R6, ubicaciones.** `api/src/db/ubicaciones.rs`, `api/src/casos/mapa/ubicaciones.rs`, `api/src/routes/ubicaciones.rs` y `api/tests/mapa_ubicaciones.rs`:
   - `GET /api/v2/ubicaciones`, primero las no verificadas, con las formas de `contrato-previo.md`;
   - `PATCH /api/v2/ubicaciones/{id}` con rango de latitud y longitud, 400 por un campo desconocido o no finito, y evento `ubicacion_actualizada` en la misma transacción;
   - solo monitoreo: 401, 403 de doble factor y 403 para los dos roles de cliente, también si el rol se pierde a media petición. `no-store`. 405 con `Allow`. Todo error en el JSON del proyecto;
   - también funciona durante la convivencia: no usa `EscrituraNativa`.
3. Registra tus líneas en `domain/mod.rs`, `db/mod.rs`, `casos/mod.rs`, `casos/mapa/mod.rs`, `routes/mod.rs` y `routes/openapi.rs`. Otro agente edita esos archivos: reléelos justo antes y agrega solo lo tuyo. **No corras `generar:api`**: lo hace él.

Base: `postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20`. Compila con `CARGO_TARGET_DIR=api/target/agy CARGO_BUILD_JOBS=4`. Corre solo tus pruebas, con `--test-threads=2`. Rompe a propósito cinco puntos (rol, rango, borde de 10 km/h, posición vieja y evento) y di qué prueba lo nota.

Informe: `informe-5.md`. Sin commit.

# Encargo: revisión cruzada del receptor GPS y la purga (20) — solo lectura

Worktree `mapa-20`. No edites código ni hagas commit: otros agentes trabajan aquí. Si necesitas ejecutar algo, usa tu propia base `tracker_dev_20_sq2` en `127.0.0.1:5437`, `CARGO_TARGET_DIR=api/target/sq2` y `CARGO_BUILD_JOBS=3`.

Es la única entrada de la API que acepta escrituras sin sesión de una persona: revísala como quien quiere abusar de ella. Compara R2 y R3 de `specs/mapa-en-vivo/requirements.md` con `api/src/domain/gps.rs`, `api/src/gps/`, `api/src/routes/gps.rs`, `api/src/config.rs`, la 0021 y `api/tests/mapa_gps.rs` (informe: `informe-7.md`).

1. **Secreto:** comparación, secreto vacío o de espacios, cabecera repetida, secreto en registros, trazas o errores, y si la respuesta distingue «apagado» de «incorrecto».
2. **Límite por IP:** de dónde sale la IP detrás de un proxy, si se puede falsificar con una cabecera, si la memoria crece sin tope y si un tercero puede dejar sin servicio al proveedor legítimo.
3. **Cuerpo:** tamaño, tipo, JSON profundo, claves repetidas, números enormes, fechas con desfases raros, unidad ambigua.
4. **Purga:** dos procesos a la vez, conexión que se devuelve al pool con la llave tomada, error a mitad de un lote, apagado.
5. **Pruebas que pasarían aunque el código estuviera mal.**

Entrega `progress/mapa-en-vivo/cruce-gps.md`: por hallazgo, gravedad, archivo y línea, cómo se reproduce y qué dice la spec. Separa lo ejecutado de lo supuesto.

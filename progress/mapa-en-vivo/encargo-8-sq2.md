# Encargo: corregir el receptor GPS y la purga (20, tracker-sq2)

Origen: tu `cruce-gps.md`. Ahora con código. Dueño de `api/src/gps/`, `api/src/routes/gps.rs`, `api/src/domain/gps.rs`, la parte GPS de `api/src/config.rs` y `api/tests/mapa_gps.rs`. Prueba roja primero, con su R-id en el nombre.

1. **Origen detrás del proxy (1).** Reusa la pieza de la 19 que saca la IP con `API_PROXIES_DE_CONFIANZA`; no escribas otra. Además, que los intentos sin secreto nunca gasten la cuota del proveedor: cuenta aparte los autenticados y los que fallan. Un tercero que agote la suya no puede dejar fuera al proveedor, ni siquiera desde la misma IP.
2. **Secreto corto (2).** Con `GPS_PROVEEDOR=http`, un secreto de menos de 32 caracteres impide arrancar, con un mensaje que no lo muestra. Anótalo en `docs/conventions.md` y `.env.example`.
3. **Memoria (3).** Tope de orígenes y barrido de los inactivos. Mira cómo lo hace el limitador de la 19 y, si sirve, usa el mismo.
4. **Llave de la purga (4).** Que una cancelación o un error nunca devuelva al pool una conexión con la llave tomada. Lo más simple: `pg_try_advisory_xact_lock` dentro de la transacción de cada lote. Prueba: cancela la tarea a medio lote y comprueba que la siguiente pasada sí purga.
5. **Claves repetidas (6).** Usa el lector JSON que ya las rechaza.
6. **Pruebas que faltaban:** longitud, identificador vacío, `1e400`, JSON profundo, JSON inválido, `Retry-After` y dos orígenes.

**El hallazgo 5 no procede:** PostgreSQL no sigue IEEE 754 al comparar y trata `NaN` como mayor que cualquier número; `SELECT abs('NaN'::float8) > 90` da verdadero. La barrera funciona y el comentario es correcto. Agrega solo la prueba que lo fija.

La 0021 se puede corregir aquí si hace falta, en el mismo archivo. No toques R5, R12 ni la web. Otro agente está haciendo el commit del receptor: espera a verlo en `git log` antes de editar. Base propia `tracker_dev_20_sq2` en `127.0.0.1:5437`, `CARGO_TARGET_DIR=api/target/sq2`, `CARGO_BUILD_JOBS=3`. Seis mutaciones. Sin commit. Informe: `informe-8.md` y `listo-8.md`.

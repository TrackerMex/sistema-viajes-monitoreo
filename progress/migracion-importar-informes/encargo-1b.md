# Encargo: plantillas y paridad de la importación (16)

Otro agente lleva la lectura del XLSX, la vista previa, la confirmación y el CSV de errores. Estas dos piezas no chocan con lo suyo. Mismas reglas; prueba roja primero, con su R-id en el nombre.

Lee `encargo-comun.md`, `encargo-1.md`, `contrato-listo.md`, design.md (§§2–6 y 11) y las secciones de R7, R40 y R41 de requirements.md.

## tracker-agy: plantillas (R7)

`GET` y `PUT /api/v2/importaciones/plantillas`, hoy provisionales.

- Archivos propios: `api/src/casos/importaciones/plantillas.rs`, `api/src/db/importaciones_plantillas.rs` y `api/tests/importaciones_plantillas.rs`. En `routes/importaciones.rs` cambia solo los dos manejadores provisionales; relee el archivo justo antes de editarlo.
- El mapeo se valida con `domain/importaciones/columnas.rs::revisar_mapeo`. No lo dupliques.
- Solo `admin`: 401, 403 de doble factor, 403 para `monitorista` y los dos roles de cliente, también si el rol se pierde a media petición.
- `GET` también responde durante la convivencia. `PUT` respeta la fase, la clave de repetición, la versión vigente (409 si cambió) y deja su evento en la misma transacción.
- Compara con las fotos `plantillas_listar` y `plantilla_guardar` del PHP.

## tracker-sq2: paridad (R40, R41)

`api/tests/importaciones_paridad.rs`, según `encargo-4.md` e `informe-4.md`.

- Prepara la comparación de `plantillas_listar`, `preview`, `plantilla_guardar` y `commit` contra las fotografías, con el libro `preview-rows.xlsx` como entrada real.
- Escribe a mano, desde las reglas de la spec, qué debe salir igual y qué cambia a propósito. Cada diferencia va por id en `docs/api-v2.md`, con su motivo. No ajustes la expectativa para que pase.
- `r41_contrato_coincide_con_lo_publicado`: la CLI, la ruta autenticada y `openapi.json` dicen lo mismo, con los errores nuevos.
- Mientras las rutas sigan provisionales, la prueba queda roja por eso y lo dices: no la marques `#[ignore]` ni la aflojes.
- No toques la API: un defecto se anota con su prueba.

## Los dos

Base: crea la tuya en el PostgreSQL de `127.0.0.1:5433` (`tracker_dev_16_agy` y `tracker_dev_16_sq2`) y aplica las migraciones de este worktree. Compila con `CARGO_BUILD_JOBS=3` y `CARGO_TARGET_DIR=api/target/agy` o `api/target/sq2`. Corre solo lo tuyo, con `--test-threads=2`. Cinco mutaciones cada quien, con la prueba que las nota. Sin commit. Informe: `informe-1b-agy.md` o `informe-1b-sq2.md`.

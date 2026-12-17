# Informe 1b (`tracker-agy`) — Plantillas de importación Excel (`migracion-importar-informes`, R7)

## Qué se implementó

1. **Acceso a PostgreSQL (`api/src/db/importaciones_plantillas.rs`, registrado en `api/src/db/mod.rs`)**:
   - `listar_activas`: consulta solo plantillas activas del cliente ordenadas por `updated_at DESC, id DESC`, con `version` (`encode(sha256(record_send(p)), 'hex')`) y `actualizado_en` en RFC 3339 con desfase.
   - `buscar_por_nombre`: bloquea con `FOR UPDATE` por `(cliente_id, nombre)` para actualización o reactivación.
   - `crear` y `actualizar`: respetan los permisos de columna de `tracker_app` en `0017_importar_informes.sql` (`INSERT` sin `activo` —toma `DEFAULT true`— y `UPDATE` con `activo = true` y `created_by_usuario_id`).
   - `cliente_activo` y `solo_lectura` (`capacidad_escritura`).
   - `para_evento()`: proyecta solo `version`, `campos`, `columnas` y `activo`, cumpliendo `ck_bitacora_eventos_importar_informes`.
2. **Casos de uso (`api/src/casos/importaciones/{mod.rs,plantillas.rs}`, registrado en `api/src/casos/mod.rs`)**:
   - `listar`: solo `Rol::Admin`; funciona también durante la convivencia (`transaccion_de_lectura` + `solo_lectura`).
   - `guardar`: solo `Rol::Admin`; valida `encabezados` (1..=100, <= 255 caracteres), `nombre` (por defecto `"Plantilla principal"` si está vacío, <= 120 caracteres) y `mapeo` reutilizando `domain::importaciones::columnas::revisar_mapeo`.
   - Respeta `confirmar_escritura(&mut tx)`, `Recibo` idempotente (`solo_admin`, con `cliente_id IS NULL` como exige `guardar_recibo_propio`), `If-Match` obligatorio para actualizar una plantilla activa (`409 conflicto` si falta o cambió), reactivación (`201`) si estaba inactiva, y evento `plantilla_creada` / `plantilla_cambiada` / `plantilla_reactivada` con `eventos::registrar_en_catalogo` en la misma transacción.
3. **Manejadores HTTP (`api/src/routes/importaciones.rs`, solo `plantillas` y `guardar_plantilla`)**:
   - `GET /api/v2/importaciones/plantillas?cliente=<id>`: usa `UsuarioAdmin`, `parametros::leer` y devuelve `ListaDePlantillas`.
   - `PUT /api/v2/importaciones/plantillas`: usa `UsuarioAdmin`, `EscrituraNativa`, `If-Match` opcional, `EnvioDeAlta` (`Idempotency-Key` + JSON `PlantillaNueva` con `deny_unknown_fields`) y devuelve `200`/`201` `PlantillaDeImportacion`.
4. **Pruebas de integración (`api/tests/importaciones_plantillas.rs`)**:
   - `r7_solo_admin_401_403_mfa_403_otros_roles_y_perdida_de_rol`
   - `r7_plantillas_activas_ordenadas_crear_actualizar_version_y_evento`
   - `r7_mapeo_invalido_y_reactivacion`

## Mutaciones intencionales verificadas

1. **Rol admin en `listar`** (quitar `UsuarioAdmin` en ruta y guarda `Rol::Admin` en caso): notada por `r7_solo_admin_401_403_mfa_403_otros_roles_y_perdida_de_rol` (`200` en lugar de `403`).
2. **Validación `revisar_mapeo`** (omitirla en `validar_entrada`): notada por `r7_mapeo_invalido_y_reactivacion` (`201` en lugar de `400`).
3. **Versión vigente `If-Match`** (omitir comprobación contra `prev.version`): notada por `r7_plantillas_activas_ordenadas_crear_actualizar_version_y_evento` (`200` en lugar de `409`).
4. **Nombre por defecto «Plantilla principal»** (dejar `""` sin sustituir por `NOMBRE_POR_DEFECTO`): notada por `r7_plantillas_activas_ordenadas_crear_actualizar_version_y_evento` (`""` en lugar de `"Plantilla principal"`).
5. **Evento de reactivación** (registrar `"plantilla_cambiada"` en lugar de `"plantilla_reactivada"`): notada por `r7_mapeo_invalido_y_reactivacion` (`"plantilla_cambiada"` en lugar de `"plantilla_reactivada"`).

## Verificación final ejecutada

- `bash scripts/format api/src/db/importaciones_plantillas.rs api/src/casos/importaciones/mod.rs api/src/casos/importaciones/plantillas.rs api/src/routes/importaciones.rs api/tests/importaciones_plantillas.rs`: **OK formato aplicado**.
- `DATABASE_URL="postgres://tracker:tracker@127.0.0.1:5433/tracker_dev_16_agy" CARGO_TARGET_DIR=target/agy CARGO_BUILD_JOBS=3 cargo test --test importaciones_plantillas -- --test-threads=2`: **3/3 pasaron** (`23.09s`).
- `DATABASE_URL="postgres://tracker:tracker@127.0.0.1:5433/tracker_dev_16_agy" CARGO_TARGET_DIR=target/agy CARGO_BUILD_JOBS=3 cargo clippy --lib --test importaciones_plantillas -- -D warnings`: **0 warnings, 0 errors**.

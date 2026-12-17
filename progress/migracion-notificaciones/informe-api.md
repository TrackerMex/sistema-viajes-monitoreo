# API de planificaciones registradas · 2026-12-16

Implementación de R1–R12 en `feat/migracion-notificaciones`. El contrato está disponible para la web. La verificación contra PostgreSQL y MariaDB queda pendiente por la restricción del sandbox.

## Para integrar

- **Actualizar la expectativa de permisos en `api/tests/auth_rls.rs`**. La prueba `r14_tracker_app_solo_lee_las_26_tablas_y_el_catalogo_de_emergencias` espera solo SELECT en `notificacion_lecturas` y ninguna columna con INSERT o UPDATE. R11 exige los tres permisos. Incluir esta tabla en la comprobación de permisos completos y contemplar sus columnas en ambos controles. Añadir también la política INSERT y la UPDATE a `r16_las_tablas_y_columnas_de_escritura_tienen_politicas_rls_para_tracker_app`. Ese archivo está fuera del reparto de la API. La incompatibilidad se identificó leyendo las aserciones.
- **Correr las pruebas con las bases locales**. SQLx recibió `PermissionDenied (os error 1), Operation not permitted` al preparar la base para `r11_rls_solo_monitoreo_y_solo_la_lectura_propia`. La prueba no alcanzó las migraciones. Según el encargo no se solicitó acceso adicional. No se aplicó la migración en una base real.
- Después de la carga final y de encender la capacidad, asegurar una primera pasada antes de abrir las altas de viajes si falta la referencia importada. La migración documenta este punto para el corte. No se ejecutó ningún corte.
- Quedan para integración la suite completa, la revisión independiente y la trazabilidad con los hashes de los commits. No hice commits ni edité el estado compartido de la feature.

Desde `api/`, con la base de desarrollo asignada y MariaDB de pruebas disponibles, ejecutar `CARGO_BUILD_JOBS=4 cargo test --locked --test notificaciones_planificaciones --test notificaciones_paridad`. Después de ajustar la matriz, verificar también `cargo test --locked --test auth_rls` con el mismo límite de trabajos.

## Archivos y decisiones

- `db/migrations/0014_notificaciones.sql` y `db/migrations/README.md`. Permisos, RLS y función de servicio.
- `api/src/domain/notificaciones.rs`, `api/src/casos/notificaciones/{mod,detectar_planificaciones,listar_planificaciones,marcar_lectura}.rs`, `api/src/db/notificaciones.rs` y los tres `mod.rs` de capa. La agrupación de R1 se resuelve en la función SQL de la pasada para que el servicio solo pueda ejecutar la detección completa. La clave del lote y la fecha local se calculan en PostgreSQL. El dominio Rust calcula la diferencia por usuario, el creador y la selección de ids. No se añadieron dependencias ni variables.
- `api/src/main.rs`. Tarea cada 30 segundos, con relectura de fase y manejo de errores por pasada. El detector omite el turno si otra pasada o una marca tiene el bloqueo. Las marcas comparten la clave para mantener estables los totales hasta devolver la lista.
- `api/src/routes/{notificaciones,mod,openapi}.rs`. Las cuatro operaciones exigen monitoreo. Solo el GET usa una transacción de solo lectura. Las marcas vuelven a comprobar la capacidad bajo bloqueo después del extractor. Se acepta JSON de hasta 64 KiB y cuerpo vacío en marcar-todas.
- `web/src/lib/api/{openapi.json,tipos.ts}` y `progress/migracion-notificaciones/contrato-listo.md`. Contrato generado primero. Los dos extremos del intervalo son campos obligatorios que admiten nulos por el esquema de importación de 0001.
- `docs/api-v2.md` y `docs/security.md`. Contrato, equivalencias con PHP, entradas y controles.
- `api/tests/notificaciones_planificaciones.rs` y `api/tests/notificaciones_paridad.rs`. Pruebas identificadas a continuación.

## Cobertura

Las rutas de la tabla son relativas a `api/`. Compiladas las pruebas de base, sin resultado de ejecución en este entorno.

| Requisito | Pruebas |
|---|---|
| R1 | `tests/notificaciones_planificaciones.rs::r1_referencia_y_lotes_por_cliente_creador_y_dia_local`, `tests/notificaciones_planificaciones.rs::r1_r2_tope_margen_y_sin_doble_conteo` |
| R2 | `tests/notificaciones_planificaciones.rs::r2_pasada_simultanea_se_omite_sin_esperar`, `tests/notificaciones_planificaciones.rs::r1_r2_tope_margen_y_sin_doble_conteo` |
| R3 | `tests/notificaciones_planificaciones.rs::r3_get_repetido_no_inicializa_ni_detecta`, `tests/notificaciones_planificaciones.rs::r3_error_revierte_el_lote_y_la_siguiente_pasada_reintenta`, `tests/notificaciones_planificaciones.rs::r3_pool_cerrado_traza_y_el_ciclo_puede_continuar` |
| R4 | `tests/notificaciones_planificaciones.rs::r4_ventana_orden_limite_y_contador_completo`, `tests/notificaciones_planificaciones.rs::r4_creador_con_nombre_correo_o_nulo`, `tests/notificaciones_planificaciones.rs::r4_r5_r6_r7_contrato_del_listado_y_las_marcas` |
| R5 | `tests/notificaciones_planificaciones.rs::r5_id_inexistente_y_actualizacion`, `src/routes/notificaciones.rs::pruebas::r5_r6_r7_cuerpo_estricto_y_marcas_independientes` |
| R6 | `tests/notificaciones_planificaciones.rs::r6_primeros_cien_positivos_y_duplicados`, `src/casos/notificaciones/marcar_lectura.rs::pruebas::r5_r6_r7_una_seleccion_invalida_nunca_marca_todas` |
| R7 | `tests/notificaciones_planificaciones.rs::r7_todas_incluye_fuera_de_pagina_y_respeta_ventana_y_tipo` |
| R8 | `tests/notificaciones_planificaciones.rs::r8_reapertura_y_lecturas_independientes`, `tests/notificaciones_planificaciones.rs::r4_r8_diferencia_sin_negativos_ni_desbordamiento` |
| R9 | `tests/notificaciones_planificaciones.rs::r9_convivencia_o_fase_desconocida_bloquean_antes_del_cuerpo` |
| R10 | `tests/notificaciones_planificaciones.rs::r10_sesion_rol_y_segundo_factor_antes_de_fase`, `tests/notificaciones_planificaciones.rs::r10_sin_jwks_prevalece_el_error_de_autenticacion` |
| R11 | `tests/notificaciones_planificaciones.rs::r11_rls_solo_monitoreo_y_solo_la_lectura_propia`, `tests/notificaciones_planificaciones.rs::r11_servicio_solo_puede_ejecutar_la_pasada` |
| R12 | `tests/notificaciones_paridad.rs::r12_cuatro_fotos_de_planificaciones` |

## Verificación

Usé `CARGO_BUILD_JOBS=4`, `SQLX_OFFLINE=true` y la URL local de `tracker_dev_12` indicada en el encargo. Las consultas nuevas usan los métodos parametrizados de SQLx que emplean los módulos vecinos, sin macros de consulta ni caché nueva.

- `./init.sh --harness-only` pasó tras incorporar al PATH el pnpm instalado en `~/.local/share/pnpm/bin`. Advirtió que el grafo del proyecto está desactualizado.
- `cargo build --locked --offline` pasó al preparar la compilación. La primera generación detectó que faltaba registrar el esquema de respuesta de utoipa. Se corrigió en `routes/openapi.rs`.
- `cargo test --locked --lib notificaciones` pasó con 2 pruebas.
- `cargo test --locked --test notificaciones_planificaciones -- contrato diferencia sin_jwks pool_cerrado creador_con` pasó con 5 pruebas. La prueba sin llaves comprueba el 503 del verificador compartido. El 401 sin token se comprueba con el JWKS de prueba disponible en R10 y R12.
- `cargo test --locked --test notificaciones_planificaciones r11_rls` quedó bloqueado al conectar, como se detalla arriba. Quedan 14 pruebas con PostgreSQL y la de paridad con ambas bases.
- `cargo test --locked --test notificaciones_planificaciones --test notificaciones_paridad --no-run` compiló los dos binarios de prueba.
- `cargo clippy --locked --lib --bin tracker-api --test notificaciones_planificaciones --test notificaciones_paridad --quiet -- -D warnings` pasó.
- `pnpm --dir web generar:api` pasó. Los SHA-256 de ambos archivos coincidieron al regenerarlos al final. `api/target/debug/tracker-api openapi | cmp - web/src/lib/api/openapi.json` pasó.
- `bash scripts/format` y `bash scripts/format --check` sobre los archivos del reparto, con SQL revisado a mano. `git diff --check` sin errores.

## Ajustes

2026-12-16, según `encargo-api-2.md` (sin commits; no se tocaron las pruebas web de este worktree):

1. **Sin eventos en `bitacora_eventos`** (la spec no los pide; R6 de `migracion-escritura-monitoreo` ya dice que una detección automática o marca personal de lectura no genera evento de negocio):
   - `db/migrations/0014_notificaciones.sql`: fuera el CTE `eventos` que insertaba en `bitacora_eventos` desde `tracker_detectar_planificaciones` (y la variable `operacion` que solo servía para eso), y fuera la función `tracker_evento_lectura` con el trigger `evento_lectura_planificacion`. La suma del lote y sus vínculos se confirman juntos, sin evento.
   - Pruebas: fuera las dos aserciones de `api/tests/notificaciones_planificaciones.rs` que contaban eventos `planificacion_leida` (en `r5_id_inexistente_y_actualizacion`) y `planificacion_registrada` (en `r8_reapertura_y_lecturas_independientes`). Rojo previo: ambas fallaron con `left: 0, right: 2` tras quitar la inserción; después pasan.
   - Documentos: `db/migrations/README.md` (§0014) ya no menciona el evento en bitácora ni el trigger, y la descripción de archivos de este informe se corrigió. Sin menciones en `docs/api-v2.md`, `docs/security.md` ni en la spec de la feature.
2. **Matriz de permisos en `api/tests/auth_rls.rs`** (lo propuesto en «Para integrar»):
   - `r14_tracker_app_solo_lee_las_26_tablas_y_el_catalogo_de_emergencias`: `notificacion_lecturas` espera SELECT + INSERT + UPDATE a nivel de tabla, y sus cuatro columnas (`usuario_id`, `notificacion_id`, `viajes_leidos`, `leida_at`) en `COLUMNAS_INSERT_PERMITIDAS` y `COLUMNAS_UPDATE_PERMITIDAS`.
   - `r16_las_tablas_y_columnas_de_escritura_tienen_politicas_rls_para_tracker_app`: una política INSERT y una UPDATE para `notificacion_lecturas`.

Verificación (desde `api/`, con `CARGO_BUILD_JOBS=4` y `DATABASE_URL=postgres://tracker:tracker@localhost:5433/tracker_dev_12`):

- `cargo test --locked --test notificaciones_planificaciones --test notificaciones_paridad --test auth_rls` → 19 + 1 + 16 pruebas pasan.
- `cargo test --locked --test lectura_openapi` → 5 pasan.
- `cargo clippy --locked --all-targets -- -D warnings` → sin avisos.
- `bash scripts/format --check` sobre los archivos tocados → «OK formato al día» (el SQL se revisó a mano, sin formateador automático). `git diff --check` sin errores.

Queda pendiente la suite completa y la revisión independiente, como ya decía «Para integrar».

# API de la Bitácora general · 2026-12-16

Implementé `GET /api/v2/bitacora` en `feat/pantalla-bitacora`. **Falta verificar PostgreSQL y medir los planes de ejecución.** No cambié permisos ni apliqué migraciones a ninguna base.

## Archivos y decisiones

- `api/src/routes/{bitacora,mod,openapi}.rs` y `web/src/lib/api/{openapi.json,tipos.ts}`. Generé el contrato antes de completar la consulta. Los tipos son `PaginaBitacora`, `EventoBitacora`, `FacetasBitacora` y `FacetaBitacora`.
- `api/src/casos/mod.rs` registra el módulo de `api/src/casos/bitacora/{mod,listar_bitacora}.rs`. Siguiendo el orden de las lecturas, la ruta verifica `SesionClerk`, valida la URL y resuelve `usuario_de_la_sesion`. El caso aplica `rol.es_monitoreo()` antes de abrir la transacción. El extractor directo `UsuarioMonitoreo` consultaría la base antes de validar la URL.
- `api/src/db/eventos.rs`. Página, total y facetas comparten la transacción de lectura con RLS. Las facetas usan todo el historial, hasta 500 por lista, y el último nombre registrado de cada actor.
- `db/migrations/0013_bitacora_global.sql` y `db/migrations/README.md`. Cinco índices. El parcial incluye el folio para evaluar el patrón literal en orden temporal. Un fragmento sin prefijo fijo aún requiere recorrer candidatos.
- `docs/api-v2.md` y `docs/security.md` documentan contrato, acceso y límites.

## Pruebas por requisito

Todos los nombres siguientes corresponden a `api/tests/bitacora_global.rs`.

| Requisito | Prueba |
|---|---|
| R1 | `bitacora_global.rs::r1_metodos_y_cabeceras`, `bitacora_global.rs::r1_el_caso_rechaza_a_clientes_antes_de_abrir_la_transaccion` |
| R1, R3 | `bitacora_global.rs::r1_r3_roles_rls_y_fallo_de_consulta` |
| R2 | `bitacora_global.rs::r2_parametros_invalidos_antes_de_la_base` |
| R2, R3 | `bitacora_global.rs::r2_r3_limites_validos_y_base_cerrada` |
| R4 | `bitacora_global.rs::r4_eventos_administrativos_filtros_facetas_y_paginas`, `bitacora_global.rs::r4_facetas_acotadas_y_ultimo_nombre_por_actor` |
| R1–R4 | `bitacora_global.rs::r1_r2_r3_r4_contrato_de_lectura` |
| R14 | `bitacora_global.rs::r14_migracion_incluida_solo_crea_indices_de_eventos`, `bitacora_global.rs::r14_indices_de_orden_filtros_y_folio` |

También añadí la ruta a `api/tests/lectura_openapi.rs::r26_openapi_31_con_operaciones_unicas_sesion_parametros_y_errores`.

## Verificación

Cargo usó `DATABASE_URL` de `tracker_dev_24` en localhost, puerto 5433, con `SQLX_OFFLINE=true` y `CARGO_NET_OFFLINE=true`.

| Comando | Resultado |
|---|---|
| `./init.sh --harness-only` | Pasó al incluir en PATH el pnpm instalado. Aviso de grafo desactualizado |
| `cargo build --locked`, `pnpm generar:api` | Pasaron |
| `pnpm exec vitest run src/lib/api/tipos.test.ts` | 1/1. Tipos idénticos al contrato |
| `cargo test --test bitacora_global` | 6 pasaron, 4 bloqueadas por conexión |
| `cargo test --no-fail-fast --test lectura_openapi --test esquema_indices` | OpenAPI 4 pasaron y 1 bloqueada. Índices 4 bloqueadas |
| `cargo test --test entorno_dev r8_postgres` | 1 bloqueada |
| `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `bash scripts/format --check` de los archivos del encargo y `git diff --check` | Pasaron. Revisé el SQL a mano |

El sandbox devolvió `PermissionDenied (Operation not permitted)` al abrir la conexión. Al integrar después de 0012, repetir las pruebas con base y correr los cinco `EXPLAIN (ANALYZE, BUFFERS)` del README con 100 000 eventos sintéticos. No hay tiempos medidos. La suite completa y el cierre quedan para integración.

Caso límite de R2 para revisión. El validador compartido admite textos de hasta 100 caracteres y la ruta acota `tipo` a 80 antes de consultar la base. Si un `tipo` de 81 a 100 caracteres precede a otro parámetro inválido, el 400 puede nombrar el segundo. Para garantizar el orden también en ese caso haría falta admitir límites de texto por parámetro en `api/src/routes/parametros.rs`, fuera del reparto de archivos.

---
feature: "migracion-preparacion"
status: approved     # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[migracion-preparacion]]

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | `api/tests/esquema_paridad.rs::r1_las_migraciones_crean_las_mismas_tablas_que_01_schema`, `api/tests/esquema_paridad.rs::r1_cada_tabla_tiene_las_mismas_columnas`, `api/tests/esquema_paridad.rs::r1_las_mismas_claves_primarias`, `api/tests/esquema_paridad.rs::r1_las_mismas_claves_unicas_e_indices_con_su_nombre`, `api/tests/esquema_paridad.rs::r1_las_mismas_claves_foraneas_con_su_on_delete` | `23728d2` feat(migracion-preparacion): esquema legacy traducido a PostgreSQL con paridad contra MariaDB (R1,R2) |
| R2 | `api/tests/esquema_paridad.rs::r2_cada_columna_tiene_el_tipo_traducido_su_nulidad_y_su_default`, `api/tests/esquema_paridad.rs::r2_los_enum_tienen_los_mismos_valores_en_el_mismo_orden`, `api/tests/esquema_paridad.rs::r2_las_tablas_aceptan_todas_las_filas_del_seed_legacy` | `23728d2` feat(migracion-preparacion): esquema legacy traducido a PostgreSQL con paridad contra MariaDB (R1,R2) |
| R3 | `api/tests/esquema_paridad.rs::r3_cada_updated_at_con_on_update_en_mariadb_tiene_su_trigger`, `api/tests/esquema_paridad.rs::r3_actualizar_una_fila_pone_updated_at_a_la_hora_de_la_actualizacion`, `api/tests/esquema_paridad.rs::r3_cambiar_solo_mayusculas_tambien_cuenta_como_cambio`, `api/tests/esquema_paridad.rs::r3_un_update_que_no_cambia_nada_no_toca_updated_at`, `api/tests/esquema_paridad.rs::r3_un_updated_at_explicito_y_distinto_se_respeta` | `61be079` feat(migracion-preparacion): updated_at automático con tocar_updated_at() (R3) |
| R4 | `api/tests/esquema_paridad.rs::r4_las_columnas_que_usa_el_php_existen_con_su_tipo`, `api/tests/esquema_paridad.rs::r4_el_readme_lista_cada_diferencia_con_su_archivo_y_linea_php` | `33d2f51` feat(migracion-preparacion): tabla operadores y columnas del Planificador que faltan en 01_schema (R4,R5) |
| R5 | `api/tests/esquema_paridad.rs::r5_operadores_tiene_sus_columnas_y_activo_es_verdadero_por_defecto`, `api/tests/esquema_paridad.rs::r5_operadores_pertenece_a_clientes_y_unidades_apunta_a_operadores`, `api/tests/esquema_paridad.rs::r5_un_operador_nuevo_queda_activo_y_su_updated_at_se_toca_solo` | `33d2f51` feat(migracion-preparacion): tabla operadores y columnas del Planificador que faltan en 01_schema (R4,R5) |
| R6 | `api/tests/esquema_paridad.rs::r6_postgis_queda_habilitada_al_migrar_una_base_vacia` | `7ed5b9b` feat(migracion-preparacion): PostGIS habilitado por la migración base (R6) |
| R7 | `api/tests/esquema_paridad.rs::r7_la_collation_ci_ai_ignora_mayusculas_y_acentos`, `api/tests/esquema_paridad.rs::r7_las_columnas_unicas_o_buscadas_por_texto_usan_ci_ai`, `api/tests/esquema_paridad.rs::r7_dos_correos_que_solo_difieren_en_mayusculas_chocan_en_la_clave_unica`, `api/tests/esquema_paridad.rs::r7_buscar_con_igual_o_like_ignora_mayusculas_y_acentos` | `8749b62` feat(migracion-preparacion): collation ci_ai sin mayúsculas ni acentos como utf8mb4_unicode_ci (R7) |
| R8 | `api/tests/entorno_dev.rs::r8_postgres_es_18_con_postgis_3_7_y_las_migraciones_de_db_migrations`, `api/tests/entorno_dev.rs::r8_mariadb_es_11_8_6_con_el_esquema_y_el_seed_de_bitacora`, `api/tests/entorno_dev.rs::r8_compose_reporta_sanas_db_y_legacy_db` | `f3c7c61` feat(migracion-preparacion): compose.dev.yml con Postgres 18 + PostGIS 3.7 y MariaDB 11.8.6 (R8) |
| R9 | `api/tests/salud.rs::r9_salud_responde_200_con_estado_ok_y_base_ok`, `api/tests/salud.rs::r9_el_binario_sirve_la_salud_en_api_addr` | `33b3e4a` feat(migracion-preparacion): GET /api/v2/salud con 200 o 503 a los 2 segundos (R9,R10) |
| R10 | `api/tests/salud.rs::r10_salud_responde_503_si_postgres_no_contesta_en_2_segundos`, `api/tests/salud.rs::r10_salud_responde_503_sin_detalles_si_postgres_rechaza_la_conexion` | `33b3e4a` feat(migracion-preparacion): GET /api/v2/salud con 200 o 503 a los 2 segundos (R9,R10) |
| R11 | `api/tests/config.rs::r11_sin_database_url_el_binario_termina_con_error_que_nombra_la_variable`, `api/tests/config.rs::r11_database_url_vacia_cuenta_como_faltante`, `api/tests/config.rs::r11_database_url_que_no_es_de_postgres_falla_y_nombra_la_variable`, `api/tests/config.rs::r11_config_sin_database_url_devuelve_el_error_con_el_nombre`, `api/tests/config.rs::r11_config_api_addr_invalida_nombra_la_variable`, `api/tests/config.rs::r11_config_completa_usa_127_0_0_1_8080_si_no_hay_api_addr` | `1c1e2d5` feat(migracion-preparacion): configuración por entorno que nombra la variable faltante (R11) |
| R12 | `web/src/lib/dominio/fechas.test.ts::R12: muestra un timestamptz en America/Mexico_City (2026-12-11T15:30:00Z → 11/12/2026 09:30)`, `web/src/lib/dominio/fechas.test.ts::R12: acepta un Date además del texto ISO que manda la API`, `web/src/lib/dominio/fechas.test.ts::R12: usa la zona horaria real y no un desfase fijo (horario de verano de 2022, UTC-5)`, `web/src/lib/dominio/fechas.test.ts::R12: la medianoche se muestra como 00:05 y no como 24:05`, `web/src/lib/dominio/fechas.test.ts::R12: respeta el desfase que trae el texto (-06:00 de los DATETIME legacy)` | `1e89c32` feat(migracion-preparacion): web/ con Vite, React y TanStack, y fechas en America/Mexico_City (R12) |
| R13 | pendiente | pendiente |
| R14 | pendiente | pendiente |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(migracion-preparacion): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).

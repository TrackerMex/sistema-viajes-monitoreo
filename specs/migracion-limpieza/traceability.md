---
feature: "migracion-limpieza"
status: draft        # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[migracion-limpieza]]

> Parte local de la 21: retiro del código, la siembra de paridad en
> PostgreSQL, métricas remedidas, respaldo local ensayado y modo normal.
> Lo que toca producción (apagar el PHP, archivar el respaldo real fuera del
> servidor, aviso de 7 días y redirección de 30 días) queda en la checklist
> del humano de `docs/corte-decisiones.md` y no se ejecutó aquí.

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | `docs/corte-decisiones.md` §Retiros (84 ids cotejados: 78 con equivalente, 6 con retiro aprobado uno a uno) + verificación de corte `done` en `feature_list.json`; los 14 días de estabilidad y la evidencia de ventana son de la checklist de producción | `0f98bab` docs de decisiones (17); limpieza documental de esta feature |
| R2 | `scripts/respaldo-mariadb` (volcado + SHA-256 + restauración aislada con conteos idénticos, 28 tablas) con evidencia en `progress/migracion-limpieza/respaldo-local.json`; etiqueta anotada `pre-limpieza-legacy` creada antes de retirar `legacy/` | `c99f944` respaldo local; `e088b29` retiro tras la etiqueta |
| R3 | `convivencia_comandos.rs::r3_los_subcomandos_heredados_ya_no_existen`; `r3_los_comandos_que_quedan_siguen_en_el_uso` (invitar, vincular, reconciliar, correo); `convivencia_fase.rs::r20_r25_tras_la_limpieza_el_ultimo_refresco_es_siempre_nulo` (`ultimo_refresco` nulo, `atrasado` falso) | `bbb4a7c`/`d4ce7cd` retiros; `ecbdde4` migración 0024 |
| R4 | `cargo check`/`cargo test --no-run` sin el módulo importador ni `sqlx/mysql`; `esquema_paridad` retirada y paridad en verde sin ella; `entorno_dev.rs` solo PostgreSQL | `bbb4a7c` importe/refresco; `b905fc1` Cargo/compose/scripts; `1e025ac` pruebas; `e088b29` `legacy/` |
| R5 | `lectura_paridad.rs` (3), `notificaciones_paridad.rs` (12), `monitoreo_paridad.rs` (4) y `monitoreo_escrituras_php.rs` (1) en verde sobre `escenario_postgres.sql`, sin MariaDB ni `legacy/` en el árbol | `acd8f1e` siembra PostgreSQL |
| R6 | `docs/stack.md` §6.3 nota 5 (remedición 2026-12-18: listado p95 56.39 ms < línea base 122 ms; detalle 7.21 ms > 4 ms, diferencia documentada para aceptación en la checklist) con `medir_lectura --dia 2026-12-11 --peticiones 200` sobre el volumen sintético importado | `c99f944` métricas y respaldo |
| R7 | `bash scripts/stack-check` sin avisos; `grep` sin `LEGACY_DATABASE_URL` en `api/Cargo.toml`, `.env.example`, `.cargo/config.toml`, CI, `.gitleaks.toml` y la documentación viva listada en R7 (históricos conservados) | `b905fc1`; `7677e01` docs |
| R8 | `bash scripts/skills-lock verify` (0 bajas: ninguna skill temporal instaló el origen); `.claude/stack-profile.md` en `mode: normal`; `bash scripts/project-maps status` en verde tras regenerar el grafo; `docs/stack.md` cerrado a `approved`/`existing` | `7677e01` modo normal; `8c037d5` grafo |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(<scope>): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).

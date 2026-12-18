# Informe 1 — migración, motor y contrato (18, parte 1)

Rama `feat/motor-reglas` desde `main` (`237323f`). La base supuesta por el
encargo ya no aplica: `main` hoy trae la 15 (`0015`), la 16 (`0017`), la 19
(`0016`) y la 23 (`0018`) fusionadas, así que la 0019 encaja tras la 0018
sin copiar ninguna feature. Base de pruebas propia:
`tracker_dev_18` en el PostgreSQL de 5433 (creada vacía y migrada con el
migrador del árbol; recreada al corregir la 0019). Sin `./init.sh`
completo y sin Docker (solo `docker exec` para crear la base y aplicar el
remedio documentado al healthcheck del contenedor compartido).

## R-id → prueba → commit

| R-id | Prueba | Commit |
|---|---|---|
| R26 (migración, grants, RLS) | `auth_rls.rs` (16/16, incl. listas y conteo de políticas) + `reglas_aislamiento.rs` | `7efc430`, `7017ef4`, `94eb4bc` |
| R2 (rangos de umbral) | `domain::reglas::pruebas::r2_los_rangos_de_umbral_se_validan_por_regla` | `cac6849` |
| R6 (límites por regla) | `domain::reglas::{salida_tarde,retraso_acumulado,citas_empalmadas,monitorista_saturado}::pruebas::r6_*_debajo_igual_y_encima_del_limite` + `reglas_evaluacion::r6_en_el_limite_exacto_no_dispara_y_un_minuto_arriba_si` | `cac6849`, `bbf5962` |
| R6/R9-decisión (ventana 7 días) | `domain::reglas::pruebas::r6_la_ventana_de_siete_dias_incluye_el_limite_y_excluye_lo_que_pasa` | `cac6849` |
| R4 (pasada, lock, tolerancia) | `reglas_evaluacion::r4_dos_pasadas_simultaneas_no_duplican`, `r4_sin_el_lock_la_pasada_omite_sin_error` | `bbf5962` |
| R5 (sin duplicar disparo) | `reglas_evaluacion::r5_un_disparo_crea_alerta_accion_y_evento_y_no_duplica` | `bbf5962`, `94eb4bc` |
| R7 (auto-resolución) | `reglas_evaluacion::r7_al_limpiarse_la_condicion_la_alerta_se_resuelve_y_la_accion_queda` | `bbf5962` |
| R8/R25 (lado del job) | `reglas_evaluacion::r8_con_la_capacidad_apagada_el_job_no_crea_nada` | `bbf5962` |
| R26 (aislamiento por rol) | `reglas_aislamiento.rs` (6/6): cliente no lee, sin usuario nada, solo admin escribe reglas, DML directo del servicio = 42501, `tracker_app` no inserta, `tracker_publicar_aviso_de_accion` solo monitoreo/pendiente | `7017ef4`, `bbf5962` |
| R1–R3, R8–R11, R17 (contrato) | Contrato regenerado y verificado en `contrato-listo.md`; `lectura_openapi` en verde. Los manejadores son provisionales (401/403 ya efectivos vía extractores) | este commit |

## Decisiones y desvíos

- **Sin FK a tablas del catálogo** en `alertas.viaje_id/tramo_id` ni en
  `acciones_propuestas.decidido_por` (patrón de las tablas nativas desde
  0007): con FK, el plan del importador bloqueaba toda corrida
  (`ForaneaAjena`). Lo descubrió `auth_rls` vía la corrida completa.
- Los eventos del job los escriben las funciones de la 0019 (entidades
  `alerta` con actor nulo y regla), no el escritor de la 23, que solo
  admite entidad `mensaje` (puesta-al-dia-2 §3). La 0019 crea además
  `tracker_publicar_aviso_de_accion` para la parte 2 (decisión 8), sin dar
  `tracker_publicar_aviso_regla` a `tracker_app`.
- `retraso_acumulado` suma los cuatro hitos con real (salida de patio,
  cita, salida de carga y descarga), `max(0, real − programado)` por hito.
- `salida_tarde` no dispara con un viaje importado: exige tramo `en_curso`
  con salida de carga real, que la importación nunca escribe (corrección
  de puesta-al-dia-2 a su §2).
- El resumen de alertas va provisional como valor genérico en el enum de
  respuestas; `ResumenPorViaje` ya está en los esquemas. Aprobar responde
  200 (ver `contrato-listo.md`).

## Comandos corridos (con su resultado real)

- `cargo test --lib domain::reglas` → 10/10.
- `cargo test --test reglas_evaluacion --test reglas_aislamiento` → 6/6 y 6/6.
- `cargo test --test auth_rls --test salud --test lectura_openapi` (junto a
  las dos anteriores) → 16/16, 8/8, 5/5.
- `pnpm --dir web generar:api` → genera las 9 operaciones del motor.
- `bash scripts/format` sobre los archivos tocados → aplicado.

## Lo que falta

- **Parte 2:** rutas definitivas (R1–R3, R8–R15, R16-API con `en_riesgo`,
  R17 SSE, R19), casos `listar_*`, `resumen_alertas`, `aprobar/editar/
  descartar_accion`, `actualizar_regla`, escritor actor+regla en
  `db/eventos.rs` (sin tocar `registrar`), y publicar `planificacion`
  tras el commit del detector.
- **Partes 3–4:** web del motor, SSE en cliente, admin de reglas y Playwright.

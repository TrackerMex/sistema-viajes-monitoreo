---
feature: "migracion-notificaciones"
status: draft        # draft | approved
tags: [harness, spec]
---

# Tareas — [[migracion-notificaciones]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.

## R1 — Detección periódica de viajes nuevos en lotes por cliente, creador y día

- [ ] (1) Escribir test que falla para R1 (`api/tests/notificaciones_planificaciones.rs::r1_*`)
- [ ] (2) Implementación mínima que lo pasa (`domain/notificaciones.rs`, `db/notificaciones.rs`, `casos/notificaciones/detectar_planificaciones.rs`, tarea en `main.rs`)
- [ ] (3) Refactor con tests verdes

## R2 — Serialización con advisory lock e idempotencia (un viaje nunca se cuenta dos veces)

- [ ] (1) Escribir test que falla para R2 (`api/tests/notificaciones_planificaciones.rs::r2_*`)
- [ ] (2) Implementación mínima que lo pasa (`pg_try_advisory_xact_lock` y anti-join con `notificacion_viajes`)
- [ ] (3) Refactor con tests verdes

## R3 — Tolerancia a fallos en tarea periódica y pureza del GET sin efectos secundarios

- [ ] (1) Escribir test que falla para R3 (`api/tests/notificaciones_planificaciones.rs::r3_*`)
- [ ] (2) Implementación mínima que lo pasa (log con `tracing::warn!` en el bucle y `GET` estrictamente de solo lectura)
- [ ] (3) Refactor con tests verdes

## R4 — Listado de planificaciones para monitoreo (ventana 14 días, límite 30, `no_leidas`, `solo_lectura`)

- [ ] (1) Escribir test que falla para R4 (`api/tests/notificaciones_planificaciones.rs::r4_*`)
- [ ] (2) Implementación mínima que lo pasa (`GET /api/v2/notificaciones/planificaciones`)
- [ ] (3) Refactor con tests verdes

## R5 — Marcar una notificación como leída (post-corte)

- [ ] (1) Escribir test que falla para R5 (`api/tests/notificaciones_planificaciones.rs::r5_*`)
- [ ] (2) Implementación mínima que lo pasa (`POST /api/v2/notificaciones/planificaciones/marcar-leida`)
- [ ] (3) Refactor con tests verdes

## R6 — Marcar varias notificaciones como leídas (hasta 100, post-corte)

- [ ] (1) Escribir test que falla para R6 (`api/tests/notificaciones_planificaciones.rs::r6_*`)
- [ ] (2) Implementación mínima que lo pasa (`POST /api/v2/notificaciones/planificaciones/marcar-leidas`)
- [ ] (3) Refactor con tests verdes

## R7 — Marcar todas las notificaciones de la ventana como leídas (post-corte)

- [ ] (1) Escribir test que falla para R7 (`api/tests/notificaciones_planificaciones.rs::r7_*`)
- [ ] (2) Implementación mínima que lo pasa (`POST /api/v2/notificaciones/planificaciones/marcar-todas`)
- [ ] (3) Refactor con tests verdes

## R8 — Reapertura de lote leído al llegar viajes nuevos del mismo cliente, creador y día

- [ ] (1) Escribir test que falla para R8 (`api/tests/notificaciones_planificaciones.rs::r8_*`)
- [ ] (2) Implementación mínima que lo pasa (cálculo por usuario en `notificacion_lecturas`)
- [ ] (3) Refactor con tests verdes

## R9 — Comportamiento por fase (capacidad de escritura nativa): convivencia vs. corte

- [ ] (1) Escribir test que falla para R9 (`api/tests/notificaciones_planificaciones.rs::r9_*`; la fase se lee de la base con `db::fase` de `migracion-convivencia-lectura`, no de `config.rs`: enmienda técnica del 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa (capacidad de escritura nativa en la base, sin tarea periódica y 503 `solo_lectura` en `POST` cuando está apagada)
- [ ] (3) Refactor con tests verdes

## R10 — Autorización por rol (monitoreo 200, cliente 403 `sin_permiso`, sin sesión 401, sin 2FA 403)

- [ ] (1) Escribir test que falla para R10 (`api/tests/notificaciones_planificaciones.rs::r10_*`)
- [ ] (2) Implementación mínima que lo pasa (guarda `UsuarioMonitoreo` antes de validar fase o cuerpo)
- [ ] (3) Refactor con tests verdes

## R11 — Permisos y políticas RLS de escritura en `notificacion_lecturas`

- [ ] (1) Escribir test que falla para R11 (`api/tests/notificaciones_planificaciones.rs::r11_*`)
- [ ] (2) Implementación mínima que lo pasa (la migración de esta feature, sin número fijo; enmienda técnica del 2026-12-16)
- [ ] (3) Refactor con tests verdes

## R12 — Paridad con las fotografías PHP de `planificaciones.php`

- [ ] (1) Escribir test que falla para R12 (`api/tests/notificaciones_paridad.rs::r12_*`)
- [ ] (2) Implementación mínima que lo pasa (detección previa + `GET` con reloj en `FECHA_ANCLA` y mapeo de campos)
- [ ] (3) Refactor con tests verdes

## R13 — Campana con badge en la barra superior de monitoreo (oculta para clientes)

- [ ] (1) Escribir test que falla para R13 (`web/src/lib/notificaciones/CampanaNotificaciones.test.tsx`)
- [ ] (2) Implementación mínima que lo pasa (`CampanaNotificaciones.tsx`, `MarcoDeUsuario`, `_monitoreo.tsx`)
- [ ] (3) Refactor con tests verdes

## R14 — Panel desplegable de planificaciones y sus estados (incluyendo solo lectura)

- [ ] (1) Escribir test que falla para R14 (`web/src/lib/notificaciones/CampanaNotificaciones.test.tsx`)
- [ ] (2) Implementación mínima que lo pasa (lista, formato de fechas, «Marcar todas», aviso solo lectura, estados y accesibilidad)
- [ ] (3) Refactor con tests verdes

## R15 — Navegación a `/despacho` con filtros al hacer clic en una notificación

- [ ] (1) Escribir test que falla para R15 (`web/src/lib/notificaciones/CampanaNotificaciones.test.tsx`)
- [ ] (2) Implementación mínima que lo pasa (`marcarLeida` solo si `!solo_lectura` + navegación con `cliente_id`, `desde`, `hasta`)
- [ ] (3) Refactor con tests verdes

## R16 — Refresco periódico (30 s), toast discreto y avisos de escritorio opcionales

- [ ] (1) Escribir test que falla para R16 (`web/src/lib/notificaciones/CampanaNotificaciones.test.tsx`)
- [ ] (2) Implementación mínima que lo pasa (`useNotificaciones.ts` con detección de nuevos lotes, toast y `Notification`)
- [ ] (3) Refactor con tests verdes

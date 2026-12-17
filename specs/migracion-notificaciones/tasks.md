---
feature: "migracion-notificaciones"
status: approved        # draft | approved
tags: [harness, spec]
---

# Tareas — [[migracion-notificaciones]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.

## R1 — Detección periódica de viajes nuevos en lotes por cliente, creador y día

- [x] (1) Escribir test que falla para R1 (`api/tests/notificaciones_planificaciones.rs::r1_*`)
- [x] (2) Implementación mínima que lo pasa (`domain/notificaciones.rs`, `db/notificaciones.rs`, `casos/notificaciones/detectar_planificaciones.rs`, tarea en `main.rs`)
- [x] (3) Refactor con tests verdes

## R2 — Serialización con advisory lock e idempotencia (un viaje nunca se cuenta dos veces)

- [x] (1) Escribir test que falla para R2 (`api/tests/notificaciones_planificaciones.rs::r2_*`)
- [x] (2) Implementación mínima que lo pasa (`pg_try_advisory_xact_lock` y anti-join con `notificacion_viajes`)
- [x] (3) Refactor con tests verdes

## R3 — Tolerancia a fallos en tarea periódica y pureza del GET sin efectos secundarios

- [x] (1) Escribir test que falla para R3 (`api/tests/notificaciones_planificaciones.rs::r3_*`)
- [x] (2) Implementación mínima que lo pasa (log con `tracing::warn!` en el bucle y `GET` estrictamente de solo lectura)
- [x] (3) Refactor con tests verdes

## R4 — Listado de planificaciones para monitoreo (ventana 14 días, límite 30, `no_leidas`, `solo_lectura`)

- [x] (1) Escribir test que falla para R4 (`api/tests/notificaciones_planificaciones.rs::r4_*`)
- [x] (2) Implementación mínima que lo pasa (`GET /api/v2/notificaciones/planificaciones`)
- [x] (3) Refactor con tests verdes

## R5 — Marcar una notificación como leída (post-corte)

- [x] (1) Escribir test que falla para R5 (`api/tests/notificaciones_planificaciones.rs::r5_*`)
- [x] (2) Implementación mínima que lo pasa (`POST /api/v2/notificaciones/planificaciones/marcar-leida`)
- [x] (3) Refactor con tests verdes

## R6 — Marcar varias notificaciones como leídas (hasta 100, post-corte)

- [x] (1) Escribir test que falla para R6 (`api/tests/notificaciones_planificaciones.rs::r6_*`)
- [x] (2) Implementación mínima que lo pasa (`POST /api/v2/notificaciones/planificaciones/marcar-leidas`)
- [x] (3) Refactor con tests verdes

## R7 — Marcar todas las notificaciones de la ventana como leídas (post-corte)

- [x] (1) Escribir test que falla para R7 (`api/tests/notificaciones_planificaciones.rs::r7_*`)
- [x] (2) Implementación mínima que lo pasa (`POST /api/v2/notificaciones/planificaciones/marcar-todas`)
- [x] (3) Refactor con tests verdes

## R8 — Reapertura de lote leído al llegar viajes nuevos del mismo cliente, creador y día

- [x] (1) Escribir test que falla para R8 (`api/tests/notificaciones_planificaciones.rs::r8_*`)
- [x] (2) Implementación mínima que lo pasa (cálculo por usuario en `notificacion_lecturas`)
- [x] (3) Refactor con tests verdes

## R9 — Comportamiento por fase (capacidad de escritura nativa): convivencia vs. corte

- [x] (1) Escribir test que falla para R9 (`api/tests/notificaciones_planificaciones.rs::r9_*`; la fase se lee de la base con `db::fase` de `migracion-convivencia-lectura`, no de `config.rs`: enmienda técnica del 2026-12-16)
- [x] (2) Implementación mínima que lo pasa (capacidad de escritura nativa en la base, sin tarea periódica y 503 `solo_lectura` en `POST` cuando está apagada)
- [x] (3) Refactor con tests verdes

## R10 — Autorización por rol (monitoreo 200, cliente 403 `sin_permiso`, sin sesión 401, sin 2FA 403)

- [x] (1) Escribir test que falla para R10 (`api/tests/notificaciones_planificaciones.rs::r10_*`)
- [x] (2) Implementación mínima que lo pasa (guarda `UsuarioMonitoreo` antes de validar fase o cuerpo)
- [x] (3) Refactor con tests verdes

## R11 — Permisos y políticas RLS de escritura en `notificacion_lecturas`

- [x] (1) Escribir test que falla para R11 (`api/tests/notificaciones_planificaciones.rs::r11_*`)
- [x] (2) Implementación mínima que lo pasa (la migración de esta feature, sin número fijo; enmienda técnica del 2026-12-16)
- [x] (3) Refactor con tests verdes

## R12 — Paridad con las fotografías PHP de `planificaciones.php`

- [x] (1) Escribir test que falla para R12 (`api/tests/notificaciones_paridad.rs::r12_*`)
- [x] (2) Implementación mínima que lo pasa (detección previa + `GET` con reloj en `FECHA_ANCLA` y mapeo de campos)
- [x] (3) Refactor con tests verdes

## R13 — Campana con badge en la barra superior de monitoreo (oculta para clientes)

- [x] (1) Escribir test que falla para R13 (`web/src/lib/notificaciones/CampanaNotificaciones.test.tsx`)
- [x] (2) Implementación mínima que lo pasa (`CampanaNotificaciones.tsx`, `MarcoDeUsuario`, `_monitoreo.tsx`)
- [x] (3) Refactor con tests verdes

## R14 — Panel desplegable de planificaciones y sus estados (incluyendo solo lectura)

- [x] (1) Escribir test que falla para R14 (`web/src/lib/notificaciones/CampanaNotificaciones.test.tsx`)
- [x] (2) Implementación mínima que lo pasa (lista, formato de fechas, «Marcar todas», aviso solo lectura, estados y accesibilidad)
- [x] (3) Refactor con tests verdes

## R15 — Navegación a `/despacho` con filtros al hacer clic en una notificación

- [x] (1) Escribir test que falla para R15 (`web/src/lib/notificaciones/CampanaNotificaciones.test.tsx`)
- [x] (2) Implementación mínima que lo pasa (`marcarLeida` solo si `!solo_lectura` + navegación con `cliente_id`, `desde`, `hasta`)
- [x] (3) Refactor con tests verdes

## R16 — Refresco periódico (30 s), toast discreto y avisos de escritorio opcionales

- [x] (1) Escribir test que falla para R16 (`web/src/lib/notificaciones/CampanaNotificaciones.test.tsx`)
- [x] (2) Implementación mínima que lo pasa (`useNotificaciones.ts` con detección de nuevos lotes, toast y `Notification`)
- [x] (3) Refactor con tests verdes

---
feature: "motor-reglas"
status: draft        # draft | approved
tags: [harness, spec]
---

# Tareas — [[motor-reglas]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.
>
> **Antes de R1:**
>
> - Las decisiones del 2026-12-16 ya incorporadas en [[requirements]]
>   («Decisiones»: N43 umbrales, N6 roles, N7 aviso, N8 sin tipos nuevos,
>   N44 editar/descartar y En riesgo).
> - `migracion-lectura-viajes`, `migracion-escritura-monitoreo` (13: `Toast` y
>   `Casilla` a reusar; `bitacora_eventos`, recibos y casos a reusar),
>   `sistema-de-diseno`, pantallas 7–9, `migracion-notificaciones` (12: detector
>   y panel a migrar), `migracion-administracion` (14: layout y guardas del admin)
>   y `enlace-publico-seguimiento` (19: `Interruptor`) y
>   `migracion-convivencia-lectura` (11: `GET /api/v2/fase`, `useFase()`,
>   `tracker_servicio` y funciones de fase)
>   implementadas; `mensajes-viaje` (23, su R9 `publicar_aviso_regla`)
>   implementada antes de probar
>   `avisar_cliente` (decisión N7). Capacidad y autorización de servicio: dueña 11
>   (`progress/orden-api.md`); sus dependencias se declaran arriba.
> - Orden: la 18 se implementa **después de la 12, la 14, la 19 y la 23**
>   (enmienda técnica del leader, 2026-12-16).
> - Migración de esta feature aplicada en dev (`compose.dev.yml down -v` y levantar si
>   cambia una migración en la rama).
>
> **Orden sugerido:**
>
> 1. R1–R3, R25–R26: tablas, RLS, reglas y capacidad.
> 2. R4–R8: job como `tracker_servicio` (funciones acotadas + bloqueo de fase), dedupe por alcance, límites por comparador, auto-resolución (primero domain puro).
> 3. R9–R16: alertas, acciones, aprobar/editar/descartar con `Idempotency-Key` e `If-Match`, idempotencia, En riesgo (7–9).
> 4. R17–R19: SSE con Bearer (sin URL) + hook + migración de la campana (solo planificaciones).
> 5. R20–R24: panel, diálogo, admin y estados web.
> 6. Entregables: `docs/api-v2.md` y demás documentos, `impl` con capturas.
>
> Cada prueba aprobada que cambia de expectativa se anota con su motivo en
> `progress/impl_motor-reglas.md` (lista de partida en [[design]]).

## R1 — GET /api/v2/reglas: lista con umbral y activa; 403 por rol

- [ ] (1) Escribir test que falla para R1
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R2 — PUT /api/v2/reglas/{clave}: solo admin, rangos por regla, evento

- [ ] (1) Escribir test que falla para R2
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R3 — Reglas en convivencia: PUT 503, GET disponible

- [ ] (1) Escribir test que falla para R3
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R4 — Job cada 60 s con capacidad encendida, lock, tolerante a fallos

- [ ] (1) Escribir test que falla para R4
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R5 — Sin alerta activa con el mismo alcance: crea alerta + acción + evento; sin duplicados

- [ ] (1) Escribir test que falla para R5
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R6 — Comparador por regla: debajo no dispara, igual no dispara, encima dispara

- [ ] (1) Escribir test que falla para R6
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R7 — Condición que se limpia: alerta resuelta auto con evento

- [ ] (1) Escribir test que falla para R7
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R8 — Capacidad apagada: sin job, GETs con listas vacías

- [ ] (1) Escribir test que falla para R8
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R9 — GET /api/v2/acciones: pendientes primero, filtros, paginado

- [ ] (1) Escribir test que falla para R9
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R10 — GET /api/v2/alertas: filtro activa por omisión, paginado

- [ ] (1) Escribir test que falla para R10
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R11 — GET /api/v2/alertas/resumen?viajes=: activas y en_riesgo por viaje

- [ ] (1) Escribir test que falla para R11
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R12 — Aprobar con Idempotency-Key: revalida, ejecuta escritura reusada + evento, sin duplicar

- [ ] (1) Escribir test que falla para R12
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R13 — Editar parámetros por tipo con If-Match: valida, sigue pendiente, evento

- [ ] (1) Escribir test que falla para R13
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R14 — Descartar con motivo opcional e If-Match: cierra alerta y registra evento

- [ ] (1) Escribir test que falla para R14
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R15 — Doble aprobación: una sola ejecuta, la otra 409 sin duplicar

- [ ] (1) Escribir test que falla para R15
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R16 — En riesgo: alerta activa sin retraso; Con retraso gana

- [ ] (1) Escribir test que falla para R16
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R17 — GET /api/v2/eventos: SSE con Bearer, sin URL, tipos y latido, sin reenvío

- [ ] (1) Escribir test que falla para R17
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R18 — useEventos invalida queries; campana deja el sondeo (solo planificaciones)

- [ ] (1) Escribir test que falla para R18
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R19 — Lotes de notificaciones emiten evento planificacion post-corte

- [ ] (1) Escribir test que falla para R19
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R20 — Panel del motor reemplaza al provisional; vacío sin pendientes

- [ ] (1) Escribir test que falla para R20
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R21 — Diálogo de propuesta con editar, decidir y Toast

- [ ] (1) Escribir test que falla para R21
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R22 — Admin Reglas: tabla con umbral e interruptor, solo admin

- [ ] (1) Escribir test que falla para R22
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R23 — Playwright estructural del diálogo, panel y acciones

- [ ] (1) Escribir test que falla para R23
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R24 — Esqueleto, errores con Reintentar y foco conservado

- [ ] (1) Escribir test que falla para R24
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R25 — Capacidad apagada: 503 en escrituras sin validar; GETs disponibles

- [ ] (1) Escribir test que falla para R25
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R26 — RLS y permisos mínimos; prueba por rol sin filtro

- [ ] (1) Escribir test que falla para R26
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

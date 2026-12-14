---
feature: "migracion-importador"
status: approved     # draft | approved
tags: [harness, spec]
---

# Tareas — [[migracion-importador]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.
>
> **Antes de R1:** las ayudas de prueba de [[design]] («Pruebas»), que van en
> `api/tests/comun/`:
>
> - base MariaDB por prueba con `LEGACY_ADMIN_DATABASE_URL`;
> - usuario con solo `SELECT`;
> - `api/tests/fixtures/importador/planificador.sql`.
>
> **Orden sugerido:**
>
> 1. R2, R1, R3 (CLI y configuración).
> 2. R8, R9 (conversión pura).
> 3. R4.
> 4. R5–R7 (esquema y catálogo).
> 5. R19 y R10–R11 (modo completo, ids, fechas de control).
> 6. R16–R18 (huella y atomicidad).
> 7. R12–R15 (datos problemáticos y reporte).
> 8. R20–R22 (incremental, auto-recarga, corridas).
> 9. R23–R24.
> 10. R25, y al final los entregables de la línea base.

## R1 — `tracker-api importar <modo>` corre sin abrir el servidor y sale con 0

- [x] (1) Escribir test que falla para R1
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R2 — Variable faltante o inválida, o uso incorrecto: código 1 sin conectarse

- [x] (1) Escribir test que falla para R2
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R3 — Error de conexión o de consulta: código 1, revierte, sin contraseñas

- [x] (1) Escribir test que falla para R3
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R4 — Origen de solo lectura: basta `SELECT` y MariaDB queda igual

- [x] (1) Escribir test que falla para R4
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R5 — Tabla o columna del origen sin lugar en PostgreSQL: código 2

- [x] (1) Escribir test que falla para R5
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R6 — Tabla o columna que falta en el origen: vacía o con su DEFAULT, y reportada

- [x] (1) Escribir test que falla para R6
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R7 — Solo toca el catálogo; nunca arrastra tablas ajenas

- [x] (1) Escribir test que falla para R7
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R8 — `DATETIME` y `TIMESTAMP` con desfase fijo `-06:00`

- [x] (1) Escribir test que falla para R8
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R9 — ENUM, booleanos, JSON, números y texto convertidos sin pérdida

- [x] (1) Escribir test que falla para R9
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R10 — Mismas claves primarias e identidades ajustadas

- [ ] (1) Escribir test que falla para R10
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R11 — `created_at` y `updated_at` del origen se conservan

- [ ] (1) Escribir test que falla para R11
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R12 — Valores que no caben: código 2 con todos los casos

- [ ] (1) Escribir test que falla para R12
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R13 — Huérfanas CASCADE/RESTRICT y duplicados: código 2 con todos los casos

- [ ] (1) Escribir test que falla para R13
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R14 — Las cuatro correcciones, reportadas

- [ ] (1) Escribir test que falla para R14
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R15 — Ningún valor de columna en reporte, salida ni trazas

- [ ] (1) Escribir test que falla para R15
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R16 — Conteo y huella por tabla antes de confirmar

- [ ] (1) Escribir test que falla para R16
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R17 — Resumen por tabla y reporte JSON con `--reporte`

- [ ] (1) Escribir test que falla para R17
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R18 — Si no cuadra: revierte todo y código 3

- [ ] (1) Escribir test que falla para R18
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R19 — Modo completo: exactamente el snapshot, en una transacción

- [ ] (1) Escribir test que falla para R19
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R20 — Modo incremental: ventana por `updated_at` y recarga de las 17 tablas

- [ ] (1) Escribir test que falla para R20
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R21 — Auto-recarga de una tabla que no cuadra en el incremental

- [ ] (1) Escribir test que falla para R21
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R22 — Registro en `importador_corridas` y marca

- [ ] (1) Escribir test que falla para R22
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R23 — Dos corridas seguidas dejan lo mismo

- [ ] (1) Escribir test que falla para R23
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R24 — Otra corrida en curso: código 4 sin cambios

- [x] (1) Escribir test que falla para R24
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R25 — Volumen sintético determinista e importable

- [ ] (1) Escribir test que falla para R25
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## Entregables (sin R-id, los revisa el reviewer)

- [ ] `db/dev/volumen/conteos-produccion.sql` (solo agregados)
- [ ] `compose.linea-base.yml` y `scripts/linea-base-php`
- [ ] Línea base del PHP (p50 y p95 de listado y detalle; memoria en reposo) y duración y memoria del importador con el volumen, en `docs/stack.md` §6.3
- [ ] `docs/conventions.md`, `.env.example`, `docs/security.md`, `db/migrations/README.md`, `docs/stack.md` §5 y `AGENTS.md` §9.4 al día

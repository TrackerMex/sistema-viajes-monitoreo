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
>
> **Nota TDD (revisión 1, 2026-12-13).** El paso «(1) test que falla» no se
> cumplió como dice la disciplina. El código del importador entró completo en
> `c90c300`, junto con las pruebas de R1–R3 y R24, sin rojo registrado. Las
> pruebas de los demás requisitos llegaron después, y casi todas pasaron a la
> primera. Hubo rojo real en R6: dos bugs, corregidos en `b1689dd`. En R4,
> R19 y R20 el rojo vino de pruebas mal planteadas, y en R14 se comprobó con
> una mutación que la prueba discrimina. Las correcciones de la revisión 1 (R18 y R3
> identidades, R13 en incremental, R12 `nulo_en_columna_obligatoria`) sí se
> hicieron con la prueba primero, y su rojo está registrado en
> `progress/impl_migracion-importador.md` («Correcciones tras la revisión 1»).
> Si se acepta esta desviación, lo decide el humano (observación C4 de
> `progress/review_migracion-importador.md`). Los requisitos afectados llevan
> «(ver Nota TDD)» en su paso (1).

## R1 — `tracker-api importar <modo>` corre sin abrir el servidor y sale con 0

- [x] (1) Escribir test que falla para R1 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R2 — Variable faltante o inválida, o uso incorrecto: código 1 sin conectarse

- [x] (1) Escribir test que falla para R2 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R3 — Error de conexión o de consulta: código 1, revierte, sin contraseñas

- [x] (1) Escribir test que falla para R3 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R4 — Origen de solo lectura: basta `SELECT` y MariaDB queda igual

- [x] (1) Escribir test que falla para R4 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R5 — Tabla o columna del origen sin lugar en PostgreSQL: código 2

- [x] (1) Escribir test que falla para R5 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R6 — Tabla o columna que falta en el origen: vacía o con su DEFAULT, y reportada

- [x] (1) Escribir test que falla para R6 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R7 — Solo toca el catálogo; nunca arrastra tablas ajenas

- [x] (1) Escribir test que falla para R7 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R8 — `DATETIME` y `TIMESTAMP` con desfase fijo `-06:00`

- [x] (1) Escribir test que falla para R8 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R9 — ENUM, booleanos, JSON, números y texto convertidos sin pérdida

- [x] (1) Escribir test que falla para R9 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R10 — Mismas claves primarias e identidades ajustadas

- [x] (1) Escribir test que falla para R10 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R11 — `created_at` y `updated_at` del origen se conservan

- [x] (1) Escribir test que falla para R11 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R12 — Valores que no caben: código 2 con todos los casos

- [x] (1) Escribir test que falla para R12 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R13 — Huérfanas CASCADE/RESTRICT y duplicados: código 2 con todos los casos

- [x] (1) Escribir test que falla para R13 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R14 — Las cuatro correcciones, reportadas

- [x] (1) Escribir test que falla para R14 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R15 — Ningún valor de columna en reporte, salida ni trazas

- [x] (1) Escribir test que falla para R15 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R16 — Conteo y huella por tabla antes de confirmar

- [x] (1) Escribir test que falla para R16 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R17 — Resumen por tabla y reporte JSON con `--reporte`

- [x] (1) Escribir test que falla para R17 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R18 — Si no cuadra: revierte todo y código 3

- [x] (1) Escribir test que falla para R18 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R19 — Modo completo: exactamente el snapshot, en una transacción

- [x] (1) Escribir test que falla para R19 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R20 — Modo incremental: ventana por `updated_at` y recarga de las 17 tablas

- [x] (1) Escribir test que falla para R20 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R21 — Auto-recarga de una tabla que no cuadra en el incremental

- [x] (1) Escribir test que falla para R21 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R22 — Registro en `importador_corridas` y marca

- [x] (1) Escribir test que falla para R22 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R23 — Dos corridas seguidas dejan lo mismo

- [x] (1) Escribir test que falla para R23 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R24 — Otra corrida en curso: código 4 sin cambios

- [x] (1) Escribir test que falla para R24 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R25 — Volumen sintético determinista e importable

- [x] (1) Escribir test que falla para R25 (ver Nota TDD)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## Entregables (sin R-id, los revisa el reviewer)

- [x] `db/dev/volumen/conteos-produccion.sql` (solo agregados)
- [x] `compose.linea-base.yml` y `scripts/linea-base-php`
- [x] Línea base del PHP (p50 y p95 de listado y detalle; memoria en reposo) y duración y memoria del importador con el volumen, en `docs/stack.md` §6.3
- [x] `docs/conventions.md`, `.env.example`, `docs/security.md`, `db/migrations/README.md`, `docs/stack.md` §5 y `AGENTS.md` §9.4 al día

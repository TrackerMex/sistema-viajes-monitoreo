---
feature: "migracion-preparacion"
status: approved     # draft | approved
tags: [harness, spec]
---

# Tareas — [[migracion-preparacion]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.
>
> Orden sugerido: R8 (las bases), R11, R9–R10, R1–R7, R12, R13–R14. Antes de R4,
> el `explorer` lista las tablas y columnas que el PHP usa y no están en
> `01_schema.sql` (resultado en `progress/explore_migracion-preparacion.md`).

## R1 — Mismas tablas, columnas y claves que la MariaDB de desarrollo

- [x] (1) Escribir test que falla para R1
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R2 — Tipos traducidos que aceptan el seed

- [x] (1) Escribir test que falla para R2
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R3 — `updated_at` se actualiza solo

- [x] (1) Escribir test que falla para R3
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R4 — Tablas y columnas que usa el PHP y faltan en 01_schema.sql

- [x] (1) Escribir test que falla para R4
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R5 — Tabla operadores

- [x] (1) Escribir test que falla para R5
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R6 — PostGIS habilitado

- [x] (1) Escribir test que falla para R6
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R7 — Comparación sin mayúsculas ni acentos

- [x] (1) Escribir test que falla para R7
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R8 — compose.dev.yml con las dos bases sanas

- [x] (1) Escribir test que falla para R8
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R9 — Salud 200 con la base arriba

- [x] (1) Escribir test que falla para R9
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R10 — Salud 503 con la base caída

- [x] (1) Escribir test que falla para R10
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R11 — Falla al arrancar sin variable obligatoria

- [x] (1) Escribir test que falla para R11
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R12 — Fechas en America/Mexico_City

- [x] (1) Escribir test que falla para R12
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R13 — ./init.sh en verde con api/ y web/

- [x] (1) Escribir test que falla para R13
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R14 — CI en GitHub Actions

- [ ] (1) Escribir test que falla para R14
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

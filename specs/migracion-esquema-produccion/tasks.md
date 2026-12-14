---
feature: "migracion-esquema-produccion"
status: approved  # draft | approved
tags: [harness, spec]
---

# Tareas — [[migracion-esquema-produccion]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.
>
> **Antes de R1:**
>
> - `docker compose -f compose.dev.yml down -v` cuando R15 cambie la imagen de `legacy-db`.
> - El volcado sintético de R1 (`api/tests/fixtures/produccion/volcado_sintetico.sql`), con valores inventados y un texto marcador en sus `INSERT`.
> - Pedir al humano la ruta del volcado real y su permiso para correr sobre él `scripts/estructura-produccion`. Nadie abre el volcado ni lo copia.
>
> **Orden sugerido:**
>
> 1. R15, para que todo lo demás se pruebe contra la versión de producción.
> 2. R1, y después generar `db/dev/produccion/estructura.sql` con el volcado real. Luego R2 y R3.
> 3. R4–R8 (la `0003`), con las listas de `esquema_paridad.rs` al día.
> 4. R14, la red de seguridad del origen de desarrollo.
> 5. R9, R10, R11 y R12 (importador).
> 6. R13, con el fixture `produccion_sintetica.sql`.
> 7. Entregables: la documentación y la corrida real contra el volcado, con permiso del humano.
>
> Cada prueba aprobada que cambia de expectativa se anota con su motivo en
> `progress/impl_migracion-esquema-produccion.md` (lista de partida en
> [[design]]).

## R1 — `scripts/estructura-produccion` saca solo la estructura, sin valores en ninguna salida

- [x] (1) Escribir test que falla para R1
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R2 — `db/dev/produccion/estructura.sql`: solo `CREATE TABLE` y `ALTER TABLE`, carga en 12.3.4 sin filas

- [x] (1) Escribir test que falla para R2
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R3 — Ningún archivo versionado trae datos de un volcado

- [x] (1) Escribir test que falla para R3
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R4 — Las 7 columnas de producción, con sus FK y su única, y `contactos.nombre NOT NULL`

- [x] (1) Escribir test que falla para R4
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R5 — Ninguna columna de PostgreSQL más estrecha que en producción; `direccion` a `text`

- [x] (1) Escribir test que falla para R5
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R6 — Las columnas que producción no tiene: NULL sin `DEFAULT`

- [x] (1) Escribir test que falla para R6
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R7 — Las únicas de producción, con la de operador solo entre activos

- [x] (1) Escribir test que falla para R7
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R8 — Las FK de producción, con su `ON DELETE`

- [x] (1) Escribir test que falla para R8
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R9 — Lista explícita de exclusiones con su motivo; `import_lote_errores` queda vacía

- [ ] (1) Escribir test que falla para R9
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R10 — Huérfana de una FK `CASCADE`: se omite con sus dependientes y se reporta

- [ ] (1) Escribir test que falla para R10
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R11 — Choque en una única parcial: código 2; única de expresión: aviso que bloquea

- [ ] (1) Escribir test que falla para R11
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R12 — Fecha implausible: se copia tal cual y se observa

- [ ] (1) Escribir test que falla para R12
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R13 — La estructura de producción con datos sintéticos importa con código 0

- [ ] (1) Escribir test que falla para R13
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R14 — El origen de desarrollo sigue importando con código 0

- [ ] (1) Escribir test que falla para R14
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R15 — `legacy-db` con `mariadb:12.3.4` en desarrollo y en el CI

- [x] (1) Escribir test que falla para R15
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

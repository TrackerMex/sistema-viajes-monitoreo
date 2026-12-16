---
feature: "migracion-lectura-viajes"
status: draft # draft | approved
tags: [harness, spec]
---

# Tareas — [[migracion-lectura-viajes]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.
>
> **Antes de R1:**
>
> - Las respuestas del humano a las preguntas de [[requirements]], ya reflejadas en la spec aprobada.
> - `docker compose -f compose.dev.yml down -v` y volver a levantar las bases cuando llegue la migración `0005`.
> - Para R25: `bash scripts/volumen-sintetico --crear` y `bash scripts/linea-base-php importador` (deja el volumen en `tracker_volumen`).
>
> **Orden sugerido:**
>
> 1. R24 y R21: la migración `0005` (índices y políticas).
> 2. R2, R3, R4 y R1: parámetros, errores, fechas y el esqueleto de las rutas con el reloj en `AppState`.
> 3. R6, R10, R7, R8, R9, R5, R11 y R12: el listado.
> 4. R13, R14 y R15: detalle, unidades y KPI.
> 5. R16, R17 y R18: despachos, seguimiento y origen-destino.
> 6. R19 y R20: aislamiento.
> 7. R22 y R23: paridad.
> 8. R26, R27 y R28: OpenAPI, tipos y cliente de la web.
> 9. R25: medición con el volumen; los índices que pida van a `0005` antes de fusionar.
> 10. Entregables: `docs/api-v2.md` y los demás documentos de [[requirements]].
>
> Cada prueba aprobada que cambia de expectativa se anota con su motivo en
> `progress/impl_migracion-lectura-viajes.md` (lista de partida en [[design]]).

> Relevo del 16 de diciembre. En R5–R18 y parte de R19–R23, Claude había
> entregado ya las consultas. La cobertura HTTP y la paridad se completaron contra
> esa implementación. Las marcas registran la tarea cubierta. No se pudo reconstruir
> un fallo previo para todas las pruebas heredadas. Véase el informe de implementación.

## R1 — Rutas de lectura: sesión del extractor, cuatro roles, `no-store` y 405

- [x] (1) Escribir test que falla para R1
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R2 — Parámetros desconocidos, repetidos, vacíos o fuera de formato: 400 `datos_invalidos`

- [x] (1) Escribir test que falla para R2
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R3 — Errores de la base: 503 o 500 sin texto de la base

- [x] (1) Escribir test que falla para R3
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R4 — Instantes en RFC 3339 con el desfase de `America/Mexico_City`, fechas, booleanos y nulos

- [x] (1) Escribir test que falla para R4
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R5 — `GET /api/v2/viajes`: forma de la respuesta y campos de cada viaje

- [x] (1) Escribir test que falla para R5
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R6 — Solo viajes y tramos visibles en listado, conteos y KPI

- [x] (1) Escribir test que falla para R6
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R7 — Filtros del listado, con `q` sin mayúsculas ni acentos y sin comodines

- [x] (1) Escribir test que falla para R7
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R8 — Cinco órdenes con el `id` como último criterio

- [x] (1) Escribir test que falla para R8
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R9 — Paginación por `limite` y `pagina`, con `total` y sin repetir ni perder viajes

- [x] (1) Escribir test que falla para R9
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R10 — Retraso e incidencias con el reloj de la API, en un solo lugar

- [x] (1) Escribir test que falla para R10
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R11 — `incluir_resumen`: resumen y facetas de unidades sobre todo lo filtrado

- [x] (1) Escribir test que falla para R11
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R12 — Tramo: campos, `despacho_id`, catálogo de tramos e incidencias

- [x] (1) Escribir test que falla para R12
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R13 — `GET /api/v2/viajes/{id}`: detalle con todos los tramos, o 404 igual para todo lo demás

- [x] (1) Escribir test que falla para R13
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R14 — `GET /api/v2/unidades?cliente=`: unidades activas del cliente

- [x] (1) Escribir test que falla para R14
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R15 — `GET /api/v2/kpis/hoy`: resumen del día, tramos en curso e incidencias por severidad

- [x] (1) Escribir test que falla para R15
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R16 — `GET /api/v2/despachos`: paginado, sin papelera y con lectores

- [x] (1) Escribir test que falla para R16
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R17 — `GET /api/v2/seguimiento`: cliente por la fila o por su despacho, con incidencias

- [x] (1) Escribir test que falla para R17
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R18 — `GET /api/v2/origen-destino`: paginado; un cliente solo con despacho suyo

- [x] (1) Escribir test que falla para R18
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R19 — Filtro explícito de cliente en cada ruta para los roles cliente

- [x] (1) Escribir test que falla para R19
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R20 — RLS devuelve solo filas del cliente aunque falte el filtro

- [x] (1) Escribir test que falla para R20
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R21 — RLS de seguimiento y origen-destino por el despacho visible

- [x] (1) Escribir test que falla para R21
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R22 — Paridad con las fotografías de los 7 endpoints PHP

- [x] (1) Escribir test que falla para R22
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R23 — Diferencias intencionales con el PHP, probadas como transformaciones

- [x] (1) Escribir test que falla para R23
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R24 — Migración `0005`: índice en toda clave foránea, sin el índice repetido

- [x] (1) Escribir test que falla para R24
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R25 — p95 por debajo de la línea base del PHP con el volumen sintético

- [x] (1) Escribir test que falla para R25
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R26 — Documento OpenAPI 3.1: `tracker-api openapi` y `GET /api/v2/openapi.json`

- [x] (1) Escribir test que falla para R26
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R27 — `openapi.json` y `tipos.ts` versionados y al día

- [x] (1) Escribir test que falla para R27
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R28 — Cliente openapi-fetch con el middleware de la sesión

- [x] (1) Escribir test que falla para R28
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## E1 — Aislamiento por encima de la equivalencia con el PHP (enmienda)

- [x] (1) Escribir test que falla para E1
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## E2 — Vínculos inconsistentes: `despacho_id` nulo y unidad del mismo cliente (enmienda)

- [x] (1) Escribir test que falla para E2
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## E3 — Campos internos fuera del JSON de los roles cliente (enmienda)

- [x] (1) Escribir test que falla para E3
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## E4 — Paridad sin los campos internos para los roles cliente (enmienda)

- [x] (1) Escribir test que falla para E4
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

---
feature: "pantalla-detalle-viaje"
status: draft        # draft | approved
tags: [harness, spec]
---

# Tareas — [[pantalla-detalle-viaje]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.
>
> **Antes de R1:**
>
> - Las respuestas del humano a las preguntas de [[requirements]], ya reflejadas
>   en la spec aprobada.
> - `migracion-lectura-viajes` implementada (tipos y cliente en
>   `web/src/lib/api/`), y `pantalla-inicio` (7) y `pantalla-despacho` (8)
>   implementadas antes (orden 7 → 8 → 9 de `progress/pantallas-componentes.md`):
>   `estados.ts`, `viajes.ts`, funciones nuevas de `fechas.ts`, `Esqueleto`,
>   `Vacio`, `Tabla`, `TarjetaViajeDestacado`, `LineaAvance`, config de Playwright
>   y `tracto.webp` ya existen y aquí solo se reusan.
>
> **Orden sugerido:**
>
> 1. R1–R5: datos, sesión, cargando, error y no-encontrado (con `Esqueleto` de 7).
> 2. R6–R8: cabecera y tarjeta (reusando `TarjetaViajeDestacado`, `LineaAvance`,
>    `estados.ts` y `fechas.ts` de 7, con el folio como texto).
> 3. R9–R11: `Segmentado` (`tabs` de shadcn, lo crea esta feature) + `Tabla` (de 8)
>    + diferencias de `viajes.ts` (de 7).
> 4. R12–R14: `BitacoraViaje` en solo lectura y bloqueo de alcance (sin botones
>    futuros, slots reservados).
> 5. R15–R16: roles y guardas (el compuesto recibe el rol o `ocultarMonitorista`).
> 6. R17–R20: responsive, texto largo, neutros y Playwright estructural (spec propio
>    sobre la config de 7).
> 7. Entregables: comparación estructural con `07` y `17`, `docs/architecture.md`.

## R1 — Pedir solo GET /api/v2/viajes/{id} con el cliente tipado y el Bearer

- [ ] (1) Escribir test que falla para R1
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R2 — Sesión: 401/doble factor/falla como las pantallas existentes, sin pedir el detalle

- [ ] (1) Escribir test que falla para R2
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R3 — Cargando con esqueleto sin saltos de layout

- [ ] (1) Escribir test que falla para R3
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R4 — Error con qué pasó y «Reintentar» junto a donde ocurrió

- [ ] (1) Escribir test que falla para R4
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R5 — 404 «No encontramos ese viaje.» con volver, sin decir el caso

- [ ] (1) Escribir test que falla para R5
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R6 — Encabezado: volver, miga y título con folio (id solo en URL)

- [ ] (1) Escribir test que falla para R6
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R7 — Tarjeta de viaje destacado reusada de 7 (chip, ruta, cita, operador, línea)

- [ ] (1) Escribir test que falla para R7
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R8 — Rol cliente: oculta operador_monitoreo, muestra el resto igual

- [ ] (1) Escribir test que falla para R8
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R9 — Programado vs. real: Segmentado propio + Tabla de 8 + diferencias de viajes.ts

- [ ] (1) Escribir test que falla para R9
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R10 — Programado y real distinguibles sin color, sin celdas vacías

- [ ] (1) Escribir test que falla para R10
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R11 — Tramo cancelado con chip neutro, sin esconderlo

- [ ] (1) Escribir test que falla para R11
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R12 — BitacoraViaje en solo lectura (incidencias del detalle), sin estados

- [ ] (1) Escribir test que falla para R12
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R13 — Sin incidencias: texto sin ícono de éxito, sin pedir más

- [ ] (1) Escribir test que falla para R13
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R14 — Sin botones futuros; slots reservados para 13, 18, 19 y 23

- [ ] (1) Escribir test que falla para R14
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R15 — Cliente solo sus viajes (404 sin oráculo); monitoreo todos

- [ ] (1) Escribir test que falla para R15
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R16 — Rol cliente en URL de monitoreo: aviso sin permiso sin pedir el detalle

- [ ] (1) Escribir test que falla para R16
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R17 — Responsive 1440/390: apilado, tabla con scroll, 44 px en celular

- [ ] (1) Escribir test que falla para R17
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R18 — Texto largo se parte, sin truncar ni tapar

- [ ] (1) Escribir test que falla para R18
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R19 — Sin GPS o sin real: «—», «Pendiente» o «Sin GPS» en neutro, nunca un hueco

- [ ] (1) Escribir test que falla para R19
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R20 — Playwright estructural (regiones, axe AA, sin overflow, 44×44) sobre config de 7

- [ ] (1) Escribir test que falla para R20
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

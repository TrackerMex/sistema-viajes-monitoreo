---
feature: "pantalla-inicio"
status: draft        # draft | approved
tags: [harness, spec]
---

# Tareas — [[pantalla-inicio]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden. El orden sugerido va entre
> paréntesis; los R-ids no cambian.
>
> **Antes de R1:**
>
> - Rama `feat/pantalla-inicio` en su propio worktree. Esta feature es solo web:
>   no toques `api/`, `db/`, `compose*.yml`, Docker ni `web/src/lib/api/` (esa
>   carpeta es de `migracion-lectura-viajes`, en paralelo). No recrees las bases.
>   Orden 7 → 8 → 9 → 10 (`progress/pantallas-componentes.md`): esta feature crea
>   `estados.ts`, `viajes.ts`, `Esqueleto`, `Vacio`, `Dialogo` y Playwright; las
>   demás los reusan.
> - `sistema-de-diseno` debe estar implementado (MarcoApp, EncabezadoPagina, Boton,
>   EnlaceBoton, Campo, ChipEstado, Tarjeta, Aviso, Avatar, `foco`, tokens) y
>   `migracion-lectura-viajes` debe exponer `web/src/lib/api/cliente.ts` con
>   `tipos.ts` (si aún no está, trabaja contra sus tipos con datos simulados en la
>   prueba y no inventes campos: los huecos H1–H6 de [[design]] no se resuelven aquí).
> - Con el CLI fijado (`pnpm exec shadcn add` desde `web/`, solo registro oficial):
>   `skeleton`, `empty` y `dialog` a `web/src/lib/ui/shadcn/`, adaptados a los tokens
>   (44 px, radios, foco); `@axe-core/playwright` con `pnpm --dir web add -D
>   --save-exact` (versión exacta verificada en el registro, anotada en
>   `docs/stack.md` §5). Copia `docs/referencia/prototipo/web/assets/tracto.webp`
>   a `web/public/` (`alt=""`, sin cambios) y confirma que `Logo`, `Avatar`
>   (iniciales), el riel y `web/src/lib/dominio/fechas.ts` existen (a `fechas.ts`
>   se le agregan funciones, no se crea).
>
> **Orden sugerido:** R21 (cliente y sesión) → R1 (guardas) →
> `viajes.ts` + `estados.ts` (dominio compartido) → `Dialogo`, `Esqueleto`, `Vacio`
> (shacdn + envoltura) → R4, R5 (KPIs) → R6, R7, R8 (destacado y línea) → R9, R10,
> R11 (panel y cronograma, sin mapa) → R3 (buscador sobre `Dialogo`) → R2 (marco y
> saludo) → R12–R17 (estados) → R18, R19 (responsive y accesibilidad) → R20
> (Playwright + axe + capturas) → documentos (`visual-direction` con el velo
> primero, `docs/stack.md` §5 con axe).

## R1 — Solo monitoreo: un rol cliente recibe 403 y no ve el destino

- [ ] (1) Escribir test que falla para R1
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R2 — MarcoApp con «Inicio» activo, saludo con nombre y fecha CDMX, sin «Nuevo viaje»

- [ ] (1) Escribir test que falla para R2
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R3 — Buscador con Ctrl K / ⌘K sobre `Dialogo` reutilizable, 10 resultados a `q`

- [ ] (1) Escribir test que falla para R3 (`Dialogo` sobre `dialog` de Base UI con velo y título, foco que vuelve al buscador)
- [ ] (2) Implementación mínima que lo pasa (`BuscadorViajes` + `Campo` de búsqueda, `Vacio` sin resultados, enlaces al detalle)
- [ ] (3) Refactor con tests verdes

## R4 — Fila de cinco KPIs con datos de `kpis/hoy`, sin variaciones ni «En riesgo»

- [ ] (1) Escribir test que falla para R4
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R5 — Cada KPI navega a `/despacho` con su filtro de hoy

- [ ] (1) Escribir test que falla para R5
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R6 — Viaje destacado: primer con retraso y si no primer activo, si no vacío

- [ ] (1) Escribir test que falla para R6
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R7 — Tarjeta del destacado con Cita, chip de `estados.ts` (con Sin GPS/En patio), prop `folioComoEnlace`, operador y último GPS, sin ETA ni desvío

- [ ] (1) Escribir test que falla para R7 (`estados.ts` viaje + `viajes.ts` tramo en curso —primero `en_curso`, si no primero `pendiente`, si no último—, sin ETA futura)
- [ ] (2) Implementación mínima que lo pasa (`TarjetaViajeDestacado` con Cita, diferencia de hitos registrados, tracto `alt=""`, folio como enlace o texto según la prop)
- [ ] (3) Refactor con tests verdes

## R8 — Línea de avance con `viajes.ts`: real, programado y diferencia con texto

- [ ] (1) Escribir test que falla para R8 (`diferenciaMinutos` con cruce de medianoche y varios días, paradas dichas)
- [ ] (2) Implementación mínima que lo pasa (`LineaAvance` con `estados.ts`: «+52 min», «−3 min», «a tiempo»)
- [ ] (3) Refactor con tests verdes

## R9 — «Resumen de hoy» con conteos reales, aviso del motor y «Abrir despacho»

- [ ] (1) Escribir test que falla para R9
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R10 — `CronogramaOperadores` con título y enlace configurables, tres viajes en 06:00–18:00, «ahora» y etiquetas en texto

- [ ] (1) Escribir test que falla para R10 (título «Cronograma de viajes» + «Abrir despacho»; variante «Turno de operadores» + «Ver viajes» de la 8)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R11 — Sin mapa «Red en vivo» hasta `mapa-en-vivo`

- [ ] (1) Escribir test que falla para R11
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R12 — `Vacio` (sobre `empty`): «No hay viajes programados para hoy…» con «Abrir despacho»

- [ ] (1) Escribir test que falla para R12 (`Vacio` sobre `empty` de shadcn, sin ícono de éxito)
- [ ] (2) Implementación mínima que lo pasa (vacío de R12 y del buscador R3 con la voz de producto)
- [ ] (3) Refactor con tests verdes

## R13 — `Esqueleto` (sobre `skeleton`): reserva sin saltos ni texto inventado

- [ ] (1) Escribir test que falla para R13 (`Esqueleto` sobre `skeleton` de shadcn, espacio reservado)
- [ ] (2) Implementación mínima que lo pasa (KPIs, tarjeta y cronograma)
- [ ] (3) Refactor con tests verdes

## R14 — Error junto a donde ocurrió con «Reintentar» que repite la consulta

- [ ] (1) Escribir test que falla para R14
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R15 — Sesión vencida o sin permiso: aviso con camino de vuelta

- [ ] (1) Escribir test que falla para R15
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R16 — Texto largo se parte, no se trunca ni desborda

- [ ] (1) Escribir test que falla para R16
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R17 — Sin GPS: último reporte con antigüedad en `neutro`, nunca hueco

- [ ] (1) Escribir test que falla para R17
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R18 — 1440 px con riel y 390 px con barra inferior, sin tapar contenido

- [ ] (1) Escribir test que falla para R18
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R19 — Teclado, foco visible, 44 × 44, texto + ícono y `prefers-reduced-motion`

- [ ] (1) Escribir test que falla para R19
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R20 — Playwright de estructura + axe a 1440/390, capturas como artefacto

- [ ] (1) Escribir test que falla para R20 (`playwright.config.ts`, `test:e2e` real, regiones presentes, axe AA, sin desbordamiento, 44 × 44)
- [ ] (2) Implementación mínima que lo pasa (capturas 1440/390 como artefacto para el reviewer, diferencias en `impl_pantalla-inicio.md`)
- [ ] (3) Refactor con tests verdes

## R21 — Llamadas con el cliente `openapi-fetch` tipado y Bearer de Clerk

- [ ] (1) Escribir test que falla para R21
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

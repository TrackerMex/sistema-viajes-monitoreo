---
feature: "mapa-en-vivo"
status: draft        # draft | approved
tags: [harness, spec]
---

# Tareas — [[mapa-en-vivo]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.

## R1 — Migración PostGIS (`ubicaciones`, `posiciones_gps`, índices GIST y RLS)

- [ ] (1) Escribir test que falla para R1
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R2 — Adaptador `ProveedorGps`, validación de rangos e ingesta idempotente

- [ ] (1) Escribir test que falla para R2, incluida la convivencia: ni el receptor ni la purga usan `EscrituraNativa` ni `confirmar_escritura` (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R3 — Tarea de retención y purga de `posiciones_gps`

- [ ] (1) Escribir test que falla para R3
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R4 — Cálculo de `km_restantes`, `avance_pct`, `velocidad`, `detenido` y `eta`

- [ ] (1) Escribir test que falla para R4, con el umbral único de velocidad de la ETA: reciente si `> 10 km/h`; con 10 o menos, el promedio de 60 km/h (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R5 — Endpoints `GET /api/v2/seguimiento-vivo` y `GET /api/v2/viajes/{id}/mapa` con aislamiento

- [ ] (1) Escribir test que falla para R5
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R6 — Gestión de `ubicaciones` (solo monitoreo, 403 cliente)

- [ ] (1) Escribir test que falla para R6
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R7 — Actualización por SSE o sondeo 30 s en TanStack Query

- [ ] (1) Escribir test que falla para R7, con el sondeo cada 30 s como base y el canal SSE de la 18 como aceleración cuando esté disponible (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R8 — `MapaTracker` con MapLibre + OpenFreeMap y marcadores fuera de React

- [ ] (1) Escribir test que falla para R8
- [ ] (2) Implementación mínima que lo pasa: `maplibre-gl` se agrega con pnpm en la versión de `docs/stack.md` §5 (6.22.0) (enmienda técnica del leader, 2026-12-16).
- [ ] (3) Refactor con tests verdes

## R9 — Marcadores 44×44, rutas por estado, leyenda siempre visible y ruta sin geocodificar

- [ ] (1) Escribir test que falla para R9
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R10 — `FichaUnidad` flotante/fija con cierre por Esc y enlace a viaje/compartir

- [ ] (1) Escribir test que falla para R10
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R11 — Pantalla `/seguimiento` con modos Mapa · Mixta · Lista y lista equivalente

- [ ] (1) Escribir test que falla para R11, con la tabla propia de unidades del modo Lista (sin cambiar la `Tabla` de viajes) y el destino bajo «Más» en móvil si no cabe, como dice `docs/visual-direction.md` §4 (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R12 — Activación de mapas y ETA en Inicio, Despacho, Detalle, Mis viajes y `/s/$token`

- [ ] (1) Escribir test que falla para R12, incluido el mapa en el enlace público sobre `s.$token.tsx` de la 19 y su permiso `mostrar_mapa` (enmienda técnica del leader, 2026-12-16)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R13 — Estados cargando, vacío, error, 44×44 y Playwright + axe (1440 y 390 px)

- [ ] (1) Escribir test que falla para R13
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

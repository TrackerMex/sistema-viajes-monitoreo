# Resumen de spec — `pantalla-bitacora`

- **Requisitos escritos:** 15 (`R1`–`R15`) en `specs/pantalla-bitacora/requirements.md` (`status: draft`, casilla de aprobación humana sin marcar).

## Dependencias con otras features

- **`migracion-auth-roles` (`done`):** extractor `Usuario`, guarda `UsuarioMonitoreo`, RLS (`tracker_es_monitoreo()`).
- **`migracion-lectura-viajes` (`in_progress`):** formato de errores, validación de parámetros (`parametros.rs`), `Cache-Control: no-store`, `America/Mexico_City`, OpenAPI y `web/src/lib/api/cliente.ts`.
- **`migracion-escritura-monitoreo` (13, `draft`):** tabla `bitacora_eventos` (solo anexado, estructura de actor, acción, entidad, antes, después, motivo, regla).
- **`sistema-de-diseno` (6):** `MarcoApp`, `EncabezadoPagina`, `Boton`, `EnlaceBoton`, `Campo`, `Aviso`, `Avatar`, `cn()`.
- **`pantalla-inicio` (7):** `Esqueleto`, `Vacio`, utilidades de `fechas.ts`, buscador ⌘K / Ctrl K, Playwright + axe.
- **`pantalla-despacho` (8):** `Tabla` (`table`).

## Huecos de API detectados (documentados en `design.md`)

- `migracion-escritura-monitoreo` (13) solo expone lectura de eventos **por viaje**. Esta feature (`pantalla-bitacora`, 24) agrega `GET /api/v2/bitacora` (con filtros por fecha, folio, cliente, usuario y tipo, facetas y paginación) y sus índices en PostgreSQL.

## Preguntas para el humano (con recomendación)

1. **Eventos administrativos sin `viaje_id` (`R4`, `R8`):** ¿la Bitácora global muestra solo eventos de viajes o también los administrativos sin `viaje_id`? **Recomendación:** mostrar ambos, poniendo «—» en Folio cuando no haya viaje.
2. **Botón «Añadir nota» de `11-bitacora.webp` (`R6`):** ¿confirmas omitir «Añadir nota» en `/bitacora` (manteniendo la pantalla en solo lectura y las notas dentro del detalle de cada viaje)? **Recomendación:** omitirlo aquí.
3. **Visibilidad entre `admin` y `monitorista` (`R4`):** ¿ambos roles de monitoreo ven exactamente los mismos eventos y campos? **Recomendación:** sí, ambos pertenecen al centro de monitoreo (`docs/product.md` §6).

## Decisiones (2026-12-16)

- **N14, N5 y Técnica (`R4`, `R6`, `R8`):** se incluyen eventos administrativos sin `viaje_id` (mostrando «—» en Folio), `admin` y `monitorista` ven los mismos eventos y campos, y se omite «Añadir nota» en `/bitacora`. Se eliminaron las marcas `(pregunta N)`.

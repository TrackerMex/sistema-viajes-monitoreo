---
feature: "mapa-en-vivo"
status: draft        # draft | approved
tags: [harness, spec]
---

# Diseño — [[mapa-en-vivo]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Sigue `docs/PLAN.md` §5, `docs/stack.md` §5, `AGENTS.md` §9.2 y `docs/DISENO.md`.

## Decisiones técnicas

- **Esquema PostGIS (`db/migrations/00XX_mapa_en_vivo.sql`) (R1, R3):**
  - `ubicaciones`: `id`, `texto_normalizado` (único), `etiqueta`, `punto geography(Point, 4326) NOT NULL`, `geocerca geography(Polygon, 4326) NULL`, `fuente`, `verificado`, `created_at`, `updated_at`; índices GIST en `punto` y `geocerca`.
  - `posiciones_gps`: `id`, `unidad_id`, `cliente_id`, `ts`, `punto geography(Point, 4326) NOT NULL`, `velocidad`, `rumbo`, `created_at`; `UNIQUE (unidad_id, ts)`, índice `(unidad_id, ts DESC)`, índice GIST en `punto` e índice `(ts)` para purga por retención.
  - RLS: `posiciones_gps` con `SELECT` filtrado por `tracker_es_monitoreo()` o `cliente_id` en `usuario_clientes`; `ubicaciones` solo accesible para monitoreo (`tracker_es_monitoreo()`).
- **Adaptador `ProveedorGps` y pruebas sin proveedor real (R2):**
  - En `api/src/domain/gps.rs`: trait `ProveedorGps` y tipo validado `ReporteGps` (`lat`, `lng`, `velocidad`, `rumbo`, `ts`, `economico_o_equipo`).
  - En `api/src/gps/`: `ProveedorGpsFalso` para pruebas unitarias y de integración, más el receptor HTTP/tarea preparada para conectar las credenciales del proveedor cuando se confirmen.
  - **Mecanismo de fase (convivencia vs. corte):** la ingesta en `posiciones_gps` y su tarea de retención/purga corren **siempre**, incluso durante la convivencia con la capacidad de escritura nativa apagada, porque `posiciones_gps` y `ubicaciones` son tablas nuevas sin contraparte en MariaDB (`docs/stack.md` §6.2) y no colisionan con el importador.
  - **Umbral de «Sin GPS»:** el umbral configurado aquí (pregunta 2: 30 min) se pasa como parámetro a `web/src/lib/dominio/estados.ts` (`pantalla-inicio`, 7).
- **Cálculo técnico de ETA y avance sin servicios de pago (R4):**
  - Se calcula en `api/src/domain/eta.rs` + consulta PostGIS (`ST_Distance` sobre `geography(Point, 4326)`):
    - `distancia_restante_km = ST_Distance(pos_actual, destino_punto) * FACTOR_SINUOSIDAD / 1000.0` (con `FACTOR_SINUOSIDAD = 1.25` como constante documentada en `domain/eta.rs`).
    - `avance_pct`: proporción `1 - (distancia_restante / distancia_total_origen_destino)` acotada a `[0, 100]` cuando origen y destino están geocodificados.
    - `eta`: `ahora + (distancia_restante_km / velocidad_efectiva_kmh)`, usando la velocidad reciente si es `> 10 km/h` o la velocidad operativa promedio (`60 km/h`) si está detenido o en patio, evitando divisiones por cero o ETAs infinitas.
    - Si faltan coordenadas de `ubicaciones` o no hay posición GPS, `eta` y `km_restantes` devuelven `null`.
- **MapLibre GL JS + OpenFreeMap fuera del estado de React (R8–R10):**
  - Dependencia `maplibre-gl` (versión fijada en `web/package.json` y registrada en `docs/stack.md` §5).
  - `web/src/lib/ui/MapaTracker.tsx`: inicializa `maplibregl.Map` en `useRef` dentro de `useEffect`, apunta a los tiles de OpenFreeMap con estilo base monocromo (grises, sin API key ni colores de estado) y actualiza fuentes GeoJSON y `maplibregl.Marker` imperativamente cuando cambian las props, sin guardar instancias de marcadores ni coordenadas en `useState`.
  - Marcadores accesibles: cada marcador es un `<button>` de 44 × 44 px con `aria-label="<economico>, <estado>"` y el ícono Lucide correspondiente al estado.
  - La leyenda siempre visible y los botones del mapa (`Acercar`, `Alejar`, `Centrar mapa`) usan componentes de `web/src/lib/ui/` y tokens de `tokens.css`.
- **Integración con otras features (R7, R10–R12):**
  - Reusa `Segmentado` (de 9), `Dialogo` (de 7), `Filtros` y `Tabla` (de 8), `Esqueleto` y `Vacio` (de 7), y el botón/diálogo «Compartir seguimiento» de `enlace-publico-seguimiento` (19).
  - Actualiza las secciones reservadas en Inicio (7), Despacho/Viajes (8), Detalle del viaje (9), Mis viajes (10) y `/s/$token` (19).
  - Se suscribe al canal SSE de `motor-reglas` (18) si está disponible, o usa sondeo cada 30 s en TanStack Query.

## Huecos de API detectados

Esta feature cierra los huecos que dejaron abiertos las features 7, 8, 9, 10 y 19:

- Agrega `GET /api/v2/seguimiento-vivo`, `GET /api/v2/viajes/{id}/mapa`, `GET /api/v2/ubicaciones` y `PATCH /api/v2/ubicaciones/{id}` (con los campos `eta`, `km_restantes`, `avance_pct`, `velocidad`, `detenido` y traza/paradas), y completa los datos de mapa/ETA en el enlace público `/s/{token}`.

## Archivos afectados

- **domain / application / db / routes / gps (API):** `api/src/domain/{gps,eta}.rs`, `api/src/gps/{mod,falso}.rs`, `api/src/casos/mapa/*.rs`, `api/src/db/{ubicaciones,posiciones_gps}.rs`, `api/src/routes/{mapa,ubicaciones,seguimiento_publico,mod,openapi}.rs`.
- **migraciones y pruebas API:** `db/migrations/00XX_mapa_en_vivo.sql`, `db/migrations/README.md`, `api/tests/mapa_en_vivo.rs`.
- **contrato:** `web/src/lib/api/{openapi.json,tipos.ts}`.
- **web:** `web/package.json` (`maplibre-gl`), `web/src/lib/ui/{MapaTracker,FichaUnidad}.tsx`, `web/src/routes/_monitoreo.tsx`, `web/src/routes/_monitoreo/seguimiento.tsx`, actualización de `inicio.tsx`, `despacho.tsx`, `viajes.tsx`, `viajes.$viajeId.tsx`, `_cliente/mis-viajes.tsx` y `s.$token.tsx`, pruebas Vitest y `web/e2e/seguimiento.spec.ts`.
- **docs:** `docs/stack.md` §5 (`maplibre-gl`), `docs/security.md` (ingesta GPS y retención).

## Alternativas descartadas

- **Pagar API externa de ruteo (Google Directions / Mapbox Matrix) para la ETA:** descartado por costo recurrente y dependencia de API key; `ST_Distance` en PostGIS con factor de sinuosidad cubre la estimación sin costo externo.
- **Guardar marcadores o viewport del mapa en `useState` de React:** descartado explícitamente por `AGENTS.md` §9.2 («marcadores fuera del estado de React») para evitar re-renders continuos al mover el mapa o recibir posiciones.
- **Fijar el protocolo de un proveedor GPS real sin confirmación:** descartado para no inventar credenciales ni contratos que aún están pendientes fuera del repo.

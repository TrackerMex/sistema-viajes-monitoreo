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

- **Esquema PostGIS (migración prevista `0021_mapa_en_vivo.sql`) (R1, R3):** (enmienda técnica del leader, 2026-12-16):
  - `ubicaciones`: `id`, `texto_normalizado` (único), `etiqueta`, `punto geography(Point, 4326) NOT NULL`, `geocerca geography(Polygon, 4326) NULL`, `fuente`, `verificado`, `created_at`, `updated_at`; índices GIST en `punto` y `geocerca`.
  - `posiciones_gps`: `id`, `unidad_id`, `cliente_id`, `ts`, `punto geography(Point, 4326) NOT NULL`, `velocidad`, `rumbo`, `created_at`; `UNIQUE (unidad_id, ts)`, índice `(unidad_id, ts DESC)`, índice GIST en `punto` e índice `(ts)` para purga por retención.
  - RLS: `posiciones_gps` con `SELECT` filtrado por `tracker_es_monitoreo()` o `cliente_id` en `usuario_clientes`; `ubicaciones` solo accesible para monitoreo (`tracker_es_monitoreo()`).
  - La posición guarda el `cliente_id` que la unidad tenía al recibirla: si la unidad se reasigna a otro cliente, cada cliente conserva solo el historial de cuando fue suya y las posiciones nuevas nacen con el cliente nuevo (enmienda técnica del leader, 2026-12-17).
  - `gps_equipos` (0022, enmienda técnica del leader, 2026-12-17): el equipo que lleva cada unidad lo confirma un operador con `tracker-api gps vincular/desvincular`; la ingesta solo reconoce el identificador de un equipo confirmado y solo desde su confirmación, con precedencia sobre el económico; lo declarado por un cliente en `unidades.equipos` sin confirmar no guarda nada. Sin llave foránea hacia `unidades` a propósito (la lista del comando reporta la unidad inexistente). El evento de equipo no lleva cliente ni viaje y solo lo ve monitoreo.
  - Un viaje cuyos tramos están todos cancelados no tiene tramo en curso y, por tanto, no tiene mapa en el enlace público aunque el viaje siga en curso y el enlace permita el mapa (enmienda técnica del leader, 2026-12-17).
  - `tracker_enlace_mapa` (R12) solo enseña posiciones desde que empezó el viaje: antes del primer horario real no muestra ninguna, aunque monitoreo sí la vea en Seguimiento y en el detalle, porque puede ser de un traslado que no le toca a quien abre el enlace. Su «ahora» es el reloj de la base (`now()`), el mismo que decide si el enlace venció (enmienda técnica del leader, 2026-12-17).
- **Adaptador `ProveedorGps` y pruebas sin proveedor real (R2):**
  - En `api/src/domain/gps.rs`: trait `ProveedorGps` y tipo validado `ReporteGps` (`lat`, `lng`, `velocidad`, `rumbo`, `ts`, `economico_o_equipo`).
  - En `api/src/gps/`: `ProveedorGpsFalso` para pruebas unitarias y de integración, más el receptor HTTP/tarea preparada para conectar las credenciales del proveedor cuando se confirmen.
  - **Mecanismo de fase (convivencia vs. corte):** la ingesta en `posiciones_gps` y su tarea de retención/purga corren **siempre**, incluso durante la convivencia con la capacidad de escritura nativa apagada, porque `posiciones_gps` y `ubicaciones` son tablas nuevas sin contraparte en MariaDB (`docs/stack.md` §6.2) y no colisionan con el importador. Ni el receptor ni la purga usan `EscrituraNativa` ni `confirmar_escritura` (enmienda técnica del leader, 2026-12-16).
  - **Umbral de «Sin GPS»:** el umbral de 30 minutos configurado aquí se pasa como parámetro a `web/src/lib/dominio/estados.ts` (`pantalla-inicio`, 7).
- **Cálculo técnico de ETA y avance sin servicios de pago (R4):**
  - Se calcula en `api/src/domain/eta.rs` + consulta PostGIS (`ST_Distance` sobre `geography(Point, 4326)`):
    - `distancia_restante_km = ST_Distance(pos_actual, destino_punto) * FACTOR_SINUOSIDAD / 1000.0` (con `FACTOR_SINUOSIDAD = 1.25` como constante documentada en `domain/eta.rs`).
    - `avance_pct`: proporción `1 - (distancia_restante / distancia_total_origen_destino)` acotada a `[0, 100]` cuando origen y destino están geocodificados.
    - `eta`: `ahora + (distancia_restante_km / velocidad_efectiva_kmh)`, con un solo umbral (enmienda técnica del leader, 2026-12-16): velocidad reciente si es `> 10 km/h`; con 10 km/h o menos, la velocidad operativa promedio (`60 km/h`), evitando divisiones por cero o ETAs infinitas.
    - Si faltan coordenadas de `ubicaciones` o no hay posición GPS, `eta` y `km_restantes` devuelven `null`.
- **MapLibre GL JS + OpenFreeMap fuera del estado de React (R8–R10):**
  - Dependencia `maplibre-gl`: se agrega con pnpm en la versión fijada en `docs/stack.md` §5 (6.22.0) (enmienda técnica del leader, 2026-12-16).
  - `web/src/lib/ui/MapaTracker.tsx`: inicializa `maplibregl.Map` en `useRef` dentro de `useEffect`, apunta a los tiles de OpenFreeMap con estilo base monocromo (grises, sin API key ni colores de estado) y actualiza fuentes GeoJSON y `maplibregl.Marker` imperativamente cuando cambian las props, sin guardar instancias de marcadores ni coordenadas en `useState`.
  - Marcadores accesibles: cada marcador es un `<button>` de 44 × 44 px con `aria-label="<economico>, <estado>"` y el ícono Lucide correspondiente al estado.
  - La leyenda siempre visible y los botones del mapa (`Acercar`, `Alejar`, `Centrar mapa`) usan componentes de `web/src/lib/ui/` y tokens de `tokens.css`.
- **Integración con otras features (R7, R10–R12):**
  - Reusa `Segmentado` (de 9), `Dialogo` (de 7), `Filtros`, `Esqueleto` y `Vacio` (de 7), y el botón/diálogo «Compartir seguimiento» de `enlace-publico-seguimiento` (19). El modo Lista usa una tabla propia de unidades sobre las primitivas de `shadcn/table` (componente nuevo en `web/src/lib/ui/`); la `Tabla` de viajes de la 8 no cambia (enmienda técnica del leader, 2026-12-16). En móvil, si el destino «Seguimiento en vivo» no cabe en la barra inferior, va bajo «Más», como dice `docs/visual-direction.md` §4 (enmienda técnica del leader, 2026-12-16).
  - Actualiza las secciones reservadas en Inicio (7), Despacho/Viajes (8), Detalle del viaje (9), Mis viajes (10), e incluye el mapa en el enlace público `/s/$token` (19), sobre `s.$token.tsx` de la 19 y su permiso `mostrar_mapa` (enmienda técnica del leader, 2026-12-16).
  - El sondeo cada 30 s en TanStack Query es la base de actualización; el canal SSE de `motor-reglas` (18) lo acelera cuando esté disponible (enmienda técnica del leader, 2026-12-16).

## Huecos de API detectados

Esta feature cierra los huecos que dejaron abiertos las features 7, 8, 9, 10 y 19:

- Agrega `GET /api/v2/seguimiento-vivo`, `GET /api/v2/viajes/{id}/mapa`, `GET /api/v2/ubicaciones` y `PATCH /api/v2/ubicaciones/{id}` (con los campos `eta`, `km_restantes`, `avance_pct`, `velocidad`, `detenido` y traza/paradas), y completa los datos de mapa/ETA en el enlace público `/s/{token}`.

## Archivos afectados

- **domain / application / db / routes / gps (API):** `api/src/domain/{gps,eta}.rs`, `api/src/gps/{mod,falso}.rs`, `api/src/casos/mapa/*.rs`, `api/src/db/{ubicaciones,posiciones_gps}.rs`, `api/src/routes/{mapa,ubicaciones,seguimiento_publico,mod,openapi}.rs`.
- **migraciones y pruebas API:** migración prevista `0021_mapa_en_vivo.sql` en `db/migrations/`, `db/migrations/README.md`, `api/tests/mapa_en_vivo.rs`. (enmienda técnica del leader, 2026-12-16).
- **contrato:** `web/src/lib/api/{openapi.json,tipos.ts}`.
- **web:** `web/package.json` (`maplibre-gl`), `web/src/lib/ui/{MapaTracker,FichaUnidad}.tsx`, `web/src/routes/_monitoreo.tsx`, `web/src/routes/_monitoreo/seguimiento.tsx`, actualización de `inicio.tsx`, `despacho.tsx`, `viajes.tsx`, `viajes.$viajeId.tsx`, `_cliente/mis-viajes.tsx` y `s.$token.tsx`, pruebas Vitest y `web/e2e/seguimiento.spec.ts`.
- **docs:** `docs/stack.md` §5 (`maplibre-gl`), `docs/security.md` (ingesta GPS y retención).

## Alternativas descartadas

- **Pagar API externa de ruteo (Google Directions / Mapbox Matrix) para la ETA:** descartado por costo recurrente y dependencia de API key; `ST_Distance` en PostGIS con factor de sinuosidad cubre la estimación sin costo externo.
- **Guardar marcadores o viewport del mapa en `useState` de React:** descartado explícitamente por `AGENTS.md` §9.2 («marcadores fuera del estado de React») para evitar re-renders continuos al mover el mapa o recibir posiciones.
- **Fijar el protocolo de un proveedor GPS real sin confirmación:** descartado para no inventar credenciales ni contratos que aún están pendientes fuera del repo.

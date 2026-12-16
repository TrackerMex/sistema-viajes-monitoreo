---
feature: "mapa-en-vivo"
status: approved        # draft | approved
tags: [harness, spec]
---

# Requisitos — [[mapa-en-vivo]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§3, §4 T4–T5, §5, §6 y §10),
> los tokens, estados y accesibilidad de [[../../docs/visual-direction|visual-direction]] (§3–§9),
> las especificaciones de «Mapa y marcadores» y «Ficha de unidad» de [[../../docs/DISENO|DISENO]],
> [[../../docs/PLAN|PLAN]] §5 y [[../../docs/security|security]].
> Referencia visual: `docs/referencia/capturas/04-seguimiento-en-vivo.webp` y
> `05-seguimiento-panel-unidad.webp`.

Esta feature incorpora `ubicaciones` y `posiciones_gps` con PostGIS, un adaptador
intercambiable para ingerir posiciones GPS (con proveedor falso para pruebas), el
cálculo de ETA, distancia restante, porcentaje de avance y «Detenido», el mapa
interactivo con MapLibre GL JS y tiles de OpenFreeMap (sin API key y con
marcadores fuera del estado de React), la pantalla **Seguimiento en vivo**
(`/_monitoreo/seguimiento` con modos Mapa · Mixta · Lista y `FichaUnidad`), y
completa los mapas y ETA pendientes en Inicio (7), Despacho y Viajes (8),
Detalle del viaje (9), Mis viajes (10) y el enlace público `/s/$token` (19).

## Términos

- **Ubicación geocodificada (`ubicaciones`):** lugar fijo (patio, planta, CEDIS o destino) con `texto_normalizado`, `punto` (`geography(Point, 4326)`), `geocerca` (`geography(Polygon, 4326)` opcional), `fuente` y bandera `verificado`.
- **Posición GPS (`posiciones_gps`):** reporte de una unidad con `unidad_id`, `cliente_id`, instante `ts`, `punto` (`geography(Point, 4326)`), `velocidad` (km/h) y `rumbo` (0–360°).
- **Sin GPS:** unidad cuyo último reporte supera el umbral de 30 minutos o carece de reportes, mostrada en `neutro` con su antigüedad («hace 42 min»). Este umbral fijado por `mapa-en-vivo` es el parámetro que consume `web/src/lib/dominio/estados.ts` (`pantalla-inicio`, id 7) para todas las pantallas (`progress/pantallas-componentes.md`).
- **Detenido:** unidad con señal GPS reciente cuya velocidad es menor o igual a 2 km/h.

## Requisitos funcionales

### Esquema PostGIS, adaptador GPS y retención

- **R1**: WHEN se aplica la migración de `mapa-en-vivo` THE SYSTEM SHALL crear en PostgreSQL las tablas `ubicaciones` y `posiciones_gps` con columnas `geography(Point, 4326)` (y `geocerca geography(Polygon, 4326)` en `ubicaciones`), índices espaciales GIST, índice `(unidad_id, ts DESC)`, clave de deduplicación `(unidad_id, ts)` en `posiciones_gps`, y políticas RLS que permiten a monitoreo leer todo y a un rol cliente leer únicamente `posiciones_gps` de sus `usuario_clientes`.
- **R2**: WHEN el adaptador de ingesta recibe un reporte GPS (por webhook HTTP o consulta periódica configurada tras conectar el proveedor, o del proveedor falso en pruebas) THE SYSTEM SHALL validar rango de latitud (`-90..90`), longitud (`-180..180`), velocidad (`>= 0`), rumbo (`0..360`) e instante válido, rechazar reportes inválidos o de proveedor no autenticado, e insertar en `posiciones_gps` de forma idempotente (sin duplicar `(unidad_id, ts)`). Esta ingesta corre **siempre**, también durante la convivencia (con la capacidad de escritura nativa apagada), porque `posiciones_gps` es una tabla nueva sin contraparte en MariaDB ni conflicto con el importador. Ni el receptor ni la purga usan `EscrituraNativa` ni `confirmar_escritura` (enmienda técnica del leader, 2026-12-16).
- **R3**: WHEN corre la tarea de retención de `posiciones_gps` THE SYSTEM SHALL eliminar únicamente las posiciones anteriores a 90 días sin bloquear las lecturas en vivo. Esta purga corre **siempre**, también durante la convivencia, por tratarse de una tabla exclusiva de PostgreSQL.

### Cálculo de ETA, avance, velocidad y APIs de mapa

- **R4**: WHEN se consulta el seguimiento vivo de un viaje con su última posición GPS y origen/destino presentes en `ubicaciones` THE SYSTEM SHALL calcular en el servidor (sin servicios de ruteo de pago):
  - `km_restantes` con `ST_Distance` sobre `geography` y factor de corrección vial;
  - `avance_pct` (0 a 100);
  - `velocidad` y bandera `detenido` (`velocidad <= 2` con GPS reciente);
  - `eta` (`timestamptz` en `America/Mexico_City`), o `null` cuando falte posición o geocodificación (nunca valores inventados).
- **R5**: WHEN un usuario autenticado pide `GET /api/v2/seguimiento-vivo` o `GET /api/v2/viajes/{id}/mapa` THE SYSTEM SHALL:
  - aplicar la guarda de sesión (`401 sin_sesion`, `403 doble_factor_requerido` en monitoreo) y filtrar por `Usuario.clientes` más RLS para roles cliente (`404 no_encontrado` en viaje ajeno);
  - devolver `200` con `Cache-Control: no-store`, última posición, traza del viaje, paradas de `ubicaciones`, `eta`, `km_restantes`, `avance_pct`, `velocidad` y `detenido`;
  - en `GET /api/v2/viajes/{id}/mapa` incluir el texto «Falta georreferenciar esta ruta personalizada.» cuando falten coordenadas de origen o destino.
- **R6**: WHEN monitoreo (`admin` o `monitorista`) consulta `GET /api/v2/ubicaciones` o actualiza coordenadas en `PATCH /api/v2/ubicaciones/{id}` THE SYSTEM SHALL listar lugares (priorizando no verificados) y guardar `punto` verificado validando rangos de latitud/longitud (un rol cliente recibe `403 sin_permiso`).
- **R7**: WHEN llega una nueva posición GPS en tiempo real THE SYSTEM SHALL invalidar las consultas de mapa en TanStack Query con sondeo cada 30 s como base; el canal SSE de `motor-reglas` (18) lo acelera cuando esté disponible (enmienda técnica del leader, 2026-12-16). Esta feature va después de la 18 y la 19, así que su canal y su vista pública ya existirán (enmienda técnica del leader, 2026-12-16).

### Componente `MapaTracker`, marcadores fuera de React y `FichaUnidad`

- **R8**: WHEN `MapaTracker` renderiza un mapa en la web THE SYSTEM SHALL usar MapLibre GL JS con tiles de OpenFreeMap (sin API key) y estilo base en grises sin colores de estado, manteniendo los marcadores y capas fuera del estado de React (`useRef` / API imperativa de MapLibre).
- **R9**: WHILE `MapaTracker` muestra unidades y rutas THE SYSTEM SHALL dibujar:
  - marcadores de 44 × 44 px de objetivo con círculo en el tono oscuro de su estado, aro `blanco` de 2 px, ícono de Lucide distinto por estado y nombre accesible con unidad y estado («TN-101, En tiempo»);
  - rutas con recorrido real en `texto`, tramo con retraso en `retraso` y tramo programado restante punteado en `acento`;
  - botones de mapa de 44 × 44 px (`Acercar`, `Alejar`, `Centrar mapa`) en `fondo` con sombra `flotante`;
  - la **leyenda siempre visible** (con ícono y texto por estado) en todo mapa;
  - cuando no existan coordenadas de la ruta, el estado `Vacio` con «Falta georreferenciar esta ruta personalizada.».
- **R10**: WHEN el usuario selecciona una unidad en el mapa o en la lista de `/seguimiento` THE SYSTEM SHALL abrir `FichaUnidad` (flotante con `shadow-flotante` en modo Mapa o fija en modo Mixta) mostrando `folio`, último GPS con antigüedad, `economico`, `ChipEstado`, imagen ilustrativa `tracto.webp` (`alt=""`), `Avatar` + `operador`, chips de `Velocidad`, `Último GPS`, `Avance` y `ETA`, barra de avance con porcentaje en texto, «Ver viaje» (`EnlaceBoton` variante `negro`) y «Compartir seguimiento» (reusando `enlace-publico-seguimiento`, 19). Pulsar `Esc` o el botón cerrar (44 × 44) la cierra y devuelve el foco.

### Pantalla Seguimiento en vivo (`/_monitoreo/seguimiento`) e integración en otras vistas

- **R11**: WHEN monitoreo abre `/seguimiento` THE SYSTEM SHALL mostrar el destino «Seguimiento en vivo» (`MapPinned`) en `MarcoApp`, `EncabezadoPagina` con miga «OPERACIÓN / SEGUIMIENTO EN VIVO», título `h1` «Seguimiento en vivo», buscador ⌘K / Ctrl K, `Segmentado` **Mapa · Mixta · Lista** (reusado de 9) y «Compartir seguimiento» (19). En modos Mapa y Mixta muestra la lista lateral con `Filtros` (Todas · En ruta · Alertas), `MapaTracker` y la lista equivalente accesible para teclado y lector de pantalla; en modo Lista muestra una tabla propia de unidades sobre las primitivas de `shadcn/table` (componente nuevo en `web/src/lib/ui/`); la `Tabla` de viajes de la 8 no cambia (enmienda técnica del leader, 2026-12-16). En móvil, si el destino «Seguimiento en vivo» no cabe en la barra inferior, va bajo «Más», como dice `docs/visual-direction.md` §4 (enmienda técnica del leader, 2026-12-16).
- **R12**: WHEN `mapa-en-vivo` está activo THE SYSTEM SHALL completar:
  - en Inicio (7): el mapa mini «Red en vivo» (con leyenda siempre visible) y los datos de ETA, velocidad, km restantes y «Detenido» en tarjeta destacada y cronograma;
  - en Despacho y Viajes (8): el mapa de despacho (con leyenda) y la columna `ETA` en `/viajes`;
  - en Detalle del viaje (9) y Mis viajes (10): la `ETA` y el mapa del trayecto (con leyenda);
  - en el enlace público `/s/$token` (19): el mapa con leyenda siempre visible y la `ETA` cuando `mostrar_mapa` esté activo (respetando la ocultación de operador si `mostrar_operador` es falso). Esta feature incluye el mapa en el enlace público, sobre `s.$token.tsx` de la 19 y su permiso `mostrar_mapa` (enmienda técnica del leader, 2026-12-16).
- **R13**: WHILE las vistas de mapa están cargando, vacías, con error o en pantalla angosta (`390 px`) THE SYSTEM SHALL mostrar `Esqueleto`, `Vacio`, `Aviso` de error con «Reintentar», textos partidos en líneas sin truncar con «…», objetivos de 44 × 44 px, contraste AA y validación Playwright + axe a 1440 y 390 px guardando capturas comparadas con `04-seguimiento-en-vivo.webp` y `05-seguimiento-panel-unidad.webp`.

## Fuera de alcance

- Servicios de ruteo o geocodificación de pago (Google Maps, Mapbox, HERE).
- «Desvío sugerido» o cálculo automático de rutas alternativas (`docs/product.md` §9).
- Inventar credenciales o protocolos de un proveedor GPS real mientras no confirme acceso.
- Modificar posiciones GPS manualmente desde la web (solo se ingresan vía adaptador `ProveedorGps`; monitoreo solo verifica `ubicaciones` fijas).

## Decisiones (2026-12-16) y datos pendientes

1. **Decidido el 2026-12-16** (recomendación aceptada, `progress/preguntas-negocio.md` N39): la entrada de posiciones usa webhook HTTP (o consulta periódica detrás de `ProveedorGps` si el proveedor solo expone API REST).
2. **Decidido el 2026-12-16** (recomendación aceptada, `progress/preguntas-negocio.md` N40): el umbral de «Sin GPS» es **30 minutos** sin reporte.
3. **Decidido el 2026-12-16** (recomendación aceptada, `progress/preguntas-negocio.md` N41): las posiciones históricas en `posiciones_gps` se conservan **90 días** antes de purgarlas.

### Dato pendiente antes del despliegue (no bloquea la spec)

- **Proveedor GPS real (N39, N40, N42):** nombre del proveedor, credenciales/contrato (y si tiene costo adicional), endpoint/formato exacto y frecuencia de reporte. Mientras no se entregue ese dato, la feature se implementa y prueba completa detrás del adaptador `ProveedorGps` con `ProveedorGpsFalso` y el receptor HTTP configurable listo para conectar el proveedor real.

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-16) — aprobada por el leader con la aprobación general del humano del 2026-12-16 (AGENTS.md §3): las preguntas quedaron decididas con la recomendación de `progress/preguntas-negocio.md`

# Resumen de spec — `mapa-en-vivo`

- **Requisitos escritos:** 13 (`R1`–`R13`) en `specs/mapa-en-vivo/requirements.md` (`status: draft`, casilla de aprobación humana sin marcar).

## Dependencias con otras features

- **`migracion-auth-roles` (`done`) y `migracion-lectura-viajes` (`in_progress`):** extractor `Usuario`, RLS por `usuario_clientes`, OpenAPI y `web/src/lib/api/cliente.ts`.
- **`sistema-de-diseno` (6), `pantalla-inicio` (7), `pantalla-despacho` (8), `pantalla-detalle-viaje` (9), `pantalla-mis-viajes` (10), `enlace-publico-seguimiento` (19):** reusa `Dialogo` (7), `Esqueleto` y `Vacio` (7), `Filtros` y `Tabla` (8), `Segmentado` (9), «Compartir seguimiento» (19), y completa los mapas y ETA pendientes en todas esas pantallas.
- **`motor-reglas` (18):** si está activo, usa su canal SSE para invalidar queries al recibir una posición; en su ausencia usa sondeo de 30 s.

## Huecos de API detectados (resueltos por esta feature)

- Agrega `ubicaciones` y `posiciones_gps` con PostGIS, el adaptador `ProveedorGps` (con proveedor falso para pruebas), `GET /api/v2/seguimiento-vivo`, `GET /api/v2/viajes/{id}/mapa`, `GET /api/v2/ubicaciones` y `PATCH /api/v2/ubicaciones/{id}`, cerrando los huecos de ETA, avance, velocidad, «Detenido» y mapas de las features 7, 8, 9, 10 y 19.

## Preguntas para el humano (con recomendación)

1. **Proveedor GPS y mecanismo de entrega (`R2`):** ¿qué proveedor GPS usa TRACKER MEXICO GPS y cómo entregará las posiciones (webhook HTTP, API REST o archivo)? **Recomendación:** webhook HTTP (o consulta periódica detrás de `ProveedorGps` si solo ofrece API REST).
2. **Frecuencia de reporte y umbral de «Sin GPS» (`R2`):** ¿cada cuántos minutos reportan las unidades y a partir de cuántos minutos sin reporte se marca «Sin GPS»? **Recomendación:** marcar «Sin GPS» a partir de 30 minutos sin reporte.
3. **Retención de `posiciones_gps` (`R3`):** ¿cuánto tiempo se conservan las posiciones históricas antes de purgarlas? **Recomendación:** 90 días.
4. **Costo y credenciales del proveedor GPS:** ¿el acceso a las posiciones tiene costo adicional o requiere contrato/credenciales nuevas? **Pendiente de confirmar con el proveedor.**

## Revisión 1

- **Mecanismo de fase en ingesta y purga (`R2`, `R3`, `design.md`):** se explicitó que la ingesta de `posiciones_gps` y la purga por retención corren **siempre**, también durante la convivencia con la capacidad de escritura nativa apagada, por ser tablas nuevas sin contraparte en MariaDB.
- **Ruta del detalle (`design.md`):** se corrigió `viajes.$folio.tsx` por `viajes.$viajeId.tsx` (según `pantalla-detalle-viaje`, 9).
- **Umbral de «Sin GPS» (`Términos`, `design.md`):** se explicitó que el umbral de `mapa-en-vivo` es el parámetro que consume `web/src/lib/dominio/estados.ts`.

## Decisiones (2026-12-16)

- **N39, N40, N41 (`R2`, `R3`, `design.md`):** recepción por webhook HTTP (o pull detrás de `ProveedorGps`), umbral de «Sin GPS» fijado en **30 minutos**, y retención de `posiciones_gps` fijada en **90 días**.
- **Dato pendiente antes del despliegue (N42):** nombre, credenciales, costo y frecuencia del proveedor GPS real (no bloquea la spec; mientras tanto corre con `ProveedorGpsFalso`).

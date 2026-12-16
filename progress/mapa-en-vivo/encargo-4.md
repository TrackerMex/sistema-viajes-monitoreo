# Encargo: vistas integradas, /s/$token y gancho SSE (20, parte 4)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. No haces commit.

**Qué depende de la 18 y qué no:**
- **R12 NO depende de la 18** (`motor-reglas`): puedes completar todas las vistas (Inicio, Despacho, Viajes, Detalle, Mis viajes y `/s/$token` de la 19) en cuanto existan el contrato (parte 2) y `MapaTracker` (parte 3).
- **Solo la aceleración por SSE de R7** depende de la 18: se conecta a su hook `useEventos` (`web/src/lib/tiempo-real/`, con `fetch` y Bearer, nunca `EventSource`) invalidando las queries de mapa cuando llegue el evento `posicion` (solo con ids de unidad y como máximo uno por lote recibido, definido por la segunda entre 18 y 20 en llegar a `main`); si la 18 aún no está en `main`, la base es el sondeo de 30 s de `mapa.ts` (`basta para cerrar la 20`) y la aceleración queda anotada en tu informe. No inventes un endpoint ni uses `EventSource`.

## Qué construyes y pruebas en local

- **Gancho SSE (`web/src/lib/api/sseMapa.ts`, R7):** cuando `useEventos` (`18`) y el evento `posicion` existan, suscribe a ese evento vía `fetch` + `Authorization: Bearer` (nunca `EventSource`) para invalidar `["mapa", ...]` y `["seguimiento-vivo"]` al instante, manteniendo el sondeo de 30 s (`mapa.ts` de la parte 3) como base/respaldo.
- **Integración en vistas existentes (R12):**
  - `web/src/routes/_monitoreo/inicio.tsx` (7): mapa mini «Red en vivo» (con leyenda siempre visible) y ETA, velocidad, km restantes y «Detenido» en tarjeta destacada y cronograma.
  - `web/src/routes/_monitoreo/despacho.tsx` (8): sustituye el vacío reservado del mapa (`despacho.tsx:57`) por `MapaTracker` con leyenda siempre visible.
  - `web/src/routes/_monitoreo/viajes.index.tsx` (8 — ojo: en `main` es `viajes.index.tsx`, no `viajes.tsx`): añade columna `ETA`.
  - `web/src/routes/_monitoreo/viajes.$viajeId.tsx` (9) y `web/src/routes/_cliente/mis-viajes.tsx` (10): integran `ETA` y mapa del trayecto con leyenda siempre visible (conservando el parámetro `umbralMinutos = 30` en `estadoViaje` de `web/src/lib/dominio/estados.ts:20`).
  - `web/src/routes/s.$token.tsx` (19): muestra el mapa con leyenda siempre visible y `ETA` cuando `mostrar_mapa` esté activo, respetando la ocultación del operador si `mostrar_operador` es falso (`enmienda 20-C3`).
- **E2E (`web/e2e/seguimiento_integracion.spec.ts`, `E2E_PUERTO=4181`):** recorre todas las vistas integradas a 1440 y 390 px con respuestas simuladas propias (sin tocar `web/e2e/api-sintetica.ts`), contraste AA, objetivos 44 × 44 px y cero errores de consola.

## Pruebas exigidas por requisito (TDD: roja primero)

- **R7** (`web/src/lib/api/sseMapa.test.ts::r7_invalida_por_sse_y_respaldo_30s`): falla si el evento `posicion` en `useEventos` (`fetch` + Bearer) no invalida las queries de mapa o si deja de refrescar cada 30 s cuando el canal SSE no está disponible.
- **R12** (`web/e2e/seguimiento_integracion.spec.ts::r12_mapas_y_eta_en_inicio_despacho_viajes_detalle_cliente_y_publico`): falla si alguna de las seis vistas omite el mapa/leyenda o `ETA`, o si `/s/$token` muestra el mapa con `mostrar_mapa=false` o expone el operador con `mostrar_operador=false`.
- **R13** (`web/e2e/seguimiento_integracion.spec.ts::r13_estados_axe_y_390_en_vistas_integradas`): falla si hay desborde en 390 px, violación axe AA o controles < 44 × 44 px en las vistas actualizadas.

## Trampas

- En `main` la ruta del listado de viajes es `web/src/routes/_monitoreo/viajes.index.tsx`, **no** `viajes.tsx`.
- En `web/src/lib/dominio/estados.ts:20-31`, `estadoViaje(..., umbralMinutos = 30)` ya parametriza el umbral «Sin GPS»: pasa la constante `30` de forma explícita, no dupliques la lógica.

Informe: `progress/mapa-en-vivo/informe-4.md`.

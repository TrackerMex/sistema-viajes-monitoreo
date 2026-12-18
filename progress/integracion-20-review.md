# Auditoría de la unión `b507993` (`integracion/mapa-20`)

Fecha: 2026-12-17  
Alcance: inspección de solo lectura del commit de merge `b507993` (`4c98577` + `aedcca0`, base común `1dfa716`) en `/home/pakotako/Escritorio/bitacora y planificador/.claude/worktrees/integracion-20`. Sin edición de código ni ejecución de `./init.sh`.

**Veredicto: SIN HALLAZGOS BLOQUEANTES** (2 notas menores de cierre/formato).

---

## 1. Conservación de `main` (portal `cf36453`/`d58d6d1`, `0016`, importar `0017`, mensajes `0018`)

- **Migraciones y correcciones posteriores del portal:** `git diff --name-only 4c98577..b507993` no reporta diferencias en `db/migrations/0015_portal_cliente.sql`, `0016_enlaces.sql`, `0017_importar_informes.sql`, `0018_mensajes_viaje.sql`, `api/tests/portal_cliente_permisos.rs`, `web/src/routes/_cliente/-planificar/FormularioViaje.tsx` ni `ResumenViaje.tsx`. Las correcciones `cf36453` y `d58d6d1` están intactas.
- **Extractores, errores y OpenAPI:**
  - `api/src/routes/envio.rs` conserva `sin_reservados && trae_campos_reservados(&datos)` antes de `leer_json` en `cuerpo(...)` junto con `leer_json_con_decimales` del mapa.
  - `api/src/error.rs` conserva los errores de `migracion-importar-informes` (`LimiteExcedido`, `ArchivoInvalido`, `ArchivoNoAdmitido`, `InformeDuplicado`, `Recurso::{Plantilla, VistaPrevia, Informe}`) junto con los del mapa.
  - `api/src/routes/mod.rs`, `api/src/routes/openapi.rs` y `web/src/lib/api/{openapi.json,tipos.ts}` incluyen las rutas de `importaciones`, `informes`, `kpis`, `mensajes`, `gps`, `mapa` y `ubicaciones`.
- **Pruebas transversales de RLS, convivencia y paridad:**
  - `api/tests/auth_rls.rs` suma las políticas de `0017`, `0018` y `0021` (`bitacora_eventos` = 11 políticas, `import_plantillas_excel`, `viaje_mensajes`, `viaje_mensaje_lecturas`, `viaje_avisos_operador`, `ubicaciones`).
  - `api/tests/comun/mod.rs` y `api/tests/esquema_paridad.rs` conservan las exclusiones de `0017`, `0018`, `0021` y `0022` (`gps_equipos` y `idx_informes_guardados_creacion`).
  - `api/tests/convivencia_escritura.rs` conserva la excepción de marcas (`/notificaciones/.../marcar-` de `12` y `23`) junto con `/api/v2/gps/ingesta` y `PATCH /api/v2/ubicaciones`.
- **Web (`MarcoApp`, navegación, rutas y pantallas):**
  - `web/src/lib/navegacion.ts` conserva `KPIs`, `Informes`, `Importar` y `Mis informes` junto con `Seguimiento en vivo`.
  - `web/src/lib/ui/MarcoApp.tsx` conserva `precargarDialogo()`.
  - `web/src/routes/_cliente/mis-viajes.tsx` y `web/src/routes/_monitoreo/viajes.$viajeId.tsx` conservan `ConversacionViaje`, `DialogoAvisoOperador`, `SeccionMapaDelViaje` y la carga de viaje solicitado.
  - `web/src/routeTree.gen.ts` registra `/importar`, `/informes`, `/kpis`, `/mis-informes` y `/seguimiento`.

## 2. Integridad de `feat/mapa-en-vivo` (`0021`/`0022`, `gps`, `seguimiento`)

- `git diff --name-only aedcca0..b507993` devuelve vacío en todos los archivos propios del mapa: `db/migrations/0021_mapa_en_vivo.sql`, `db/migrations/0022_gps_equipos.sql`, `api/src/gps/`, `api/src/cli/gps.rs`, `api/src/domain/{gps,eta,mapa}.rs`, `api/src/casos/mapa/`, `api/src/db/{mapa,ubicaciones}.rs`, `api/src/routes/{gps,mapa,ubicaciones}.rs`, `web/src/lib/ui/{MapaTracker,FichaUnidad}.tsx` y `web/src/routes/_monitoreo/seguimiento.tsx`.

## 3. Notas menores (no bloquean la unión)

1. **`feature_list.json` (L342):** `mapa-en-vivo` quedó con `"status": "spec_ready"` (tomado de `main`); actualizar a `"done"` al cerrar la feature (en su commit de cierre).
2. **`web/src/routes/_cliente/mis-viajes.tsx` (L231):** `<ConversacionViaje api={api} viajeId={viaje.id} />` quedó sin indentación tras el merge; formatear con `oxfmt` (`scripts/format`) antes de cerrar para que `./init.sh` pase `FORMAT_CMD`.

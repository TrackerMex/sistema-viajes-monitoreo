# Encargo: rutas y contrato OpenAPI (20, parte 2)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. **No dependes de la 18: puedes empezar en paralelo con la parte 1** sobre las firmas de `domain` y `db`. Puedes hacer commit de tus archivos (por nombre, nunca `-A`).

- **Publica el contrato OpenAPI** (`web/src/lib/api/{openapi.json,tipos.ts}` con `pnpm --dir web generar:api`) para destrabar a las partes 3 y 4.
- **Casos y rutas (`api/src/casos/mapa/{mod,seguimiento_vivo,viaje_mapa,ubicaciones}.rs`, `api/src/routes/{mapa,ubicaciones,mod,openapi}.rs`):**
  - `GET /api/v2/seguimiento-vivo`: sesión (`401 sin_sesion`), segundo factor en monitoreo (`403 doble_factor_requerido`), filtro por `Usuario.clientes` más RLS (`tracker_app`) para cliente, `Cache-Control: no-store`, última posición, traza, paradas, `eta`, `km_restantes`, `avance_pct`, `velocidad`, `detenido`.
  - `GET /api/v2/viajes/{id}/mapa`: mismas guardas, `404 no_encontrado` en viaje ajeno, e incluye el texto `"Falta georreferenciar esta ruta personalizada."` cuando falten coordenadas de origen o destino (`R5`).
  - `GET /api/v2/ubicaciones` y `PATCH /api/v2/ubicaciones/{id}`: solo monitoreo (`admin` o `monitorista`; cliente recibe `403 sin_permiso`), prioriza no verificados y valida latitud/longitud al guardar `punto` verificado (`R6`).
- **Enlace público (`api/src/routes/seguimiento_publico.rs`, de la 19):**
  - Completa los datos de mapa/ETA en `/s/{token}` respetando `mostrar_mapa` y ocultando operador si `mostrar_operador` es falso. (Si la 19 aún no está en la rama al empezar, publica primero las cuatro rutas nuevas y agrega esta extensión en cuanto la 19 se integre.)
- **Documentación:** actualiza `docs/api-v2.md` y la sección de ingesta GPS/retención en `docs/security.md`.

## Pruebas exigidas por requisito (TDD: roja primero)

- **R5** (`api/tests/mapa_en_vivo_rutas.rs::r5_seguimiento_vivo_y_viaje_mapa_aislamiento`): falla si devuelve `200` sin sesión o sin 2FA en monitoreo, si expone viaje ajeno a un cliente (debe dar `404 no_encontrado`), si omite `Cache-Control: no-store` o si omite `"Falta georreferenciar esta ruta personalizada."` sin coordenadas.
- **R6** (`api/tests/mapa_en_vivo_rutas.rs::r6_ubicaciones_solo_monitoreo_y_validacion_rangos`): falla si un rol cliente no recibe `403 sin_permiso` en `GET`/`PATCH /api/v2/ubicaciones`, si acepta lat/lng fuera de rango o si no marca `verificado = true`.

## Piezas reutilizables y trampas

- Reusa `UsuarioMonitoreo`, `UsuarioAdmin` y `UsuarioCliente` (`main:api/src/routes/auth.rs:89,93,97`), el struct `Usuario` con sus `clientes` (`main:api/src/domain/roles.rs:82-88`), `AppError` (`api/src/error.rs:86-93`) y el patrón de cabeceras `no-store` de `api/src/routes/viajes.rs`.
- **No colisiona con `GET /api/v2/seguimiento`:** esa ruta ya existe en `api/src/routes/mod.rs` (de la 5); las nuevas son `/api/v2/seguimiento-vivo` y `/api/v2/viajes/{id}/mapa`.

Informe: `progress/mapa-en-vivo/informe-2.md`.

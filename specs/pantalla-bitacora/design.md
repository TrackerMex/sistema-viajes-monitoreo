---
feature: "pantalla-bitacora"
status: draft        # draft | approved
tags: [harness, spec]
---

# Diseño — [[pantalla-bitacora]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Depende de `bitacora_eventos` definida en
> [[../migracion-escritura-monitoreo/design|migracion-escritura-monitoreo]] (id 13),
> de las convenciones de [[../migracion-lectura-viajes/design|migracion-lectura-viajes]]
> y de las piezas compartidas de `progress/pantallas-componentes.md`.

## Decisiones técnicas

- **API `GET /api/v2/bitacora` (R1–R4):**
  - `api/src/routes/bitacora.rs`: usa `UsuarioMonitoreo` (guarda de `admin` o `monitorista` con segundo factor; devuelve `403 sin_permiso` a roles cliente), `RawQuery` + `api/src/routes/parametros.rs` para validar parámetros con las mismas reglas de `migracion-lectura-viajes` R2, y anota el handler con `#[utoipa::path]` en `ApiDoc` regenerando `openapi.json` y `tipos.ts`.
  - `api/src/casos/bitacora/listar_bitacora.rs`: caso de uso en `application` que valida el rango de fechas en `domain` y delega en `api/src/db/eventos.rs`.
  - `api/src/db/eventos.rs`: reutiliza la transacción de solo lectura (`SET LOCAL TimeZone = 'America/Mexico_City'`, `SET LOCAL ROLE tracker_app`) de `db/sesion.rs`. Hace `LEFT JOIN clientes` (por `cliente_id`) para devolver `cliente_nombre`, aplica los filtros dinámicos parametrizados (con `COLLATE ci_ai LIKE '%' || $folio || '%' ESCAPE '\'` para `folio`, igual que `db/viajes.rs`), pagina por `LIMIT`/`OFFSET` y ordena por `instante DESC, id DESC`.
  - **Facetas de filtros (`incluir_facetas=true`):** en lugar de exigirle a `monitorista` acceso a rutas de `admin` (`migracion-administracion`, 14) para poblar los selectores de cliente, usuario y tipo, `GET /api/v2/bitacora?incluir_facetas=true` devuelve las listas distintas presentes en `bitacora_eventos` (acotadas a un límite razonable, p. ej. 500 por faceta).
- **Migración e índices (R14):**
  - `db/migrations/00XX_bitacora_global.sql` (numeración consecutiva tras `migracion-escritura-monitoreo`): índices compuestos `(instante DESC, id DESC)`, `(cliente_id, instante DESC, id DESC)`, `(actor_id, instante DESC, id DESC)` y `(accion, instante DESC, id DESC)` sobre `bitacora_eventos`, más índice de soporte para `folio`, documentados con `EXPLAIN` en `db/migrations/README.md`.
- **Web (`/_monitoreo/bitacora`) y reutilización (R5–R13, R15):**
  - `web/src/routes/_monitoreo.tsx`: agrega el destino «Bitácora» (`BookOpen`) en `MarcoApp`.
  - `web/src/routes/_monitoreo/bitacora.tsx`: ruta delgada con `validateSearch` para `desde`, `hasta`, `folio`, `cliente`, `usuario`, `tipo`, `pagina`. Reusa `EncabezadoPagina`, `Campo`, `Boton`, `EnlaceBoton`, `Aviso`, `Avatar` (`sistema-de-diseno`), `Esqueleto`, `Vacio`, `fechas.ts`, buscador ⌘K / Ctrl K y Playwright + axe (`pantalla-inicio`), y `Tabla` (`pantalla-despacho`).
  - Formateo seguro de `antes` / `despues`: una función pura en `web/src/lib/dominio/bitacora.ts` convierte los pares clave-valor JSON en texto legible en español (p. ej. `descarga_real: — → 12:30`), renderizado como texto React escapado (sin `dangerouslySetInnerHTML`).
- **Pruebas:**
  - Rust (`api/tests/bitacora_global.rs`): autorización (401, 403 cliente, 200 admin/monitorista), RLS sin filtro explícito, validación de parámetros 400, escape de `%`/`_`/`\` en `folio`, paginación sin duplicados y verificación OpenAPI.
  - Web (`web/src/routes/_monitoreo/bitacora.test.tsx`, `web/src/lib/dominio/bitacora.test.ts`): filtros sincronizados en URL, enlace a viaje, estados cargando/vacío/error, escape de texto, paginación.
  - E2E (`web/e2e/bitacora.spec.ts`): 1440 × 900 y 390 × 844 px, axe AA, sin desbordamiento horizontal, objetivos 44 × 44 px, capturas para C11.

## Huecos de API detectados

- `migracion-escritura-monitoreo` (13) define la lectura paginada de eventos **por viaje** (`GET /api/v2/viajes/{id}`), pero no una lectura global de todos los viajes. Esta feature (`pantalla-bitacora`, 24) agrega explícitamente `GET /api/v2/bitacora` y sus índices en PostgreSQL.

## Archivos afectados

- **application / db / routes (API):** `api/src/casos/bitacora/listar_bitacora.rs`, `api/src/db/eventos.rs`, `api/src/routes/{bitacora,mod,openapi}.rs`.
- **migraciones y pruebas API:** `db/migrations/00XX_bitacora_global.sql`, `db/migrations/README.md`, `api/tests/bitacora_global.rs`.
- **contrato:** `web/src/lib/api/{openapi.json,tipos.ts}`.
- **web:** `web/src/routes/_monitoreo.tsx`, `web/src/routes/_monitoreo/bitacora.tsx`, `web/src/lib/dominio/bitacora.ts`, `web/src/routes/_monitoreo/bitacora.test.tsx`, `web/src/lib/dominio/bitacora.test.ts`, `web/e2e/bitacora.spec.ts`.

## Alternativas descartadas

- **Reutilizar los endpoints de `migracion-administracion` (14) para poblar los filtros de cliente y usuario:** los endpoints de administración son exclusivos de `admin`, mientras que `monitorista` también usa `/bitacora`. Devolver `facetas` en `GET /api/v2/bitacora?incluir_facetas=true` funciona para ambos roles sin abrir rutas administrativas.
- **Renderizar `antes` y `despues` como JSON crudo:** difícil de leer para un usuario operativo (`docs/product.md` §1); formatearlos a pares legibles en `bitacora.ts` mantiene el lenguaje del dominio.
- **Usar `migracion-escritura-monitoreo` por cada viaje en el cliente:** inviable para consultar cientos de viajes en una sola tabla paginada.

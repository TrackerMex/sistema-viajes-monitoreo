---
feature: "migracion-notificaciones"
status: draft        # draft | approved
tags: [harness, spec]
---

# Diseño — [[migracion-notificaciones]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Toca las tres capas: `domain` (agrupación en lotes y cálculo de no leídos),
> `application` (casos de uso de detectar, listar y marcar lectura) e
> `infrastructure` (tarea periódica en Tokio, rutas Axum, consultas SQLx,
> configuración de convivencia/corte, migración RLS de `notificacion_lecturas`
> y componentes web en `MarcoDeUsuario`).

## Decisiones técnicas

### 1. Mecanismo de fase: convivencia (`solo_lectura`) vs. corte (R9)

- **Cómo sabe la app en qué fase está:**
  Actualmente `api/src/config.rs` no tiene bandera de modo solo lectura (`migracion-convivencia-lectura` aún está `pending`). Esta feature introduce en `Config` el campo `solo_lectura: bool`, leído de la variable de entorno **obligatoria** `TRACKER_SOLO_LECTURA` (acepta `true`/`false`/`1`/`0`). No tiene valor por defecto: sin ella la API no arranca, igual que con `CLERK_ISSUER` (R5 de `migracion-auth-roles`). Así, un olvido en el despliegue de producción no activa escrituras durante la convivencia. En desarrollo y pruebas la fija `.cargo/config.toml` en `false` (decisión del leader en la revisión).
  - **En convivencia (`migracion-convivencia-lectura`):** el despliegue de producción en Dokploy fija `TRACKER_SOLO_LECTURA=true`. La tarea periódica de detección no se inicia y los `POST` de marcado responden **503 `solo_lectura`** (alineado con el criterio de `migracion-convivencia-lectura`: «Las rutas que escriben responden 503 con mensaje claro»).
  - **En `migracion-corte` (dependencia explícita):** tras la importación final desde MariaDB y el cambio de fuente de escritura, se cambia `TRACKER_SOLO_LECTURA=false` (o se retira la variable) para activar en un solo corte tanto la detección periódica como las escrituras de `notificacion_lecturas`.
  - **Orden de evaluación:** en los `POST .../marcar-*`, el extractor `UsuarioMonitoreo` corre primero (401 `sin_sesion`, 403 `sin_acceso`, 403 `doble_factor_requerido`, 403 `sin_permiso` para clientes) y después el handler verifica `state.solo_lectura` antes de validar cuerpo o abrir transacción de escritura, devolviendo `AppError::SoloLectura` (503 `solo_lectura`).

### 2. Detección fuera del `GET`: tarea periódica en Tokio (R1, R2, R3)

- **Por qué no en `GET`:**
  `GET /api/v2/notificaciones/planificaciones` es consumido por TanStack Query, que realiza prefetch, reintentos automáticos y refrescos al recuperar el foco de la ventana. Ejecutar escrituras o bloqueos en un `GET` viola la semántica HTTP y genera contención innecesaria. Por ello, `GET` pasa a ser una lectura pura (`SELECT` dentro de `TransaccionDeUsuario`), sin efectos secundarios.
- **Por qué una tarea periódica en Tokio y no en la escritura del viaje (`migracion-portal-cliente`):**
  1. `migracion-portal-cliente` (feature 15) e `migracion-importar-informes` (feature 16, carga por Excel) aún no existen y representan múltiples orígenes de viajes.
  2. Desacoplar la detección mantiene la regla del diseño original: un fallo al agrupar notificaciones nunca debe bloquear ni retrasar el alta de un viaje.
  3. En `main.rs`, al arrancar el servidor con `!config.solo_lectura`, se lanza una tarea con `tokio::spawn` que cada 30 segundos llama a `casos::notificaciones::detectar_planificaciones(&pool, ahora)` (usando el `PgPool` de conexión, fuera de `TransaccionDeUsuario`, igual que `acceso_por_clerk` en `db/sesion.rs`).
- **Serialización e idempotencia (R2):**
  La transacción de detección toma `SELECT pg_try_advisory_xact_lock($1)` con una constante fija de 64 bits propia del detector. Al usar `_xact_lock`, el bloqueo se libera automáticamente al hacer `commit()` o `rollback()`, protegiendo incluso si hay múltiples réplicas de la API. `notificacion_viajes` tiene `PRIMARY KEY (viaje_id)` y el anti-join excluye viajes ya notificados: un viaje nunca se cuenta dos veces.
- **Tolerancia a fallos (R3):**
  Si una pasada devuelve error de base de datos, el bucle de Tokio lo registra con `tracing::warn!` y espera al siguiente intervalo sin abortar la tarea ni afectar al servidor HTTP.

### 3. Reglas puras en `domain/notificaciones.rs` (R1, R4, R8)

- Siguiendo `docs/architecture.md`, la lógica pura vive sin `sqlx` ni `axum`:
  - `agrupar_candidatos(viajes, ahora)`: recibe los viajes candidatos, calcula `registrado_at = min(created_at, ahora)`, extrae `lote_fecha` en `America/Mexico_City` y agrupa por `(cliente_id, creador_usuario_id, lote_fecha)` calculando `desde`, `hasta`, `ultimo_viaje_id`, `registrado_at` y `viaje_ids`.
  - `calcular_viajes_nuevos(total_viajes, viajes_leidos)`: `total_viajes.saturating_sub(viajes_leidos).max(0)`.
- **Reloj inyectado para pruebas (R1, R4, R12):**
  Los casos de uso `detectar_planificaciones`, `listar_planificaciones` y `marcar_lectura` reciben el instante `ahora` (o un proveedor de reloj en `AppState`) para poder probar la ventana de 14 días y la paridad exacta con `FECHA_ANCLA` (`2026-12-11 12:00:00 -06:00`).

### 4. Rutas HTTP y contrato JSON en `/api/v2` (R4–R10, R12)

- Se agregan las rutas en `api/src/routes/notificaciones.rs` bajo `/api/v2/notificaciones/planificaciones`, todas exigiendo `UsuarioMonitoreo`:
  - `GET /api/v2/notificaciones/planificaciones` → solo lectura; devuelve `{ "notificaciones": [...], "no_leidas": i64, "solo_lectura": bool }` con `Cache-Control: no-store`.
  - `POST /api/v2/notificaciones/planificaciones/marcar-leida` → cuerpo `{ "id": i64 }`.
  - `POST /api/v2/notificaciones/planificaciones/marcar-leidas` → cuerpo `{ "ids": Vec<i64> }`.
  - `POST /api/v2/notificaciones/planificaciones/marcar-todas` → cuerpo vacío o `{}`.
- **`AppError`:** suma `AppError::Invalido` (400 `invalido`) y `AppError::SoloLectura` (503 `solo_lectura`).
- **Formato de fecha:** `registrado_at` en `America/Mexico_City` (`-06:00`); `lote_fecha`, `fecha_viaje_desde` y `fecha_viaje_hasta` como `YYYY-MM-DD`.

### 5. Migración SQL para RLS de `notificacion_lecturas` (R11)

- Nueva migración `db/migrations/0005_notificaciones_lecturas_rls.sql`:
  - `GRANT INSERT, UPDATE ON notificacion_lecturas TO tracker_app;`
  - `CREATE POLICY escritura_tracker_app ON notificacion_lecturas FOR INSERT TO tracker_app WITH CHECK (usuario_id = (SELECT tracker_usuario_actual()) AND (SELECT tracker_es_monitoreo()));`
  - `CREATE POLICY actualizacion_tracker_app ON notificacion_lecturas FOR UPDATE TO tracker_app USING (usuario_id = (SELECT tracker_usuario_actual()) AND (SELECT tracker_es_monitoreo())) WITH CHECK (usuario_id = (SELECT tracker_usuario_actual()) AND (SELECT tracker_es_monitoreo()));`

### 6. Zona horaria `America/Mexico_City` en Rust

- El implementer revisará `Cargo.lock` primero para reusar crates ya presentes o usar `AT TIME ZONE 'America/Mexico_City'` en SQL para `lote_fecha` y conversión explícita sin añadir licencias no aprobadas en `api/deny.toml`.

### 7. Interfaz web en `MarcoDeUsuario` (R13–R16)

- **Integración:** `web/src/routes/_monitoreo.tsx` pasa `<CampanaNotificaciones />` a `MarcoDeUsuario` (`web/src/lib/auth/marco.tsx`), solo en el layout de monitoreo.
- **Estado y polling (R16):**
  - Hook `useNotificacionesPlanificacion()` con TanStack Query (`refetchInterval: 30_000`, `refetchIntervalInBackground: false`, `refetchOnWindowFocus: true`).
  - Compara `viajes_nuevos` contra un `Map<number, number>` en `useRef` para disparar toast discreto y, si `document.visibilityState === "hidden"` y `Notification.permission === "granted"`, aviso de escritorio.
  - Cuando `solo_lectura === true`, muestra el aviso de modo solo lectura en el panel, deshabilita «Marcar todas» y al hacer clic en un lote navega a `/despacho` sin llamar a `marcar-leida` (R14, R15).
- **Accesibilidad y estados (`docs/visual-direction.md` §6, R13–R14):**
  - Botón de al menos 44×44 px (`min-h-11 min-w-11`), cierre por `Escape` y clic fuera devolviendo el foco, `aria-busy="true"` en carga, `min-w-0` para truncar nombres largos, y botón «Reintentar» en error conservando lotes previos.

## Archivos afectados

- **Migración (infrastructure):**
  - `db/migrations/0005_notificaciones_lecturas_rls.sql` — `GRANT INSERT, UPDATE` y políticas RLS en `notificacion_lecturas` (R11).
  - `db/migrations/README.md` — documentar migración `0005`.
- **API (`api/src/` por capa):**
  - domain: `api/src/domain/notificaciones.rs` y `api/src/domain/mod.rs` (R1, R4, R8).
  - application: `api/src/casos/notificaciones/mod.rs`, `detectar_planificaciones.rs`, `listar_planificaciones.rs`, `marcar_lectura.rs` (R1–R9).
  - infrastructure:
    - `api/src/db/notificaciones.rs` y `api/src/db/mod.rs` (R1–R8).
    - `api/src/routes/notificaciones.rs` y `api/src/routes/mod.rs` (R4–R10).
    - `api/src/config.rs` (`TRACKER_SOLO_LECTURA`, R9), `api/src/error.rs` (`Invalido`, `SoloLectura`), `api/src/main.rs` (tarea periódica en Tokio cuando `!config.solo_lectura`, R1, R3, R9).
- **Pruebas API (`api/tests/`):**
  - `api/tests/notificaciones_planificaciones.rs` — R1–R11 (detección, concurrencia, no doble conteo, pureza del GET, convivencia `solo_lectura`, ventana 14 días, límite 30, reapertura, roles, RLS).
  - `api/tests/notificaciones_paridad.rs` — R12 (paridad contra fixtures PHP con `FECHA_ANCLA`).
- **Web (`web/src/`):**
  - `web/src/lib/notificaciones/api.ts`, `useNotificaciones.ts`, `CampanaNotificaciones.tsx`, `CampanaNotificaciones.test.tsx` (R13–R16).
  - `web/src/lib/auth/marco.tsx` y `web/src/routes/_monitoreo.tsx` (R13).
- **Configuración y documentación:**
  - `.env.example`, `docs/conventions.md` (`TRACKER_SOLO_LECTURA`, códigos `invalido` y `solo_lectura`) y `docs/security.md` (entradas nuevas).

## Alternativas descartadas

- **Detección dentro de `GET /api/v2/notificaciones/planificaciones`:** descartada porque TanStack Query ejecuta `GET` en prefetch, reintentos y foco de ventana, generando escrituras y bloqueos inesperados en una ruta de lectura.
- **Detección en el handler de creación de viajes (`migracion-portal-cliente`):** descartada porque esa feature y la carga por Excel (`migracion-importar-informes`) aún no existen y acoplarían el alta de viajes al agrupamiento de notificaciones.
- **Permitir marcas de lectura en `notificacion_lecturas` antes de `migracion-corte`:** descartada porque el importador copia `notificacion_lecturas` desde MariaDB hasta el corte y sobrescribiría o colisionaría con escrituras locales en PostgreSQL.
- **Triggers en `viajes`:** descartado por el mismo motivo de convivencia y acoplamiento.
- **Modal emergente bloqueante / SSE:** descartados por `docs/visual-direction.md` (centro de control tranquilo) y porque SSE llega en `motor-reglas` (feature 18).

---
feature: "migracion-notificaciones"
status: approved        # draft | approved
tags: [harness, spec]
---

# Diseño — [[migracion-notificaciones]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.
> Toca las tres capas: `domain` (agrupación en lotes y cálculo de no leídos),
> `application` (casos de uso de detectar, listar y marcar lectura) e
> `infrastructure` (tarea periódica en Tokio, rutas Axum, consultas SQLx,
> lectura de la fase de `migracion-convivencia-lectura`, migración RLS de `notificacion_lecturas`
> y componentes web en `MarcoDeUsuario`).

## Decisiones técnicas

### 1. Mecanismo de fase: convivencia (`solo_lectura`) vs. corte (R9)

- **Cómo sabe la app en qué fase está:** por la capacidad de escritura nativa guardada en la base, común con `migracion-administracion` ([[../../docs/stack|stack]] §6.2 «Fase de escritura», decisión del leader en la revisión). Se instala apagada; solo el rol de despliegue la enciende en `migracion-corte`. La capacidad (migración apagada, lectura en la base en cada petición y en cada pasada, sin copia en memoria ni en `config`, guarda común y `AppError::SoloLectura` con 503 `solo_lectura`) la crea la 11 (dueña, `progress/orden-api.md`); esta feature la reutiliza y es su dependencia. Enmienda técnica del 2026-12-16 (revisión cruzada API).
  - **Cómo se usa (11 §6):** en cada `POST .../marcar-*`, el extractor `EscrituraNativa` de la 11 va después de `UsuarioMonitoreo` y antes del cuerpo, con el mensaje propio de R9 (excepción aprobada); dentro de la transacción de escritura, `db::fase::confirmar_escritura` toma el lado compartido del bloqueo de fase y relee la capacidad antes de confirmar. Cada pasada del detector hace lo mismo en su transacción. `solo_lectura` del `GET` sale de `db::fase` (la misma lectura que `GET /api/v2/fase`). Enmienda técnica del 2026-12-16.
  - **En convivencia (apagada):** la tarea periódica de detección no corre y los `POST` de marcado responden **503 `solo_lectura`**, alineado con el criterio de `migracion-convivencia-lectura`: «Las rutas que escriben responden 503 con mensaje claro».
  - **Tras `migracion-corte` (encendida):** se activan juntas la detección periódica y las escrituras de `notificacion_lecturas`. El importador se niega a correr con la capacidad encendida (código 5, R13 de la 11; Enmienda técnica del 2026-12-16).
  - **Orden de evaluación:** en los `POST .../marcar-*`, el extractor `UsuarioMonitoreo` corre primero (401 `sin_sesion`, 403 `sin_acceso`, 403 `doble_factor_requerido`, 403 `sin_permiso` para clientes) y después el handler verifica `la capacidad de escritura nativa` antes de validar cuerpo o abrir transacción de escritura, devolviendo `AppError::SoloLectura` (503 `solo_lectura`).

### 2. Detección fuera del `GET`: tarea periódica en Tokio (R1, R2, R3)

- **Por qué no en `GET`:**
  `GET /api/v2/notificaciones/planificaciones` es consumido por TanStack Query, que realiza prefetch, reintentos automáticos y refrescos al recuperar el foco de la ventana. Ejecutar escrituras o bloqueos en un `GET` viola la semántica HTTP y genera contención innecesaria. Por ello, `GET` pasa a ser una lectura pura (`SELECT` dentro de `TransaccionDeUsuario`), sin efectos secundarios.
- **Por qué una tarea periódica en Tokio y no en la escritura del viaje (`migracion-portal-cliente`):**
  1. `migracion-portal-cliente` (feature 15) e `migracion-importar-informes` (feature 16, carga por Excel) aún no existen y representan múltiples orígenes de viajes.
  2. Desacoplar la detección mantiene la regla del diseño original: un fallo al agrupar notificaciones nunca debe bloquear ni retrasar el alta de un viaje.
  3. En `main.rs`, al arrancar el servidor, se lanza una tarea con `tokio::spawn` que cada 30 segundos llama a `casos::notificaciones::detectar_planificaciones(&pool, ahora)` (usando el `PgPool` de conexión, fuera de `TransaccionDeUsuario`, igual que `acceso_por_clerk` en `db/sesion.rs`; en producción ese pool actúa como `tracker_servicio`, R25 de la 11, que no hereda `tracker_app`: Enmienda técnica del 2026-12-16); cada pasada comprueba la capacidad en la base con el bloqueo de fase de la 11 y omite si está apagada o no se puede leer, y la referencia se verifica o inicializa tras la carga final conservando la importada. Enmienda técnica del 2026-12-16 (revisión cruzada API).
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
- **`AppError`:** usa `Invalido` (400 `datos_invalidos`) y `SoloLecturaNotificaciones` (503 `solo_lectura` con el mensaje de R9), que ya existen en `api/src/error.rs`. No agrega variantes (enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16).
- **Formato de fecha:** `registrado_at` en `America/Mexico_City` (`-06:00`); `lote_fecha`, `fecha_viaje_desde` y `fecha_viaje_hasta` como `YYYY-MM-DD`.

### 5. Migración SQL para RLS de `notificacion_lecturas` (R11)

- Migración de esta feature (`notificacion_lecturas_rls`). Enmienda técnica del 2026-12-16 (revisión cruzada API): sin número fijo (`progress/orden-api.md`, «Migraciones»).
  - `GRANT INSERT, UPDATE ON notificacion_lecturas TO tracker_app;`
  - `CREATE POLICY escritura_tracker_app ON notificacion_lecturas FOR INSERT TO tracker_app WITH CHECK (usuario_id = (SELECT tracker_usuario_actual()) AND (SELECT tracker_es_monitoreo()));`
  - `CREATE POLICY actualizacion_tracker_app ON notificacion_lecturas FOR UPDATE TO tracker_app USING (usuario_id = (SELECT tracker_usuario_actual()) AND (SELECT tracker_es_monitoreo())) WITH CHECK (usuario_id = (SELECT tracker_usuario_actual()) AND (SELECT tracker_es_monitoreo()));`
  - El detector escribe sus tablas con operaciones internas acotadas bajo la autorización de servicio de la 11 (dueña de roles). Enmienda técnica del 2026-12-16 (revisión cruzada API). Concretamente: una función `SECURITY DEFINER` de la migración de esta feature hace la pasada (o sus escrituras en `notificaciones`, `notificacion_viajes` y `notificaciones_estado`), con `EXECUTE` solo para `tracker_servicio`; la prueba comprueba que el mismo `INSERT`/`UPDATE` directo sin sesión, como `tracker_servicio`, da `42501` en esas tablas importadas. Enmienda técnica del 2026-12-16.

### 6. Zona horaria `America/Mexico_City` en Rust

- El implementer revisará `Cargo.lock` primero para reusar crates ya presentes o usar `AT TIME ZONE 'America/Mexico_City'` en SQL para `lote_fecha` y conversión explícita sin añadir licencias no aprobadas en `api/deny.toml`.

### 7. Interfaz web en `MarcoDeUsuario` (R13–R16)

- **Integración:** `web/src/routes/_monitoreo.tsx` pasa `<CampanaNotificaciones />` a `MarcoDeUsuario` (`web/src/lib/auth/marco.tsx`), solo en el layout de monitoreo.
- **Estado y polling (R16 hasta SSE):**
  - Hook `useNotificacionesPlanificacion()` con TanStack Query (`refetchInterval: 30_000`, `refetchIntervalInBackground: false`, `refetchOnWindowFocus: true`). Enmienda técnica del 2026-12-16 (revisión cruzada API): con la pestaña oculta, el sondeo solo sigue si el permiso de avisos de escritorio está concedido; al migrar a SSE (18, dueña) se quita el sondeo.
  - Compara `viajes_nuevos` contra un `Map<number, number>` en `useRef` para disparar toast discreto y, si `document.visibilityState === "hidden"` y `Notification.permission === "granted"`, aviso de escritorio.
  - Cuando `solo_lectura === true`, muestra el aviso de modo solo lectura en el panel, deshabilita «Marcar todas» y al hacer clic en un lote navega a `/despacho` sin llamar a `marcar-leida` (R14, R15).
- **Accesibilidad y estados (`docs/visual-direction.md` §6, R13–R14):**
  - Botón de al menos 44×44 px (`min-h-11 min-w-11`), cierre por `Escape` y clic fuera devolviendo el foco, `aria-busy="true"` en carga, `min-w-0` para truncar nombres largos, y botón «Reintentar» en error conservando lotes previos.

## Archivos afectados

- **Migración (infrastructure):**
  - la migración de esta feature (el número se asigna al implementar; `0005` es de `migracion-lectura-viajes`) — `GRANT INSERT, UPDATE` y políticas RLS en `notificacion_lecturas` (R11) y la función del detector para `tracker_servicio`. Enmienda técnica del 2026-12-16.
  - `db/migrations/README.md` — documentar la migración de esta feature.
- **API (`api/src/` por capa):**
  - domain: `api/src/domain/notificaciones.rs` y `api/src/domain/mod.rs` (R1, R4, R8).
  - application: `api/src/casos/notificaciones/mod.rs`, `detectar_planificaciones.rs`, `listar_planificaciones.rs`, `marcar_lectura.rs` (R1–R9).
  - infrastructure:
    - `api/src/db/notificaciones.rs` y `api/src/db/mod.rs` (R1–R8).
    - `api/src/routes/notificaciones.rs` y `api/src/routes/mod.rs` (R4–R10).
    - la capacidad de escritura nativa (R9; dueña 11, `progress/orden-api.md`), `api/src/error.rs` (`Invalido`; `SoloLectura` la crea la 11), `api/src/main.rs` (tarea periódica en Tokio con comprobación de capacidad por pasada, R1, R3, R9). Enmienda técnica del 2026-12-16 (revisión cruzada API).
- **Pruebas API (`api/tests/`):**
  - `api/tests/notificaciones_planificaciones.rs` — R1–R11 (detección, concurrencia, no doble conteo, pureza del GET, convivencia `solo_lectura`, ventana 14 días, límite 30, reapertura, roles, RLS).
  - `api/tests/notificaciones_paridad.rs` — R12 (paridad contra fixtures PHP con `FECHA_ANCLA`).
- **Web (`web/src/`):**
  - `web/src/lib/api/notificaciones.ts` (consulta, marcado y sondeo) y `web/src/lib/ui/CampanaNotificaciones.tsx` con sus pruebas (R13–R16). `sistema-de-diseno` ya existe, así que los componentes van en `web/src/lib/ui/` con su acabado definitivo (enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16).
  - `web/src/lib/ui/MarcoApp.tsx`: un espacio para la campana en la barra superior. `Confirmaciones` pasa a envolver también al marco para que la campana pueda mostrar avisos.
  - `web/src/lib/auth/marco.tsx` y `web/src/routes/_monitoreo.tsx` (R13).
- **Configuración y documentación:**
  - `docs/api-v2.md` (rutas nuevas) y `docs/security.md` (entradas nuevas).

## Alternativas descartadas

- **Detección dentro de `GET /api/v2/notificaciones/planificaciones`:** descartada porque TanStack Query ejecuta `GET` en prefetch, reintentos y foco de ventana, generando escrituras y bloqueos inesperados en una ruta de lectura.
- **Detección en el handler de creación de viajes (`migracion-portal-cliente`):** descartada porque esa feature y la carga por Excel (`migracion-importar-informes`) aún no existen y acoplarían el alta de viajes al agrupamiento de notificaciones.
- **Permitir marcas de lectura en `notificacion_lecturas` antes de `migracion-corte`:** descartada porque el importador copia `notificacion_lecturas` desde MariaDB hasta el corte y sobrescribiría o colisionaría con escrituras locales en PostgreSQL.
- **Triggers en `viajes`:** descartado por el mismo motivo de convivencia y acoplamiento.
- **Modal emergente bloqueante / SSE:** descartados por `docs/visual-direction.md` (centro de control tranquilo) y porque SSE llega en `motor-reglas` (feature 18, dueña del SSE). Enmienda técnica del 2026-12-16 (revisión cruzada API).

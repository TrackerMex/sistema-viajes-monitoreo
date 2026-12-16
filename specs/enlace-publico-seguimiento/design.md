---
feature: "enlace-publico-seguimiento"
status: draft        # draft | approved
tags: [harness, spec]
---

# Diseño — [[enlace-publico-seguimiento]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto
> (`routes` → `casos` → `domain`, `casos` → `db`; `domain` sin `sqlx` ni `axum`).
> Fuentes: [[../../docs/product|product]] (§4 T5, §5 y §6 con las decisiones del
> humano del 2026-12-15), [[../../docs/visual-direction|visual-direction]] y
> [[../../docs/DISENO|DISENO]] (diálogo, interruptor, casilla, toast, programado
> vs. real, mapa y leyenda), las capturas `08-compartir-seguimiento.webp` y
> `15-enlace-publico.webp`, el prototipo (`share()`, `publicTrip()` y `keepLink()`
> en `app.js`), [[../../docs/stack|stack]] §6.2 (estrategia y fase de escritura),
> [[../migracion-convivencia-lectura/requirements|migracion-convivencia-lectura]] (id 11, dueño de la capacidad de escritura nativa),
> [[../migracion-escritura-monitoreo/design|migracion-escritura-monitoreo]] (id 13, dueño de `bitacora_eventos` y recibos),
> [[../../docs/security|security]] (superficie pública), [[../migracion-auth-roles/requirements|migracion-auth-roles]] (extractor
> y guardas), [[../migracion-lectura-viajes/design|migracion-lectura-viajes]]
> (visibilidad, retraso, cliente tipado), `progress/orden-api.md` y `progress/pantallas-componentes.md`
> (reparto con las pantallas 7–10 y con 18/23).

## Fase: escritura nativa y por qué el corte no la bloquea

`docs/stack.md` §6.2 dice que las tablas nuevas (`bitacora_eventos`, reglas,
**enlaces**, `posiciones_gps`) viven solo en PostgreSQL desde que se crean, y que
el importador nunca las toca. Se reutiliza la capacidad de escritura nativa y
`AppError::SoloLectura` creadas por `migracion-convivencia-lectura` (id 11, dueño):

- Capacidad apagada (convivencia): `POST`, `PATCH` y `DELETE` del enlace responden
  503 `solo_lectura` con mensaje claro, **después** del extractor y las guardas
  (401/403 antes que 503, como en notificaciones). No hay conflicto con el
  importador: MariaDB no conoce los enlaces.
- Capacidad encendida (tras el corte): crear, actualizar y revocar funcionan; el
  importador se niega a correr con la capacidad encendida.
- La vista pública (`GET /api/v2/s/{token}` y `s.$token.tsx`) es lectura: funciona
  siempre, sin sesión y sin mirar la capacidad.

## Decisiones técnicas

- **Rutas y capas (R1–R10):** `api/src/routes/seguimiento_publico.rs` (handlers +
  DTOs serde con utoipa) → `api/src/casos/enlaces/{crear_enlace, ver_enlace,
  actualizar_enlace, revocar_enlace, ver_publico}.rs` → `api/src/domain/enlaces.rs`
  (reglas puras: vigencia a `vence_el`, qué campos deja ver cada permiso) →
  `api/src/db/enlaces.rs` (SQLx). Rutas con sesión bajo `/api/v2/viajes/{id}/enlaces` (`POST` crea, `GET` devuelve
  el activo o 404, `PATCH` actualiza, `DELETE` revoca) con extractor `Usuario` y guardas de monitoreo
  más filtro de cliente para `cliente_editor` (404 ajeno, RLS de segunda barrera);
  `cliente_lector` recibe 403 `sin_permiso`. Ruta pública `GET /api/v2/s/{token}`
  sin extractor ni guarda, fuera de la transacción de usuario (como `salud`).
  `s.$token.tsx` la consume sin sesión y nunca envía el Bearer. Sirve a R1–R9 y R18.
- **Token, custodia e idempotencia (R1, R8):** 32 bytes del generador del sistema (`getrandom`,
  ya en el árbol vía otras dependencias), URL en base64url sin relleno (43
  caracteres). En base: `token_hash` (sha256 hex, `UNIQUE`, para buscar en una sola
  consulta con la misma respuesta 404 siempre) y `token` (para reconstruir la URL
  al reabrir el diálogo). Ambas columnas solo las lee `tracker_app`; nunca salen
  en trazas, reportes ni en la bitácora (el evento usa el esquema de `bitacora_eventos` de la 13 y guarda permisos y vigencia, nunca el
  token ni la URL). `POST /api/v2/viajes/{id}/enlaces` exige `Idempotency-Key` UUID con los recibos de la 13: un reintento tras pérdida de respuesta devuelve el mismo enlace sin rotar el token (una rotación deliberada usa otra clave; la misma clave con otra huella da 409 y nunca recupera un token revocado). Vigencia a `vence_el = creado_en + 24h/7d/30d`; revocar pone `revocado_en` sin borrar la fila (auditoría). Al enviar un viaje a papelera en la 13 se revoca su enlace activo en la misma transacción (R19, decisión del 2026-12-16); al restaurar no revive: se crea uno nuevo. Sirve a R1, R4, R8, R12 y R19.
- **Permisos y visibilidad (R5, R7, R10):** `domain/enlaces.rs` decide qué sale por
  permiso; la ruta pública arma el DTO con `GET /api/v2/viajes/{id}` más tramos
  (mismos fragmentos de visibilidad de `db/viajes.rs` de lectura) y recorta: sin
  `mostrar_horarios` no hay programados ni reales; sin `mostrar_operador` no hay
  nombre del operador; placas, teléfonos, equipos, `operador_monitoreo`, correos,
  incidencias internas e IDs internos no salen nunca. El viaje en papelera o sin
  tramos visibles responde 404 igual que un token malo. Sirve a R5, R7 y R10.
- **Límite público (R9):** ventana deslizante en memoria por IP (120/min) en
  `GET /api/v2/s/{token}`; pasado el límite, 429 `limite` con `Retry-After: 60` y
  mensaje «Espera un minuto y vuelve a intentarlo.» Sin crate nuevo (ver
  descartadas). Las lecturas anónimas no tocan la bitácora. Sirve a R9.
- **Sin índice ni rastro (R9):** `X-Robots-Tag: noindex, nofollow` en la API pública
  y `<meta name="robots" content="noindex, nofollow">` en `s.$token.tsx`; la ruta
  no entra al mapa del sitio ni a ningún listado. Sirve a R9.
- **Interino sin mapa (R7, R10):** la vista pública reusa `estados.ts`, `viajes.ts`
  (diferencia en minutos) y el `Vacio` de la 7, y el compuesto «Programado vs.
  real» de `pantalla-detalle-viaje` (9, ya implementado antes que esta feature). Muestra Cita en lugar de ETA y el
  `Vacio` «El mapa en vivo todavía no está disponible.» donde irá el mapa. Con
  `mapa-en-vivo` (20): mapa con leyenda siempre visible + lista equivalente y ETA
  por viaje cuando `mostrar_mapa` está activo; sin el permiso, la sección no se
  dibuja. Sirve a R7 y R10.
- **Diálogo y componentes (R11–R14):** `DialogoCompartir` sobre el `Dialogo` de la
  7 (título obligatorio, `Esc` con foco devuelto); `Campo` selección de la 6 para
  la vigencia; `Interruptor` nuevo sobre el `switch` de Base UI (lo reusa la 18);
  `Casilla` y `Toast` reusados de `migracion-escritura-monitoreo` (13), que se
  implementa antes; `ChipEstado`, `EnlaceBoton` y `Aviso` de la 6. «Copiar» usa el
  portapapeles con alternativa de selección manual (R12). Sin destinatarios ni
  envío: diferencia intencional contra el prototipo, que simula envío de demo.
  Cualquier pantalla huésped (detalle 9, Mis viajes 10, ficha de unidad de la 20)
  solo coloca el botón «Compartir seguimiento» y pasa el viaje (R14). Sirve a
  R11–R14.
- **Estados y verificación (R15–R17):** `Esqueleto` y `Vacio` de la 7; errores con
  «Reintentar» junto a donde ocurrieron (`role="alert"`), nunca solo toast.
  Playwright con la infraestructura de la 7 (regla de `pantallas-componentes.md`):
  estructura contra las dos capturas, axe AA, sin desbordamiento, 44 × 44;
  capturas como artefacto. Sirve a R15–R17.
- **Errores y seguridad (para `docs/security.md`):** se reusan `NoEncontrado`
  (404, mismo cuerpo para inexistente/revocado/vencido/ajeno), `Invalido` (400 con
  parámetro y regla), `SinPermiso` (403 `cliente_lector`), `Limite` (429) y
  `SoloLectura` (503). Nada de SQL armado; `q` no existe aquí; el token viaja solo
  en la ruta, nunca en trazas. Filas nuevas en «Entradas externas»: las cuatro
  rutas con sesión (validación + autorización por rol y cliente) y la pública
  (formato, vencimiento, revocación, límite, `noindex`, sin bitácora de lecturas).
  Ninguna variable de entorno nueva. Sirve a C8.

## Huecos de API

- **H1 — Mapa, posiciones y ETA:** la vista pública con `mostrar_mapa` muestra el
  `Vacio` hasta `mapa-en-vivo` (20). Propuesta: esa feature rellena la sección
  (mapa + leyenda + ETA) sin cambiar este contrato.
- **H2 — `%` de avance y velocidad:** solo existen con posiciones GPS. Propuesta:
  `mapa-en-vivo` (20); la vista pública no los inventa.

## Archivos afectados

- **Migración:** migración de esta feature en `db/migrations/` (nuevo, `infrastructure`):
  tabla `enlaces` (`viaje_id` bigint sin FK física hacia `viajes` — siguiendo `migracion-escritura-monitoreo` 13 §5 y `mensajes-viaje` 23 para no bloquear recargas del importador en ensayos; se valida en transacción y la FK física se aplaza a `migracion-limpieza`, `token_hash` único, `token`, permisos,
  `vence_el`, `creado_por`, `creado_en`, `revocado_en`), índice en `viaje_id`,
  índices parciales de activos, RLS (`tracker_app` con filtro de cliente para
  roles cliente; la ruta pública lee por huella fuera de la transacción de
  usuario). Reusa la capacidad de escritura nativa de la 11 y `bitacora_eventos`/recibos de la 13.
- **API (`domain` → `application` → `infrastructure`):**
  `api/src/domain/enlaces.rs` (vigencias, recorte por permiso), `api/src/casos/enlaces/*.rs`
  (cinco casos, uno por archivo), `api/src/db/enlaces.rs` (consultas por huella y
  por viaje + cliente), `api/src/routes/seguimiento_publico.rs` (cuatro rutas con
  sesión + una pública, DTOs + utoipa), `api/src/routes/mod.rs` y `api/src/error.rs`
  (reusa `SoloLectura` de la 11 y `NoEncontrado`, `Invalido`, `SinPermiso`, `Conflicto`).
- **Pruebas API:** `api/tests/enlaces_{acceso,validacion,publico,limite,fase}.rs`
  (aislamiento por cliente, 404 sin oráculo, vencidos, revocados, 429, 503).
- **Web:** `web/src/routes/s.$token.tsx` (nueva, `PantallaDePaso`, sin sesión,
  `noindex`), `web/src/lib/ui/DialogoCompartir.tsx` (+ prueba y gancho
  `useEnlaceDeViaje`), `web/src/lib/ui/Interruptor.tsx` (+ prueba; `Casilla` y
  `Toast` reusados de la 13), `web/src/lib/ui/shadcn/switch.tsx` (CLI fijado,
  adaptado; `checkbox` y `toast` los agrega la 13),
  `web/e2e/enlace-publico.spec.ts` (estructura + axe, artefactos
  1440/390).
- **Docs:** `docs/security.md` (filas de las cinco rutas), `docs/api-v2.md`
  (contrato del enlace), `docs/conventions.md` si hay código de error nuevo;
  `AGENTS.md` §9.4 lo edita el leader si hay comando nuevo.

## Alternativas descartadas

- **Solo hash del token (sin guardar el valor):** impide mostrar «Copiar» al
  reabrir el diálogo. Se guardan huella y valor con acceso restringido y sin
  trazas.
- **Varios enlaces activos por viaje:** complica la revocación y el diálogo (¿cuál
  se comparte?). Uno activo por viaje: crear reemplaza, guardar actualiza,
  desactivar revoca.
- **Enviar el enlace por correo o SMS desde la app:** ningún origen lo pide;
  `product.md` habla de compartir el enlace, no de enviarlo. La app no envía nada.
- **Sección de destinatarios del prototipo:** simula un envío de demo. Fuera.
- **Crate de límite (`tower_governor` u otro):** dependencia nueva con aprobación
  de stack para un contador simple. Ventana en memoria por IP, sin crate.
- **Mapa gris o ETA inventada mientras llega el 20:** prohibido por
  `product.md` §7. `Vacio` + Cita, sin promesas.
- **Bitácora de lecturas anónimas:** registrar quién abre un enlace anónimo crea
  datos personales sin base. No se registra.

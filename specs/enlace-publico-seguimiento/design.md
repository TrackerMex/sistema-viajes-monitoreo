---
feature: "enlace-publico-seguimiento"
status: approved        # draft | approved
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
  `cliente_lector` recibe 403 `sin_permiso`. La API devuelve `url` como ruta relativa `/s/<token>` y la web la completa con `location.origin`, sin variable de entorno de dominio (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16). Ruta pública `GET /api/v2/s/{token}` sin extractor ni guarda, mediante una función `SECURITY DEFINER` acotada con `search_path` fijo y `EXECUTE` solo para `tracker_servicio` que recibe la huella del token y devuelve solo los campos de R7 (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16). La guarda raíz web admite `/s/<token>` sin sesión y no consulta Clerk ni `/api/v2/fase` en esa ruta (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16). `s.$token.tsx` la consume sin sesión y nunca envía el Bearer. Sirve a R1–R9 y R18.
- **Token, custodia e idempotencia (R1, R8):** 32 bytes del generador del sistema (`getrandom`,
  ya en el árbol vía otras dependencias), URL en base64url sin relleno (43
  caracteres). En base: `token_hash` (sha256 hex, `UNIQUE`, para buscar en una sola
  consulta con la misma respuesta 404 siempre) y `token` (para reconstruir la URL
  al reabrir el diálogo). Ningún rol de la API lee `token_hash` directamente (solo dentro de la función `SECURITY DEFINER`); `token` solo lo lee `tracker_app` (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16); nunca salen
  en trazas, reportes ni en la bitácora (el evento usa el esquema de `bitacora_eventos` de la 13 y guarda permisos y vigencia, nunca el
  token ni la URL). `POST` y `PATCH` de `/api/v2/viajes/{id}/enlaces` piden `Idempotency-Key` UUID y no `If-Match`, reusando el extractor de altas de `migracion-administracion` (14; Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16): un reintento tras pérdida de respuesta devuelve el mismo enlace sin rotar el token (una rotación deliberada usa otra clave; la misma clave con otra huella da 409 y nunca recupera un token revocado). Vigencia a `vence_el = creado_en + 24h/7d/30d`; revocar pone `revocado_en` sin borrar la fila (auditoría). Al enviar un viaje a papelera en la 13 se revoca su enlace activo en la misma transacción (R19, decisión del 2026-12-16); al restaurar no revive: se crea uno nuevo. Sirve a R1, R4, R8, R12 y R19.
- **Permisos y visibilidad (R5, R7, R10):** `domain/enlaces.rs` decide qué sale por
  permiso; la ruta pública arma el DTO con los datos que devuelve la función `SECURITY DEFINER`, que aplica las mismas reglas de visibilidad que `db/viajes.rs` de lectura, y recorta: sin
  `mostrar_horarios` no hay programados ni reales; sin `mostrar_operador` no hay
  nombre del operador. La respuesta trae además, siempre, `mostrar_mapa` (el permiso
  del enlace, para que la página sepa si dibuja el espacio del mapa) y
  `tramo_en_curso` (el número del tramo en curso según su estado real, con la regla
  de Mis viajes, calculado en el servidor aunque `mostrar_horarios` esté apagado)
  (enmienda técnica del leader tras la revisión, 2026-12-16); placas, teléfonos, equipos, `operador_monitoreo`, correos,
  incidencias internas e IDs internos no salen nunca. El viaje en papelera o sin
  tramos visibles responde 404 igual que un token malo. Sirve a R5, R7 y R10.
- **Límite público (R9):** ventana deslizante en memoria por IP (120/min) en
  `GET /api/v2/s/{token}`; pasado el límite, 429 `limite` con `Retry-After: 60` y
  mensaje «Espera un minuto y vuelve a intentarlo.» La IP es la de la conexión; `X-Forwarded-For` solo cuenta si la conexión viene de un proxy declarado en la variable nueva `API_PROXIES_DE_CONFIANZA` (redes separadas por comas, vacía por omisión), tomando la dirección más a la derecha que no sea de un proxy de confianza (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16). Sin crate nuevo (ver
  descartadas). Las lecturas anónimas no tocan la bitácora. Sirve a R9.
- **Sin índice ni rastro (R9):** `X-Robots-Tag: noindex, nofollow` en la API pública
  y `<meta name="robots" content="noindex, nofollow">` en `s.$token.tsx`; la ruta
  no entra al mapa del sitio ni a ningún listado. Además, `Referrer-Policy:
  no-referrer` (con el `X-Robots-Tag`) viaja en la API pública y en el HTML de
  `/s/*` desde la primera respuesta —también en 404, 429 y 503—, fijada dentro de
  la capa global de cabeceras para que nada la pise; las demás rutas conservan su
  cabecera de siempre (enmienda técnica del leader tras la revisión, 2026-12-16).
  Sirve a R9.
- **Interino sin mapa (R7, R10):** la vista pública reusa `estados.ts`, `viajes.ts`
  (diferencia en minutos) y el `Vacio` de la 7, y `TablaProgramadoVsReal` de `pantalla-detalle-viaje` (9), que recibe un tipo mínimo con los hitos y vuelve opcionales `instrucciones` y `operador_monitoreo` para que la vista pública no los mande (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16). Muestra Cita en lugar de ETA y el
  `Vacio` «El mapa en vivo todavía no está disponible.» donde irá el mapa, y solo
  con el permiso `mostrar_mapa` activo (enmienda técnica del leader tras la revisión,
  2026-12-16): sin el permiso la página no dibuja ese espacio ni habla del mapa. Con
  `mapa-en-vivo` (20): esa feature sustituirá el `Vacio` por el mapa con leyenda
  siempre visible + lista equivalente y la ETA por viaje cuando `mostrar_mapa`
  está activo, usando este mismo campo de la respuesta sin cambiar el contrato;
  sin el permiso, la sección seguirá sin dibujarse. Sirve a R7 y R10.
- **Diálogo y componentes (R11–R14):** `DialogoCompartir` sobre el `Dialogo` de la
  7 (`Dialogo` no cambia; el subtítulo va como contenido; Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16); `Campo` selección de la 6 para
  la vigencia; `Interruptor` nuevo sobre el `switch` de Base UI, como `Casilla` sobre `checkbox` (sin `shadcn/switch.tsx`; lo reusa la 18);
  `Casilla` y `Toast` reusados de `migracion-escritura-monitoreo` (13), que se
  implementa antes; `ChipEstado`, `EnlaceBoton` y `Aviso` de la 6. «Copiar» usa el
  portapapeles con alternativa de selección manual (R12). Sin destinatarios ni
  envío: diferencia intencional contra el prototipo, que simula envío de demo.
  Esta feature coloca el botón «Compartir» en el detalle del viaje y en Mis viajes reusando el espacio `acciones` de `ResumenMisViajes` (sin reabrir 9 ni 10; `mapa-en-vivo` 20 lo coloca en `FichaUnidad`; Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16) (R14). Sirve a
  R11–R14.
- **Estados y verificación (R15–R17):** `Esqueleto` y `Vacio` de la 7; errores con
  «Reintentar» junto a donde ocurrieron (`role="alert"`), nunca solo toast.
  Playwright con la infraestructura de la 7 (regla de `pantallas-componentes.md`):
  estructura contra las dos capturas, axe AA, sin desbordamiento, 44 × 44;
  capturas como artefacto. Sirve a R15–R17.
- **Errores y seguridad (para `docs/security.md`):** se reusan `NoEncontrado` (404 para rutas con sesión), `Invalido` (400 con parámetro y regla), `SinPermiso` (403 `cliente_lector`) y `SoloLectura` (503). Esta feature **introduce** `AppError::EnlaceNoDisponible` (404 `no_encontrado` con el mensaje de R8 para la ruta pública) y `AppError::Limite` (429 `limite` con `Retry-After`) (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16). Nada de SQL armado; `q` no existe aquí; el token viaja solo en la ruta, nunca en trazas. Al implementar se corrige la frase de `docs/security.md` que dice que toda `/api/v2` pide sesión salvo `salud`, y se añaden las filas en «Entradas externas»: las cuatro rutas con sesión (validación + autorización por rol y cliente) y la pública (formato, vencimiento, revocación, límite, `noindex`, sin bitácora de lecturas) (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16). Se documenta `API_PROXIES_DE_CONFIANZA` en `docs/conventions.md` y `docs/security.md` (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16). Sirve a C8.

## Huecos de API

- **H1 — Mapa, posiciones y ETA:** la vista pública con `mostrar_mapa` muestra el
  `Vacio` hasta `mapa-en-vivo` (20). Propuesta: esa feature rellena la sección
  (mapa + leyenda + ETA) sin cambiar este contrato.
- **H2 — `%` de avance y velocidad:** solo existen con posiciones GPS. Propuesta:
  `mapa-en-vivo` (20); la vista pública no los inventa.

## Archivos afectados

- **Migración:** `db/migrations/0016_enlaces.sql` (Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16) (`infrastructure`):
  tabla `enlaces` (`viaje_id` bigint sin FK física hacia `viajes` — siguiendo `migracion-escritura-monitoreo` 13 §5 y `mensajes-viaje` 23 para no bloquear recargas del importador en ensayos; se valida en transacción y la FK física se aplaza a `migracion-limpieza`, `token_hash` único, `token`, permisos,
  `vence_el`, `creado_por`, `creado_en`, `revocado_en`), índice en `viaje_id`,
  índices parciales de activos, RLS (`tracker_app` con filtro de cliente para
  roles cliente) y función `SECURITY DEFINER` acotada (`search_path` fijo, `EXECUTE` solo para `tracker_servicio`) para la lectura pública por huella (ningún rol de la API lee `token_hash` directamente). Reusa la capacidad de escritura nativa de la 11 y `bitacora_eventos`/recibos de la 13.
- **API (`domain` → `application` → `infrastructure`):**
  `api/src/domain/enlaces.rs` (vigencias, recorte por permiso), `api/src/casos/enlaces/*.rs`
  (cinco casos, uno por archivo), `api/src/db/enlaces.rs` (consultas por huella vía función pública y
  por viaje + cliente), `api/src/routes/seguimiento_publico.rs` (cuatro rutas con
  sesión + una pública, extractor de `Idempotency-Key` de la 14, DTOs + utoipa), `api/src/routes/mod.rs` y `api/src/error.rs`
  (reusa `SoloLectura` de la 11 y `NoEncontrado`, `Invalido`, `SinPermiso`, `Conflicto`; introduce `EnlaceNoDisponible` y `Limite` con `Retry-After`).
- **Pruebas API:** `api/tests/enlaces_{acceso,validacion,publico,limite,fase}.rs`
  (aislamiento por cliente, 404 sin oráculo, vencidos, revocados, 429, 503).
- **Web:** `web/src/routes/__root.tsx` (admite `/s/<token>` sin sesión, sin Clerk ni fase), `web/src/routes/s.$token.tsx` (nueva, `PantallaDePaso`, sin sesión,
  `noindex`), `web/src/lib/ui/DialogoCompartir.tsx` (+ prueba y gancho
  `useEnlaceDeViaje`), `web/src/lib/ui/TablaProgramadoVsReal.tsx` (tipo mínimo con hitos; `instrucciones` y `operador_monitoreo` opcionales), rutas de detalle y Mis viajes (colocan «Compartir» usando `acciones` de `ResumenMisViajes`), `web/src/lib/ui/Interruptor.tsx` (sobre `@base-ui/react/switch`, + prueba; `Casilla` y `Toast` reusados de la 13),
  `web/e2e/enlace-publico.spec.ts` (estructura + axe, artefactos
  1440/390).
- **Docs:** `docs/security.md` (corregir frase sobre `/api/v2`, filas de las cinco rutas y `API_PROXIES_DE_CONFIANZA`), `docs/api-v2.md`
  (contrato del enlace), `docs/conventions.md` (`EnlaceNoDisponible`, `Limite` con `Retry-After`, `API_PROXIES_DE_CONFIANZA`);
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

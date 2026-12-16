---
feature: "migracion-convivencia-lectura"
role: spec_author
status: draft
---

# Resumen de spec — `migracion-convivencia-lectura`

- **Requisitos escritos:** 29 (`R1`–`R29`) en `specs/migracion-convivencia-lectura/requirements.md`
  (`status: draft`, casilla «Aprobado por humano» sin marcar). Los ids que citan otras specs no
  se movieron: R11–R13 (capacidad, guarda y comandos), R20 (estado de fase) y R24 (consulta en `MarcoApp`).
- **Archivos generados:**
  - `specs/migracion-convivencia-lectura/requirements.md`
  - `specs/migracion-convivencia-lectura/design.md`
  - `specs/migracion-convivencia-lectura/tasks.md`
  - `specs/migracion-convivencia-lectura/traceability.md`
- **Validaciones:**
  - `bash scripts/format specs/migracion-convivencia-lectura` → OK
  - `bash scripts/format --check specs/migracion-convivencia-lectura` → OK
  - `bash scripts/validate-feature-gates migracion-convivencia-lectura spec_ready` → falla solo por
    el gate de aprobación (`status: draft` y casilla sin marcar). En una copia temporal con la
    aprobación marcada, el gate pasa (código 0).
- **No toqué** `feature_list.json` (el brief lo prohíbe): el cambio a `spec_ready` lo hace el leader.

## Qué entrega

- Una imagen (distroless `cc`, sin root ni shell, menos de 100 MB) con el binario y `web/dist`, y dos
  contenedores en Dokploy: `servidor` (API + web, en un subdominio propio, sin secretos de escritura) y
  `refresco` (`tracker-api refrescar`: incremental cada 5 min, un completo ante el código 2, `clerk
  sincronizar`, alertas en Sentry). El PHP no se toca.
- Las tres piezas de las que es **dueña única** (`progress/orden-api.md`):
  - la capacidad de escritura nativa apagada, la función que la cambia (`tracker_cambiar_fase`), el
    **bloqueo de fase** (asesor: compartido para quien escribe o importa, exclusivo para cambiarla; sin
    `FOR SHARE`, así el servicio no necesita `UPDATE`), la guarda común y `AppError::SoloLectura` con
    el mensaje neutro «La aplicación está en modo de solo lectura.»;
  - `GET /api/v2/fase` (`escritura_nativa`, `solo_lectura`, `ultimo_refresco`, `atrasado`): una sola
    ruta, que cumple R42 de la 15; con la fase desconocida responde 503, nunca un valor supuesto;
  - `useFase()` en la web: la usa `MarcoApp` para la línea «Solo lectura. Datos de las 10:42 (hace 3
    min).» y la usarán las pantallas que escriben.
- Servir la web desde Axum con CSP estricta por nonce, cabeceras de seguridad, sin CORS y con
  compresión; `tracker_servicio` como identidad del servidor fuera de una petición (no hereda
  `tracker_app`); ensayo completo con Docker sin producción (`scripts/ensayo-convivencia`) y
  comprobación de producción sin credenciales (`scripts/convivencia-verificar`); job del CI que
  publica la imagen en GHCR.

## Correcciones de la revisión cruzada aplicadas (mensaje del leader)

- Sin «si ninguna feature anterior la introdujo»: la 11 crea capacidad, guarda, error, bloqueo y ruta de fase.
- Mensaje neutro en el 503 y en la línea (ninguno dice «registra en la aplicación anterior»); se
  conserva la excepción aprobada de R9 de la 12.
- Comandos heredados: `importar` (los dos modos), `clerk importar` y `clerk sincronizar` (con y sin
  `--simular`) toman el bloqueo de fase y salen con 5 (encendida), 4 (cambio de fase en curso) o 1
  (fase desconocida), sin tocar MariaDB, Clerk ni PostgreSQL.
- SIGTERM: la garantía se limita a la transacción abierta; lo hecho en Clerk no se deshace y la
  corrida siguiente concilia por `external_id`. Pruebas antes y después del `COMMIT`, entre dos
  usuarios y con la respuesta de Clerk perdida.
- La vuelta de R28 solo vale en convivencia; desde la congelación manda la 17 (R29–R32).
  `docs/despliegue.md` documenta cómo pausar y comprobar la parada del refresco para la 17.
- Identidad fuera de sesión: `tracker_servicio` (sin herencia de `tracker_app`, con `SET` hacia él);
  12 y 18 concretan sus operaciones internas como funciones concedidas a ese rol.
- Sin números de migración: «la migración de esta feature».

## Dependencias con otras features

- **`migracion-lectura-viajes` (5):** debe estar `done` antes (rutas, OpenAPI, `AppState.reloj`,
  `base_no_disponible`). Orden de la API: 5 → 11 → 13 → …
- **`sistema-de-diseno` (6):** `MarcoApp` gana la propiedad opcional `aviso` (compatible) y la línea
  usa `Aviso` y `Boton` de `web/src/lib/ui/`.
- **`pantalla-inicio` (7):** su configuración de Playwright, para R10 (CSP sin violaciones). Si 7 no
  está `done` al implementar, R10 es lo único que espera.
- **`migracion-importador` (2) y `migracion-auth-roles` (4), ya `done`:** cambian con notas en sus
  specs: catálogo de borrado físico de 7 a 5 tablas (si se aprueba la pregunta 4), bloqueo de fase y
  códigos 1/4/5, TLS obligatorio fuera del equipo local, `tracker_acceso_por_clerk` también para
  `tracker_servicio`.
- **Las que reusan la capacidad (12–19, 23):** el leader corrige sus referencias («la crea la primera»,
  `GET /api/v2/refresco`, `FOR SHARE`, `config.solo_lectura`); la lista está en `design.md`,
  «Cambios a specs y documentos aprobados».
- **`migracion-corte` (17):** cambia la fase solo con `tracker_cambiar_fase`, pausa el refresco como
  dice `design.md` §15 y trata todo código distinto de 0 de los comandos heredados como bloqueo.
- **`mapa-en-vivo` (20):** tendrá que ampliar la CSP con los orígenes de OpenFreeMap.

## Huecos de API

- **Estado de fase y hora del último refresco:** `migracion-lectura-viajes` no los expone. Se agregan
  **aquí** como `GET /api/v2/fase` (R20), con una función de la base para que el rol de la API no lea
  `importador_corridas`. No hay otros huecos: la línea solo usa esta ruta.

## Decisiones del 2026-12-16 (Revisión 1)

El humano aceptó todas las recomendaciones de `progress/preguntas-negocio.md`. Las 6 preguntas quedaron como «Decidido el 2026-12-16» en `requirements.md` §«Decisiones» (N58 subdominio propio; N15 todos los usuarios, primero monitoreo; N59 cada 5 min con atraso a los 15; N60 `despachos` y `unidades` por `updated_at`; N61 MariaDB solo `SELECT`, IP restringida y `verify_identity`; N62 Clerk Pro, Sentry nuevo, imagen pública en GHCR y respaldos en `migracion-corte`).

**Datos pendientes antes del despliegue** (no bloquean la spec ni la implementación): el subdominio y su DNS; lo que permite Hostinger (MySQL remoto con TLS, host, IP de salida de Dokploy, cuenta de solo `SELECT`); el plan de Sentry y el tamaño actual de la base.

**Enmiendas escritas en la Revisión 1:**

- `specs/migracion-importador/requirements.md` y `specs/migracion-auth-roles/requirements.md`: sección final «Enmienda del 2026-12-16 (la implementa migracion-convivencia-lectura)».
- `specs/migracion-notificaciones/` (requirements, design, tasks) y `specs/migracion-administracion/` (requirements, design): «Enmienda técnica del 2026-12-16», sin renumerar R ni tocar `status` ni la casilla; la 12 conserva su mensaje de R9.
- `docs/stack.md` §6.2: 5 tablas con borrado físico, el subdominio propio como dato pendiente y la 11 como dueña de la fase.

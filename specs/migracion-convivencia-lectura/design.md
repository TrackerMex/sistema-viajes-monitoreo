---
feature: "migracion-convivencia-lectura"
status: draft # draft | approved
tags: [harness, spec]
---

# Diseño — [[migracion-convivencia-lectura]]

> Decisiones técnicas para cumplir [[requirements]]. Respeta
> [[../../docs/architecture|architecture]] (`routes` → `casos` → `domain`, y
> `casos` → `db`) y [[../../docs/conventions|conventions]]. Parte de lo que
> dejaron [[../migracion-importador/design|migracion-importador]] (el comando
> `importar`, `importador_corridas` y el bloqueo), [[../migracion-auth-roles/design|migracion-auth-roles]]
> (Clerk, `tracker_app`, `clerk sincronizar`), [[../migracion-lectura-viajes/design|migracion-lectura-viajes]]
> (`/api/v2`, OpenAPI, `AppState.reloj`) y [[../sistema-de-diseno/design|sistema-de-diseno]]
> (`MarcoApp` y los componentes de `web/src/lib/ui/`).

## Cómo queda en producción

```
navegador ──https──▶ Traefik (Dokploy) ──▶ servidor  (tracker-api)          ──▶ PostgreSQL de Dokploy (rol de la API)
   │  <dominio-app>    límite por IP          /api/v2 + web/dist + CSP          (sin puerto público)
   └──▶ clerk.<dominio> (Clerk)                                                       ▲
                                              refresco (tracker-api refrescar) ───────┘ (rol dueño)
                                                 ├──TLS, solo SELECT──▶ MariaDB de Hostinger (el PHP sigue escribiendo)
                                                 └──https──▶ Clerk Backend API (clerk sincronizar)
          servidor y refresco ──https──▶ Sentry (solo códigos, rutas y conteos)
```

El PHP, su dominio y su proxy no cambian. La app nueva no tiene ninguna ruta dentro del dominio de Bitácora.

## Rutas

| Ruta | Qué hace | Requisitos |
|---|---|---|
| `GET /api/v2/fase` | `{ escritura_nativa, solo_lectura, ultimo_refresco, atrasado }`. Es el **hueco de API** de esta feature: `migracion-lectura-viajes` no expone ni la fase ni la hora de la copia, y se agrega aquí. Cumple también R42 de `migracion-portal-cliente` | R20 |
| `/api/…` que no existe | 404 `no_encontrado` en JSON | R5 |
| `/`, `/index.html` y las rutas de la web | `index.html` con nonce y CSP | R5, R7 |
| `/assets/*` y demás archivos de `WEB_DIR` | archivos estáticos con caché | R5, R6 |

Ninguna ruta nueva escribe. Las que escriben (de otras features) pasan por la guarda de R12.

## Decisiones técnicas

### 1. Un subdominio propio, sin proxy por ruta (R4, R28; decisión 1)

- **Decidido el 2026-12-16** (decisión 1 de [[requirements]]). El nombre del subdominio y su DNS son un dato pendiente del humano: no cambian nada del diseño; `docs/despliegue.md` los pide antes de desplegar, y hasta entonces todo se prueba en local y en el ensayo.
- La web y `/api/v2` viven en `https://<dominio-app>`, servidos por el mismo binario: mismo origen, sin CORS ([[../../docs/architecture|architecture]]: «un solo binario sirve API y web»).
- `docs/PROMPTS.md` pedía rutear `/api/v2/*` y la web nueva a Rust dentro del dominio del PHP. Se descarta (ver «Alternativas descartadas»): con el mismo origen, el XSS almacenado de los informes del PHP podría leer la cookie `__session` de Clerk y el `localStorage` de la app nueva, y para volver atrás habría que tocar el proxy del PHP.
- «Quitar la ruta del proxy» (criterio de `feature_list.json`) es quitar el router de Traefik de `<dominio-app>`, que vive en `compose.produccion.yml`: detener el compose lo quita. El PHP no se entera.

### 2. La imagen (R1, R2, R3)

`Dockerfile` en la raíz, de tres etapas, siguiendo la skill `docker-build-strategies`:

| Etapa | Base | Qué hace |
|---|---|---|
| `web` | `node:26.14.0-trixie-slim` | instala pnpm 12.26.0 (`npm install -g pnpm@12.26.0`: la herramienta, no dependencias del proyecto; Node 26 ya no trae corepack), copia los manifiestos, `pnpm install --frozen-lockfile` con montaje de caché del almacén de pnpm, copia `web/` y corre `pnpm --dir web build` con `ARG VITE_CLERK_PUBLISHABLE_KEY` |
| `api` | `rust:1.100.1-slim-trixie` (la misma que `db/dev/Dockerfile`; coincide con `api/rust-toolchain.toml`) | copia `api/` y `db/migrations/` (las incrusta `sqlx::migrate!`), `SQLX_OFFLINE=true`, `cargo build --release --locked` con montajes de caché del registro y de `target/`, y copia el binario fuera del montaje |
| final | `gcr.io/distroless/cc-debian13:nonroot@sha256:<digest>` | `COPY --from=api` a `/app/tracker-api`, `COPY --from=web` de `web/dist` a `/app/web`, `ENV API_ADDR=0.0.0.0:8080 WEB_DIR=/app/web TRACKER_VERSION=…`, `USER 65532:65532`, `EXPOSE 8080`, `ENTRYPOINT ["/app/tracker-api"]` |

- **distroless `cc`:** trae glibc (la misma de Debian 13 con la que compila la etapa `api`), `libgcc`, los certificados de CA (rustls los lee con `rustls-native-certs`) y el usuario `nonroot`; no trae shell, ni `apt`, ni `curl`. La API no necesita `tzdata`: las zonas las resuelve PostgreSQL.
- **Digest:** se fija el `@sha256:` de la etiqueta `nonroot` el día que se implementa; `scripts/stack-check` acepta digest. Las dos primeras etapas van por versión exacta.
- **Sin `# syntax`:** el BuildKit de Docker actual ya entiende `RUN --mount=type=cache`.
- **`.dockerignore` por lista blanca:** empieza con `*` y vuelve a admitir `api/` (sin `api/target/`), `web/` (sin `web/node_modules/`, `web/dist/`, `web/test-results/`), `db/migrations/`, `package.json`, `pnpm-lock.yaml`, `pnpm-workspace.yaml` y `.nvmrc`; al final excluye `**/.env*`, `**/*.pem` y `**/*.key`. `.cargo/config.toml` no entra: sus variables son de desarrollo.
- **Argumentos de construcción:** solo `VITE_CLERK_PUBLISHABLE_KEY` (pública por diseño: va en el JavaScript) y `TRACKER_VERSION` (el SHA del commit). Nada secreto se pasa con `ARG`.
- **Sin `HEALTHCHECK` en la imagen:** el refresco usa la misma imagen y no escucha HTTP; con `HEALTHCHECK` en la imagen quedaría siempre «unhealthy». El chequeo va en `compose.produccion.yml`, solo en `servidor`: `test: ["CMD", "/app/tracker-api", "salud"]`, cada 30 s, 5 s de espera, 3 reintentos, 15 s de arranque.
- **`tracker-api salud`:** sin crates nuevos: abre un `TcpStream` de Tokio a `127.0.0.1:<puerto>`, escribe `GET /api/v2/salud HTTP/1.1` con `Host` y `Connection: close`, lee la línea de estado y la compara con `200`, todo dentro de un `tokio::time::timeout` de 3 s. Lee `API_ADDR` solo para el puerto.
- **Tamaño:** el binario de release ronda las decenas de MB y `web/dist` ~1 MB; distroless `cc` ~25 MB. 100 MB deja margen; si se pasa, primero `strip = true` y `lto = "thin"` en el perfil de release.
- **Arquitectura:** `linux/amd64` (supuesto: el servidor de Dokploy es x86_64; el runbook lo comprueba con `uname -m`).

### 3. Dos contenedores en `compose.produccion.yml` (R4)

| | `servidor` | `refresco` |
|---|---|---|
| Comando | (ninguno: arranca el servidor) | `refrescar --cada ${REFRESCO_CADA_MINUTOS:-5}` |
| Base | `SERVIDOR_DATABASE_URL` → `DATABASE_URL` (rol de la API) | `REFRESCO_DATABASE_URL` → `DATABASE_URL` (rol dueño) |
| Otras variables | `CLERK_ISSUER`, `CLERK_AUTHORIZED_PARTIES=https://${DOMINIO_APP}`, `SENTRY_DSN`, `RUST_LOG` | `LEGACY_DATABASE_URL`, `CLERK_SECRET_KEY`, `SENTRY_DSN`, `RUST_LOG` |
| Salud | `tracker-api salud` | ninguna |
| Memoria | `mem_limit: 256m` | `mem_limit: 256m` |
| Red | `dokploy-network` (externa) + etiquetas de Traefik | `dokploy-network` |

- Los dos: `image: ${TRACKER_IMAGEN}`, `read_only: true`, `cap_drop: [ALL]`, `security_opt: [no-new-privileges:true]`, `restart: unless-stopped`, sin `ports:`.
- **Separar el servidor del refresco** es la decisión de seguridad central: el proceso expuesto a internet no tiene ni la credencial de MariaDB, ni `CLERK_SECRET_KEY`, ni el rol dueño. Si alguien lograra ejecutar código en el servidor, solo tendría lo que puede leer `tracker_app`.
- **Traefik:** las etiquetas van en el compose (versionadas): un router `tracker` en `websecure` con `Host(\`${DOMINIO_APP}\`)`, `tls.certresolver=letsencrypt` y el middleware `tracker-limite` (`ratelimit.average=50`, `ratelimit.burst=100`, `period=1s`, por IP de origen); un router en `web` con el middleware `redirectscheme` (`scheme=https`, `permanent=true`); y `loadbalancer.server.port=8080`. El implementer confirma los nombres de *entrypoints* y del *certresolver* en el Traefik que instala Dokploy y anota la versión en `docs/despliegue.md`. El límite es por IP: el centro de monitoreo sale por una sola IP, y 50/s con ráfagas de 100 cubre a todos sus usuarios cargando pantallas a la vez.
- **PostgreSQL** es una base de Dokploy (`postgis/postgis:18-3.7`), fuera del compose, sin puerto externo. Así detener o borrar el compose nunca borra datos, y la base tiene su propio ciclo de vida.
- **Desplegar una versión** es cambiar `TRACKER_IMAGEN` (`ghcr.io/<repo>:sha-<commit>`) en Dokploy y redesplegar; volver a la versión anterior es poner la etiqueta anterior. Sin despliegue automático en esta feature: la primera vez en producción, cada paso lo da una persona.

### 4. El refresco (R14–R18)

- **Subcomando `tracker-api refrescar [--cada <minutos>]`** (`api/src/cli/refrescar.rs` para los argumentos, `api/src/casos/refrescar.rs` para el ciclo). Reusa `importador::correr` y el caso de uso de `clerk sincronizar` como funciones, no como procesos hijos.
- **Configuración (R14):** `ConfigRefresco` reúne `ConfigImportador` (que ya valida `DATABASE_URL` y `LEGACY_DATABASE_URL`) y `ConfigClerkCli`, más `SENTRY_DSN`. La regla de TLS vive en `ConfigImportador`, así que también la cumple `tracker-api importar` (cambio a una spec aprobada, abajo):
  - host local (`127.0.0.1`, `[::1]`, `localhost`) o socket: sin exigencia, como hoy en desarrollo y en las pruebas;
  - otro host: `ssl-mode` debe ser `required`, `verify_ca` o `verify_identity` (sin distinguir mayúsculas, como los acepta SQLx). Con `required` sale un `warn!` al arrancar;
  - SQLx necesita su feature de TLS con rustls, el proveedor ring y los certificados del sistema (en 0.8 se llamaba `tls-rustls-ring-native-roots`; el implementer confirma el nombre en 0.9.1). No `webpki-roots`: su licencia (CDLA) no está en `deny.toml`.
- **Al arrancar (R15):**
  1. `MIGRATOR.run(&pool)` con el rol dueño. En producción nada más aplica migraciones: en desarrollo lo hace el contenedor `db`, y el comando no estorba porque las encuentra aplicadas.
  2. `SHOW GRANTS FOR CURRENT_USER()` en MariaDB. Cada línea se analiza con una función pura (`domain::refresco::permisos_de_solo_lectura(&[String]) -> Result<(), Vec<String>>`): acepta `GRANT USAGE ON *.* …` y `GRANT SELECT[, SHOW VIEW] ON \`base\`.* …` (o por tabla), y rechaza cualquier otro privilegio, `ALL PRIVILEGES` y `WITH GRANT OPTION`. Los nombres de privilegio que rechaza van en la alerta; la línea completa, no (lleva el nombre de usuario y el host).
- **El ciclo (R16):** una función `ciclo(&Contexto) -> ResultadoCiclo` que el bucle llama:
  1. `importador::correr(incremental)`; si da 2, `importador::correr(completo)` (el falso positivo de R13 del importador se resuelve recargando todo, y el modo completo ya sabe hacerlo);
  2. con un 0, `SELECT EXISTS (SELECT 1 FROM vinculos_clerk)` y, si hay vínculos, `clerk sincronizar`;
  3. `DELETE FROM importador_corridas WHERE inicio < now() - interval '30 days' AND id <> (la última con código 0)`.
  - El bucle: `loop { ciclo; select! { sleep(n min), señal } }`. El intervalo se cuenta desde el fin del ciclo, así dos ciclos nunca se pisan aunque uno tarde más que el intervalo.
  - Un código 4 (otra corrida en curso, por ejemplo un `importar completo` que alguien lanzó a mano con `docker exec`) no es una falla del refresco: se cuenta para la alerta de «tres seguidos» de R17, nada más.
- **SIGTERM (R18):** el bucle corre dentro de un `tokio::select!` con la señal. Si llega a media corrida, el futuro de la corrida se suelta: SQLx cierra las conexiones que estaban en uso (también la del bloqueo de fase, que así se libera), PostgreSQL revierte la transacción abierta y MariaDB suelta el snapshot. Docker espera 10 s antes de matar (`stop_grace_period: 10s`); el proceso sale antes de 5 s.
  - **Lo que la cancelación garantiza** se limita a la transacción que aún no se confirmó. El importador hace todo en una (R18 del importador): antes del `COMMIT` no queda nada; después, la corrida queda entera y registrada.
  - **Clerk no se deshace.** `clerk sincronizar` llama a Clerk usuario por usuario y guarda cada vínculo al terminar ese usuario (R20 de `migracion-auth-roles`). Cortarlo deja hechos los usuarios terminados, y uno a medias queda **incierto**: Clerk pudo crearlo o cambiarlo sin que llegara la respuesta. La corrida siguiente lo resuelve antes de repetir: busca por `external_id` (R22 de esa spec) y compara correo y huella con lo que hay en Clerk; enviar otra vez el mismo correo o la misma huella no cambia nada. `migracion-corte` (su R22) usa esta misma propiedad para conciliar antes de congelar.
  - **Las pruebas** cortan en cuatro puntos con un `Notify` de Tokio en el importador y en el Clerk falso: antes del `COMMIT`, justo después, entre dos usuarios y con la petición de creación ya recibida por el Clerk falso pero sin respuesta. Después corren el ciclo otra vez y miran PostgreSQL y el registro del Clerk falso (un usuario por `external_id`).
- **Estado de las alertas en memoria:** cuántos ciclos seguidos con 1 o 4, cuándo se alertó el código 5 por última vez. Si el contenedor se reinicia, la cuenta empieza de cero; un reinicio por fallo de arranque ya alerta por R15. La comparación de omisiones (R17) sí usa lo guardado: el `resumen` de `importador_corridas` de esta corrida y de la última correcta anterior.
- **Frecuencia (decisión 3, decidida el 2026-12-16):** 5 minutos por omisión, atraso a los 15. Con ~23 000 filas fuera de `import_lote_errores`, el incremental tardó ~5 s en local; contra Hostinger, con la red y TLS, se mide en la prueba real. Bajar a 2 minutos es cambiar `REFRESCO_CADA_MINUTOS`.

### 5. `despachos` y `unidades` por `updated_at` (R19; decisión 4, decidida el 2026-12-16)

- `CON_BORRADO_FISICO` pasa de 7 a 5 tablas en `api/src/importador/catalogo.rs`; el comentario que cita `limpiar_historico_google_sheets.php` se reemplaza por la decisión del humano y la fecha.
- Las dos tablas tienen `updated_at … ON UPDATE current_timestamp()` en producción (`db/dev/produccion/estructura.sql`), así que la ventana las cubre. Un borrado lo detecta la verificación de conteos e ids del importador y lo resuelve la auto-recarga de esa tabla (R21 del importador) en la misma corrida.
- El Planificador borra despachos de forma lógica (`eliminado_at`, `viajes.php` ~2840): eso es un `UPDATE` y lo trae la ventana.
- La prueba borra en MariaDB, con las FK de producción, un despacho con lectores, solicitudes, seguimiento y origen-destino. MariaDB borra en cascada o pone `NULL` según cada FK; PostgreSQL debe quedar igual tras una corrida incremental con código 0. Si la auto-recarga de `despachos` choca con las FK de sus hijas en PostgreSQL, el implementer para y vuelve a la spec (no se cambia la FK).

### 6. La capacidad de escritura nativa y el bloqueo de fase (R11–R13)

Esta feature es la **dueña única** (decisión del leader, `progress/orden-api.md`): la migración, la guarda, `AppError::SoloLectura`, el bloqueo y la función que la cambia. Las features que escriben (12–19, 23) la usan tal cual y la ponen como dependencia; ninguna la crea.

- **La migración de esta feature** (el número se asigna al implementar):

  ```sql
  CREATE TABLE capacidad_escritura (
      unica        boolean PRIMARY KEY DEFAULT true CHECK (unica),
      encendida    boolean NOT NULL DEFAULT false,
      cambiada_at  timestamptz NOT NULL DEFAULT now(),
      cambiada_por text NOT NULL DEFAULT 'instalación'
  );
  INSERT INTO capacidad_escritura DEFAULT VALUES;
  GRANT SELECT ON capacidad_escritura TO tracker_app, tracker_servicio;

  CREATE FUNCTION tracker_cambiar_fase(encender boolean, por text) RETURNS void
      LANGUAGE plpgsql SET search_path = public, pg_temp AS $$
  BEGIN
      PERFORM pg_advisory_xact_lock(<CLAVE_FASE>);   -- exclusivo: espera a todos
      UPDATE capacidad_escritura
         SET encendida = encender, cambiada_at = now(), cambiada_por = por;
  END $$;
  REVOKE ALL ON FUNCTION tracker_cambiar_fase(boolean, text) FROM PUBLIC;
  ```

  Sin `SECURITY DEFINER`: corre con los permisos de quien la llama, y solo el dueño de la tabla (o el rol de despliegue al que `migracion-corte` le dé `UPDATE` y `EXECUTE`) puede cambiar la fila. Ni `tracker_app`, ni `tracker_servicio`, ni el rol de la API tienen `UPDATE`: no lo necesitan para el protocolo, porque usa bloqueos asesores, no `FOR SHARE` (que pide `UPDATE` sobre la tabla).
- **El bloqueo de fase:** una clave fija de 64 bits, `CLAVE_FASE` (`0x7472_6163_6b66_6173`, «trackfas»), distinta de la del importador (`CLAVE_BLOQUEO`), en `api/src/db/fase.rs` y escrita igual en la función. Los bloqueos asesores no piden privilegios.

  | Quién | Qué toma | Cuándo | Luego |
  |---|---|---|---|
  | Transacción de una ruta que escribe (13+) | `pg_advisory_xact_lock_shared` | al empezar la transacción, antes de releer la fila | relee; si está apagada o falla, 503 sin confirmar; el lado compartido se suelta con el `COMMIT` o el `ROLLBACK` |
  | Tarea de fondo que escribe (12, 18) | `pg_advisory_xact_lock_shared` | en cada pasada, igual que una ruta | igual |
  | `importar`, `clerk importar`, `clerk sincronizar` (también dentro del refresco) | `pg_try_advisory_lock_shared` en una conexión propia, de sesión | antes de tocar MariaDB, Clerk o PostgreSQL | lo sostiene durante todo el comando, incluidas las llamadas a Clerk y sus reintentos; se suelta al terminar o al cerrarse la conexión |
  | Cambio de fase (`migracion-corte`) | `pg_advisory_xact_lock` (exclusivo) dentro de `tracker_cambiar_fase` | al encender o apagar | espera a que suelten todos; mientras espera, PostgreSQL pone en cola los compartidos nuevos, así que nadie se cuela |

  - Los comandos usan `try` (no esperan): si el lado exclusivo está tomado o en cola, salen con 4 «Hay un cambio de fase en curso: no se corre.». Las rutas y tareas sí esperan, con el `statement_timeout` de 15 s del rol de la API como tope.
  - El refresco toma el lado compartido **por comando**, no por todo el proceso: entre ciclos no lo tiene, y un cambio de fase nunca queda esperando a un proceso dormido.
- **La guarda (R12):** un extractor `EscrituraNativa` en `api/src/routes/escritura.rs` que lee la fila con el pool (como `tracker_servicio`) y devuelve `AppError::SoloLectura` si está apagada o si la lectura falla (con `warn!` sin datos de la petición). En los handlers que escriben va **después** del extractor de sesión y rol y **antes** de `Json<…>`: axum corre los extractores en ese orden, así que el 401/403 sale primero y el cuerpo ni se lee.
  - Además, `db::fase::confirmar_escritura(&mut tx) -> Result<(), AppError>` toma el lado compartido y relee dentro de la transacción de escritura. La guarda sola no basta: entre ella y el `COMMIT` la fase puede cambiar. Toda ruta que escribe llama a las dos; la prueba de la ruta de prueba lo comprueba apagando la fase entre la guarda y el `COMMIT`.
- **`AppError::SoloLectura`** (en `api/src/error.rs`): 503, `solo_lectura`, con el mensaje neutro «La aplicación está en modo de solo lectura.» por omisión (el mismo de R3 de la 13 y R2 de la 15). Un constructor con otro mensaje existe solo para la excepción aprobada de R9 de `migracion-notificaciones`.
- **La prueba que recorre el contrato:** lee las operaciones `post`, `put`, `patch` y `delete` de `GET /api/v2/openapi.json`, llena los parámetros de ruta con `1` y manda `{"x":` (JSON roto) como cuerpo. Si no hay ninguna (al implementar esta feature, ninguna ruta escribe), la prueba lo dice en su salida y sigue con la ruta de prueba (`#[cfg(test)]`, montada solo en el router de la prueba). Cada feature que agrega una ruta que escribe queda cubierta sin tocar la prueba.
- **Los comandos (R13):** una función común `db::fase::tomar_para_comando(&PgConnectOptions) -> Result<GuardaComando, SalidaFase>` que abre la conexión propia, prueba el lado compartido y lee la fila; `GuardaComando` sostiene la conexión hasta que se suelta. `importador::correr`, `clerk importar` y `clerk sincronizar` la llaman primero, antes de conectarse a MariaDB o de crear el cliente de Clerk. Encendida da 5, no libre da 4, error da 1 con su mensaje: para los comandos, la duda se resuelve **no** corriendo. Ninguno registra corrida en esos casos.
- **La prueba de la espera:** abre una corrida con un origen falso que se detiene en un punto (un `Notify`), llama a `tracker_cambiar_fase(true, 'prueba')` desde otra conexión con `lock_timeout` de 1 s y comprueba que falla por el bloqueo; suelta la corrida, repite (pasa) y corre otra vez: código 5. Luego `tracker_cambiar_fase(false, 'prueba')` (la vuelta) y otra corrida: código 0.

### 7. Estado de fase y hora del último refresco (R20, R21)

- **Función de la base** (en la migración de esta feature):

  ```sql
  CREATE FUNCTION tracker_ultimo_refresco() RETURNS timestamptz
      LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp
  AS $$ SELECT marca_origen FROM importador_corridas
        WHERE codigo_salida = 0 ORDER BY inicio DESC LIMIT 1 $$;
  REVOKE ALL ON FUNCTION tracker_ultimo_refresco() FROM PUBLIC;
  GRANT EXECUTE ON FUNCTION tracker_ultimo_refresco() TO tracker_app, tracker_servicio;
  ```

  Como las de `0004_auth_roles.sql`: el rol de la API no lee `importador_corridas` (tiene conteos de omisiones por tabla), solo la hora. Un índice `(inicio DESC) WHERE codigo_salida = 0` la deja en un acceso directo; con 30 días de corridas cada 5 min son ~8 600 filas.
- **Regla pura** en `api/src/domain/refresco.rs`: `UMBRAL_ATRASO = 15 min` y `esta_atrasado(escritura_nativa, ultimo: Option<Instante>, ahora) -> bool` (con la escritura nativa encendida = no atrasado; sin último refresco = atrasado; un último refresco en el futuro por relojes desfasados = no atrasado). La usan la ruta y la alerta, así que la interfaz y Sentry nunca discrepan.
- **Una sola ruta de fase: `GET /api/v2/fase`** (`api/src/routes/fase.rs`). Es la alternativa que deja abierta el diseño de `migracion-portal-cliente` (§1: «si otra feature ya expuso la capacidad a todos los roles con otra ruta, se usa esa»): su R42 (`GET /api/v2/fase` con `escritura_nativa`) queda cumplida con esta, con el mismo camino y el mismo campo. Extractor `Usuario` (cualquier rol efectivo), transacción de usuario (con `SET LOCAL TimeZone`, como las lecturas), una consulta `SELECT (SELECT encendida FROM capacidad_escritura), tracker_ultimo_refresco()`, y la regla con `AppState.reloj`.
  - `escritura_nativa` y `solo_lectura` salen de esa misma fila: nunca discrepan. Si la consulta falla, la ruta responde 503 `base_no_disponible` (el de `migracion-lectura-viajes`) en vez de suponer un valor: la web lo trata como fase desconocida.
  - `ultimo_refresco` sale como texto RFC 3339 de PostgreSQL, igual que las fechas de las lecturas. Con la escritura nativa encendida sigue saliendo (la última importación queda fija), pero la web no lo muestra.
  - Se anota con utoipa y entra en `web/src/lib/api/openapi.json`. Los campos `solo_lectura` que ya devuelven otros `GET` aprobados (el de planificaciones de la 12) se calculan con la misma función de `db/fase.rs`: son proyecciones del mismo dato.
- **La alerta de atraso (R21):** una tarea de Tokio en el servidor que cada minuto llama a la función y lee la fila con el pool, como `tracker_servicio` (igual que `tracker_acceso_por_clerk`, fuera de una transacción de usuario), y pasa el resultado a una máquina de estados pura (`domain::refresco::VigiaAtraso`: estado anterior, hora del último aviso → aviso o nada). Solo corre con la capacidad apagada; la tarea la revisa en cada vuelta.

### 8. Servir la web (R5, R6)

- `api/src/routes/web.rs`: el *fallback* del router de axum.
  - `/api/…` → 404 `no_encontrado`.
  - `/`, `/index.html`, o una ruta sin archivo fuera de `/assets/` → `index.html` con nonce.
  - El resto → `tower_http::services::ServeDir` sobre `WEB_DIR`, sin `append_index_html_on_directories`. `ServeDir` ya rechaza `..` y separadores codificados; la prueba de R5 lo comprueba igual.
- **`index.html` en memoria:** se lee una vez al arrancar y se parte por el marcador del nonce (`__TRACKER_CSP_NONCE__`, el valor de `html.cspNonce` en `web/vite.config.ts`). Cada respuesta une las partes con el nonce nuevo. Si el archivo no existe o no trae el marcador, la API no arranca (R5): sin el marcador, la CSP bloquearía todos los scripts.
- **Caché:** una capa que mira la ruta: `/assets/` (nombres con hash de Vite) `immutable` por un año; `index.html` `no-store`; los demás archivos (logo, favicon) `no-cache`.
- **Compresión:** `tower_http::compression::CompressionLayer` con brotli y gzip; por defecto no comprime respuestas de menos de 32 bytes ni tipos ya comprimidos, y se ajusta a `SizeAbove(1024)`. Precomprimir en el build ahorraría CPU, pero el tráfico es de decenas de usuarios internos y las respuestas JSON hay que comprimirlas al vuelo de todas formas.
- **Sin `WEB_DIR`** el router queda como hoy (`/api/v2` y 404 para lo demás): en desarrollo la web la sirve Vite con su proxy.

### 9. Cabeceras y CSP (R7–R10)

- **Nonce:** 16 bytes de `ring::rand::SystemRandom` (ring ya está en `Cargo.lock` por rustls; pasa a dependencia directa con la misma versión) en base64 estándar con el crate `base64` que ya está.
- **La política** se arma en una función pura (`routes::cabeceras::csp_de_la_web(nonce, emisor) -> String`) con prueba de texto exacto. El emisor de Clerk sale de `ConfigClerk` (ya validado como `https://` sin ruta).
  - `script-src 'nonce-…' 'strict-dynamic' https: 'unsafe-inline'`: la forma «CSP estricta» que recomiendan Google y OWASP. Con `'strict-dynamic'`, los navegadores con CSP 3 confían en lo que cargue un script con nonce (clerk-js desde la Frontend API, y lo que clerk-js cargue: Turnstile, `*.protect.clerk.com`), e ignoran `https:` y `'unsafe-inline'`, que solo quedan para navegadores viejos. Así no hay que mantener la lista de dominios de scripts de Clerk ([[../migracion-auth-roles/design|migracion-auth-roles]], tabla «CSP»).
  - `style-src 'self' 'nonce-…'`: la hoja de Tailwind es `'self'`; los `<style>` que insertan Base UI y Clerk llevan el nonce si se les pasa. Los `style="…"` que pone React van por CSSOM y la CSP no los bloquea. Si aun así aparece una violación, aplica el respaldo de R7 (`'unsafe-inline'` sin nonce en estilos: inyectar CSS no ejecuta código).
  - `connect-src 'self' <emisor>`: la API y la Frontend API de Clerk. Con la telemetría de Clerk apagada no hace falta `clerk-telemetry.com`.
  - Sin `upgrade-insecure-requests`: no hay recursos `http://` que subir, y en `http://127.0.0.1` (Playwright y el ensayo) subiría a `https://` las peticiones al mismo origen y rompería la página.
- **Las demás cabeceras** con `tower_http::set_header::SetResponseHeaderLayer`: `overriding` para HSTS, `nosniff`, `Referrer-Policy`, `X-Frame-Options`, `Permissions-Policy` y COOP; `if_not_present` para la CSP restrictiva, que así no pisa la de `index.html`. HSTS sin `includeSubDomains` ni `preload`: el dominio padre es de la empresa y no es decisión de esta feature.
- **Sin CORS (R9):** no se instala `CorsLayer`. Un `OPTIONS` a una ruta solo-`GET` ya da 405 en axum.
- **La web (R10):**
  - `web/vite.config.ts`: `html: { cspNonce: "__TRACKER_CSP_NONCE__" }`. Vite pone el nonce en sus `<script>`, `<link>` y `<style>` y agrega `<meta property="csp-nonce" nonce="…">`.
  - `web/src/lib/csp.ts`: `leerNonce()` con `document.querySelector('meta[property="csp-nonce"]')?.nonce` (la propiedad `nonce`: el atributo lo vacía el navegador). En `pnpm dev` devuelve el marcador sin reemplazar, que no hace daño porque no hay CSP.
  - `ClerkProvider` recibe `nonce` y `telemetry={false}`; el proveedor de CSP de Base UI recibe el mismo nonce.
  - La prueba de Playwright (`web/e2e/csp.spec.ts`) arranca el binario con `WEB_DIR=web/dist`, se suscribe a `securitypolicyviolation` antes de cargar y también lee la consola. Si la suite e2e de `pantalla-inicio` no dejó una sesión de prueba, usa la instancia de desarrollo de Clerk con el usuario de `scripts/clerk-prueba-real`, y la prueba queda `#[ignore]`-equivalente (`test.skip` sin `CLERK_ISSUER`) para no romper el CI sin red hacia Clerk.

### 10. Alertas y Sentry (R17, R21)

- **`api/src/alertas/`:** un trait `Alertas` con `alertar(Alerta)`, donde `Alerta` es un enum con un caso por fila de R17 y de R21 y solo campos de tipos seguros (códigos, nombres de tabla del catálogo, conteos, nombres de privilegio, método, plantilla de ruta). No hay un caso con `String` libre: así ningún valor de fila puede colarse.
  - `AlertasSentry`: crea el evento con nivel, mensaje fijo por caso, etiquetas (`componente`, `modo`, `codigo`) y `release = TRACKER_VERSION`. `send_default_pii: false` y sin integraciones que adjunten la petición (nada de `sentry-tower`).
  - `AlertasTraza`: la misma línea con `error!`/`warn!`. Se usa sin `SENTRY_DSN` y en las pruebas; las pruebas usan una tercera, `AlertasEnMemoria`.
- **El crate `sentry` 0.49.6** (decidido en `docs/stack.md` §5) con `default-features = false` y las features `backtrace`, `contexts` y `panic`, sin transporte HTTP propio: se implementa `sentry::Transport` sobre el `ClienteHttp` de `api/src/clerk/http.rs` (hyper + rustls + certificados del sistema). Un canal acotado (100 sobres) y una tarea que hace el `POST` al endpoint de *envelope* del DSN; si el canal está lleno, el sobre se descarta con un `warn!`. Al apagar, `flush` espera como mucho 2 s. Se evita `reqwest`, que se descartó en `migracion-auth-roles` por licencias. Si el transporte propio resulta inviable con la API pública del crate, el implementer para y vuelve a la spec.
- **Errores del servidor (R21):** un middleware lee `MatchedPath` y el estado de la respuesta; con 500, alerta. `tower_http::catch_panic::CatchPanicLayer` convierte un pánico en 500 `error_interno` (con el cuerpo JSON de `AppError`) y lo alerta; la integración `panic` de Sentry pone la traza.
- **Omisiones (R17):** `resumen.correcciones` ya tiene los conteos por (tabla, columna, regla). Se suman por tabla las de `huerfana_omitida` de esta corrida y de la última con código 0 anterior; alerta si alguna tabla sube. Responde a «qué alerta el job periódico ante omisiones nuevas» de `docs/security.md`.

### 11. Roles de PostgreSQL e identidad fuera de sesión (R25)

Tres identidades, separadas (lo pide la revisión cruzada, `progress/revision-cruzada-api.md` §3, «Identidad de las tareas fuera de sesión»; esta feature fija los roles y 12 y 18 concretan sus operaciones):

| Rol | Login | Qué puede | Para qué |
|---|---|---|---|
| `tracker_app` (de `0004_auth_roles.sql`) | no | lo de hoy (`SELECT` con RLS) y lo que agregue cada feature que escribe, con RLS | dentro de una petición con sesión, tras `SET LOCAL ROLE tracker_app` |
| `tracker_servicio` (migración de esta feature) | no | `EXECUTE` de `tracker_acceso_por_clerk`, `tracker_ultimo_refresco` y las funciones internas que le concedan 12 y 18; `SELECT` de `capacidad_escritura`; nada más | lo que el servidor hace fuera de una petición: buscar el vínculo antes de abrir la transacción, la tarea de atraso, las tareas de fondo |
| rol de la API (`tracker_api`, `db/produccion/rol-api.sql`) | sí | lo de `tracker_servicio` por herencia, y `SET ROLE tracker_app` | la conexión del servidor |

- **La migración de esta feature** crea `tracker_servicio` (con el bloque `DO` que ignora `duplicate_object`, como `0004`) y le da `GRANT tracker_app TO tracker_servicio WITH INHERIT FALSE, SET TRUE` (PostgreSQL 16+): puede pasar a `tracker_app`, pero **no hereda** sus permisos. Así, una tarea sin sesión que intente un `INSERT` en una tabla de negocio recibe `42501` aunque `tracker_app` tenga ese permiso para las peticiones. También concede `EXECUTE` de `tracker_acceso_por_clerk` a `tracker_servicio` (hoy solo lo tiene `tracker_app`, y el servidor lo llama fuera de la transacción).
- **`db/produccion/arranque.sql`** (superusuario de la base de Dokploy, una vez):
  - `CREATE EXTENSION IF NOT EXISTS postgis;`
  - el rol dueño `tracker_owner` con `LOGIN CREATEROLE NOSUPERUSER NOCREATEDB NOREPLICATION NOBYPASSRLS`, en un bloque `DO` que ignora `duplicate_object` (como `0004_auth_roles.sql`);
  - `ALTER DATABASE <la actual> OWNER TO tracker_owner` con `format('%I', current_database())`: desde PostgreSQL 15, el esquema `public` es de `pg_database_owner`, así que el dueño de la base puede crear tablas ahí.
- **`db/produccion/rol-api.sql`** (con `tracker_owner`, después de la primera corrida del refresco):
  - `tracker_api` con `LOGIN`, `INHERIT` e `IN ROLE tracker_servicio`. La cadena `tracker_api → tracker_servicio → tracker_app` tiene `SET` en los dos pasos, así que `SET LOCAL ROLE tracker_app` funciona; la herencia se corta en el segundo paso;
  - `ALTER ROLE tracker_api SET statement_timeout = '15s'` e `idle_in_transaction_session_timeout = '30s'`.
  - Va después de las migraciones porque `tracker_app` y `tracker_servicio` los crea el rol que migra. Desde PostgreSQL 16, un rol con `CREATEROLE` solo administra los roles que creó: si los creara el superusuario, `tracker_owner` no podría concederlos.
- **El servidor no cambia:** `db::sesion` ya abre la transacción con `SET LOCAL ROLE tracker_app`; fuera de ella usa el pool tal cual, que en producción es `tracker_servicio`. En desarrollo el pool es el superusuario, así que solo la prueba de R25 y el ensayo ejercen la separación.
- **Contraseñas:** ninguna en los archivos. El runbook dice ponerlas con `\password` en `psql` y copiarlas a Dokploy como secretas.
- **La prueba (`api/tests/convivencia_rol_api.rs`):** en el PostgreSQL de desarrollo, `tracker_app` y `tracker_servicio` los creó el superusuario, así que ahí `rol-api.sql` lo corre el superusuario (el camino de producción, con `tracker_owner` creando todo, lo cubre el ensayo). Los roles son globales del clúster: la prueba toma un `pg_advisory_lock` propio para no chocar consigo misma, usa una contraseña al azar y no borra los roles al final (los archivos se pueden aplicar otra vez). Cada comprobación de `42501` se hace sin `SET ROLE` (como una tarea) y, donde aplica, con `SET LOCAL ROLE tracker_app` (como una petición).
- Si una migración pide superusuario (además de `CREATE EXTENSION`), el ensayo lo descubre porque migra con `tracker_owner`: se agrega a `arranque.sql` y se anota.

### 12. La interfaz (R22–R24)

- **`web/src/lib/api/fase.ts`:** `useFase()` con TanStack Query sobre el cliente tipado (`GET /api/v2/fase`, clave `["fase"]`): `refetchInterval: 60_000`, `refetchOnWindowFocus: true`, `staleTime: 30_000`. Es la única consulta de fase de la web: `MarcoApp` la usa para la línea, y las pantallas que escriben (12–16, 19, 23) para deshabilitar sus controles; ninguna pide la fase por su cuenta.
  - Devuelve `{ escrituraNativa, ultimoRefresco, atrasado, estado }`, con `escrituraNativa: false` mientras no hay una respuesta válida (cargando, error o 503): la web nunca supone que se puede escribir.
  - Un efecto compara `ultimo_refresco` y `escritura_nativa` con los anteriores y, si alguno cambió, llama a `queryClient.invalidateQueries({ predicate })` con todas las consultas menos `["fase"]`. La primera respuesta no invalida nada.
  - El cliente de `web/src/lib/api/cliente.ts` gana un `onResponse`: ante un 503 con `code` `solo_lectura`, invalida `["fase"]` para pedirla de inmediato.
- **`web/src/lib/dominio/fechas.ts`** (funciones puras, con prueba):
  - `horaDeLosDatos(instante, ahora)`: «de las 10:42» si es del mismo día en `America/Mexico_City`, si no «del 15 de diciembre a las 10:42»;
  - `antiguedad(instante, ahora)`: «hace menos de 1 min», «hace N min» (1–59), «hace N h» (1–23), «hace N d»; si `instante` está en el futuro, «hace menos de 1 min».
  - Con `Intl.DateTimeFormat("es-MX", { timeZone, hour: "2-digit", minute: "2-digit", hourCycle: "h23" })`, como `formatearFechaHora`.
- **`web/src/lib/ui/EstadoDatos.tsx`** (presentacional, sin consultas): props `estado` (`"cargando" | "error" | "al_dia" | "atrasado" | "sin_copia"`), `ultimoRefresco`, `ahora` y `alReintentar`. Es un `Aviso` de tono `neutro` (`bg-control`, `text-texto`), en una sola línea que se parte (`wrap-break-word`, `min-w-0`), con el ícono de lucide `aria-hidden` y `size-4`. Altura mínima reservada (`min-h-11`) para que «cargando» no salte. El contenedor con `aria-live="polite"` solo recibe el texto cuando cambia el **estado** (no la antigüedad): el texto visible va en un elemento y el anunciado, en otro `sr-only` que solo cambia con el estado.
- **`ahora` en la web:** un `useAhora(60_000)` (un `setInterval` en un hook) para que «hace N min» avance sin pedir nada a la API.
- **`MarcoApp`** ya incluye la propiedad opcional `aviso?: ReactNode`, que pinta al principio del `main`, antes de los hijos (y por tanto antes del `EncabezadoPagina`). Es compatible con lo que ya usa `sistema-de-diseno`. `MarcoDeUsuario` (`web/src/lib/auth/marco.tsx`) llama a `useFase()` y le pasa `<EstadoDatos …/>` mientras la escritura nativa no está confirmada como encendida (apagada, cargando o con error).
- **Textos neutros:** ninguno dice dónde registrar los cambios. En convivencia, esa instrucción («regístralo en la aplicación anterior») sería correcta, pero durante la congelación de `migracion-corte` la capacidad sigue apagada y el PHP ya no acepta cambios: la app no puede distinguir los dos momentos sin otra bandera de fase, que `migracion-corte` descarta. La instrucción va en el anuncio de lanzamiento, y la pausa la cubren los avisos de operación de esa feature.
- **Íconos:** `RefreshCw` (al día), `Hourglass` (atrasado, sin copia), `CircleAlert` (error). Ninguno usa color de estado: `neutro`, porque «datos de hace 3 min» no es un problema de la operación ([[../../docs/visual-direction|visual-direction]] §6: «Sin GPS o dato desactualizado… en `neutro`»).
- **No hay captura** para esta línea en `docs/referencia/`. Su lugar (arriba del contenido) sale del encabezado de `01-inicio`, que no se toca.

### 13. Pruebas sin producción (R26, R27)

- **`cargo test`** contra las bases de `compose.dev.yml`, como las demás: R3, R5–R9, R11–R21, R25. Las de Sentry con `AlertasEnMemoria`; la de TLS (R14) solo valida la configuración, sin servidor TLS.
- **Vitest + Testing Library:** R22–R24 con reloj falso (`vi.useFakeTimers`) y la API falsa que ya usan las pruebas de `lib/api`.
- **Playwright:** R10 (§9).
- **`scripts/ensayo-convivencia`** (bash, `set -euo pipefail`, `trap` que siempre baja todo): proyecto de Compose `tracker-ensayo`, contraseñas con `openssl rand` en un archivo de entorno dentro de `$TMPDIR` (se borra en el `trap`). `compose.ensayo.yml`:
  - agrega `postgres` (`postgis/postgis:18-3.7`) y `mariadb` (`mariadb:12.3.4`, con los mismos archivos de inicio que `legacy-db` de `compose.dev.yml`);
  - reemplaza la red `dokploy-network` por una red propia y publica `servidor` en `127.0.0.1:<puerto libre>`;
  - no toca `read_only`, `cap_drop`, `mem_limit` ni las variables de cada servicio: lo que comprueba el ensayo es `compose.produccion.yml`.
  - MariaDB 11.4 y posteriores generan un certificado propio al arrancar, así que `ssl-mode=required` funciona sin configurar nada; `verify_identity` no (el certificado es autofirmado).
  - «Como lo haría el PHP» es un `UPDATE viajes SET <columna programada> = …` que deja que `ON UPDATE current_timestamp()` mueva `updated_at`.
  - Sin Traefik: `convivencia-verificar` corre sin `--limite` y con una URL `http://`, así que se salta la redirección, el puerto 5432 y el 429, que se comprueban en producción.
- **`scripts/convivencia-verificar`:** bash + `curl` (sin dependencias nuevas). Cada comprobación imprime `ok` o `FALLA: <qué>` y el código final es el número de fallas (como mucho 100). El 5432 se prueba con `bash -c '</dev/tcp/<host>/5432'` y `timeout 3`. La ráfaga: 300 peticiones con `xargs -P 50`.

### 14. Imagen en el CI (R29)

- Un job `imagen` en `.github/workflows/harness.yml` con `needs: harness`, `if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'` (el workflow ya filtra `push` a `main`), `permissions: { contents: read, packages: write }` solo en ese job.
- Sin acciones nuevas: `actions/checkout` (fijada por SHA, `persist-credentials: false`, como el job `harness`), y `docker build`, `bash scripts/ensayo-convivencia --imagen …`, `docker login ghcr.io --password-stdin` (con `GITHUB_TOKEN` por `env:`) y `docker push`, que ya están en el runner.
- `VITE_CLERK_PUBLISHABLE_KEY` desde `vars.VITE_CLERK_PUBLISHABLE_KEY` (variable del repositorio, pública) y `TRACKER_VERSION` desde `github.sha`, las dos por `env:` y usadas como `"$VAR"` dentro de `run:`.
- El nombre de la imagen: `ghcr.io/` + `github.repository` en minúsculas (con `${REPO,,}` en bash) + `:sha-<commit>`.

### 15. Volver atrás (R28) y pausar el refresco

- **Alcance:** solo la convivencia: mientras la capacidad nunca se encendió y no empezó la congelación del origen de `migracion-corte`. Desde la congelación, la vuelta es la de `migracion-corte` (R29–R32: drenar, apagar la capacidad, demostrar que no hubo operaciones nativas o exportarlas, conciliar Clerk), y `docs/despliegue.md` lo dice en la primera línea de «Volver atrás». Detener el compose después de una escritura nativa perdería datos.
- **Procedimiento:** en Dokploy, detener el compose de la app nueva (quita el router de `<dominio-app>` y los dos contenedores). Opcional: borrar el registro DNS del subdominio y, en Hostinger, la cuenta de solo `SELECT`.
- **Qué no se toca nunca:** el código del PHP, sus archivos `.htaccess`, sus dominios, su base (salvo la cuenta nueva) y su CORS.
- **Reactivar:** arrancar el compose. El refresco sigue desde la última corrida correcta; si pasó mucho tiempo, la ventana del incremental sigue cubriendo (se calcula desde la `marca_origen` de la última corrida correcta).
- **Se ensaya en producción** antes de anunciar la app (entregables): con la app arriba, se detiene, se comprueba que el PHP responde igual, y se vuelve a arrancar.
- **Pausar el refresco** (lo usa `migracion-corte` en su R14, «pausar y drenar»): detener solo el servicio `refresco`. Recibe SIGTERM y sale en menos de 5 s (R18); con `restart: unless-stopped`, Dokploy no lo vuelve a arrancar. Comprobar la parada: el contenedor está detenido y `SELECT pg_try_advisory_lock(<CLAVE_FASE>)` con el rol dueño da `true` (ningún comando sostiene el lado compartido; se suelta enseguida). Un `docker exec` manual tampoco puede correr si el contenedor está detenido. Retirar los permisos de esos procesos (la cuenta de MariaDB, `CLERK_SECRET_KEY` del servicio) lo decide `migracion-corte`.

### 16. Seguridad: entradas, controles y riesgos (para `docs/security.md`)

- **Entradas nuevas:** argumentos y entorno de `tracker-api refrescar` (validados antes de conectar, R14); `tracker-api salud` (sin entrada externa); `GET /api/v2/fase` (sin parámetros); las rutas de archivos bajo `WEB_DIR` (normalizadas por `ServeDir`, R5); `SENTRY_DSN` (URL `https://` validada); lo que responde MariaDB (`SHOW GRANTS`, ya tratado como texto).
- **Controles que se cierran:** CORS (no hay), cabeceras de seguridad y CSP (R7, R8), límite de peticiones (Traefik, R4), HTTPS con redirección (Traefik), el proceso expuesto sin secretos de escritura (§3), base sin puerto público, rol de la API mínimo (R25), cuenta de MariaDB de solo lectura y con TLS (R14, R15), imagen sin root ni shell (R1).
- **Riesgos que se documentan:**
  - la clave publicable de Clerk va en el JavaScript y en la imagen (es pública por diseño);
  - la imagen es pública (decisión 6) y trae el mismo código que el repositorio, que ya es público;
  - la credencial de MariaDB (lectura de datos personales de producción) vive en Dokploy, como hoy la del PHP en Hostinger;
  - Sentry recibe metadatos sin datos personales (§10);
  - el respaldo de estilos de R7, si llega a aplicarse;
  - la cuenta de MariaDB (decisión 5): solo `SELECT`, IP restringida y `verify_identity`; si Hostinger no permite alguna de las tres, no se despliega hasta que el leader lo decida con el humano, y lo que se acepte entra aquí con fecha de revisión.

### Supuestos

- Dokploy trae Traefik v3 con los *entrypoints* `web` y `websecure`, el *certresolver* `letsencrypt` y la red `dokploy-network`. El implementer lo confirma en la documentación de la versión instalada.
- El servidor de Dokploy es x86_64.
- El DNS de `<dominio-app>` no pasa por el proxy de Cloudflare. Si pasa, el límite por IP de Traefik vería las IP de Cloudflare: se usa `CF-Connecting-IP` como criterio y se anota.
- `importador_corridas.marca_origen` es `timestamptz` (la hora de MariaDB convertida desde `-06:00` fijo, como los demás `DATETIME`).
- La MariaDB de Hostinger acepta TLS 1.2 o superior (rustls no habla versiones anteriores).

### Datos pendientes antes del despliegue

No cambian el diseño ni bloquean ninguna tarea; solo el despliegue y la prueba real los esperan ([[requirements]], «Datos pendientes antes del despliegue»):

- el nombre del subdominio y quién administra su DNS (decisión 1): fijan `DOMINIO_APP`, `CLERK_AUTHORIZED_PARTIES`, el `Host` de Traefik y los registros de Clerk;
- lo que permite Hostinger (decisión 5): MySQL remoto con lista de IP, el host, la IP de salida del servidor de Dokploy, la cuenta de solo `SELECT` y `verify_identity`. Si falta algo, R15 impide arrancar y el leader decide con el humano antes de desplegar;
- el plan de la organización de Sentry (decisión 6) y el tamaño actual de la base (decisión 3: con él se decide si se baja a 2 minutos).

### Variables de entorno nuevas

| Variable | Dónde | Para qué |
|---|---|---|
| `WEB_DIR` | servidor (la imagen la define) | carpeta con el build de la web; sin ella solo se sirve `/api/v2` |
| `SENTRY_DSN` | servidor y refresco (secreta) | proyecto de Sentry; sin ella, las alertas van a la traza |
| `TRACKER_VERSION` | la imagen (argumento de construcción) | `release` en Sentry |
| `TRACKER_IMAGEN`, `DOMINIO_APP`, `SERVIDOR_DATABASE_URL`, `REFRESCO_DATABASE_URL`, `REFRESCO_CADA_MINUTOS` | `compose.produccion.yml` (Dokploy) | imagen, dominio, las dos conexiones a PostgreSQL y el intervalo |

Se documentan en `docs/conventions.md` y en `.env.example` (sin valores reales) en el mismo cierre.

### Cambios a specs y documentos aprobados

El 2026-12-16 ya quedaron escritos: una sección «Enmienda del 2026-12-16 (la implementa migracion-convivencia-lectura)» al final de los requirements de `migracion-importador` y `migracion-auth-roles` (están `done` y no se reescriben), enmiendas técnicas marcadas en `migracion-notificaciones` y `migracion-administracion` (sin renumerar ni tocar su aprobación) y `docs/stack.md` §6.2. Al cerrar, el implementer solo confirma que lo implementado coincide con esas notas.

- **[[../migracion-importador/requirements|migracion-importador]]:** R20 (las tablas con borrado físico pasan de 7 a 5, R19 de aquí); el bloqueo de fase y los códigos 1 (fase desconocida), 4 (cambio de fase en curso) y 5 (capacidad encendida) (R13 de aquí); TLS obligatorio hacia un host que no es local (R14 de aquí, en `ConfigImportador`). Nota al pie de cada requisito con la fecha y esta feature, como hizo `migracion-esquema-produccion`.
- **[[../migracion-auth-roles/requirements|migracion-auth-roles]]:** el bloqueo de fase y los mismos tres códigos en `clerk importar` y `clerk sincronizar` (R13 de aquí); el servidor se conecta en producción como miembro de `tracker_servicio`, y `tracker_acceso_por_clerk` se concede también a ese rol (R25 de aquí).
- **Specs que reusan la capacidad** (las corrige el leader según `progress/orden-api.md`; las de 12 y 14 ya están corregidas el 2026-12-16): `migracion-notificaciones` §1 y R9 («si esta feature se implementa primero, la introduce»; el arranque con `config.solo_lectura` debe leer la base); `migracion-administracion` R17 y su punto 5 («la introduce la primera de las dos»); `migracion-escritura-monitoreo` §1 (ya apunta aquí); `migracion-portal-cliente` §1 (`FOR SHARE` pasa al bloqueo de fase; R42 queda cumplida por R20 de aquí); `migracion-corte` §2 (`GET /api/v2/fase` es la ruta de la 11; el protocolo de §6 de aquí); `enlace-publico-seguimiento` R1 y `mensajes-viaje` («si esta feature la introduce»).
- **[[../sistema-de-diseno/design|sistema-de-diseno]]:** `MarcoApp` ya incluye `aviso` (compatible).
- **`docs/stack.md`** §6.2 (el subdominio y las 5 tablas), §5 y §6.3 (entregables); **`docs/PROMPTS.md`** queda como está (es el prompt original), con la desviación explicada aquí y en §6.2.

### Para las features siguientes

- **Toda feature que escribe (12–19, 23):** pone esta como dependencia; en cada ruta usa el extractor `EscrituraNativa` (después de la guarda de rol, antes del cuerpo) y `db::fase::confirmar_escritura` dentro de la transacción; en la web, `useFase()` para deshabilitar controles. No crea otra tabla, otra ruta de fase ni otro `AppError`.
- **Tareas de fondo que escriben (detector de 12, motor de 18):** corren como `tracker_servicio`, sin `SET ROLE tracker_app`; para escribir, cada una agrega funciones `SECURITY DEFINER` acotadas con `EXECUTE` para `tracker_servicio`, toma el lado compartido del bloqueo de fase en cada pasada y prueba que el mismo DML directo sin sesión da `42501` (también sobre las tablas importadas de la 12).
- **`migracion-corte`:** cambia la fase solo con `tracker_cambiar_fase` (espera a todos, §6), con el rol dueño o un rol de despliegue al que le dé `UPDATE` y `EXECUTE`; pausa el refresco como dice §15; todo código distinto de 0 de los comandos heredados, incluido 5, le impide avanzar; al volver, apagar la capacidad no reanuda el refresco (sigue detenido hasta conciliar); quita el servicio `refresco` al cerrar; la línea de R22 desaparece sola con `escritura_nativa` en `true`; decide los respaldos y Sentry en la web; mueve el dominio del PHP si se decide.
- **`mapa-en-vivo`:** MapLibre y OpenFreeMap necesitan agregar a la CSP los orígenes de los tiles y estilos (`connect-src`, `img-src`) y `worker-src blob:` (ya está). Toda pantalla que cargue algo de otro origen cambia `csp_de_la_web` y su prueba.
- **`migracion-limpieza`:** quita `tracker-api refrescar`, la regla de TLS de `ConfigImportador`, `LEGACY_DATABASE_URL` de Dokploy y la cuenta de MariaDB.

## Archivos afectados

- **domain:** `api/src/domain/refresco.rs` (umbral, atraso, `VigiaAtraso`, decisión de alertas del ciclo, permisos de `SHOW GRANTS`), `api/src/domain/mod.rs`.
- **application (casos):** `api/src/casos/refrescar.rs` (ciclo, limpieza de corridas), los casos de uso de `clerk importar` y `clerk sincronizar` (bloqueo de fase y códigos).
- **db:** `api/src/db/fase.rs` (`CLAVE_FASE`, lectura de la capacidad para la guarda y `GET /fase`, `confirmar_escritura`, `tomar_para_comando`), `api/src/db/refresco.rs` (último refresco, limpieza, `vinculos_clerk` vacía).
- **routes:** `api/src/routes/{fase,web,cabeceras,escritura}.rs` (la ruta nueva, la web, CSP y cabeceras, el extractor `EscrituraNativa`), `api/src/routes/mod.rs` (capas: compresión, cabeceras, pánico, errores 500), la anotación de utoipa.
- **importador:** `api/src/importador/catalogo.rs` (7 → 5), `api/src/importador/mod.rs` (bloqueo de fase y códigos 1, 4 y 5).
- **resto de la API:** `api/src/main.rs` (subcomandos `refrescar` y `salud`, Sentry, tarea de atraso), `api/src/cli/{refrescar,salud}.rs`, `api/src/config.rs` (`WEB_DIR`, `SENTRY_DSN`, `TRACKER_VERSION`, `ConfigRefresco`, regla de TLS), `api/src/alertas/{mod,sentry}.rs`, `api/src/error.rs` (`SoloLectura` con el mensaje neutro), `api/Cargo.toml` y `Cargo.lock` (`tower-http` con `fs`, `compression-br`, `compression-gzip`, `set-header` y `catch-panic`; `sentry`; `ring` directo; la feature de TLS de SQLx).
- **migraciones:** la migración de esta feature (el número se asigna al implementar: `capacidad_escritura`, `tracker_cambiar_fase()`, `tracker_servicio`, `tracker_ultimo_refresco()`, índice y concesiones), `db/migrations/README.md`, `db/produccion/{arranque,rol-api}.sql`.
- **pruebas:** `api/tests/{convivencia_web,convivencia_solo_lectura,convivencia_fase,convivencia_refresco,convivencia_rol_api,convivencia_salud}.rs`; ajuste en las del importador que cuentan `CON_BORRADO_FISICO`.
- **web:** `web/vite.config.ts`, `web/src/lib/csp.ts`, `web/src/lib/auth/aplicacion.tsx` (nonce a Clerk y Base UI), `web/src/lib/auth/marco.tsx`, `web/src/lib/api/fase.ts`, `web/src/lib/api/cliente.ts` (503 `solo_lectura` → pedir la fase), `web/src/lib/api/openapi.json` y tipos, `web/src/lib/dominio/fechas.ts`, `web/src/lib/ui/{EstadoDatos,MarcoApp}.tsx`, sus pruebas, `web/e2e/csp.spec.ts`.
- **despliegue:** `Dockerfile`, `.dockerignore`, `compose.produccion.yml`, `compose.ensayo.yml`, `scripts/ensayo-convivencia`, `scripts/convivencia-verificar`, `.github/workflows/harness.yml`.
- **docs:** `docs/despliegue.md` (nuevo), `docs/security.md`, `docs/conventions.md`, `.env.example`, `docs/stack.md`, `docs/verification.md`, `docs/maps/`; `AGENTS.md` §9.4 lo edita el leader.

## Alternativas descartadas

- **Rutear `/api/v2` y la web nueva dentro del dominio del PHP** (`docs/PROMPTS.md`): compartiría origen con un PHP que tiene un XSS almacenado y guarda su token en `localStorage`; volver atrás obligaría a tocar el proxy del PHP, y las cookies de Clerk quedarían al alcance de páginas que no controlamos.
- **El refresco como tarea de Tokio dentro del servidor:** el proceso expuesto a internet tendría la credencial de MariaDB, la clave secreta de Clerk y el rol dueño, y un refresco pesado competiría con las peticiones. Además, con dos réplicas del servidor habría dos refrescos (el bloqueo lo evitaría, pero los secretos seguirían duplicados).
- **Un *cron* de Dokploy que arranque un contenedor por corrida:** cada corrida pagaría el arranque y la conexión TLS; no puede guardar entre corridas el estado de las alertas («tres seguidos»), y deja la programación fuera del repositorio.
- **Que Dokploy construya la imagen en el servidor:** compilar Rust en release pide varios GB de memoria y minutos de CPU en la misma máquina que sirve la app, y la imagen no pasaría por el ensayo ni por el CI antes de llegar a producción.
- **Imagen final `debian:trixie-slim`:** trae shell y `apt` (más superficie y más avisos de vulnerabilidades) solo para tener `curl` en el chequeo de salud; `tracker-api salud` lo hace sin nada extra.
- **`scratch` con musl:** ring y la asignación de memoria de musl dan problemas conocidos de rendimiento, y habría que copiar los certificados a mano; distroless `cc` pesa unos MB más y evita las dos cosas.
- **La bandera de solo lectura por variable de entorno:** descartada en `docs/stack.md` §6.2: una variable mal puesta encendería escrituras con el importador corriendo. En la base, encenderla espera a la corrida (§6).
- **`SELECT … FOR SHARE` sobre la fila de la capacidad** (lo que proponían los borradores de 15 y de esta spec): PostgreSQL exige `UPDATE` sobre la tabla para bloquear filas, así que habría que dárselo a `tracker_app` y al servicio, que entonces podrían cambiar la fase. El bloqueo asesor no pide privilegios y da el mismo orden.
- **Que la primera feature que escribe cree la capacidad:** cada spec lo decía a su manera y habría quedado una sola tabla con varias formas de leerla. Con un dueño único, todas usan la misma guarda, el mismo bloqueo y la misma ruta (`progress/orden-api.md`).
- **Dos rutas de estado (`/refresco` y `/fase`):** dos consultas con polaridades inversas pueden discrepar unos segundos y dejar la caché de la web a medias. Una sola, con los dos campos de la misma lectura.
- **Una instrucción de «registra en la aplicación anterior» en la interfaz y en el 503:** falsa durante la congelación del corte (ver §12).
- **Que el servidor herede `tracker_app`:** una tarea de fondo tendría, sin sesión, los permisos de escritura que cada feature le dé a `tracker_app`; RLS los frenaría, pero el permiso estaría ahí. Con `tracker_servicio` sin herencia, el `42501` llega antes.
- **Replicación por *binlog* o CDC:** Hostinger compartido no da *binlog* ([[../../docs/stack|stack]] §6.2).
- **Reutilizar la cuenta de MariaDB del PHP:** puede escribir; un error en el importador podría tocar producción. R15 lo impide.
- **CORS con lista blanca:** solo hace falta si la web y la API viven en orígenes distintos; aquí comparten origen.
- **Limitar peticiones dentro de axum** (por ejemplo `tower_governor`): Traefik ya lo hace antes de que la petición llegue al proceso, y con una sola réplica no hay estado que compartir.
- **`sentry` con su transporte `reqwest`, o `sentry-tower`:** `reqwest` duplica el cliente HTTP y se descartó por licencias en `migracion-auth-roles`; `sentry-tower` adjunta la URL y las cabeceras de la petición.
- **Avisar del refresco con SSE:** el tiempo real llega con su propia feature; una consulta cada 60 s cuesta poco y la copia cambia cada 5 min.
- **Calcular «atrasado» en la web:** la alerta de Sentry y la interfaz podrían discrepar; con la regla en la API, las dos dicen lo mismo.
- **La hora en el menú de la cuenta o en el encabezado de cada página:** en el menú no se ve; en el encabezado, cada pantalla tendría que acordarse de ponerla. `MarcoApp` la pone en todas.
- **El servidor con el rol dueño, como en desarrollo:** RLS no aplica a los dueños de las tablas fuera de `SET ROLE`, y un error en una ruta podría escribir en el catálogo. El rol de la API solo puede lo que `tracker_app`.
- **Precomprimir los archivos de la web en el build:** pide un plugin de Vite más; el tráfico es bajo y el JSON se comprime al vuelo de todas formas.

## R30 — Ejecución local

El script crea un entorno efímero de PostgreSQL y MariaDB con los datos de paridad, aplica migraciones, importa y prepara vínculos de prueba. Arranca Axum en 127.0.0.1:8181 y Vite en 127.0.0.1:5174. Un complemento exclusivo de la configuración local de Vite emite identidades de prueba y expone su JWKS. Solo existe en esa ejecución. No se altera la verificación de Clerk en la API ni la compilación habitual de la web. Cerrar la ejecución retira sus procesos y sus dos contenedores temporales.

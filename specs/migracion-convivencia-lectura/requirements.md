---
feature: "migracion-convivencia-lectura"
status: approved # draft | approved
tags: [harness, spec]
---

# Requisitos — [[migracion-convivencia-lectura]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§5, §6 y §10).
> Contexto: `docs/stack.md` §6.2 (estrategia y «Fase de escritura»), §6.3 y §6.5
> (rollback de la fase 11), `docs/PLAN.md` §4 y §7, `docs/security.md`,
> [[../migracion-importador/design|migracion-importador]] («Para las features
> siguientes» y la limitación conocida de R13),
> [[../migracion-auth-roles/design|migracion-auth-roles]] («Para las features
> siguientes»), [[../sistema-de-diseno/requirements|sistema-de-diseno]]
> («Fuera de alcance»: servir `web/dist` y la CSP), `progress/orden-api.md` (dueños
> y orden de la API) y `progress/revision-cruzada-api.md` §2, §3 y §6.

Esta feature saca la app nueva a producción por primera vez, **en solo lectura**.
Una sola imagen Docker trae el binario de Rust y la web; en Dokploy corren dos
contenedores de esa imagen: el **servidor** (API de `/api/v2` y la web, en un
dominio propio) y el **refresco** (copia periódica de MariaDB a PostgreSQL y
sincronización de usuarios con Clerk). El PHP sigue siendo el sistema principal y
no se toca: los monitoristas y los clientes siguen escribiendo en Bitácora y en el
Planificador, y la app nueva muestra esa copia con la hora a la que corresponde.
La seguridad y la reversibilidad mandan: la app nueva nunca escribe en MariaDB, y
quitarla deja todo como estaba.

Esta feature es la **dueña única** de tres piezas que reusan todas las que escriben
(12–19 y 23, `progress/orden-api.md`): la capacidad de escritura nativa con su guarda
común, `AppError::SoloLectura` y el bloqueo de fase (R11–R13); el estado de fase para
la web, `GET /api/v2/fase` (R20), que cumple también R42 de `migracion-portal-cliente`;
y la consulta de ese estado en `MarcoApp` (R24). Se implementa justo después de
`migracion-lectura-viajes`. Usa `MarcoApp` de `sistema-de-diseno` (R22–R24) y la
configuración de Playwright de `pantalla-inicio` (R10).

Los requisitos marcados **(decisión N)** siguen la decisión del humano del
2026-12-16 con ese número (al final, «Decisiones»). Los datos que solo tiene el
humano (el subdominio y su DNS, la IP de salida de Dokploy y lo que permite
Hostinger) no bloquean la spec: todo se implementa y se prueba en local y con el
ensayo, y solo el despliegue a producción espera esos datos («Datos pendientes
antes del despliegue»).

## Entrega local prioritaria del 2026-12-16

Por decisión del usuario, la puesta en producción y sus verificaciones R27 y R28 se reservan para el final. Siguen siendo obligatorias antes del anuncio y del corte. La aceptación local comprueba la herramienta de verificación sobre datos sintéticos y la retirada y reactivación local. La evidencia real se registra por separado en `progress/produccion-pendiente.md`. Ningún ensayo local se presenta como despliegue.

- **R30**: Al ejecutar `bash scripts/tracker-local` en el equipo de desarrollo, el usuario podrá navegar por las cinco pantallas con la API Rust, PostgreSQL, viajes y cuentas sintéticas de hoy, en modo lectura. El acceso local permitirá alternar monitoreo y cliente y salir. Solo se simula la identidad, con un emisor aislado y efímero en loopback. El servidor real verifica los tokens, roles y asignaciones. La compilación ordinaria no incluirá esta opción. Detener y reiniciar el entorno no cambiará otras bases, ni usará datos de producción o claves reales.

Ampliación aprobada por el leader con la aprobación general del humano del 2026-12-16 y su instrucción de priorizar el funcionamiento local.

## Términos

- **App nueva:** el binario `tracker-api` más la salida de `pnpm --dir web build`, en una sola imagen.
- **Servidor:** `tracker-api` sin subcomando: la API de `/api/v2` y la web.
- **Refresco:** el proceso `tracker-api refrescar`, en su propio contenedor con la misma imagen. **Ciclo:** una pasada del refresco (R16).
- **Origen:** la MariaDB de producción en Hostinger (`u558294948_bitacora_dev`), leída con `LEGACY_DATABASE_URL`. **Host local:** `127.0.0.1`, `[::1]` o `localhost`.
- **Último refresco:** la `marca_origen` (hora de MariaDB al abrir su snapshot) de la corrida del importador más reciente que terminó con código 0, según `importador_corridas`. Es la hora a la que corresponden los datos que muestra la app nueva.
- **Refresco atrasado:** no hay último refresco, o tiene más de **15 minutos** según el reloj de la API **(decisión 3)**.
- **Capacidad de escritura nativa:** la de `docs/stack.md` §6.2 «Fase de escritura»: una sola, guardada en PostgreSQL y creada por esta feature (R11). **Apagada** es la convivencia; la enciende y, si hay vuelta, la apaga `migracion-corte` con su rol de despliegue.
- **Bloqueo de fase:** un bloqueo asesor de PostgreSQL con una clave fija. Quien escribe o importa toma su lado **compartido** antes de leer la capacidad y lo suelta al terminar; cambiar la capacidad toma el lado **exclusivo**, así que espera a que terminen todos los que lo tienen y nadie empieza mientras dura (R11).
- **Fase desconocida:** la capacidad no se pudo leer (base caída, error de permisos). Nunca se trata como permiso para escribir ni para importar.
- **Ruta que escribe:** toda operación de `/api/v2` con método `POST`, `PUT`, `PATCH` o `DELETE` que declara el contrato OpenAPI (R26 de `migracion-lectura-viajes`).
- **Rol de servicio:** `tracker_servicio`, el rol sin login que crea esta feature para lo que el servidor hace **fuera** de una petición con sesión (buscar el vínculo de Clerk, leer la fase y el último refresco, tareas de fondo). No hereda los permisos de `tracker_app`: solo puede pasar a él con `SET LOCAL ROLE` dentro de la transacción de cada petición (R25).
- **Rol de la API:** el rol de login de PostgreSQL con el que se conecta el servidor en producción: miembro de `tracker_servicio` y de nada más. **Rol dueño:** el que aplica las migraciones e importa (dueño de las tablas y miembro de `tracker_importador`).
- **Dominio de la app:** el subdominio propio de la app nueva **(decisión 1)**. En los requisitos, `<dominio-app>`.
- **Alerta:** un evento en Sentry (con `SENTRY_DSN`) o, sin él, una línea `ERROR` o `WARN` en la traza con el mismo texto. Nunca lleva valores de filas, correos, nombres, hashes, tokens ni URL con contraseña: solo el componente, el modo, los códigos de salida, nombres de tabla y conteos.
- **Ensayo:** el despliegue completo en la máquina de desarrollo (o en el CI), con la imagen y bases propias en contenedores (R26). Nunca toca producción ni las bases de `compose.dev.yml`.

Códigos de salida nuevos:

| Comando | Código | Significa |
|---|---|---|
| `tracker-api importar …`, `tracker-api clerk importar …`, `tracker-api clerk sincronizar …` | 5 | La capacidad de escritura nativa está encendida: no se tocó nada (R13) |
| los mismos | 4 | Además de «otra corrida en curso»: un cambio de fase en curso (R13) |
| los mismos | 1 | Además de los casos de hoy: fase desconocida (R13) |
| `tracker-api refrescar` | 0 | Terminó por SIGTERM (con `--cada`), o el único ciclo terminó con su importador en 0 (sin `--cada`) |
| `tracker-api refrescar` | 1 | Uso, configuración o arranque (R14, R15) |
| `tracker-api refrescar` sin `--cada` | 2 a 5 | El código de la última corrida del importador de ese ciclo |
| `tracker-api salud` | 0 / 1 | El servidor respondió sano / cualquier otro caso (R3) |

## Requisitos funcionales

### Imagen y contenedores

- **R1**: WHEN se construye la imagen desde la raíz del repositorio con `docker build` y los argumentos `VITE_CLERK_PUBLISHABLE_KEY` y `TRACKER_VERSION` THE SYSTEM SHALL producir una imagen de varias etapas cuya etapa final:
  - corre como un usuario distinto de root (UID y GID distintos de 0);
  - no trae shell, gestor de paquetes, compilador, `node_modules` ni código fuente: solo `/app/tracker-api`, `/app/web` (la salida del build de la web), los certificados de CA del sistema y lo que trae su imagen base;
  - parte, en todas sus etapas, de imágenes fijadas por versión exacta o por digest (`bash scripts/stack-check` sin avisos `DK001`);
  - define `API_ADDR=0.0.0.0:8080`, `WEB_DIR=/app/web` y `TRACKER_VERSION`, expone el puerto 8080 y, sin argumentos, arranca el servidor;
  - pesa menos de 100 MB según `docker image inspect`.
- **R2**: WHILE se construye la imagen THE SYSTEM SHALL mandar a Docker solo lo que permite la lista de `.dockerignore`: `api/` sin `target/`, `web/` sin `node_modules/` ni `dist/`, `db/migrations/` y los manifiestos de pnpm y Node de la raíz. Ni `legacy/`, ni `.git/`, ni `docs/`, ni `progress/`, ni ningún archivo `.env*` llega al contexto ni a la imagen, y la imagen no contiene ninguna variable del entorno de quien construye salvo `VITE_CLERK_PUBLISHABLE_KEY` y `TRACKER_VERSION`. La prueba crea en la raíz un `.env.ensayo` con un marcador, pone otro marcador en `CLERK_SECRET_KEY` del entorno, construye, borra el archivo siempre, y busca los dos marcadores en todos los archivos de la imagen y en `docker history`.
- **R3**: WHEN se ejecuta `tracker-api salud` THE SYSTEM SHALL pedir `GET http://127.0.0.1:<puerto de API_ADDR>/api/v2/salud` y terminar con código 0 si responde 200 en menos de 3 s, o con 1 en cualquier otro caso (sin respuesta, otro estado, más de 3 s), sin leer `DATABASE_URL` ni las variables de Clerk. Es el chequeo de salud del servidor; la imagen no declara `HEALTHCHECK`, para que el contenedor del refresco no lo herede.
- **R4**: **(decisiones 1 y 3)** WHEN se despliega `compose.produccion.yml` THE SYSTEM SHALL levantar dos servicios de la misma imagen (`TRACKER_IMAGEN`):
  - `servidor`: el servidor, con el chequeo de salud de R3; recibe solo `DATABASE_URL` (del rol de la API), `CLERK_ISSUER`, `CLERK_AUTHORIZED_PARTIES` (igual a `https://<dominio-app>`), `SENTRY_DSN` y `RUST_LOG`; Traefik lo publica en `https://<dominio-app>` con certificado, redirección de `http://` a `https://` y un límite de peticiones por IP;
  - `refresco`: `tracker-api refrescar --cada <REFRESCO_CADA_MINUTOS>` (5 por omisión), sin chequeo de salud; recibe solo `DATABASE_URL` (del rol dueño), `LEGACY_DATABASE_URL`, `CLERK_SECRET_KEY`, `SENTRY_DSN` y `RUST_LOG`;
  - los dos: sistema de archivos de solo lectura, sin capacidades de Linux (`cap_drop: ALL`), con `no-new-privileges`, con límite de memoria, `restart: unless-stopped` y sin puertos publicados en el servidor de Dokploy.

  PostgreSQL no va en este archivo: es la base que administra Dokploy, así que quitar o detener el compose nunca borra datos. El ensayo comprueba cada punto con `docker inspect` de los contenedores, incluido que `servidor` no tiene `LEGACY_DATABASE_URL` ni `CLERK_SECRET_KEY` en su entorno.

### La web servida por el binario

- **R5**: WHILE `WEB_DIR` está definida THE SYSTEM SHALL atender, además de `/api/v2`:
  - `GET` o `HEAD` de un archivo que existe dentro de `WEB_DIR`, salvo `index.html`: el archivo con su `Content-Type`; bajo `/assets/` con `Cache-Control: public, max-age=31536000, immutable`, y fuera de ahí con `Cache-Control: no-cache`;
  - `/`, `/index.html` y toda ruta que no es un archivo y no empieza con `/api/` ni con `/assets/`: `index.html` con 200, el nonce de R7 y `Cache-Control: no-store` (las rutas de la web las resuelve TanStack Router);
  - un archivo que no existe bajo `/assets/`: 404 sin HTML;
  - una ruta bajo `/api/` que no existe: 404 con `{"error":{"code":"no_encontrado","message":"No existe esa ruta."}}`;
  - una ruta que intenta salir de `WEB_DIR` (`..`, `%2e%2e`, `%2f`, barras invertidas): 400 o 404, nunca un archivo de fuera;
  - un método distinto de `GET` y `HEAD` fuera de `/api/`: 405.

  IF `WEB_DIR` está definida y no es una carpeta con un `index.html` que trae el marcador del nonce que deja el build (R7) THEN THE SYSTEM SHALL no arrancar, con un error que nombra la variable sin repetir su valor. Sin `WEB_DIR`, el servidor solo atiende `/api/v2`, como hoy en desarrollo (la web la sirve Vite).
- **R6**: WHEN una respuesta de JSON, HTML, JavaScript, CSS o SVG de más de 1 KiB se pide con un `Accept-Encoding` que incluye `br` o `gzip` THE SYSTEM SHALL mandarla comprimida, con brotli si se acepta y si no con gzip, y con `Vary: Accept-Encoding`. Las fuentes `woff2` y las imágenes ya comprimidas van tal cual.

### Cabeceras de seguridad

- **R7**: WHEN el servidor responde `index.html` THE SYSTEM SHALL:
  - generar un nonce nuevo para esa respuesta: 16 bytes de un generador criptográfico en base64; dos respuestas nunca repiten nonce;
  - ponerlo en cada `<script>`, `<link>` y `<style>` que trae el build y en la etiqueta `<meta property="csp-nonce">`, sin que quede en el cuerpo el marcador que deja Vite;
  - mandar exactamente esta `Content-Security-Policy`, con `<n>` el nonce y `<emisor>` el valor de `CLERK_ISSUER`: `default-src 'self'; script-src 'nonce-<n>' 'strict-dynamic' https: 'unsafe-inline'; style-src 'self' 'nonce-<n>'; img-src 'self' data: https://img.clerk.com; font-src 'self'; connect-src 'self' <emisor>; frame-src https://challenges.cloudflare.com; worker-src 'self' blob:; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'`.

  `https:` y `'unsafe-inline'` en `script-src` solo los usan los navegadores sin CSP 3: con nonce y `'strict-dynamic'`, los demás los ignoran ([[design]]). IF la prueba de R10 o la prueba real con Clerk de producción muestra que Clerk o Base UI insertan estilos sin nonce THEN `style-src` pasa a `'self' 'unsafe-inline'` (sin nonce), el resto de la política no cambia y queda anotado en `docs/security.md` como riesgo aceptado.
- **R8**: WHEN el servidor responde cualquier petición (API, web, errores y 404) THE SYSTEM SHALL mandar `Strict-Transport-Security: max-age=31536000`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, `X-Frame-Options: DENY`, `Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()` y `Cross-Origin-Opener-Policy: same-origin`; y, en toda respuesta que no es `index.html`, `Content-Security-Policy: default-src 'none'; frame-ancestors 'none'; base-uri 'none'`.
- **R9**: WHEN llega una petición con un `Origin` de otro sitio, o una petición `OPTIONS` de verificación previa de CORS, THE SYSTEM SHALL no mandar ninguna cabecera `Access-Control-*`: la web y la API comparten origen y la lista blanca de CORS queda vacía. La prueba usa `Origin: https://otro.example` en `GET /api/v2/salud`, en una ruta con sesión y en un `OPTIONS` con `Access-Control-Request-Method: GET`.
- **R10**: WHEN la web corre servida por el binario con la CSP de R7 THE SYSTEM SHALL leer el nonce de `<meta property="csp-nonce">` y pasarlo a `ClerkProvider` (`nonce`, con la telemetría de Clerk apagada) y al proveedor de CSP de Base UI, de modo que el navegador no registra ninguna violación de CSP (`securitypolicyviolation`) en `/entrar`, `/inicio` (monitoreo) y `/mis-viajes` (cliente). Lo prueba Playwright (con la configuración que estrena `pantalla-inicio`) contra el binario con `web/dist` y la sesión de prueba de esa suite; la carga real de Clerk se comprueba en la prueba real (entregables).

### Solo lectura

- **R11**: WHEN se aplican las migraciones THE SYSTEM SHALL crear, en la migración de esta feature, la capacidad de escritura nativa común, **apagada**, y el protocolo para cambiarla:
  - una sola fila; `tracker_app` y `tracker_servicio` solo la leen;
  - la única forma de cambiarla es una función de la base que toma el lado exclusivo del bloqueo de fase, cambia la fila y anota quién y cuándo; solo puede ejecutarla el rol dueño (o el rol de despliegue que defina `migracion-corte`), nunca `tracker_app`, `tracker_servicio` ni el rol de la API;
  - ninguna ruta, comando ni tarea de esta feature la cambia.

  La prueba hace ida y vuelta (encender y apagar) con el rol dueño; comprueba que con el rol de la API el `UPDATE` directo y la función responden `42501`; y que, mientras una transacción de escritura de prueba tiene el lado compartido, el cambio espera y solo se confirma cuando esa transacción termina.
- **R12**: WHILE la capacidad está apagada o la fase es desconocida THE SYSTEM SHALL responder a toda ruta que escribe, después de la guarda de sesión y de rol de esa ruta y antes de validar su cuerpo o de abrir una transacción de escritura, con 503 y `{"error":{"code":"solo_lectura","message":"La aplicación está en modo de solo lectura."}}` (el mensaje neutro de R3 de `migracion-escritura-monitoreo` y R2 de `migracion-portal-cliente`), sin cambiar ninguna fila; con la fase desconocida, además, una línea en la traza sin datos de la petición. La excepción aprobada de R9 de `migracion-notificaciones` conserva su mensaje, con el mismo código y estado. Con la capacidad encendida, la guarda deja pasar, y la transacción de escritura de cada ruta llama a una función común que toma el lado compartido del bloqueo de fase, vuelve a leer la capacidad y responde el mismo 503 sin confirmar nada si la encuentra apagada o no la puede leer. La prueba recorre las rutas que escriben del contrato OpenAPI con un cuerpo inválido y sesiones de `admin` y de `cliente_editor`: cada una recibe 503 `solo_lectura` o el 403 de la guarda de esa ruta, nunca otra respuesta ni un cambio en la base. Además prueba la guarda sobre una ruta que solo existe en la prueba, porque al implementar esta feature puede no haber ninguna ruta que escriba.
- **R13**: WHEN empieza `tracker-api importar` (los dos modos), `tracker-api clerk importar` o `tracker-api clerk sincronizar` (con o sin `--simular`, y también dentro de un ciclo del refresco) THE SYSTEM SHALL, después de validar su configuración y antes de conectarse a MariaDB, llamar a Clerk o escribir en PostgreSQL, tomar el lado compartido del bloqueo de fase en una conexión propia, conservarlo hasta terminar (incluidas todas las llamadas a Clerk y sus reintentos) y leer la capacidad:
  - IF el bloqueo no está libre (un cambio de fase en curso) THEN terminar con código 4 y «Hay un cambio de fase en curso: no se corre.»;
  - IF la fase es desconocida THEN terminar con código 1 y «No se pudo leer la fase de escritura: no se corre.»;
  - IF la capacidad está encendida THEN terminar con código 5 y «La aplicación nueva ya registra los cambios: este comando no corre después del corte.».

  En los tres casos, sin escribir en PostgreSQL, sin conectarse a MariaDB y sin llamar a Clerk. Los demás códigos no cambian. La prueba, con cada uno de los tres comandos: con la capacidad encendida, un `LEGACY_DATABASE_URL` que no responde y un Clerk falso, recibe 5 y cero peticiones a Clerk; con el lado exclusivo tomado por otra conexión, recibe 4 de inmediato; y con una corrida detenida a la mitad, comprueba que el cambio de fase espera a que termine y que la corrida siguiente recibe 5.

### El refresco

- **R14**: **(decisión 5)** WHEN se ejecuta `tracker-api refrescar [--cada <minutos>]` THE SYSTEM SHALL validar, antes de conectarse a nada y sin repetir ningún valor:
  - los argumentos: `--cada` como mucho una vez, un entero de 1 a 60; cualquier otro argumento muestra el uso (`tracker-api refrescar [--cada <minutos>]`) y termina con código 1;
  - `DATABASE_URL`, `LEGACY_DATABASE_URL`, `CLERK_SECRET_KEY` y `CLERK_API_URL` con las reglas de `tracker-api importar` y `tracker-api clerk` (R2 de `migracion-importador`, R25 de `migracion-auth-roles`); `SENTRY_DSN` es opcional y, si viene, debe ser una URL `https://`;
  - IF `LEGACY_DATABASE_URL` apunta a un host que no es local y no trae `ssl-mode` igual a `required`, `verify_ca` o `verify_identity` THEN terminar con código 1 y «LEGACY_DATABASE_URL: fuera del equipo local, la conexión a MariaDB va con TLS (ssl-mode=verify_identity).». Con `required`, que cifra sin verificar el certificado, el arranque deja un aviso en la traza.
- **R15**: **(decisión 5)** WHEN el refresco arranca THE SYSTEM SHALL, antes del primer ciclo y en este orden:
  - aplicar las migraciones pendientes del binario (`MIGRATOR`) con `DATABASE_URL`;
  - leer `SHOW GRANTS FOR CURRENT_USER()` en el origen, y IF la cuenta tiene algún privilegio distinto de `SELECT` y `USAGE` (incluidos `GRANT OPTION`, `ALL PRIVILEGES` y los globales) THEN alertar «cuenta de MariaDB con permisos de escritura» y terminar con código 1 sin leer filas;
  - IF cualquiera de los dos pasos falla THEN alertar y terminar con código 1 (Dokploy lo reinicia).

  La prueba usa en la MariaDB de desarrollo una cuenta con solo `SELECT` (arranca), una con `SELECT, INSERT` y una con `ALL PRIVILEGES` (no arrancan).
- **R16**: WHEN corre un ciclo THE SYSTEM SHALL:
  1. hacer una corrida `incremental` del importador;
  2. si termina con código 2, hacer en el mismo ciclo una corrida `completo` (el falso positivo conocido de R13 de `migracion-importador`) y alertar solo si esa también falla;
  3. si alguna de las dos terminó con código 0, correr `clerk sincronizar`; IF `vinculos_clerk` está vacía THEN saltarla con una línea en la traza y sin alerta (todavía no se importa el primer usuario, R19 de `migracion-auth-roles`);
  4. borrar de `importador_corridas` las corridas que empezaron hace más de 30 días, salvo la última con código 0.

  Con `--cada <n>`, el primer ciclo empieza al arrancar y cada siguiente `n` minutos después de que termina el anterior: nunca hay dos ciclos a la vez en un proceso, y el bloqueo del importador (R24 de `migracion-importador`) los evita entre procesos. Sin `--cada`, hace un ciclo y termina con el código de su última corrida del importador.
- **R17**: **(decisión 6)** WHEN termina un ciclo THE SYSTEM SHALL alertar en estos casos, y en ningún otro:

  | Situación | Nivel | Cuándo |
  |---|---|---|
  | `incremental` con código 2 y `completo` también distinto de 0 | error | en ese ciclo |
  | importador con código 3 | error | en ese ciclo |
  | importador con código 1 o 4 | error | en el tercer ciclo seguido con 1 o 4, y después cada 12 ciclos mientras siga |
  | importador con código 5 | error | la primera vez, y después una vez cada 24 h mientras siga |
  | alguna tabla con más filas omitidas (regla `huerfana_omitida`) que en la corrida correcta anterior | aviso | en ese ciclo, con la tabla y el conteo |
  | `clerk sincronizar` con código 2 | aviso | en ese ciclo, con los conteos por resultado |
  | `clerk sincronizar` con código 1 o 4 | error | en el tercer ciclo seguido, y después cada 12 ciclos mientras siga |

  Un ciclo correcto reinicia la cuenta de ciclos seguidos. Cada alerta cumple la definición de Términos. La prueba recorre cada fila con un importador y un Clerk falsos, y busca en los eventos capturados correos, hashes y valores de filas del escenario.
- **R18**: WHEN el refresco recibe SIGTERM THE SYSTEM SHALL terminar con código 0 en menos de 5 s, soltando sus conexiones y el bloqueo de fase:
  - entre ciclos, de inmediato;
  - a media corrida del importador, antes de su `COMMIT`: la transacción abierta se revierte y PostgreSQL queda como antes de esa corrida (R18 de `migracion-importador`); después del `COMMIT`, la corrida queda confirmada;
  - a media `clerk sincronizar`: **no se deshace** lo ya hecho en Clerk ni los vínculos ya guardados; un usuario con la respuesta de Clerk perdida queda como resultado incierto, y la siguiente corrida lo resuelve antes de repetir nada (lo busca por `external_id`, R22 de `migracion-auth-roles`), sin crear otro usuario en Clerk.

  La prueba manda SIGTERM antes y después del `COMMIT` del importador, y entre dos usuarios y a media llamada de `clerk sincronizar` con un Clerk falso; en cada caso, la siguiente corrida termina con código 0 y Clerk tiene un solo usuario por `external_id`.
- **R19**: **(decisión 4)** WHEN corre el importador en modo `incremental` THE SYSTEM SHALL refrescar `despachos` y `unidades` por la ventana de `updated_at`, como las demás tablas con `updated_at` que el PHP no borra. La lista de tablas con borrado físico pasa de 7 a 5: `migration_map`, `usuario_tabs`, `viaje_incidencias`, `seguimiento_incidencias` e `informes_guardados`. IF una fila de `despachos` o de `unidades` se borra en MariaDB (como lo haría `limpiar_historico_google_sheets.php`) THEN THE SYSTEM SHALL detectarlo con la auto-recarga (R21 de `migracion-importador`) y dejarla borrada en PostgreSQL en esa misma corrida, con código 0. La prueba borra un despacho que tiene lectores, seguimiento y origen-destino, y comprueba que sus filas dependientes quedan como en MariaDB (`despacho_lectores` y `solicitudes_edicion_tramo` borradas en cascada; `seguimiento_despacho` y `despacho_origen_destino` con `despacho_id` nulo). La duración del `incremental` sin cambios con el volumen sintético queda en `docs/stack.md` §6.3, junto a los 10.7 s de hoy.

### Estado de fase y hora del último refresco

- **R20**: WHEN un usuario pide `GET /api/v2/fase` THE SYSTEM SHALL responder 200 con `Cache-Control: no-store` y `{ "escritura_nativa": <booleano>, "solo_lectura": <booleano>, "ultimo_refresco": <instante o null>, "atrasado": <booleano> }`:
  - pide sesión como R1 de `migracion-lectura-viajes` (los cuatro roles efectivos; mismas respuestas 401, 403 y 503) y responde 405 a otro método;
  - `escritura_nativa` es el valor de la capacidad, y `solo_lectura` su inverso: los dos salen de la misma lectura válida. IF la fase es desconocida THEN responde 503 `base_no_disponible`, nunca un valor supuesto;
  - `ultimo_refresco` es el último refresco en RFC 3339 con el desfase de `America/Mexico_City` (R4 de `migracion-lectura-viajes`), o `null` si no hay ninguna corrida con código 0; después del corte puede quedar fijo en la última importación;
  - `atrasado` sigue la definición de Términos, con el reloj de la API, y es `false` con la escritura nativa encendida;
  - la ruta está en el contrato OpenAPI y en los tipos de la web (R26 y R27 de `migracion-lectura-viajes`).

  Es la única ruta de estado de fase: cumple R42 de `migracion-portal-cliente` (`GET /api/v2/fase` con `escritura_nativa`) y la usan todas las pantallas. El rol de la API no lee `importador_corridas`: la ruta usa una función de la base que solo devuelve esa hora, y la prueba comprueba el `42501` de un `SELECT` directo.
- **R21**: WHILE el servidor corre THE SYSTEM SHALL alertar:
  - con la capacidad apagada, revisando el último refresco cada minuto: un aviso «refresco atrasado», con los minutos de atraso, cuando pasa de no atrasado a atrasado, y de nuevo cada 60 min mientras siga atrasado; cuando vuelve a estar al día, deja una línea de información en la traza. Así se sabe que el refresco se detuvo aunque su contenedor no pueda avisar;
  - un error cuando una petición termina en 500 `error_interno` o un handler entra en pánico, con el método, la plantilla de la ruta (`/api/v2/viajes/{id}`, nunca la ruta con sus valores), el código y la versión (`TRACKER_VERSION`), sin cabeceras, consulta, cuerpo ni token.

  La prueba usa el reloj fijo de la API, corridas armadas en `importador_corridas`, una ruta de prueba que falla y un transporte de Sentry falso que guarda los eventos.

### Interfaz

- **R22**: **(decisión 2)** WHILE un usuario con sesión ve una pantalla dentro de `MarcoApp` (monitoreo o cliente) y `escritura_nativa` es `false` THE SYSTEM SHALL mostrar arriba del contenido, antes del encabezado de página, una línea en tono `neutro` con el ícono `RefreshCw` y el texto «Solo lectura. Datos de las 10:42 (hace 3 min).»:
  - la hora en `America/Mexico_City`, `HH:mm` de 24 h; si no es de hoy, «Datos del 15 de diciembre a las 10:42»;
  - la antigüedad: «hace menos de 1 min», «hace N min» (de 1 a 59), «hace N h» (de 1 a 23) o «hace N d»; se recalcula cada minuto sin pedir nada a la API y nunca es negativa;
  - con `escritura_nativa` en `true`, la línea no aparece, y la hora del último refresco no se muestra en ningún lado;
  - el texto no dice dónde registrar los cambios: durante la pausa del corte esa instrucción sería falsa, y lo cubren el anuncio de lanzamiento y los avisos de operación de `migracion-corte`.

  (supuesto: los textos tutean, `docs/product.md` §7.)
- **R23**: WHILE la línea de R22 está visible THE SYSTEM SHALL cubrir estos estados de `docs/visual-direction.md` §6, cada uno con su ícono y su texto, en tono `neutro`:
  - **atrasado:** ícono `Hourglass` y «Solo lectura. Los datos tienen atraso: la última copia es de las 10:12 (hace 33 min).»; el paso a este estado se anuncia una vez a los lectores de pantalla (`aria-live="polite"`), y el cambio de cada minuto no se anuncia;
  - **sin copia** (`ultimo_refresco` en `null`): ícono `Hourglass` y «Solo lectura. Todavía no hay una copia de los datos.»;
  - **cargando:** el espacio de la línea queda reservado, sin texto y sin salto de layout cuando llega la respuesta;
  - **error** al pedir `/api/v2/fase` (también con la fase desconocida): ícono `CircleAlert` y «No se pudo consultar el estado de los datos.», con el botón «Reintentar» (`Boton`, variante enlace, objetivo de 44 × 44) que vuelve a pedirla;
  - **contenido largo:** a 390 px el texto se parte en líneas, sin truncarse, sin desbordar y sin tapar el encabezado ni la barra inferior.
- **R24**: WHILE la web está abierta con sesión THE SYSTEM SHALL pedir `GET /api/v2/fase` al montar `MarcoApp`, cada 60 s y al volver el foco a la ventana, con una sola consulta compartida (`useFase()`) que usan `MarcoApp` y las pantallas que escriben; y:
  - WHEN cambia `ultimo_refresco` o `escritura_nativa`, invalidar las demás consultas de `/api/v2` en caché (viajes, KPIs, despachos…), para que las pantallas muestren la copia nueva sin recargar la página;
  - WHEN cualquier petición a `/api/v2` responde 503 `solo_lectura`, volver a pedir la fase de inmediato;
  - WHILE la consulta no tiene una respuesta válida (cargando, error o fase desconocida), `useFase()` informa la escritura nativa como no disponible. La web solo refleja la fase para deshabilitar controles; quien autoriza es la API (R12).

  La prueba usa un reloj falso y una API falsa que cambia `ultimo_refresco`, luego `escritura_nativa`, y responde un 503 `solo_lectura` a otra consulta.

### Producción

- **R25**: WHILE el servidor se conecta a PostgreSQL con el rol de la API THE SYSTEM SHALL atender igual que con el rol dueño `GET /api/v2/salud`, `GET /api/v2/auth/yo`, las rutas de lectura de `migracion-lectura-viajes` y `GET /api/v2/fase`, con la identidad separada así:
  - **fuera de una petición con sesión** (el vínculo de Clerk antes de la transacción, la tarea de atraso de R21 y las tareas de fondo de otras features), el rol de la API actúa como `tracker_servicio`: solo puede ejecutar las funciones que se le conceden una por una (en esta feature: buscar el vínculo de Clerk, el último refresco y leer la capacidad), y recibe `42501` al leer o escribir cualquier tabla del catálogo del importador, `importador_corridas`, `vinculos_clerk` o `decisiones_rol`, y al cambiar la capacidad;
  - **dentro de una petición con sesión**, pasa a `tracker_app` con `SET LOCAL ROLE` y tiene sus permisos, con RLS.

  Las features con tareas de fondo que escriben (12, 18) concretan sus operaciones internas como funciones concedidas a `tracker_servicio`, nunca con DML directo.

  Dos archivos, sin ninguna contraseña escrita y que se pueden aplicar dos veces sin error, crean los roles de producción: `db/produccion/arranque.sql`, que corre el superusuario antes de la primera migración (PostGIS, y el rol dueño con `CREATEROLE`, sin `SUPERUSER`, como dueño de la base), y `db/produccion/rol-api.sql`, que corre el rol dueño después de que el refresco aplicó las migraciones (el rol de la API, miembro de `tracker_servicio`, con `statement_timeout` de 15 s e `idle_in_transaction_session_timeout` de 30 s). La prueba aplica los dos archivos en el PostgreSQL de desarrollo, le pone al rol de la API una contraseña al azar, levanta el router con un pool de ese rol y hace las comprobaciones, cada una con y sin `SET LOCAL ROLE tracker_app`.
- **R26**: WHEN se ejecuta `bash scripts/ensayo-convivencia [--imagen <etiqueta>]` THE SYSTEM SHALL, sin tocar producción ni las bases de `compose.dev.yml`, en un proyecto de Compose propio:
  - construir la imagen (o usar la dada) y comprobar R1 y R2;
  - levantar `compose.produccion.yml` con `compose.ensayo.yml` encima, que agrega un PostgreSQL nuevo (la misma imagen que el de Dokploy) y una MariaDB nueva con el esquema y el seed de `legacy-db`, y publica `servidor` solo en `127.0.0.1`;
  - preparar el PostgreSQL como en producción: `db/produccion/arranque.sql` con el superusuario, `refresco` con el rol dueño (que aplica las migraciones), `db/produccion/rol-api.sql` con el rol dueño y `servidor` con el rol de la API, con contraseñas al azar que no se escriben en el repositorio;
  - `refresco` con `--cada 1`, contra una cuenta de MariaDB de solo `SELECT` y con `ssl-mode=required`;
  - comprobar R4 con `docker inspect`, que el servidor queda sano (R3) y que la primera corrida termina con código 0 en menos de 2 min;
  - cambiar un viaje en MariaDB como lo haría el PHP y comprobar en PostgreSQL, en menos de 3 min, el valor nuevo y una corrida con código 0 posterior al cambio;
  - correr `scripts/convivencia-verificar` contra el servidor (R27);
  - comprobar que MariaDB tiene al final el mismo `CHECKSUM TABLE` en todas sus tablas que justo después del cambio simulado (el refresco solo leyó);
  - apagar y borrar todo lo que creó, también si algo falla.

  Termina con código 0 solo si todo pasa, y nombra cada comprobación que falla.
- **R27**: WHEN se ejecuta `bash scripts/convivencia-verificar <url-base> [--limite]` THE SYSTEM SHALL comprobar lo siguiente y terminar con un código distinto de 0 que nombra cada comprobación que falla:
  - `GET /api/v2/salud` responde 200 con su JSON fijo;
  - `/`, `/inicio` y `/api/v2/salud` traen las cabeceras de R7 y R8, y dos peticiones a `/` traen nonces distintos;
  - un archivo de `/assets/` responde con la caché de R5 y comprimido (R6);
  - `GET /api/v2/viajes` y `GET /api/v2/fase` sin token responden 401 `sin_sesion`, y `POST /api/v2/salud` responde 405;
  - una petición con un `Origin` ajeno no recibe `Access-Control-Allow-Origin` (R9);
  - con una URL `https://`: `http://` redirige a `https://` con 301 o 308, y el puerto 5432 del mismo servidor no acepta conexiones;
  - con `--limite`: una ráfaga de 300 peticiones a `/api/v2/salud` recibe al menos un 429 del proxy.

  No usa credenciales, no lee archivos de entorno y solo hace peticiones `GET`, `HEAD`, `OPTIONS` y el `POST` de arriba.
- **R28**: WHILE la capacidad nunca se ha encendido y no ha empezado la congelación del origen de `migracion-corte` (su R14), WHEN se retira la app nueva de producción con el procedimiento «Volver atrás» de `docs/despliegue.md` (detener el compose, que quita su ruta de Traefik y los dos contenedores) THE SYSTEM SHALL dejar Bitácora, el Planificador y MariaDB como estaban antes del despliegue: la app nueva no cambió ningún archivo, dominio, ruta de proxy ni configuración del PHP, y en MariaDB solo agregó la cuenta de solo lectura, que se puede borrar. Lo comprueba el ensayo de vuelta atrás en producción antes de anunciar la app (entregables): `GET bitacora:health.php` y la pantalla de entrada del Planificador responden igual antes del despliegue, con la app nueva arriba y después de retirarla, y `<dominio-app>` deja de responder. Desde la congelación, o si la capacidad se encendió alguna vez, este procedimiento no aplica: manda el de `migracion-corte` (sus R29–R32), y `docs/despliegue.md` lo dice al principio de «Volver atrás».
- **R29**: **(decisión 6)** WHEN se hace push a `main` (o se lanza a mano) THE SYSTEM SHALL, en un job del workflow que corre solo después de que pasa `init.sh`, construir la imagen, correr el ensayo (R26) y, solo si pasa, publicarla en GitHub Container Registry con la etiqueta `sha-<commit>`. El job:
  - pide `permissions: contents: read, packages: write` solo para sí, y el resto del workflow sigue con `contents: read`;
  - fija cada acción por SHA, no pone ninguna expresión dentro de un `run:` y `zizmor` sigue sin hallazgos;
  - recibe la clave publicable de Clerk como variable del repositorio (`vars`), por `env:`.

  En los PR la imagen no se construye ni se publica.

## Entregables sin requisito EARS (los revisa el reviewer)

- **`docs/despliegue.md`** (nuevo): el procedimiento completo, para que lo siga el humano sin el agente:
  - **preparar:** el subdominio y su DNS; la instancia de producción de Clerk con la «Configuración de Clerk» de `docs/security.md` (orígenes: `https://<dominio-app>`); en Hostinger, la cuenta de solo `SELECT`, la IP de salida del servidor de Dokploy y TLS; PostgreSQL en Dokploy con `postgis/postgis:18-3.7`, sin puerto externo, y `db/produccion/arranque.sql` con el superusuario;
  - **desplegar:** las variables del compose en Dokploy (cuáles van a cada servicio y cuáles son secretas), el límite de memoria y de peticiones; primero el refresco (aplica las migraciones), después `db/produccion/rol-api.sql` con el rol dueño y la contraseña del rol de la API puesta a mano en `psql` (`\password`), y al final el servidor;
  - **primeros pasos:** el primer usuario a Clerk (`tracker-api clerk importar --usuario <id>`) y las decisiones de rol (`tracker-api accesos asignar`), con `docker exec` en el contenedor del refresco, que es el que tiene el rol dueño y la clave de Clerk;
  - **comprobar:** `scripts/convivencia-verificar https://<dominio-app> --limite`;
  - **pausar el refresco** (lo que usará `migracion-corte` al congelar): detener el servicio `refresco` en Dokploy (SIGTERM, R18; con `restart: unless-stopped` no vuelve solo), y comprobar que se detuvo: el contenedor parado y el lado exclusivo del bloqueo de fase obtenido sin esperar (ningún comando a media corrida);
  - **volver atrás** (R28): solo durante la convivencia; desde la congelación, el de `migracion-corte`; y **qué hacer con cada alerta** de R17 y R21.
- **Prueba real en producción**, anotada en `progress/impl_migracion-convivencia-lectura.md` sin datos personales (solo códigos, tiempos, conteos y resultados): `convivencia-verificar` en verde; duración y memoria máxima de los primeros 10 ciclos contra Hostinger; memoria en reposo del servidor tras 5 min sin tráfico; cero violaciones de CSP en `/entrar` (con doble factor), el menú de la cuenta y una pantalla de cada grupo, con la instancia de producción de Clerk; el ensayo de vuelta atrás de R28 y la reactivación.
- **`docs/stack.md`:** en §5, la fila «Dependencias añadidas en `migracion-convivencia-lectura`» (`tower-http` con sus features, `sentry` sin transporte por defecto, la feature de TLS de SQLx con rustls y los certificados del sistema; versiones y licencias); en §6.2 (ya anotados el 2026-12-16 la lista de 5 tablas de R19 y el subdominio propio), el nombre del subdominio cuando llegue; en §6.3, columna «Al terminar»: peso comprimido de lo que carga `/inicio`, memoria en reposo del servidor y la duración del `incremental` en producción; en §6.5, la fila 11 con el procedimiento real.
- **`docs/security.md`:** «Exposición» (el dominio de la app y lo que se publica); «Entradas externas»: `tracker-api refrescar`, `tracker-api salud`, `GET /api/v2/fase`, los archivos de `WEB_DIR` y `SENTRY_DSN`; «Controles mínimos»: CORS, cabeceras y límite de peticiones marcados con esta feature; «Configuración de Clerk»: la instancia de producción; «Riesgos aceptados»: la fila de las omisiones (qué alerta, R17) y la cuenta de MariaDB (decisión 5).
- **`docs/conventions.md`:** las variables `WEB_DIR`, `SENTRY_DSN` y `TRACKER_VERSION`, y las del compose (`TRACKER_IMAGEN`, `DOMINIO_APP`, `SERVIDOR_DATABASE_URL`, `REFRESCO_DATABASE_URL`, `REFRESCO_CADA_MINUTOS`); el código `solo_lectura` con su mensaje neutro, los códigos de salida 4, 5 y 1 de R13, el bloqueo de fase (clave y quién toma cada lado) y los roles `tracker_servicio` y de la API; `.env.example` con las variables nuevas sin valores reales.
- **`docs/verification.md`:** cómo se corren el ensayo y `convivencia-verificar`, y qué cubre cada uno.
- **`db/migrations/README.md`:** la migración de esta feature (capacidad, función para cambiarla, rol `tracker_servicio` y función del último refresco).
- **Notas en specs aprobadas** (escritas el 2026-12-16 como «Enmienda del 2026-12-16»; al cerrar, el implementer confirma que coinciden con lo implementado y corrige lo que haya cambiado): en `migracion-importador`, R20 y su lista de tablas (R19 de aquí), el bloqueo de fase y los códigos 1, 4 y 5 (R13) y el TLS fuera del equipo local (R14); en `migracion-auth-roles`, el bloqueo de fase y los códigos de `clerk importar` y `clerk sincronizar` (R13) y que el servidor se conecta como `tracker_servicio` (R25). Las referencias de las specs que reusan la capacidad (12–17, 19, 23: «la crea la primera que se implemente», `GET /api/v2/refresco`, `FOR SHARE`) las corrige el leader según `progress/orden-api.md`.
- **`AGENTS.md` §9.4** (lo edita el leader): `cd api && cargo run -- refrescar [--cada <minutos>]`, `bash scripts/ensayo-convivencia` y `bash scripts/convivencia-verificar <url>`.
- **`docs/maps/`:** el diagrama del stack con Dokploy, Traefik, Sentry y los dos contenedores (`scripts/project-maps`).

## Fuera de alcance

- Encender o apagar la capacidad de escritura en producción, la congelación, el corte y su vuelta, retirar el PHP y la sincronización (`migracion-corte`, `migracion-limpieza`). Esta feature solo deja la función que la cambia y el bloqueo.
- Los avisos a los usuarios durante la pausa del corte (avisos de operación de `migracion-corte`).
- Las operaciones internas de las tareas de fondo que escriben (detector de `migracion-notificaciones`, motor de `motor-reglas`): esta feature solo crea `tracker_servicio`.
- Cambiar algo del PHP: su código, sus dominios, su proxy, su CORS o sus parches (`docs/security.md`, «Fuera de este repo»).
- Las pantallas (features 7–10): esta feature solo agrega la línea de R22 y R23 a `MarcoApp` y sirve la web.
- Sentry en la web (`@sentry/react`): en convivencia, los errores de la web que importan llegan a la API como respuestas 5xx; se decide con `migracion-corte`, cuando la web escriba.
- Respaldos programados de PostgreSQL (decisión 6: llegan con `migracion-corte`): en convivencia la copia se rehace con `importar completo` y los vínculos con Clerk se recuperan por `external_id` (R22 de `migracion-auth-roles`).
- Un grupo piloto con bloqueo técnico (decisión 2: no hace falta), un entorno de staging y más de una réplica del servidor.
- Monitoreo externo de disponibilidad: lo cubren el chequeo de salud de Dokploy y la alerta de atraso (R21).
- Un límite de peticiones dentro de la app: lo pone Traefik (R4).
- Medir latencias en producción: la comparación con el PHP es la de R25 de `migracion-lectura-viajes` sobre el volumen sintético.

## Decisiones (2026-12-16)

El humano aceptó todas las recomendaciones de `progress/preguntas-negocio.md` y delegó en el leader las decisiones futuras (AGENTS.md §3).

1. **Decidido el 2026-12-16** (recomendación aceptada, `progress/preguntas-negocio.md` N58): la app nueva vive en un **subdominio propio** (web y `/api/v2` en el mismo origen), **no** en una ruta dentro del dominio de Bitácora como decía `docs/PROMPTS.md`. Con el mismo origen, el XSS almacenado de los informes del PHP (`docs/security.md`) podría leer la sesión de Clerk de la app nueva, y volver atrás obligaría a tocar el proxy del PHP. La instancia de producción de Clerk pide sus registros (`clerk.<dominio>` y los de correo) en ese dominio. (R4, R7, R28)
2. **Decidido el 2026-12-16** (recomendación aceptada, N15): durante la convivencia usan la app nueva **todos los usuarios con rol efectivo**, sin bloqueo técnico para los clientes: se anuncia primero a monitoreo y después a los clientes. La app solo lee y cada cliente ve solo lo suyo (R19 de `migracion-lectura-viajes`); quién entra lo deciden las decisiones de rol (`tracker-api accesos asignar`) y el modo *Restricted* de Clerk. La línea de R22 y R23 es neutra («Solo lectura. Datos de las 10:42 (hace 3 min).») y el anuncio de lanzamiento dice que los cambios se siguen registrando en Bitácora y en el Planificador. (R22, R23)
3. **Decidido el 2026-12-16** (recomendación aceptada, N59): el refresco corre **cada 5 minutos** y la copia se considera **atrasada a los 15**. Se baja a 2 minutos (`REFRESCO_CADA_MINUTOS`, sin cambiar código) si los primeros ciclos contra Hostinger tardan menos de 30 s y Hostinger no pone límites; lo decide el leader con la medición de la prueba real. (Términos, R4, R21)
4. **Decidido el 2026-12-16** (recomendación aceptada, N60): `despachos` y `unidades` pasan a la **ventana por `updated_at`** aunque nadie corra `limpiar_historico_google_sheets.php`: si alguien lo corriera, la auto-recarga del importador (su R21) deja PostgreSQL bien en esa misma corrida. (R19)
5. **Decidido el 2026-12-16** (recomendación aceptada, N61): la cuenta de MariaDB del refresco es de **solo `SELECT`**, limitada a la **IP de salida del servidor de Dokploy** y con **TLS verificado** (`ssl-mode=verify_identity`). Si Hostinger no permite alguna de las tres, **no se sale a producción** hasta que el leader decida con el humano (riesgo aceptado con fecha de revisión, o túnel SSH). R15 ya impide arrancar con una cuenta que escribe. (R14, R15)
6. **Decidido el 2026-12-16** (recomendación aceptada, N62): se aceptan los costos nuevos:
   - **Clerk Pro** (25 USD/mes, decidido en `migracion-auth-roles`): empieza a cobrarse con la instancia de producción de esta feature;
   - **Sentry:** un proyecto nuevo en la organización que ya usa Bitácora, solo para el servidor y las alertas del refresco;
   - **la imagen** en GitHub Container Registry como paquete **público** (sin costo y sin credencial en Dokploy; trae el mismo código que el repositorio, que ya es público, y la clave publicable de Clerk, que no es secreta);
   - **respaldos de PostgreSQL:** llegan con `migracion-corte`; en convivencia la copia se rehace desde MariaDB;
   - **el servidor de Dokploy:** suma PostgreSQL, el servidor y el refresco; si la medición de la prueba real muestra que no alcanza, se agranda. (R17, R29)

### Datos pendientes antes del despliegue

Solo los tiene el humano. No bloquean la spec ni la implementación: todo se construye y se prueba en local, con `cargo test`, Vitest, Playwright y el ensayo (R26), y `docs/despliegue.md` deja un paso «llenar el dato» para cada uno. El despliegue a producción espera los tres:

- **El subdominio y quién administra su DNS** (decisión 1): con él se fijan `DOMINIO_APP`, `CLERK_AUTHORIZED_PARTIES` y los registros de Clerk. Mientras tanto, el ensayo usa `127.0.0.1` y la instancia de desarrollo de Clerk.
- **Lo que permite Hostinger** (decisión 5): si hay MySQL remoto con lista de IP, el host de MariaDB, la IP de salida del servidor de Dokploy, si se puede crear la cuenta de solo `SELECT` y si su certificado se verifica con `verify_identity`. Mientras tanto, R14 y R15 se prueban con la MariaDB del ensayo (cuenta de solo `SELECT`, `ssl-mode=required`).
- **El plan de la organización de Sentry** (decisión 6) y el tamaño actual de la base (el dato de ~23 000 filas es del volcado del 2026-12-14). Sin `SENTRY_DSN`, las alertas van a la traza (Términos, «Alerta»).

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-16) — aprobada por el leader con la aprobación general del humano del 2026-12-16 (AGENTS.md §3): las preguntas quedaron decididas con la recomendación de `progress/preguntas-negocio.md`

Al aprobar: marca la casilla con la fecha y cambia `status: draft` por `status: approved` en el frontmatter.

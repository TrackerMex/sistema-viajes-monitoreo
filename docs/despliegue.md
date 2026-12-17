# Despliegue — app nueva en convivencia de solo lectura

> Procedimiento completo de `migracion-convivencia-lectura` para que lo siga
> una persona sin el agente: preparar, desplegar, primeros pasos, comprobar,
> operar (pausar el refresco y atender alertas) y volver atrás.
> La app nueva sale en **solo lectura** mientras Bitácora y el Planificador
> siguen en producción sobre MariaDB; las escrituras se activan en
> `migracion-corte`, no aquí.
>
> Alcance: este documento cubre el despliegue de `compose.produccion.yml`
> (dos contenedores de la misma imagen) y su ensayo local. Encender la
> capacidad de escritura, congelar el origen y el corte son de
> `migracion-corte`.

## Qué se despliega

| Pieza | Dónde | Nota |
|---|---|---|
| `servidor` | Contenedor en Dokploy | Sirve la web y `/api/v2` en el mismo origen (`https://<dominio-app>`), Traefik delante con certificado y límite por IP |
| `refresco` | Contenedor en Dokploy | `tracker-api refrescar`: aplica migraciones, importa desde MariaDB cada `REFRESCO_CADA_MINUTOS` (5 por omisión) y sincroniza usuarios con Clerk |
| PostgreSQL 18 + PostGIS | Base administrada por Dokploy, **fuera** de este compose | Sin puerto externo; detener el compose nunca borra datos |
| MariaDB de Hostinger | Producción actual (PHP) | La app nueva solo la lee, con una cuenta de solo `SELECT` y TLS |

Los dos contenedores son la misma imagen (`TRACKER_IMAGEN`, publicada por el
CI como `sha-<commit>` cuando el ensayo pasa; ver `docs/verification.md`),
con sistema de archivos de solo lectura, sin capacidades, `no-new-privileges`,
`mem_limit: 1g` el servidor y `256m` el refresco (el servidor lee libros XLSX en un proceso hijo: la suma de topes —API, dos envíos, dos lectores a 384 MiB y un PDF— llega a ~882 MiB; con 256m el grupo moría por OOM) y `restart: unless-stopped`. El servidor no recibe la
credencial de MariaDB ni `CLERK_SECRET_KEY`: solo el refresco los tiene.

## Datos que solo el humano tiene (pendientes antes del despliegue)

Ninguno bloquea el código ni el ensayo local; el despliegue real los espera:

- **El subdominio y su DNS:** el nombre (`<dominio-app>`) y quién administra
  los registros. Fijan `DOMINIO_APP`, el `Host` de Traefik y los orígenes de
  Clerk. Decisión 1 de `migracion-convivencia-lectura` (2026-12-16):
  subdominio propio, no una ruta dentro del dominio del PHP.
- **Lo que permite Hostinger:** MySQL remoto activo para la IP de salida del
  servidor de Dokploy, su host, la creación de la cuenta de solo `SELECT` y
  si su certificado se verifica con `verify_identity`. Si falta algo de esto,
  el refresco no arranca (R15) y se decide con el humano antes de desplegar;
  no se baja la exigencia en silencio.
- **La instancia de producción de Clerk:** sus registros DNS
  (`clerk.<dominio>` y los de correo) y sus claves. Ver «Preparar».
- **El plan de Sentry y el tamaño actual de la base** (decisiones 6 y 3):
  con el tamaño se decide si el refresco baja de 5 a 2 minutos.

## Preparar

### 1. El subdominio y su DNS

Comprueba con `uname -m` que el servidor de Dokploy sea `x86_64` para la imagen `linux/amd64`.
Antes de desplegar, verifica con el administrador la versión de Traefik y la
configuración efectiva. El compose supone Traefik v3, red `dokploy-network`,
entradas `web` y `websecure` y resolución de certificados `letsencrypt`.
La [configuración de Compose de Dokploy](https://docs.dokploy.com/docs/core/docker-compose/example)
ilustra estas etiquetas. Comprueba la [configuración del servidor](https://docs.dokploy.com/docs/core/web-server)
en la instancia de destino. El ensayo local no prueba ese servidor ni su DNS.
Configura en GitHub Actions la variable pública `VITE_CLERK_PUBLISHABLE_KEY`
de la aplicación de destino antes de generar la imagen para ese entorno.


1. Crea el subdominio `<dominio-app>` y apunta sus registros al servidor de
   Dokploy, según lo que pida su panel (registro A/AAAA o CNAME).
2. Confirma que el subdominio responde en el servidor de Dokploy **antes** de
   desplegar la app (Traefik pedirá el certificado de Let's Encrypt para ese
   `Host`; la redirección http→https también sale de sus etiquetas).

### 2. La instancia de producción de Clerk

Crea una instancia **separada** de la de desarrollo y aplícale la tabla
«Configuración de Clerk» de [`docs/security.md`](security.md) (plan Pro,
registro *Restricted*, correo + contraseña, doble factor TOTP, contraseñas
filtradas rechazadas, *Device Trust*, sesión de 12 h, inicio en `/entrar`,
sin webhooks ni plantillas de JWT), con estos valores de producción:

- Orígenes permitidos: `https://<dominio-app>` (deben coincidir con
  `CLERK_AUTHORIZED_PARTIES`, que el compose deriva de `DOMINIO_APP`).
- Los registros DNS que pida esa instancia (`clerk.<dominio>` y los de
  correo) en el dominio de la app.
- Del panel (*API keys*) salen tres valores: `CLERK_ISSUER` (Frontend API
  URL, no secreta), `VITE_CLERK_PUBLISHABLE_KEY` (pública, va dentro de la
  imagen al construirla) y `CLERK_SECRET_KEY` (**secreta**: solo el servicio
  `refresco` la recibe; nunca en el repo ni en el chat).

### 3. MariaDB en Hostinger

1. Activa el acceso MySQL remoto para la dirección IP de salida del servidor
   de Dokploy.
2. Crea una cuenta de **solo lectura** para esa base, sin privilegios de
   escritura ni `GRANT OPTION`, por ejemplo:

   ```sql
   CREATE USER '<usuario-lectura>'@'<ip-de-dokploy>' IDENTIFIED BY '<secreto>';
   GRANT SELECT ON <base>.* TO '<usuario-lectura>'@'<ip-de-dokploy>';
   ```

   El refresco comprueba los privilegios al arrancar (`SHOW GRANTS`) y se
   niega a seguir si la cuenta puede escribir algo.
3. Apunta la conexión con TLS verificado: en `LEGACY_DATABASE_URL` usa
   `ssl-mode=verify_identity` (preferido) o, si el certificado de Hostinger
   no se puede verificar, `ssl-mode=required` (cifra sin verificar la
   identidad; el refresco lo avisa en la traza). Fuera del equipo local, una
   conexión sin TLS válido no arranca.

### 4. PostgreSQL en Dokploy y roles de producción

1. Crea una base PostgreSQL con `postgis/postgis:18-3.7` en Dokploy, **sin
   puerto externo** y sin ruta pública: solo la red interna de Dokploy llega.
2. Aplica `db/produccion/arranque.sql` con el superusuario de esa base, una
   sola vez. Crea la extensión PostGIS y el rol dueño `tracker_owner`
   (`LOGIN CREATEROLE`, sin superusuario), dueño de la base. El archivo no
   trae contraseñas: pon la del rol dueño con `\password` en `psql` y guárdala
   solo como secreta de Dokploy (paso «Desplegar»).

## Variables del compose

Todas llegan por el entorno de Dokploy (nunca escritas en el repo). Las
marcadas **secreta** no se pegan en chats, issues ni capturas.

| Variable | Va a | Secreta | Para qué |
|---|---|---|---|
| `TRACKER_IMAGEN` | los dos | no | Imagen a desplegar (p. ej. `ghcr.io/<repo>:sha-<commit>`) |
| `DOMINIO_APP` | `servidor` (interpolación del compose) | no | Subdominio: `Host` de Traefik y `CLERK_AUTHORIZED_PARTIES=https://<dominio-app>` |
| `SERVIDOR_DATABASE_URL` | `servidor` como `DATABASE_URL` | **sí** | Conexión PostgreSQL del rol de la API (`tracker_api`) |
| `REFRESCO_DATABASE_URL` | `refresco` como `DATABASE_URL` | **sí** | Conexión PostgreSQL del rol dueño (`tracker_owner`): aplica migraciones |
| `REFRESCO_CADA_MINUTOS` | `refresco` (argumento) | no | Intervalo del refresco, 1–60; por omisión 5 |
| `CLERK_ISSUER` | `servidor` | no | URL de la Frontend API de Clerk (`iss` y JWKS) |
| `CLERK_SECRET_KEY` | `refresco` | **sí** | Backend API de Clerk, solo para sincronizar usuarios y para los trámites del operador; el servidor no la tiene |
| `LEGACY_DATABASE_URL` | `refresco` | **sí** | MariaDB de Hostinger, cuenta de solo `SELECT` con `ssl-mode` (ver «Preparar») |
| `API_PROXIES_DE_CONFIANZA` | `servidor` | no | Red de la que llega Traefik (CIDR de `dokploy-network`), para que el límite de los enlaces públicos cuente la IP de cada visitante (ver «El enlace público detrás de Traefik»). También la usa el límite del receptor de GPS. Opcional, pero sin ella todos comparten 120 peticiones por minuto |
| `GPS_PROVEEDOR` | `servidor` | no | `http` enciende el receptor de posiciones (`POST /api/v2/gps/ingesta`); por omisión `apagado` y responde 401 |
| `GPS_INGESTA_SECRETO` | `servidor` | **sí** | Lo manda el proveedor de GPS en la cabecera `X-Tracker-Gps-Token`. Con `GPS_PROVEEDOR=http`, 32 caracteres o más (p. ej. `openssl rand -hex 32`) o el servidor no arranca; si falta, el receptor responde 401 |
| `SENTRY_DSN` | los dos | **sí** | Alertas a Sentry; opcional: sin ella, las alertas van a la traza |
| `RUST_LOG` | los dos | no | Nivel de trazas; por omisión `info` |

`VITE_CLERK_PUBLISHABLE_KEY` y `TRACKER_VERSION` no son variables de
ejecución: son argumentos de **construcción** de la imagen (la clave
publicable va dentro del JavaScript; la versión identifica el release en
Sentry). La imagen ya los trae fijados al publicarse.

## Desplegar

En este orden, sin saltarse pasos (la fase de escritura nace apagada y solo
el rol de despliegue la enciende, en `migracion-corte`):

1. **Base y arranque:** crea la base en Dokploy y aplica
   `db/produccion/arranque.sql` con el superusuario; pon la contraseña de
   `tracker_owner` con `\password` y regístrala como secreta de Dokploy.
2. **Primero el refresco:** despliega solo el servicio `refresco` con
   `REFRESCO_DATABASE_URL` (rol dueño). Al arrancar aplica las migraciones
   pendientes y hace su primer ciclo contra MariaDB (la importación
   inicial va en modo incremental; el completo solo entra si el incremental
   da código 2). Busca el mensaje `terminó el ciclo de refresco` en el registro.
   Antes de seguir confirma `importador=0` y `clerk=0`. Revisa por separado
   los avisos de usuarios sin vínculo durante la sincronización inicial.
3. **Rol de la API:** con el rol dueño aplica `db/produccion/rol-api.sql`
   (crea `tracker_api`, miembro de `tracker_servicio`, con
   `statement_timeout` de 15 s e `idle_in_transaction_session_timeout` de 30 s) y ponle su contraseña con `\password`:

   ```sql
   \password tracker_api
   ```

   Copia esa contraseña solo al secreto `SERVIDOR_DATABASE_URL` de Dokploy
   (usuario `tracker_api`, host interno de la base, puerto 5432, base
   creada en el paso 1). Nunca la escribas en el repo.
4. **Al final el servidor:** despliega el servicio `servidor` (mismo
   `TRACKER_IMAGEN`, con `SERVIDOR_DATABASE_URL`, `CLERK_ISSUER` y
   `DOMINIO_APP`). Comprueba su salud con la verificación de abajo.

Notas:

- Cambiar de versión es poner otra etiqueta en `TRACKER_IMAGEN` y
  redesplegar; volver atrás de versión es poner la etiqueta anterior.
- El servidor lleva `mem_limit: 1g` y el refresco `256m`, y el límite de peticiones por
  IP lo pone Traefik (`tracker-limite` en el compose: media 50/s, ráfaga
  100). Sin puerto publicado: solo se entra por Traefik con el certificado
  del subdominio.

### El enlace público detrás de Traefik

El enlace de seguimiento (`https://<dominio-app>/s/<token>`, que pide sus
datos a `/api/v2/s/<token>`) abre un viaje a quien tenga la URL. El token va
en la ruta, así que hay que ajustar dos cosas antes de compartir el primero:

1. **Que el límite cuente a cada visitante.** La API acepta 120 peticiones
   por minuto por IP en esa ruta. Detrás de Traefik la conexión siempre viene
   de Traefik, y la API solo lee `X-Forwarded-For` si esa dirección está en
   `API_PROXIES_DE_CONFIANZA`. Consulta la red en el servidor y pon ese CIDR
   en la variable:

   ```bash
   docker network inspect dokploy-network --format '{{range .IPAM.Config}}{{.Subnet}} {{end}}'
   ```

   Pon solo esa red: quien se conecte desde una red de la lista puede decir
   qué IP tiene. Si otro proxy (una CDN) queda delante de Traefik, Traefik
   también debe confiar en él, o el límite contará a la CDN.
2. **Que el proxy no registre el token.** La API no lo escribe en sus trazas,
   y el servidor responde `Referrer-Policy: no-referrer` en `/s/*` y en
   `/api/v2/s/*` desde la primera respuesta (también en los 404, 429 y 503):
   el token ya no viaja en el `Referer` de los CSS, JS o imágenes que pide
   la página, ni en la llamada a la API. Eso cubre el `Referer`, no el
   registro de accesos: un registro guarda la ruta completa pedida
   (`/s/<token>` y `/api/v2/s/<token>`), y con ella un enlace que funciona.
   Deja apagado el registro de accesos de Traefik (viene apagado; Dokploy
   lo puede encender desde su panel). Si hace falta encenderlo, excluye
   antes `/s/` y `/api/v2/s/`, y compruébalo abriendo un enlace de prueba y
   buscando su token en el registro. Lo mismo vale para una CDN o
   cualquier otro proxy. Si un token quedó registrado, desactiva ese
   enlace y crea otro.

## Primeros pasos

Desde el **host de Dokploy**, sustituye los marcadores entre ángulos por los
datos aprobados. Identifica en Dokploy el nombre del contenedor activo de
`refresco`. Ese servicio tiene la clave de Clerk y el rol dueño. La imagen
no incluye consola, así que invoca el binario por su ruta completa.

```bash
docker exec "<contenedor-refresco>" /app/tracker-api accesos lista --pendientes
docker exec "<contenedor-refresco>" /app/tracker-api accesos asignar "<usuario_id>" "<rol>" --por "<tu-nombre>" --nota "<motivo>"
docker exec "<contenedor-refresco>" /app/tracker-api clerk importar --usuario "<usuario_id>"
```

Revisa uno por uno los `editor` heredados y su alcance antes de asignar un
rol. La primera importación vincula al usuario elegido. El acceso requiere
tanto un vínculo de Clerk como un rol efectivo en la aplicación.

### El primer admin

Se decide aquí, antes de encender la escritura nativa, porque la web no puede
conceder `admin` y porque sus trámites necesitan una cuenta de control:

1. `accesos asignar "<usuario_id>" admin --por "<tu-nombre>"`.
2. `clerk importar --usuario "<usuario_id>"`.
3. Esa persona entra en `https://<dominio-app>`, configura su doble factor y
   abre Administración. Con eso queda probado que la clave de la Backend API y
   el emisor de las sesiones son de la misma instancia de Clerk. Anota su
   `usuario_id`: es la primera **cuenta de control** (`--control`).

Conviene dejar dos personas con `admin` antes del corte: cada una sirve de
cuenta de control para los trámites de la otra. Desde que hay un admin con
acceso (activo, vinculado y sin baneo), ni `accesos` ni la web quitan al último.

## Trámites del operador

Con la escritura nativa **encendida**, el admin da de alta y edita cuentas en
Administración, y el operador completa lo que toca a Clerk y a los admin. Los
comandos corren igual que en «Primeros pasos»: en un contenedor con la imagen
de la app, `DATABASE_URL` del rol dueño y `CLERK_SECRET_KEY`. El servidor web no
recibe ninguna de las dos.

> **Pendiente de `migracion-corte` (17):** hoy solo el contenedor `refresco`
> tiene el rol dueño y la clave, y después del corte ya no importa ni
> sincroniza. Antes de detenerlo o retirarlo, el operador necesita otro lugar
> con esas dos variables; sin él no se pueden invitar, vincular, reconciliar ni
> cambiar correos, ni decidir los admin.

En los ejemplos se omite `docker exec "<contenedor-refresco>" /app/`.
`--por` es tu nombre: queda en la bitácora de eventos y, al invitar y
reconciliar, que no cambian datos de negocio en Tracker, en el registro del
comando. `--control` es el `usuario_id` de **otra** cuenta ya vinculada que ya
entró en este entorno. Si Clerk no la encuentra con el correo de su ficha, la
clave es de otra instancia y el trámite se detiene.

| Trámite | Comando |
|---|---|
| Invitar una cuenta sin vínculo | `tracker-api clerk invitar --usuario <id> --control <id> --por <nombre>` |
| Vincularla con su identidad | `tracker-api clerk vincular --usuario <id> --clerk <user_…> --control <id> --por <nombre>` |
| Llevar a Clerk una baja o una reactivación | `tracker-api clerk reconciliar --usuario <id> --control <id> --por <nombre>` |
| Cambiar el correo | `tracker-api clerk correo --usuario <id> --correo <nuevo> --control <id> --por <nombre>` |
| Conceder o quitar `admin` | `tracker-api accesos asignar <id> <rol> --por <nombre> [--nota <texto>]` |
| Dar de baja o reactivar a un admin | `tracker-api accesos desactivar <id> --por <nombre> [--nota <texto>]` (o `reactivar`) |

### Alta de una cuenta

1. El admin crea el usuario en Administración. La ficha queda «pendiente de
   vincular» y sin acceso. Su `usuario_id` sale en `accesos lista`.
2. **Invitar.** Clerk manda el correo y aloja el registro; aquí no se ve ni se
   guarda el enlace. Repetir el comando no manda otro correo mientras la
   invitación siga pendiente (`invitacion_pendiente`). Si venció o se revocó en
   Clerk, el mismo comando manda una nueva.
3. La persona acepta la invitación con **ese mismo correo** y crea su
   contraseña.
4. **Vincular.** Copia su id (`user_…`) del panel de Clerk. El comando
   comprueba que su correo principal esté verificado y sea exactamente el de la
   ficha, y que ni la ficha ni la identidad estén vinculadas con otra. Repetirlo
   no cambia nada (`sin_cambios`).
5. Su próxima petición ya usa el rol y los clientes de Administración. Una
   cuenta de monitoreo configura además su doble factor.

Si el correo ya tenía cuenta en Clerk, `invitar` lo dice: pasa directo a
«Vincular». Un conflicto (la ficha o la identidad ya son de otra cuenta) se
revisa con el admin; el comando nunca reasigna un vínculo.

### Cuentas importadas del PHP sin vínculo

Después del corte `clerk importar` ya no corre. Una cuenta importada que
estaba inactiva y se reactiva después se tramita igual que un alta: un admin la
reactiva en Administración, el operador la invita y la vincula. Las
comprobaciones son las mismas. Su contraseña del PHP no se copia: la persona
crea una en Clerk. Si la cuenta ya tiene vínculo, no se invita ni se vincula
otra vez; usa `clerk reconciliar`.

### Baja y reactivación

La baja vale en Tracker desde que se guarda, aunque la sesión de Clerk siga
abierta. Después corre `clerk reconciliar` para bloquear también la identidad.
Manda siempre el estado guardado en Tracker: el mismo comando bloquea o quita
el bloqueo según la ficha. Si Clerk falla, la baja se conserva y el comando se
repite. Si su identidad llegó a bloquearse, un admin reactivado no cuenta como
admin con acceso hasta reconciliarlo.

Las cuentas que no son admin se dan de baja y se reactivan en Administración;
`accesos desactivar` y `accesos reactivar` son solo para admin.

### Cambio de correo

La persona agrega y verifica primero el correo nuevo en su cuenta de Clerk y lo
pone como principal. Luego corre `clerk correo`: comprueba que es el principal
verificado de la **misma** identidad y actualiza la ficha. No cambia nada en
Clerk y conserva el vínculo. No crees otra cuenta para cambiar un correo.

### Conceder o quitar `admin`

El texto de `--por` y `--nota` queda en la Bitácora, que leen `admin` y
`monitorista`: no escribas ahí correos, teléfonos ni contraseñas.

`accesos asignar` vale con la escritura encendida o apagada. Para un admin
nuevo después del corte: alta en Administración como monitorista, invitar,
vincular y `accesos asignar <id> admin`. Quitar o dar de baja al último admin
con acceso se rechaza: habilita otro antes.

### Qué devuelven

| Código | Significa | Qué hacer |
|---|---|---|
| 0 | Hecho, o ya estaba hecho | Nada |
| 1 | Argumentos o variables no válidos, o no respondió PostgreSQL o Clerk | Corrige lo que dice el mensaje y repite; es seguro |
| 2 | Los datos no lo permiten, o Clerk respondió un error | Lee el motivo. Tracker no cambió |
| 4 | Otra corrida de `tracker-api clerk` o un cambio de fase en curso | Espera y repite |
| 5 | La escritura nativa está apagada (para los comandos de `clerk importar` y `sincronizar`, encendida) | Es el comando de la otra fase |

La salida y los registros de `clerk` llevan ids y resultados: nunca correos,
claves, contraseñas ni enlaces de invitación. `accesos lista` sí muestra nombre
y correo, para que decidas. Los cambios de rol, estado, vínculo y
correo quedan en `bitacora_eventos` como «Operador: <nombre>».

## Comprobar

Contra el dominio real, con el certificado ya emitido:

```bash
bash scripts/convivencia-verificar https://<dominio-app> --limite
```

Debe terminar en 0. Si una comprobación falla, el script la nombra
(`FALLA: …`) y devuelve el número de fallas; no usa credenciales.
Qué cubre cada comprobación y cómo se corre el ensayo completo en local
están en [`docs/verification.md`](verification.md), «Ensayo y verificación de
la convivencia». Antes del primer despliegue real, corre también el ensayo
local (`bash scripts/ensayo-convivencia`) en una máquina con Docker. La
construcción de la imagen (con su comprobación de marcadores R2) es
`bash scripts/construir-convivencia <imagen:etiqueta>`, la misma que usa el
CI, y `bash scripts/prueba-imagen` comprueba los artefactos de despliegue
sin Docker.

## Operación

### El refresco y la línea de solo lectura

- El refresco importa cada `REFRESCO_CADA_MINUTOS` minutos (5 por omisión)
  y, si hubo corrida correcta, sincroniza usuarios con Clerk. Entre ciclos no
  retiene ningún bloqueo.
- En la web, mientras la escritura nativa siga apagada, cada pantalla muestra
  arriba del contenido la línea «Solo lectura. Datos de las HH:MM (hace
  N min).» (o su variante con atraso / sin copia). La fase se lee de
  `GET /api/v2/fase`; si esa consulta falla, la línea lo dice y los controles
  de escritura quedan deshabilitados (quien autoriza es siempre la API).
- Logs: los de Dokploy de cada contenedor. El servidor no guarda secretos en
  sus logs; el refresco tampoco repite los valores de las URLs de conexión.

### Pausar el refresco

Lo usará `migracion-corte` al congelar el origen; sirve también para
investigar una alerta sin que la copia siga cambiando:

1. Detén **solo** el servicio `refresco` en Dokploy. Recibe `SIGTERM`: si
   estaba a media corrida, lo ya confirmado queda entero y lo no confirmado
   se revierte; sale en menos de 5 s y, como es un paro manual, Dokploy no lo
   rearranca solo aunque lleve `restart: unless-stopped`.
2. Comprueba que se detuvo de verdad: el contenedor aparece parado **y**
   ningún comando tiene el lado compartido del bloqueo de fase. Con el rol
   dueño, la siguiente consulta debe responder `true` sin esperar:

   ```sql
   BEGIN;
   SELECT pg_try_advisory_xact_lock(0x747261636b666173);
   ROLLBACK;
   ```

   (La clave es la `CLAVE_FASE` de `api/src/db/fase.rs`; si responde `false`,
   hay una corrida en curso y hay que esperar a que termine.)
3. Para reanudar, arranca el servicio otra vez: sigue desde la última
   corrida correcta, y la ventana del incremental cubre lo que haya pasado
   en MariaDB mientras estuvo parado.

### Alertas: qué hacer con cada una

Las alertas llegan a Sentry si hay `SENTRY_DSN`, y siempre quedan en la
traza (`warn!`/`error!`) de los logs. Nunca repiten datos personales:
solo códigos, conteos, nombres de tabla y, en errores 500, método y plantilla
de la ruta.

| Alerta | Qué significa | Qué hacer |
|---|---|---|
| Importador código 2 en `incremental` **y** código ≠ 0 en `completo` (error, en ese ciclo) | La recarga completa tampoco pudo importar | Revisa los logs del `refresco`; comprueba que la cuenta de MariaDB sigue siendo de solo `SELECT`, que el TLS (`ssl-mode`) resuelve y que el host/IP de Hostinger siguen vigentes. No reintentes a mano contra producción hasta leer el error |
| Importador código 3 (error, en ese ciclo) | Error de datos del origen que el importador no puede importar | Lee el detalle en el log: trae la tabla y la regla, no valores de filas. Corrige el origen en MariaDB solo si el PHP lo permite (es producción: pide confirmación) y deja que el siguiente ciclo lo recoja |
| Importador código 1 o 4 tres ciclos seguidos (error), y cada 12 ciclos | Configuración, base caída o bloqueo de fase prolongado | Revisa logs y estado de ambas bases; un código 4 aislado puede ser el falso positivo conocido, pero tres seguidos ya no se ignoran |
| Importador código 5 (error, primera vez y luego cada 24 h) | La capacidad de escritura nativa está encendida: el importador se niega a correr | No es un fallo: alguien encendió la escritura nativa. Confirma quién y por qué (debería ser solo `migracion-corte`); mientras siga encendida, MariaDB ya no manda |
| Más filas omitidas (`huerfana_omitida`) que en la corrida correcta anterior (aviso, con tabla y conteo) | Crecen las filas huérfanas que el importador omite y salta | Anota la tabla del aviso; son filas que MariaDB habría borrado en cascada pero que el origen conserva. Escala al líder: un borrado masivo con FK apagadas es la señal que esta alerta existe para dar |
| `clerk sincronizar` código 2 (aviso, con conteos por resultado) | Algunos usuarios no se sincronizaron bien | Revisa los conteos del aviso; los usuarios con resultado incierto se resuelven solos en la siguiente corrida (se buscan por `external_id` antes de repetir) |
| `clerk sincronizar` código 1 o 4 tres ciclos seguidos (error) | Clerk no responde o la configuración no alcanza | Comprueba `CLERK_SECRET_KEY`/`CLERK_API_URL` del `refresco` y la salida a Internet; no crees usuarios a mano en Clerk |
| «Refresco atrasado» (aviso, al pasar a atrasado y cada 60 min) | La última copia en PostgreSQL tiene más de 15 min (o no hay ninguna) | Es la alerta que vigila al propio refresco: si su contenedor está parado, esta alerta sigue llegando. Revisa que `refresco` esté arriba, sus logs y la cuenta de MariaDB |
| Error 500 o pánico en una petición (error) | Un handler falló o entró en pánico | La respuesta al usuario es `error_interno` sin detalles. Busca el evento en Sentry por `TRACKER_VERSION` y plantilla de ruta; los logs del `servidor` traen el detalle sin cabeceras ni token |

Un ciclo correcto reinicia las cuentas de «ciclos seguidos»: si una alerta de
racha deja de llegar, la causa se resolvió o el ciclo volvió a 0; no hace
falta reconocerla en ningún panel.

## Volver atrás

> **Alcance:** este procedimiento vale **solo durante la convivencia**:
> mientras la capacidad de escritura nativa nunca se haya encendido y no haya
> empezado la congelación del origen de `migracion-corte`. Desde la
> congelación —o si la capacidad se encendió alguna vez— manda el
> procedimiento de `migracion-corte`, no este: detener el compose después de
> una escritura nativa perdería datos.

1. Detén el compose de la app nueva en Dokploy. Eso quita el router de
   Traefik de `<dominio-app>` y para los dos contenedores (`servidor` y
   `refresco`); la base PostgreSQL de Dokploy se queda como está (no vive en
   este compose).
2. Comprueba la vuelta: `https://<dominio-app>` deja de responder, y
   Bitácora y el Planificador siguen igual que antes (`health.php` de
   Bitácora y la pantalla de entrada del Planificador).
3. Opcional, cuando ya no vuelva atrás nadie: borra el registro DNS del
   subdominio y, en Hostinger, la cuenta de solo `SELECT` creada para la app
   nueva. Es lo único que la app nueva agregó fuera de sus contenedores.
   Nunca se toca el código del PHP, sus dominios, su proxy ni su CORS.
4. Para reactivar, arranca el compose otra vez: el refresco sigue desde la
   última corrida correcta y la ventana del incremental cubre lo ocurrido en
   MariaDB mientras estuvo parado.

Antes de anunciar la app, ensaya esta vuelta en producción una vez (arriba →
detener → PHP responde igual → reactivar) y anota el resultado, sin datos
personales, en el informe de la feature.

## Qué no cubre esta guía

- Encender la capacidad de escritura, congelar el origen, la ventana del
  corte y su reversa: `migracion-corte`.
- Apagar el PHP y retirar el importador: `migracion-limpieza`.
- La configuración interna de Clerk más allá de la tabla de
  [`docs/security.md`](security.md): esa tabla es la referencia.

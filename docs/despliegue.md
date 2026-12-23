# Despliegue — app nueva (tras el corte y la limpieza)

> Procedimiento para desplegar `compose.produccion.yml` (un solo servicio,
> `servidor`) en Dokploy. El corte ya ocurrió (`migracion-corte`) y la
> limpieza retiró la sincronización, el importador y la base heredada
> (`migracion-limpieza`): la app nueva es la única autoridad de escritura y
> de identidad (Clerk). El respaldo archivado de la base heredada es el
> punto de retorno histórico; ver `scripts/respaldo-mariadb`.

## Qué se despliega

| Pieza | Dónde | Nota |
|---|---|---|
| `servidor` | Contenedor en Dokploy | Sirve la web y `/api/v2` en el mismo origen (`https://<dominio-app>`), Traefik delante con certificado y límite por IP |
| PostgreSQL 18 + PostGIS | Base administrada por Dokploy, **fuera** de este compose | Sin puerto externo; detener el compose nunca borra datos |

El contenedor es la imagen `TRACKER_IMAGEN` (publicada por el CI como
`sha-<commit>` cuando el ensayo pasa; ver «Construir y ensayar la imagen»), con sistema
de archivos de solo lectura, sin capacidades, `no-new-privileges`,
`mem_limit: 1g` (el servidor lee libros XLSX en un proceso hijo: la suma de
topes —API, dos envíos, dos lectores a 384 MiB y un PDF— llega a ~882 MiB; con
256m el grupo moría por OOM) y `restart: unless-stopped`. El servidor no recibe
`CLERK_SECRET_KEY`: solo la usa quien corre `tracker-api clerk` como operador.

## Datos que solo el humano tiene (pendientes antes del despliegue)

Ninguno bloquea el código ni el ensayo local; el despliegue real los espera:

- **El subdominio y su DNS:** el nombre (`<dominio-app>`) y quién administra
  los registros. Fijan `DOMINIO_APP`, el `Host` de Traefik y los orígenes de
  Clerk. Decisión 1 de `migracion-convivencia-lectura` (2026-12-16):
  subdominio propio, no una ruta dentro del dominio del PHP.
- **La instancia de producción de Clerk:** sus registros DNS
  (`clerk.<dominio>` y los de correo) y sus claves. Ver «Preparar».
- **El plan de Sentry** (decisión 6): el DSN vive en las variables de Dokploy.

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
de la aplicación de destino antes de generar la imagen para ese entorno. Sin
ella el CI ensaya la imagen pero no la publica.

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
  imagen al construirla) y `CLERK_SECRET_KEY` (**secreta**: solo la usa el operador al correr
  `tracker-api clerk` en su máquina; nunca en el repo ni en el chat).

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
| `TRACKER_IMAGEN` | `servidor` | no | Imagen a desplegar (p. ej. `ghcr.io/<repo>:sha-<commit>`) |
| `DOMINIO_APP` | `servidor` (interpolación del compose) | no | Subdominio: `Host` de Traefik y `CLERK_AUTHORIZED_PARTIES=https://<dominio-app>` |
| `SERVIDOR_DATABASE_URL` | `servidor` como `DATABASE_URL` | **sí** | Conexión PostgreSQL del rol de la API (`tracker_api`) |
| `CLERK_ISSUER` | `servidor` | no | URL de la Frontend API de Clerk (`iss` y JWKS) |
| `CLERK_SECRET_KEY` | solo el operador, fuera del contenedor | **sí** si se corren trámites | Backend API de Clerk para `tracker-api clerk`; el servidor no la tiene |
| `API_PROXIES_DE_CONFIANZA` | `servidor` | no | Red de la que llega Traefik (CIDR de `dokploy-network`), para que el límite de los enlaces públicos cuente la IP de cada visitante (ver «El enlace público detrás de Traefik»). También la usa el límite del receptor de GPS. Opcional, pero sin ella todos comparten 120 peticiones por minuto |
| `GPS_PROVEEDOR` | `servidor` | no | `http` enciende el receptor de posiciones (`POST /api/v2/gps/ingesta`); por omisión `apagado` y responde 401 |
| `GPS_INGESTA_SECRETO` | `servidor` | **sí** | Lo manda el proveedor de GPS en la cabecera `X-Tracker-Gps-Token`. Con `GPS_PROVEEDOR=http`, 32 caracteres o más (p. ej. `openssl rand -hex 32`) o el servidor no arranca; si falta, el receptor responde 401 |
| `SENTRY_DSN` | `servidor` | **sí** | Alertas a Sentry; opcional: sin ella, las alertas van a la traza |
| `RUST_LOG` | `servidor` | no | Nivel de trazas; por omisión `info` |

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
2. **Migraciones:** aplica `db/migrations` con el rol dueño y `sqlx-cli` 0.9.1
   (la versión de `db/dev/Dockerfile`), desde el commit de la imagen y desde un
   lugar con acceso a la red interna de la base:

   ```bash
   sqlx migrate run --source db/migrations   # DATABASE_URL del rol tracker_owner
   ```

   **El servidor no migra al arrancar** y la imagen no trae un comando para
   hacerlo. Repite este paso antes de desplegar una versión con migraciones
   nuevas.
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
- El servidor lleva `mem_limit: 1g`, y el límite de peticiones por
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

Desde la **máquina del operador**, con `DATABASE_URL` del rol dueño y
`CLERK_SECRET_KEY` en el entorno (ningún contenedor las trae), sustituye los
marcadores entre ángulos por los datos aprobados e invoca el binario:

```bash
tracker-api accesos lista --pendientes
tracker-api accesos asignar "<usuario_id>" "<rol>" --por "<tu-nombre>" --nota "<motivo>"
```

Revisa uno por uno los `editor` heredados y su alcance antes de asignar un
rol. El acceso requiere tanto un vínculo de Clerk como un rol efectivo en la
aplicación.

### El primer admin

Se decide aquí, antes de encender la escritura nativa, porque la web no puede
conceder `admin` y porque sus trámites necesitan una cuenta de control:

1. `accesos asignar "<usuario_id>" admin --por "<tu-nombre>"`.
2. El operador la invita a Clerk (`clerk invitar`) y la vincula; sin vínculo
   no entra aunque tenga rol.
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

> El operador corre estos comandos desde su máquina con `DATABASE_URL` del
> rol dueño y `CLERK_SECRET_KEY` en el entorno; ningún contenedor los trae.
> Sin ese lugar no se pueden invitar, vincular, reconciliar ni cambiar
> correos, ni decidir los admin.

En los ejemplos se escribe `tracker-api` por el binario del operador.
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
| 5 | La escritura nativa está apagada | Es el comando de la otra fase (los trámites de `clerk` exigen encendida) |

La salida y los registros de `clerk` llevan ids y resultados: nunca correos,
claves, contraseñas ni enlaces de invitación. `accesos lista` sí muestra nombre
y correo, para que decidas. Los cambios de rol, estado, vínculo y
correo quedan en `bitacora_eventos` como «Operador: <nombre>».

## Comprobar

Contra el dominio real, con el certificado ya emitido:

```bash
curl -fsS https://<dominio-app>/api/v2/salud          # {"estado":"ok","base":"ok"}
curl -sSI http://<dominio-app>/ | grep -i '^location'  # redirige a https://<dominio-app>/
seq 300 | xargs -P 50 -I{} curl -s -o /dev/null -w '%{http_code}\n' \
  https://<dominio-app>/api/v2/salud | sort | uniq -c  # aparece algún 429 (límite de Traefik)
```

Abre además `https://<dominio-app>/entrar` y comprueba que carga el inicio de
sesión de Clerk.

## Construir y ensayar la imagen

En una máquina con Docker, lo mismo que hace el CI:

```bash
bash scripts/construir-imagen tracker:ensayo
bash scripts/ensayo-imagen tracker:ensayo
docker image rm tracker:ensayo
```

`construir-imagen` comprueba primero que ningún archivo de entorno entra al
contexto de construcción (R2). Sin `VITE_CLERK_PUBLISHABLE_KEY` usa una clave de
ensayo: esa imagen no puede iniciar sesión y no se publica.

`ensayo-imagen` revisa el contenido de la imagen, prepara un PostgreSQL
desechable con los pasos 1 a 3 de «Desplegar», arranca
`compose.produccion.yml` y comprueba la salud y la web por HTTP. Escucha solo en
`127.0.0.1` y borra todo al salir. No prueba Traefik, el DNS ni Clerk. Al final
corre `scripts/prueba-imagen`, que también funciona sin Docker para revisar solo
los artefactos de despliegue.

En cada push a `main` el CI construye y ensaya la imagen. La publica como
`ghcr.io/<repo>:sha-<commit>` solo si existe la variable de Actions
`VITE_CLERK_PUBLISHABLE_KEY`. Si falta, el job termina en verde con el aviso
«Imagen NO publicada».

## Operación

### Solo lectura (retirado)

La convivencia terminó con el corte: la escritura nativa está encendida de
forma permanente y `GET /api/v2/fase` responde con `ultimo_refresco` nulo y
`atrasado` falso. Ya no hay sincronización que pausar ni línea de solo
lectura que mostrar; los logs son los de Dokploy del contenedor `servidor`,
que no repite valores de URLs de conexión.

### Alertas: qué hacer con cada una

Las alertas llegan a Sentry si hay `SENTRY_DSN`, y siempre quedan en la
traza (`warn!`/`error!`) de los logs. Nunca repiten datos personales:
solo códigos, conteos, nombres de tabla y, en errores 500, método y plantilla
de la ruta.

| Alerta | Qué significa | Qué hacer |
|---|---|---|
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
   Traefik de `<dominio-app>` y para el contenedor `servidor`; la base
   PostgreSQL de Dokploy se queda como está (no vive en este compose).
2. Comprueba la vuelta: `https://<dominio-app>` deja de responder, y
   Bitácora y el Planificador siguen igual que antes (`health.php` de
   Bitácora y la pantalla de entrada del Planificador).
3. Opcional, cuando ya no vuelva atrás nadie: borra el registro DNS del
   subdominio. Es lo único que la app nueva agregó fuera de sus contenedores.
4. Para reactivar, arranca el compose otra vez: el servidor vuelve a servir
   exactamente la misma versión de la imagen.

Antes de anunciar la app, ensaya esta vuelta en producción una vez (arriba →
detener → PHP responde igual → reactivar) y anota el resultado, sin datos
personales, en el informe de la feature.

## Qué no cubre esta guía

- La ventana del corte y su reversa históricas: `migracion-corte` (cerrada).
- El apagado del PHP y el archivo de la base heredada en producción:
  checklist del humano de `migracion-limpieza`.
- La configuración interna de Clerk más allá de la tabla de
  [`docs/security.md`](security.md): esa tabla es la referencia.

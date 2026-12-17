---
tags: [harness, security]
---

# Seguridad — tracker

> Lo usan el `reviewer` (checkpoint C8 de [[../CHECKPOINTS|CHECKPOINTS]]) y la
> skill `security-vuln-patch`. Mantenlo corto y verdadero.

## Exposición

Igual que `exposure` en `.claude/stack-profile.md`: `public` (internet,
indexable) o `internal` (uso propio o red privada). Cambia qué controles son
obligatorios abajo.

Exposición actual: `internal`, más una superficie pública sin sesión
(`/s/{token}`, enlace de seguimiento). El servidor está en internet, así que
cabeceras, HTTPS y límites de peticiones se tratan como **obligatorios**
aunque la exposición sea `internal`.

Con `migracion-convivencia-lectura` la app nueva se publica además en un
subdominio propio (`https://<dominio-app>`, decisión 1): la web y `/api/v2`
en el mismo origen, servidos por el binario tras Traefik en Dokploy, con
certificado de Let's Encrypt, redirección http→https y límite de peticiones
por IP. Sin CORS (origen único). La imagen de producción es pública en GHCR
y trae el mismo código que este repositorio, también público. El dominio
sigue siendo «interno» en usuarios (nadie entra sin cuenta de Clerk), pero
en superficie es internet: todo lo de «Controles mínimos» se aplica como si
fuera público.

### Perfiles locales de prueba

Solo `scripts/tracker-local` carga el emisor de `web/local` en la interfaz de loopback y usa un proyecto de Compose efímero. Cualquier persona con acceso a esa máquina puede usar los perfiles de prueba. No exponer este servidor a la red, publicar su puerto con un túnel ni conectarlo a datos reales. La clave de firma se crea en memoria al arrancar. Vite exige origen y host locales, método POST y JSON para emitir tokens de cinco minutos para las identidades fijas del modo activo. La aplicación solo guarda la elección de perfil en la pestaña. La API comprueba firma, emisor, parte autorizada y rol en la base. No hay un modo de omitir autenticación en Rust.

Sin opciones solo se emiten sesiones de monitorista y lector en 5174. El modo `--monitoreo` añade editor y administrador en 5175. Cada instancia crea un emisor, un par de claves y bases efímeras independientes. El arranque de escritura exige un socket local de Docker y una base `tracker_local` nueva sin viajes, importaciones ni eventos. Tras importar el escenario comprueba los vínculos de prueba y activa la fase únicamente en esa base. La API usa el rol restringido. El dueño de la base interviene solo en la preparación del entorno local.

## Entradas externas

Todo lo que entra desde fuera del proceso y hay que validar en el borde
(`api/src/routes/`, ver [[architecture]]).

Todas las rutas `/api/v2/…` piden sesión salvo una pública:
`GET /api/v2/salud`. Desde `migracion-auth-roles` la sesión la da Clerk: no
hay `POST /api/v2/auth/login` (ver «Configuración de Clerk»).

| Entrada | Tipo | Validación | Autorización |
|---|---|---|---|
| `GET /api/v2/salud` | endpoint público (`migracion-preparacion`) | sin parámetros ni cuerpo; solo GET (otro método: 405); respuesta fija `{"estado":"ok","base":"ok"}`, o 503 `base_no_disponible` sin detalles internos si Postgres no contesta en 2 s (R9, R10) | pública, sin sesión |
| Cabecera `Authorization` de cada ruta con sesión (token de sesión de Clerk; `migracion-auth-roles`) | cabecera HTTP | `api/src/clerk/verificador.rs` (R2): solo `Bearer` y una sola cabecera; algoritmo fijo RS256 (no se lee del token); firma con una llave del JWKS por su `kid`; `exp` y `nbf` con 5 s de tolerancia; `iss` igual a `CLERK_ISSUER`; `azp`, si viene, en `CLERK_AUTHORIZED_PARTIES`; `sub` y `sid` presentes y no vacíos; `sts`, si viene, igual a `active` (cualquier otro valor da 401). El 401 `sin_sesion` no dice el motivo: va a la traza, sin el token. La cookie `__session` se ignora: una petición armada por otro sitio no lleva sesión | el `sub` debe tener vínculo en `vinculos_clerk` con un usuario activo y rol efectivo (R6: 403 `sin_acceso`); `admin` y `monitorista` además con segundo factor en `fva` (R11: 403 `doble_factor_requerido`); guardas por grupo (R12: 403 `sin_permiso`) |
| JWKS de Clerk (`<CLERK_ISSUER>/.well-known/jwks.json`) | respuesta de un servicio externo | HTTPS (o `http://` solo hacia el equipo local, las pruebas), 3 s, 64 KiB, sin redirecciones; solo llaves RSA de firma RS256 con `kid` (R3). En caché 1 h; un `kid` desconocido pide otra vez como mucho una vez por minuto; tras una falla espera 30 s. Si falla, sirve llaves de menos de 24 h; sin ellas, 503 `autenticacion_no_disponible`, nunca 401 (R4) | — |
| `GET /api/v2/auth/yo` | endpoint con sesión | sin parámetros ni cuerpo; solo GET; `Cache-Control: no-store`. Devuelve nombre, correo, rol efectivo y clientes activos del usuario (R1) | cualquier sesión con rol efectivo |
| Respuestas de la Backend API de Clerk (`tracker-api clerk`) | respuesta de un servicio externo | `api/src/clerk/backend.rs`: 10 s y 1 MiB por respuesta, sin redirecciones; se leen solo los campos usados (id, `external_id`, baneo, correos y si el principal está verificado; de una invitación, su correo y su estado, nunca su enlace); de un error, solo el estado y el `code` del primero, si es una palabra. Con 429 espera `Retry-After` (a lo más 30 s) y reintenta hasta 3 veces (R23, R24). Nada de la respuesta va a la salida ni a las trazas | la `CLERK_SECRET_KEY` del operador |
| `tracker-api openapi` | CLI de generación del contrato | solo acepta el subcomando sin argumentos adicionales. Genera el JSON sin leer el entorno ni conectarse a la base | ejecución local, sin datos de usuario |
| `medir_lectura --dia AAAA-MM-DD --peticiones N` | ejemplo local de rendimiento | día de calendario válido y entre 1 y 500 peticiones. Rechaza opciones desconocidas y valores ausentes | solo `tracker_volumen` en localhost, 127.0.0.1 o ::1. Crea un vínculo y un rol de prueba en el volumen sintético |
| `tracker-api accesos lista [--pendientes]` y `tracker-api accesos asignar <usuario_id> <rol> --por <nombre> [--nota <texto>]` (`migracion-auth-roles`) | CLI de operador | argumentos validados antes de leer el entorno y de conectarse (R9, R10): uso y código 1 si no son válidos; `--por` hasta 100 caracteres y `--nota` hasta 500; usuario inexistente, inactivo, o rol cliente sin clientes: código 2 sin cambiar nada. `DATABASE_URL` validada sin repetir su valor; SQLx no registra sentencias. La salida lleva id, nombre, correo, rol legacy, rol efectivo y origen: nunca hashes | quien opera la base (el rol de PostgreSQL de `DATABASE_URL`) |
| `tracker-api clerk importar --usuario <id> [--simular]` y `tracker-api clerk sincronizar [--simular]` (`migracion-auth-roles`) | CLI de operador | argumentos, `DATABASE_URL`, `CLERK_SECRET_KEY` (`sk_test_`/`sk_live_`) y `CLERK_API_URL` (`https://`; `http://` solo local) validados antes de conectarse, sin repetir valores (R25). Solo se envía a Clerk el bcrypt que cumple R21 (`$2y$`/`$2a$`/`$2b$`, coste 04–15, 53 caracteres); a Clerk solo viajan `external_id`, el correo y el hash (R19, R20). Un `pg_try_advisory_lock` impide dos corridas a la vez (código 4). La salida y las trazas llevan ids y resultados: ni hashes, ni correos, ni la clave, ni cuerpos de Clerk (R23); las trazas de hyper, rustls y SQLx van a `warn` | quien opera, con la clave secreta en su entorno (nunca en el repo) |
| `tracker-api clerk invitar\|vincular\|reconciliar\|correo --usuario <id> --control <id> --por <nombre>` (con `--clerk <user_…>` en `vincular` y `--correo <nuevo>` en `correo`) (`migracion-administracion`) | CLI de operador | las mismas variables y validaciones de la fila anterior, y ningún error repite el valor de un argumento. Solo corren con la escritura nativa encendida (código 5 si no) y conservan el lado compartido del bloqueo de fase hasta terminar (R17). `--control` es otra cuenta activa y vinculada: si Clerk no la encuentra con el correo de su ficha, la clave es de otra instancia y no se tramita. Vincular y cambiar el correo exigen el correo principal verificado y exacto, sin ignorar acentos; una identidad bloqueada o de otra cuenta se rechaza y un vínculo no se reasigna (R8, R9). A Clerk solo viajan el correo al invitar y el baneo al reconciliar. El cambio local y su evento van en la misma transacción (R16). La salida y las trazas llevan ids y resultados, nunca correos, la clave, enlaces de invitación ni cuerpos de Clerk (R15) | quien opera, con el rol dueño de la base y la clave secreta en su entorno |
| `tracker-api accesos desactivar\|reactivar <usuario_id> --por <nombre> [--nota <texto>]` (`migracion-administracion`) | CLI de operador | argumentos validados como en `accesos asignar`. Solo cuentas `admin` y con la escritura nativa encendida. Comparte con la web el bloqueo administrativo: ni estos comandos ni `accesos asignar` quitan al último admin con acceso (código 2, R14). Cada cambio deja su evento (R16) | quien opera la base (el rol de PostgreSQL de `DATABASE_URL`) |
| `redirect` de `/entrar` (web) | parámetro de URL | solo una ruta de esta web: empieza con `/` y, resuelta contra un origen fijo, no cambia de origen (`web/src/lib/auth/redireccion.ts`); si no, se ignora y se vuelve a `/` (R26) | — |
| `VITE_CLERK_PUBLISHABLE_KEY` (web, al construir) | configuración | es la única variable que Vite deja pasar al navegador (`envPrefix` en `web/vite.config.ts`); una prueba construye la web con una clave secreta en el entorno y comprueba que no sale (R35). No es secreta | quien construye la imagen |
| `q` de Buscar viaje y filtro `clientes` en Inicio (`pantalla-inicio`) | consulta de monitoreo desde el navegador | `BuscadorViajes` elimina espacios externos y envía de 1 a 100 caracteres mediante `api.GET`, sin conservar la consulta al cerrar. Inicio acepta hasta 100 identificadores de cliente separados por coma. La API valida ambos parámetros antes de consultar | La guarda de monitoreo requiere `admin` o `monitorista`. Cada petición lleva el token de Clerk. La API decide los clientes autorizados y la web muestra texto sin interpretar HTML ni exponer errores internos. |
| Parámetros de `/despacho` y `/viajes` (`pantalla-despacho`) | filtros y selección desde enlaces, indicadores o búsqueda local | `validarCola` y `validarListado` en `filtrosViajes.ts` admiten filtros conocidos, identificadores positivos, días válidos, hasta 100 clientes y búsquedas de 1 a 100 caracteres sin controles. El cliente tipado pide páginas de 50 viajes. La búsqueda local se conserva en la URL y puede quedar en el historial del navegador | Solo monitoreo, con el alcance de la sesión validado por la API. La selección actúa sobre los resultados cargados. Si falta el viaje solicitado, el resumen nunca enlaza otro en su lugar |
| `/viajes/$viajeId?tramo=n` (`pantalla-detalle-viaje`) | enlace al detalle | El id es decimal positivo y seguro como número de JS. Un id inválido no se consulta. Solo un número de tramo válido y presente en la respuesta cambia la selección local. | El grupo de monitoreo exige sesión y rol. La API aplica el alcance al consultar el detalle. Un 404 no revela si el viaje existe. |
| Parámetros de `/mis-viajes` | enlace del portal | `validarPortal` admite `viaje` y `tramo` enteros positivos seguros, `filtro` (todos, hoy, proximos) y `q` según el listado. El día de CDMX determina el intervalo. | Solo roles de cliente. La web no acepta el alcance de clientes desde la URL. La API y RLS limitan los viajes. Al cambiar de sesión se descartan la vista y los datos anteriores antes de consultar la lista. |
| `GET /api/v2/viajes` (`migracion-lectura-viajes`) | endpoint de lectura con sesión | `api/src/routes/parametros.rs` (sin `validator`), antes de consultar la base; `GET`, y `POST` del portal (otro método: `405 metodo_no_permitido`); `Cache-Control: no-store`. Parámetros desconocidos, repetidos, vacíos o con caracteres de control dan `400 datos_invalidos` sin repetir el valor. Formatos: `clientes` (`1..100` ids `1..i64::MAX`), `unidad` (`1..i64::MAX`), `desde`/`hasta` (`AAAA-MM-DD` existente, `desde <= hasta`), `estado`, `orden`, `q` y `monitorista` (`1..100` caracteres sin espacios laterales; `q` va parametrizado con `LIKE ... ESCAPE '\'` escapando `%`, `_` y `\` como texto), banderas (`con_tramos`, `incluir_resumen`, `incluir_cancelados`, `solo_activos`, `con_incidencias`, `con_retraso`: `true`/`false`), `limite` (`1..500`), `pagina` (`1..10 000`) | `SesionClerk` valida token antes de la URL (`401` / `503`); `usuario_de_la_sesion` resuelve acceso y 2FA después (`403 sin_acceso` / `doble_factor_requerido`). Pasan los 4 roles: monitoreo ve todo; cliente filtra por `usuario_clientes` + RLS (sin `operador_monitoreo`, ni `notas`/`direccion` internas; incidencias cliente reducidas a `tipo`, `severidad`, `fecha` y `estado`) |
| `GET /api/v2/bitacora` | Lectura global de eventos y facetas | Tras verificar el token y antes de consultar PostgreSQL se validan fechas, ids, folio (100 caracteres), tipo (80), bandera y paginación. SQL parametrizado y búsqueda literal. Hasta 500 eventos por página y 500 opciones por faceta. Solo GET, `no-store`, errores sin SQL | Solo `admin` y `monitorista` con segundo factor, incluidos eventos administrativos sin viaje. Ambos roles de cliente reciben `403 sin_permiso` antes de leer eventos. Transacción de lectura como `tracker_app` con RLS de `bitacora_eventos` también en el conteo y las facetas |
| Paginación de la bitácora del viaje | `GET /api/v2/viajes/{id}` | Solo monitoreo puede usar `pagina_eventos` y `limite_eventos`. Rechaza repetidos, desconocidos y valores fuera del intervalo del contrato | El cliente no recibe eventos ni versión del viaje. SQL acota al cliente y viaje de la sesión |
| Seguimiento, GPS manual, estados, notas, reaperturas, incidencias y papelera | Escrituras de monitoreo en `/api/v2` | Sesión, segundo factor, rol y fase antes del cuerpo. JSON hasta 64 KiB sin claves repetidas. Solo campos de cada operación, versión entre comillas en `If-Match` y UUID en `Idempotency-Key` | La transacción vuelve a validar fase y acceso, bloquea los recursos y guarda eventos y recibo juntos. No registrar el cuerpo ni credenciales en las trazas |
| Solicitudes de edición de despacho | Rutas de solicitudes en `/api/v2` | El editor propone cambios de programación solo para sus clientes activos. Cada cliente lee sus propias solicitudes. Solo administración puede revisar o aplicar | Verificar la propuesta contra la programación actual antes de aplicar. Nunca aceptar reales, GPS o incidencias por esta vía |
| Catálogos y cambios de clientes y cuentas (`/api/v2/admin`, `migracion-administracion`) | endpoints de lectura y escritura con sesión | Sesión, segundo factor, rol y fase antes de las cabeceras y el cuerpo. JSON hasta 64 KiB sin claves repetidas, leído campo por campo en `api/src/routes/administracion/entrada.rs`: un campo desconocido o nulo es 400 y el error no repite ni el nombre ni el valor que llegó. `Idempotency-Key` UUID en las altas, `If-Match` en los cambios. El correo se normaliza y solo admite ASCII; un nombre no admite caracteres de control | Solo `admin`. La base vuelve a comprobar al actor y la fase bajo el bloqueo administrativo. La web no concede `admin`, no cambia el acceso de un `admin` ni el de la cuenta propia, y no puede dejar a Tracker sin el último `admin` |
| `GET /api/v2/viajes/{id}` (`migracion-lectura-viajes`) | endpoint de lectura con sesión | `GET`, y `PATCH` del portal (otro método: `405 metodo_no_permitido`); `Cache-Control: no-store`; `{id}` fuera de `1..i64::MAX` o inexistente responde `404 no_encontrado` sin confirmar existencia | `SesionClerk` antes, `usuario_de_la_sesion` después; cliente solo ve sus clientes + RLS (`404 no_encontrado` si es ajeno o en papelera); incidencias cliente reducidas a `tipo`, `severidad`, `fecha` y `estado`, sin `operador_monitoreo` |
| `GET /api/v2/unidades` (`migracion-lectura-viajes`) | endpoint de lectura con sesión | `parametros.rs`: `cliente` obligatorio (`1..i64::MAX`); `GET`, y `POST` del portal (otro método: `405 metodo_no_permitido`); `Cache-Control: no-store` | `SesionClerk` antes, `usuario_de_la_sesion` después; cliente solo ve sus clientes + RLS (cliente ajeno o inexistente → `200` con `unidades: []`) |
| `GET /api/v2/kpis/hoy` (`migracion-lectura-viajes`) | endpoint de lectura con sesión | `parametros.rs`: `clientes` opcional (`1..100` ids); solo `GET` (`405 metodo_no_permitido`); `Cache-Control: no-store` | `SesionClerk` antes, `usuario_de_la_sesion` después; cliente filtra por `usuario_clientes` + RLS |
| `GET /api/v2/despachos` (`migracion-lectura-viajes`) | endpoint de lectura con sesión | `parametros.rs`: `clientes` (`1..100` ids), `desde`/`hasta` (`AAAA-MM-DD`, `desde <= hasta`), `lector` (correo `3..255` con `@`), `limite` (`1..500`), `pagina` (`1..10 000`); solo `GET` (`405 metodo_no_permitido`); `Cache-Control: no-store` | `SesionClerk` antes, `usuario_de_la_sesion` después; cliente filtra por `usuario_clientes` + RLS y en `lectores` solo ve su propio correo |
| `GET /api/v2/seguimiento` (`migracion-lectura-viajes`) | endpoint de lectura con sesión | `parametros.rs`: `clientes` (`1..100` ids), `despachos` (`1..100` ids), `desde`/`hasta` (`AAAA-MM-DD`, `desde <= hasta`), `limite` (`1..500`), `pagina` (`1..10 000`); solo `GET` (`405 metodo_no_permitido`); `Cache-Control: no-store` | `SesionClerk` antes, `usuario_de_la_sesion` después; cliente filtra por `cliente_id` o despacho visible + RLS (`seguimiento_despacho`) e incidencias reducidas a `tipo`, `severidad`, `fecha` y `estado`, sin `observaciones` ni `operador_monitoreo` |
| `GET /api/v2/origen-destino` (`migracion-lectura-viajes`) | endpoint de lectura con sesión | `parametros.rs`: `limite` (`1..500`), `pagina` (`1..10 000`); solo `GET` (`405 metodo_no_permitido`); `Cache-Control: no-store` | `SesionClerk` antes, `usuario_de_la_sesion` después; cliente ve solo registros de sus clientes o con despacho y unidad de sus clientes + RLS (`despacho_origen_destino`) |
| `GET /api/v2/openapi.json` (`migracion-lectura-viajes`) | endpoint de contrato con sesión | sin parámetros; solo `GET` (`405 metodo_no_permitido`); `Cache-Control: no-store` | `SesionClerk` antes, `usuario_de_la_sesion` después; cualquier sesión con rol efectivo |
| Escrituras del portal, en común (`migracion-portal-cliente`) | 12 endpoints de escritura con sesión, los de las filas siguientes | Orden fijo: sesión, rol, fase, cabeceras y cuerpo. `Idempotency-Key` con un UUID y, al cambiar o dar de baja, `If-Match` con la versión leída. JSON hasta 64 KiB sin claves repetidas (1 MiB solo en `POST /viajes` y `PATCH /viajes/{id}`, y se lee después de comprobar rol y fase); un campo desconocido da 400 con su nombre y nunca con su valor, y un campo reservado a monitoreo, 403 antes que cualquier 400 | Apagadas hasta `migracion-corte`: con `capacidad_escritura` apagada responden 503 `solo_lectura`, y la base tampoco deja. El cliente se filtra en cada consulta con los de la sesión y otra vez con RLS (`portal_cliente_aislamiento.rs` apaga el filtro y comprueba que RLS basta). Ajeno e inexistente dan el mismo 404. Cada cambio deja su evento en la misma transacción; teléfonos y correos solo como `campos_cambiados`, y ni el cuerpo ni sus valores van a las trazas |
| `POST /api/v2/viajes` (`migracion-portal-cliente`) | alta de viaje | de 1 a 20 tramos; ids `1..i64::MAX`; folio y ruta hasta 100 caracteres, lugares hasta 255, instrucciones hasta 2000, sin caracteres de control; los cuatro horarios en RFC 3339 con zona, en orden, encadenados, desde hoy y hasta el año 9999 en hora de México. Empalmes y folio repetido se revisan bajo bloqueo | `UsuarioEditor`: solo `cliente_editor` (los otros tres roles, 403 `sin_permiso`), antes de la fase y del cuerpo. Escribe con funciones `tracker_prog_*`, que solo alcanzan columnas programadas |
| `POST /api/v2/viajes/{id}/tramos` (`migracion-portal-cliente`) | alta de tramo | las reglas de un tramo de la fila anterior, contra el último del viaje; no pasa de 20 | `UsuarioEditor`: solo `cliente_editor` (los otros tres roles, 403 `sin_permiso`), antes de la fase y del cuerpo. Solo un viaje activo de sus clientes |
| `PATCH /api/v2/viajes/{id}` (`migracion-portal-cliente`) | corrección de lo programado | `folio` o `tramos[]` con su `id` y lo que cambia, con los mismos formatos | `UsuarioEditor`: solo `cliente_editor` (los otros tres roles, 403 `sin_permiso`), antes de la fase y del cuerpo. Solo el día de captura en hora de México y con despacho vinculado; nunca cambia la unidad, el estado ni lo real |
| `POST /api/v2/rutas-frecuentes/ocultar` (`migracion-portal-cliente`) | baja de ruta del catálogo | `cliente_id` y lugares hasta 255 caracteres; sin origen ni destino, 400 | `UsuarioEditor`: solo `cliente_editor` (los otros tres roles, 403 `sin_permiso`), antes de la fase y del cuerpo. La función exige que el cliente sea suyo |
| `POST /api/v2/operadores`, `PATCH` y `DELETE /api/v2/operadores/{id}` (`migracion-portal-cliente`) | alta, cambio y baja | nombre hasta 150 caracteres, único entre los activos del cliente; teléfonos hasta 255; un operador asignado no se da de baja | `UsuarioEditor`: solo `cliente_editor` (los otros tres roles, 403 `sin_permiso`), antes de la fase y del cuerpo. `INSERT` y `UPDATE` por columna, sin `DELETE` |
| `POST /api/v2/unidades` y `PATCH /api/v2/unidades/{id}` (`migracion-portal-cliente`) | alta, reactivación y cambio | económico y placas hasta 100 caracteres, teléfonos y equipos hasta 255; económico único por cliente; el operador debe ser activo y del mismo cliente | `UsuarioEditor`: solo `cliente_editor` (los otros tres roles, 403 `sin_permiso`), antes de la fase y del cuerpo. La política de la tabla también exige que el operador sea del cliente |
| `POST /api/v2/contactos`, `PATCH` y `DELETE /api/v2/contactos/{id}` (`migracion-portal-cliente`) | alta, cambio y baja | nombre, cargo y área hasta 150 caracteres, prioridad hasta 190, acciones hasta 500 y observaciones hasta 2000; al menos un teléfono (de 7 a 20 caracteres, 7 dígitos o más) o un correo (hasta 254, con una `@` y dominio con punto) | `UsuarioEditor`: solo `cliente_editor` (los otros tres roles, 403 `sin_permiso`), antes de la fase y del cuerpo. Los datos personales no salen en eventos, recibos, errores ni trazas |
| `GET /api/v2/empalmes` (`migracion-portal-cliente`) | endpoint de lectura con sesión | `unidad`, `inicio` y `fin` obligatorios, `operador` y `excluir_viaje` opcionales; ids `1..i64::MAX`, instantes RFC 3339 con zona e `inicio` antes que `fin`; solo `GET`; `Cache-Control: no-store` | cliente filtra por `usuario_clientes` + RLS; una unidad o un operador ajeno da el mismo 404 que uno inexistente |
| `GET /api/v2/rutas-frecuentes` (`migracion-portal-cliente`) | endpoint de lectura con sesión | `cliente` obligatorio, `q` de 1 a 100 caracteres (parametrizado, con `%`, `_` y `\` como texto) y `limite` de 1 a 10; solo `GET`; `Cache-Control: no-store` | cliente filtra por `usuario_clientes` + RLS; un cliente ajeno da la lista vacía |
| `GET /api/v2/operadores` y `GET /api/v2/contactos` (`migracion-portal-cliente`) | endpoints de lectura con sesión, con datos personales | `cliente` `1..i64::MAX`, obligatorio en operadores; `Cache-Control: no-store` | cliente filtra por `usuario_clientes` + RLS; un cliente ajeno da la lista vacía |
| `GET /api/v2/numeros-emergencia` (`migracion-portal-cliente`) | endpoint de lectura con sesión | sin parámetros; solo `GET`; `Cache-Control: no-store` | solo `admin` y `monitorista`; los roles cliente, 403 `sin_permiso` |
| `GET /api/v2/notificaciones/planificaciones` | Lectura de lotes y avance propio | Sin parámetros, transacción de solo lectura con RLS, máximo 30 lotes en 14 días, `no-store`. Una fase desconocida indica solo lectura. | Solo monitoreo con segundo factor. La guarda se limita a planificaciones y sus marcas. |
| `POST /api/v2/notificaciones/planificaciones/marcar-leida`, `marcar-leidas` y `marcar-todas` | Marcas de lectura | JSON hasta 64 KiB sin claves adicionales. Id positivo, primeros 100 enteros positivos o todas con cuerpo vacío o `{}`. El servidor obtiene el total del lote. | Monitoreo con segundo factor antes de la fase y del cuerpo. Se confirma la fase bajo bloqueo compartido. RLS exige monitoreo, fase activa y usuario propio para insertar y actualizar. |
| Detector de planificaciones | Tarea interna cada 30 segundos | Comprueba la fase bajo bloqueo, omite pasadas simultáneas y procesa hasta 2,000 viajes. La función determina candidatos, lotes y vínculos en una transacción. | `tracker_servicio` solo recibe `EXECUTE` en `tracker_detectar_planificaciones(timestamptz)`. Sin DML directo. Funciones con `SECURITY DEFINER`, ruta de búsqueda fija y sin ejecución pública. |

| `GET /api/v2/fase` (`migracion-convivencia-lectura`) | endpoint de estado con sesión | sin parámetros; solo `GET` (`405 metodo_no_permitido`); `Cache-Control: no-store`. Devuelve `{escritura_nativa, solo_lectura, ultimo_refresco, atrasado}`; con la fase desconocida responde `503 base_no_disponible`, nunca un valor supuesto (R20) | sesión como el resto de lecturas (401/403/503 de `SesionClerk`); cualquier sesión con rol efectivo. La hora sale de la función `tracker_ultimo_refresco()` (`SECURITY DEFINER`): el rol de la API no lee `importador_corridas` (un `SELECT` directo da `42501`) |
| `tracker-api refrescar [--cada <minutos>]` (`migracion-convivencia-lectura`) | CLI de operador / tarea del contenedor `refresco` | argumentos validados antes de conectarse: `--cada` como mucho una vez, entero 1–60; otro argumento muestra el uso y termina con código 1 (R14). `LEGACY_DATABASE_URL` con host no local exige `ssl-mode=required|verify_ca|verify_identity` (con `required`, aviso en la traza). Al arrancar aplica las migraciones con el rol dueño y comprueba `SHOW GRANTS` en MariaDB: cualquier privilegio distinto de `SELECT`/`USAGE` alerta y termina con código 1 sin leer filas (R15). Errores sin repetir valores; SQLx no registra sentencias | quien opera el contenedor `refresco` (rol dueño en PostgreSQL, cuenta de solo `SELECT` en MariaDB, `CLERK_SECRET_KEY` para sincronizar) |
| `tracker-api salud` (`migracion-convivencia-lectura`) | CLI de estado (chequeo de salud del `servidor`) | sin argumentos; pide `GET /api/v2/salud` a `127.0.0.1:<puerto de API_ADDR>` con timeout de 3 s y termina 0 solo si responde 200 (R3). No lee `DATABASE_URL` ni variables de Clerk | ejecución local dentro del contenedor |
| Archivos de `WEB_DIR` (`migracion-convivencia-lectura`) | contenido estático e `index.html` servidos por el binario (fuera de `/api/`) | ruta normalizada contra `WEB_DIR`: intento de salir (`..`, `%2e%2e`, `%2f`, barras invertidas) → 400/404, nunca un archivo de fuera; archivo bajo `/assets/` inexistente → 404 sin HTML; método distinto de `GET`/`HEAD` fuera de `/api/` → 405 (R5). `index.html` trae nonce nuevo por respuesta en cabecera CSP y en `<meta property="csp-nonce">`, sin el marcador del build (R7) | pública, sin sesión (la web es cáscara: los datos siguen exigiendo sesión en `/api/v2`) |
| `SENTRY_DSN` (`migracion-convivencia-lectura`) | configuración del servidor y del refresco | si viene, debe ser URL `https://` (validada al arrancar, sin repetir su valor); sin ella, las alertas van a la traza. `send_default_pii: false` y sin integraciones que adjunten la petición: las alertas llevan solo códigos, conteos, nombres de tabla del catálogo, método, plantilla de ruta, código y `TRACKER_VERSION` (R21) | quien despliega (Dokploy); el DSN es secreto |
| Demás rutas de monitoreo (`/api/v2/…`) | endpoint | validación a mano en `routes/` (parámetros en `parametros.rs`) y DTOs `serde`; horarios y estados en `domain` | sesión + rol `admin`/`monitorista` |
| Demás rutas de cliente que se agreguen (`/api/v2/…`) | endpoint | validación a mano en `routes/` (parámetros en `parametros.rs`) y DTOs `serde`; columnas permitidas por rol en `domain/roles.rs` | sesión + rol cliente + filtro por `usuario_clientes` + RLS |
| Variables de arranque (`DATABASE_URL`, `API_ADDR`, `RUST_LOG`, `CLERK_ISSUER`, `CLERK_AUTHORIZED_PARTIES`; `LEGACY_DATABASE_URL` solo en `tracker-api importar`, que la valida igual: `mysql://` o `mariadb://`) | configuración | `api/src/config.rs`: obligatorias presentes y no vacías; `CLERK_ISSUER` `https://` sin ruta (o `http://` solo local) y `CLERK_AUTHORIZED_PARTIES` como orígenes separados por comas (R5 de `migracion-auth-roles`); el servidor no lee `CLERK_SECRET_KEY`; `DATABASE_URL` con esquema `postgres://` válido; `API_ADDR` como IP:puerto; el error nombra la variable sin mostrar su valor y la API no arranca (R11) | quien despliega (Dokploy) |
| `GET /s/{token}` | endpoint público | token de 32 bytes aleatorios; vencimiento; revocación; límite de peticiones | ninguna (solo lo que el enlace permite) |
| Importar programación (Excel) | archivo | tamaño máximo, tipo, filas validadas una por una con errores por fila | `admin` |
| Posiciones GPS del proveedor | webhook o API | firma o token del proveedor; coordenadas dentro de rango | servicio (por definir en `mapa-en-vivo`) |
| Base MariaDB legacy y argumentos de `tracker-api importar <completo\|incremental> [--reporte <ruta>]` (`migracion-importador`) | origen de datos y CLI de operador | Los argumentos se validan antes de leer el entorno y de conectarse (R2): un solo modo, `completo` o `incremental`; `--reporte` con una ruta cuya carpeta ya existe; cualquier otra opción, un modo repetido o un subcomando desconocido muestran el uso y terminan con código 1 sin conectarse. El reporte JSON se escribe al final, en la ruta que da el operador, sobrescribiendo lo que haya; no lleva valores del origen (R15). `LEGACY_DATABASE_URL` y `DATABASE_URL` validadas antes de conectarse (R2); esquema comparado con el catálogo antes de leer filas (R5–R7); cada valor convertido explícitamente o rechazado con código 2 (R12–R14); conteo y huella por tabla antes de confirmar, o se revierte todo (R16, R18). Lee dentro de una transacción `READ ONLY`. Los errores nombran la base que falló sin la contraseña de ninguna URL (R3); el reporte, la salida y las trazas no llevan valores de columnas salvo claves primarias (R15), y SQLx no registra sentencias. Escribe solo las 29 tablas del catálogo, sus secuencias de identidad (con `ALTER SEQUENCE … RESTART`, que se revierte con la transacción; `setval` no lo haría) e `importador_corridas`, en una transacción con bloqueo por base (R7, R10, R18, R24). `SET LOCAL tracker.importando = 'si'` hace que `tocar_updated_at()` conserve el `updated_at` del origen; desde `migracion-auth-roles` (R18), una sesión cuyo rol no es miembro de `tracker_importador` que la fija recibe `42501` | cuenta de MariaDB con solo `SELECT` (las pruebas usan un usuario así); el rol de PostgreSQL necesita escribir el catálogo |
| Línea base del PHP (`compose.linea-base.yml`, `scripts/volumen-sintetico`, `scripts/linea-base-php`; `migracion-importador`) | herramientas de desarrollo | levantan `legacy/bitacora` y `legacy/planificador` con sus Dockerfile sin cambios, publicados solo en `127.0.0.1:8081` y `:8082`, sobre la base `bitacora_volumen` de `legacy-db` con datos sintéticos (nunca de producción). Sus variables son de desarrollo y van en el propio compose, sin archivo de entorno: el `JWT_SECRET` compartido es un texto fijo de desarrollo que no se usa en ningún otro lado. Los scripts validan sus parámetros (enteros, fechas y nombres de base con letras, dígitos y `_`) antes de armar SQL o URLs, y `volumen-sintetico` se niega a tocar la base `bitacora`. Lo único que corre en producción es `db/dev/volumen/conteos-produccion.sql`: solo `SELECT` de agregados, con una cuenta de solo lectura y en manos del humano | quien desarrolla, en su máquina |
| Fotografías del PHP (`compose.fixtures.yml`, `scripts/grabar-fixtures`; `migracion-inventario-legacy`) | herramientas de desarrollo | levantan `legacy/bitacora` y `legacy/planificador` con sus Dockerfile sin cambios, publicados solo en `127.0.0.1:8083` y `:8084`, sobre su propia MariaDB (`legacy-db-fixtures`, sin puerto publicado y con los datos en `tmpfs`). La base se crea desde cero en cada grabación con el seed de `legacy/bitacora`, `api/tests/fixtures/importador/planificador.sql` y `api/tests/fixtures/paridad/escenario.sql`: datos inventados, con correos de dominios reservados (R22), nunca de producción. Sus variables son de desarrollo y van en el propio compose, sin archivo de entorno. El script valida sus opciones antes de llamar a Docker, no lee variables de conexión y solo nombra `compose.fixtures.yml` (R16). Las fotografías cambian tokens y horas por marcadores (R19), y `legacy_inventario.rs` busca en ellas hashes, JWT, el `JWT_SECRET` de los compose, el webhook de Make y claves de Google (R14). Al terminar apaga los servicios | quien desarrolla, en su máquina |
| Volcado de producción y `scripts/estructura-produccion` (`migracion-esquema-produccion`) | archivo con datos personales, fuera del repo; herramienta de desarrollo | El volcado trae correos, nombres, teléfonos y hashes de contraseña reales: nunca entra al repo y solo sirve de entrada al script. El script lo lee con `python3 -I`, con la ruta como argumento; copia por lista blanca solo `CREATE TABLE` y `ALTER TABLE`, sin los contadores `AUTO_INCREMENT=<n>`, y descarta sin mostrarlos los `INSERT`, los bloques `DELIMITER` (el PROCEDURE) y todo `DEFINER`: su salida y su consola solo dan conteos (R1). Antes de escribir `db/dev/produccion/estructura.sql`, de forma atómica, revisa la salida con las reglas de R2; si no pasa, termina con error sin tocar el archivo. `api/tests/produccion_volcado.rs` exige que la estructura no tenga `INSERT`, `@`, `$2y$`, `DEFINER`, contadores ni teléfonos, y que cargue sin filas en `mariadb:12.3.4` (R2); que ningún archivo versionado sea un volcado con datos, y que los fixtures de la feature solo usen correos de `example.com` o `.local` (R3). Los datos de las pruebas del importador sobre esa estructura son inventados (`api/tests/fixtures/importador/produccion_sintetica.sql`) | quien desarrolla, con el volcado en su máquina |

## Controles mínimos

| Control | `internal` | `public` |
|---|---|---|
| Validación de entrada en el borde, con test de rechazo | obligatorio | obligatorio |
| Autorización por operación, con test de acceso denegado | obligatorio | obligatorio |
| Secretos solo en variables de entorno, nunca en el repo | obligatorio | obligatorio |
| Auditoría de dependencias (`AUDIT_CMD` en `init.config.sh`) | recomendado | obligatorio |
| Errores sin trazas ni detalles internos hacia el cliente | recomendado | obligatorio |
| Cabeceras HTTP de seguridad, HTTPS y límites de peticiones | opcional | obligatorio |

Controles propios de este proyecto (de `docs/PLAN.md` §7), todos obligatorios:

- [x] CORS con lista blanca de dominios (la web se sirve desde el mismo origen; la lista cubre solo lo necesario). Con `migracion-convivencia-lectura` la lista queda vacía: web y API comparten origen en el subdominio propio y el servidor no manda ninguna cabecera `Access-Control-*` (ni ante un `Origin` ajeno ni ante un preflight `OPTIONS`), probado en R9/R27
- [x] Sesión con Clerk (`migracion-auth-roles`): la API solo acepta el token en `Authorization: Bearer` y lo verifica con el JWKS (R2–R4); ignora las cookies, así que una petición armada por otro sitio no lleva sesión y no hace falta token CSRF. El token vive 60 s; la credencial larga (`__client`) es `HttpOnly` en el dominio de Clerk. Reemplaza a «cookie httpOnly + CSRF propios».
- [x] Contraseñas: las guarda Clerk. Los hashes bcrypt `$2y$` del PHP se importan a Clerk tal cual (R19–R21) y Clerk los verifica; ya no hay argon2id ni `password_hash_v2` propios.
- [ ] Filtro por cliente en cada consulta de un rol cliente **y** RLS en Postgres como segunda barrera, con pruebas por rol.
- [ ] El servidor rechaza (403) escrituras de reales, GPS, incidencias u `operador_monitoreo` de un rol cliente.
- [x] Escritura administrativa (`migracion-administracion`, R18): `tracker_app` no escribe `clientes`, `usuarios`, `usuario_clientes`, `decisiones_rol` ni `vinculos_clerk`, ni lee `password_hash`. Solo ejecuta las funciones `tracker_admin_*` de `0012_administracion.sql`: `SECURITY DEFINER` de `tracker_administracion`, un rol sin LOGIN, sin `BYPASSRLS` y sin tablas propias, con permisos por columna y políticas RLS que exigen un actor `admin` y la escritura encendida. `search_path` fijo y `EXECUTE` retirado de `PUBLIC`.
- [x] Tablas temporales (`migracion-portal-cliente`, R48): los roles de la API no pueden crearlas (`TEMPORARY` retirado a `PUBLIC` en la 0015) y toda función `SECURITY DEFINER` o de guarda busca en `pg_temp` al final. Sin las dos cosas, una tabla temporal `accesos_efectivos` creada con SQL directo cambiaba el rol y los clientes de la sesión. Al restaurar un volcado en otra base hay que volver a retirar el permiso, que es de la base.
- [x] Auditoría administrativa (R15, R16): `bitacora_eventos` tiene cerrado el catálogo de acciones de `cliente` y `usuario`, y rechaza correos, contraseñas, hashes, tokens y enlaces como claves de `antes` y `despues`. Los leen `admin` y `monitorista` (decisión N5 de `pantalla-bitacora`), nunca un rol cliente. Los recibos guardan ids y la huella del envío.
- [ ] Límite de intentos en login (lo da Clerk: bloqueo por intentos y contraseñas filtradas, ver «Configuración de Clerk») y de peticiones en el enlace público.
- [x] Límite de peticiones de la app nueva por IP en el borde (Traefik, `tracker-limite` en `compose.produccion.yml`: media 50/s, ráfaga 100; `migracion-convivencia-lectura` R4)
- [ ] Nada de SQL armado con texto.
- [ ] Toda escritura registra un evento en `bitacora_eventos` (quién, cuándo, antes, después, regla).
- [ ] Enlace público: token de 128 bits o más, vencimiento, revocable, sin IDs internos ni datos del operador por defecto.
- [ ] Secretos solo en variables de entorno de Dokploy; `cargo audit` y `pnpm audit` en CI.
- [x] Cabeceras: CSP estricta, HSTS, X-Content-Type-Options, Referrer-Policy.
  Con `migracion-convivencia-lectura` las pone el binario en toda respuesta
  (R7/R8): CSP con nonce nuevo por respuesta para `index.html`
  (`'strict-dynamic'`, `font-src 'self'`), `default-src 'none'` en el resto,
  y el conjunto R8 (STS, nosniff, Referrer-Policy, X-Frame-Options DENY,
  Permissions-Policy, COOP). El nonce llega a Clerk y a Base UI (R10).
  Inter se sirve del propio origen y admite `font-src 'self'`. Para los estilos en línea
  de Base UI se puede pasar el `nonce` de cada respuesta a `CSPProvider` de
  `@base-ui/react/csp-provider` al configurar la política.

### Controles en el CI

Aprobados en `.claude/stack-profile.md` («Herramientas propuestas»). Corren en
el job de PR de `.github/workflows/harness.yml`, antes de `./init.sh`, y
cualquier hallazgo bloquea. Versiones fijadas en el `env:` del workflow
(`docs/conventions.md`, «Variables de entorno»); `api/tests/calidad.rs`
ejecuta cada paso con programas falsos.

| Control | Qué revisa | Configuración |
|---|---|---|
| `cargo-deny` 0.22.3 | Avisos de RustSec (vulnerabilidades, sin mantenimiento, unsound) y versiones retiradas de crates.io: bloquean. Licencias: solo Apache-2.0, BSD-3-Clause, ISC, MIT, Unicode-3.0 y Zlib, las que usan hoy las dependencias. ISC la traen `rustls-webpki`, `untrusted` y `ring` (HTTPS hacia Clerk), aceptada por el humano el 2026-12-15 en `migracion-auth-roles`. Crates duplicados: solo avisan. Orígenes: solo crates.io, ningún git | `api/deny.toml`. En local: `cargo deny --manifest-path api/Cargo.toml --locked check` |
| `gitleaks` 8.30.1 | Secretos en todo el historial de git (`gitleaks git`, con `--redact` para que no queden en el registro del CI): las reglas por defecto más dos propias, la contraseña dentro de una URL de MariaDB/MySQL o PostgreSQL y el DSN de Sentry, que las de defecto no ven | `.gitleaks.toml`. Solo permite las credenciales de desarrollo de `compose.dev.yml` contra la máquina local (`postgres://tracker:tracker@localhost` o `@127.0.0.1`, `mysql://bitacora:bitacora@localhost` y `mysql://root:root@localhost`, la cuenta root de `legacy-db` con la que las pruebas del importador crean sus bases), que están en `.env.example`, `.cargo/config.toml` y las pruebas. Además, cuatro casos de falsos positivos comprobados, cada uno con su regla, su ruta y su patrón exactos (filas «gitleaks» de «Riesgos aceptados»). Binario de la release de GitHub, ejecutado solo si su sha256 es `GITLEAKS_SHA256`. No se usa la acción de gitleaks: pide licencia de pago en organizaciones |
| `zizmor` 1.33.1 | Los workflows y `dependabot.yml` (`.github/`), sin red: acciones sin fijar por SHA, permisos de más, expresiones inyectadas en `run:`, credenciales que quedan en disco, Dependabot sin espera | `pipx run zizmor==… --offline .github/`. Por eso el workflow fija cada acción por SHA con su versión en un comentario, usa `permissions: contents: read`, `persist-credentials: false` en el checkout y ninguna expresión en `run:` (las versiones llegan por `env:`); Dependabot espera 7 días antes de proponer una versión nueva (no las de seguridad) |

Si `gitleaks` encuentra algo: se trata como fuga (se rota la credencial; borrar
el commit no basta). Solo un falso positivo comprobado se permite en un
`.gitleaks.toml` con la ruta y el patrón exactos, con su fila en «Riesgos
aceptados». Una licencia nueva se decide antes de añadirla a `allow` de
`api/deny.toml`.

### Fuera de este repo

Sistemas legacy, mientras convivan:

- cerrar el CORS `*` de la Bitácora;
- confirmar que `api/test.php` del Planificador ya no está expuesto en producción;
- subir PHP 8.2.35 → 8.2.36, y a 8.3 o 8.4 antes del 31-12-2026, cuando 8.2 deja
  de recibir parches de seguridad.

El inventario de los endpoints PHP, con sus marcas y el detalle de cada uno, es
[[api-legacy]] (`docs/api-legacy.md`, sección «Resumen de seguridad»). Por marca:

| Marca | Endpoints |
|---|---|
| `sin-sesion` (7) | `GET bitacora:health.php`, `GET bitacora:index.php` y `GET planificador:src/api/sheets.php`, inofensivos; `GET bitacora:src/informe/obtener_informes.php` y `GET bitacora:src/informe/obtener_informe_detalle.php` (Alta, abajo); `GET planificador:src/api/test.php?action=read` y `?action=write` (Baja, abajo) |
| `escala-privilegios` (1) | `POST planificador:src/api/planificador.php?action=write#tipo=usuarios` (Grave, abajo) |
| `diagnostico` (2) | `GET planificador:src/api/test.php?action=read` y `?action=write` |
| `regla-de-oro` (8) | En la Bitácora, `POST bitacora:src/api/viajes.php` con `action` `actualizar_tramo`, `guardar_gps`, `agregar_incidencia` y `eliminar_incidencia`, y `POST bitacora:src/seguimiento/guardar_seguimiento.php`: los alcanza un cliente (`editor`) solo con un token del Planificador, si las dos apps comparten `JWT_SECRET` (por confirmar). En el Planificador, `planificador:src/api/viajes.php` con `action` `guardar_gps`, `agregar_incidencia` y `eliminar_incidencia`, con el token del propio cliente |
| `cors-abierto` (43) | todos los endpoints de la Bitácora salvo `health.php` e `index.php`. El Planificador no manda `*` |

El inventario anota además fallas sin marca propia, en «Otras fallas vistas al
inventariar». Las cuatro Altas, confirmadas por el reviewer contra el código,
pasaron a la tabla de abajo; las Medias y Bajas quedan solo en el inventario.

### Fallas encontradas en el PHP de producción (2026-12-14)

Las encontró el `spec_author` de `migracion-inventario-legacy` y las confirmó el
leader leyendo el código. Aquí no se corrigen (`legacy/` es de solo lectura); el
humano avisa a los dueños de los repos el 2026-12-14. La app nueva las evita por
diseño (roles en el servidor, filtro por cliente y RLS) y las pruebas de paridad
no deben copiarlas.

| Gravedad | Dónde | Qué pasa | Arreglo sugerido en legacy |
|---|---|---|---|
| Grave | `legacy/planificador/src/api/planificador.php:741-790` (`action=write`, `tipo=usuarios`) | Basta cualquier sesión del Planificador (también `lector` o un cliente). El rol sale del propio input y el `ON DUPLICATE KEY UPDATE` sobrescribe `role` y `activo`: cualquiera puede subirse a admin, crear usuarios con la contraseña que quiera o desactivar a otros, admins incluidos. Las contraseñas existentes no se pisan | Exigir rol `admin` en `handle_write_usuarios` (o en `handle_write` para ese tipo) y no aceptar `role` del input salvo para admin |
| Alta | `legacy/bitacora/src/informe/obtener_informes.php:62-77` y `obtener_informe_detalle.php:34-50` | `informes_get_auth_user($conn, false)` deja pasar peticiones sin token, y el filtro por cliente solo se aplica si hay token: sin sesión devuelve los informes guardados de todos los clientes | Llamar con `$required = true` (401 sin token) |
| Alta | `legacy/planificador/src/api/planificador.php:1071` (`action=write`, `tipo=logistica` y `tipo=directorio_monitoreo`) | `handle_write` no mira el rol: un `lector` escribe despachos, unidades y contactos, y con 0 o 2+ clientes el cliente sale de la fila y se crea si no existe | Exigir rol de escritura en `handle_write` y cotejar el cliente con `usuario_clientes` |
| Alta (por confirmar en producción) | raíz web del Planificador (`legacy/planificador/dockerfile:33`, `.htaccess:2`, `src/config.php:41`) | El servidor publica todo el repo y `.htaccess` no niega `logs/` (donde PHP escribe su log), los archivos de entorno ni `credentials/` | Comprobar en producción si responden esas rutas; negarlas en `.htaccess` o sacar el repo del directorio público |
| Alta (si comparten `JWT_SECRET`) | `legacy/bitacora/src/seguimiento/guardar_seguimiento.php:74` y `:446` | Un `editor` sobrescribe el seguimiento de otro cliente: no se coteja folio, unidad y fecha, y el upsert pisa la fila ajena y borra sus incidencias | Exigir rol de monitoreo y cotejar el despacho con los clientes del usuario |
| Alta | `legacy/bitacora/src/informe/guardar_informe.php:31` y `src/index.html:17845` | XSS almacenado: el `titulo` del informe se guarda tal cual y la lista lo pinta con `innerHTML`; un usuario de un cliente ejecuta script en la sesión del admin que la abre | Escapar al pintar (`textContent`) y validar el título al guardar |
| Baja | `legacy/planificador/src/api/test.php` | Responde sin sesión con el entorno, si hay clave API y credenciales configuradas, la longitud del ID de la hoja y los orígenes permitidos (no las claves) | Borrarlo de producción (ya se quitó en la rama `dev`) |

## Configuración de Clerk

La aplica el humano en el panel de Clerk (`migracion-auth-roles`, pregunta 5),
primero en la instancia de desarrollo; la de producción llega con
`migracion-convivencia-lectura`. Plan **Pro** (respuesta 1). Clerk solo
autentica: el rol y los clientes viven en PostgreSQL y nunca se guardan en
Clerk (ni en sus metadatos).

| Ajuste | Valor | Por qué |
| --- | --- | --- |
| Registro (*Restrictions → Sign-up mode*) | **Restricted**: nadie crea su cuenta desde el inicio de sesión | las cuentas salen de `usuarios` con `tracker-api clerk` |
| Identificador y factor (*User & authentication*) | **correo + contraseña**; sin teléfono, usuario, códigos por correo ni proveedores sociales | los usuarios entran con la contraseña de siempre (su bcrypt importado) |
| Doble factor (*Multi-factor*) | activo, con **app de autenticación (TOTP)** y códigos de respaldo | la API exige segundo factor a `admin` y `monitorista` (R11); la web los manda a activarlo (R31) |
| Contraseñas filtradas (*Attack protection*) | **rechazar** contraseñas filtradas; dejar el bloqueo por intentos fallidos | reemplaza al límite de intentos propio del login |
| Device Trust (*Attack protection → Client Trust*) | **activo**: un código por correo al entrar desde un navegador nuevo | pide que los correos de producción sean buzones reales |
| Sesión (*Sessions*) | duración máxima **12 h**; el token de sesión, en sus 60 s por omisión | respuesta 1 |
| Rutas (*Paths*) | inicio de sesión de la aplicación en `/entrar` | la web monta `<SignIn />` ahí |
| Orígenes | `http://localhost:5173` en desarrollo (y el dominio real en producción) | deben coincidir con `CLERK_AUTHORIZED_PARTIES` (el `azp` del token) |
| Webhooks y plantillas de JWT | **ninguno** | la API usa el token de sesión normal; la sincronización va de PostgreSQL a Clerk |

Variables que salen del panel (*API keys*): `CLERK_ISSUER` (Frontend API URL,
no es secreta) para la API, `VITE_CLERK_PUBLISHABLE_KEY` (Publishable key, no
es secreta) para la web y `CLERK_SECRET_KEY` (Secret key, **secreta**) solo
para `tracker-api clerk`, en el entorno de quien lo corre: nunca en el chat
ni en el repo.

**Instancia de producción** (`migracion-convivencia-lectura`): es una
instancia separada de la de desarrollo, con la misma tabla de arriba y los
orígenes de producción (`https://<dominio-app>`, que coinciden con
`CLERK_AUTHORIZED_PARTIES`). Sus registros DNS (`clerk.<dominio>` y los de
correo) se crean en el dominio de la app; son un dato pendiente del humano
antes del despliegue (ver `docs/despliegue.md`, «Datos que solo el humano
tiene»). La clave publicable de la instancia de producción se fija al construir
la imagen (`VITE_CLERK_PUBLISHABLE_KEY`, pública por diseño); el `iss` de sus
tokens es su Frontend API URL (`https://clerk.<dominio>`), y su secret key
solo la recibe el servicio `refresco` para sincronizar usuarios.

## Dependencias de legacy/

Decisión del humano (2026-12-11): la auditoría de las dependencias PHP de
`legacy/` (composer) **avisa y no bloquea**.

- **En cada PR** (`./init.sh`, `AUDIT_CMD` en `init.config.sh`) se audita solo
  lo propio, y bloquea: `cargo audit` sobre `api/Cargo.lock` y `pnpm audit`
  sobre el `pnpm-lock.yaml` de la raíz (cubre `web/`). `legacy/` no se audita.
- **Cada lunes** el job `audit` de `.github/workflows/harness.yml` corre esa
  misma auditoría (falla por `api/` o `web/`) y además `scripts/audit-deps`
  sobre `legacy/bitacora` y `legacy/planificador`, que solo deja un aviso en el
  resumen de GitHub.
- Los arreglos van en los repos originales (TrackerMex/Bitacora y
  AlexisSM377/planificador-flotas): aquí `legacy/` es de solo lectura.
- Estado conocido (revisión 1 de `migracion-preparacion`, consulta a OSV del
  2026-12-11): `legacy/planificador/composer.lock` tiene 19 avisos, 3 HIGH
  (`guzzlehttp/guzzle` 7.10.0: GHSA-v5mv-p594-2x33; `phpseclib/phpseclib`
  3.0.48: GHSA-3qpq-r242-jqj7 y GHSA-94g3-g5v7-q4jg).

## Riesgos aceptados

Solo los acepta un humano, siempre con fecha de revisión. `./init.sh` avisa
cuando una fecha vence y bloquea la entrega hasta revisarla. Formato de la
fecha: `revisar: AAAA-MM-DD`.

En la primera columna pon **todos** los IDs con los que el auditor muestra el
aviso (`GHSA-…`, `CVE-…`, `PYSEC-…`, `RUSTSEC-…`, `GO-…`). `scripts/audit-deps`
solo deja pasar un fallo si todos los IDs de la salida están en una fila con la
revisión vigente; si falta alguno, lo lista.

`AUDIT_CMD` de tracker llama a `cargo audit` y `pnpm audit` directamente (ver
«Dependencias de legacy/»), así que un riesgo aceptado de `api/` o `web/`
necesita, además de su fila aquí, el ID en la lista de ignorados de su
auditor: `[advisories] ignore` de `.cargo/audit.toml` o
`auditConfig.ignoreGhsas` de `pnpm-workspace.yaml`. Un aviso de RustSec se
ignora en los dos auditores de `api/`: en `.cargo/audit.toml` (cargo audit) y
en `[advisories] ignore` de `api/deny.toml` (cargo-deny), con el motivo.

| Aviso (CVE/GHSA) o área | Paquete o módulo | Motivo | Mitigación aplicada | Aprobado por | Revisión |
|---|---|---|---|---|---|
| Área: token de sesión de Clerk legible desde JavaScript | `web/` (`@clerk/react`), `api/src/clerk/verificador.rs` | Es el modelo de Clerk: la cookie `__session` y `getToken()` no son `HttpOnly`, así que un XSS en la web podría leer el token | Vive 60 s; la credencial larga (`__client`) es `HttpOnly` en el dominio de Clerk; la API no acepta cookies, solo la cabecera; la CSP con la lista de dominios de Clerk llega en `migracion-convivencia-lectura` | humano en el chat (2026-12-15, respuesta 7 de la spec de `migracion-auth-roles`); la fila la escribió el implementer | revisar: 2027-03-14 |
| Área: dependencia de Clerk para entrar | `api/src/clerk/`, `web/src/lib/auth/` | Si Clerk cae, nadie entra a la app nueva: sus sesiones se renuevan contra Clerk | Mientras convive, el PHP es el respaldo (`docs/stack.md` §6.2); el JWKS en caché sigue verificando hasta 24 h (R4); el plan de contingencia del corte se decide en `migracion-corte` | humano en el chat (2026-12-15, respuesta 7 de la spec de `migracion-auth-roles`); la fila la escribió el implementer | revisar: 2027-03-14 |
| Área: usuarios creados por la escalada del Planificador | `tracker-api clerk sincronizar`, `legacy/planificador/src/api/planificador.php` (`action=write`, `tipo=usuarios`) | Cualquier sesión del Planificador puede crear usuarios ligados a cualquier cliente (falla Grave de arriba), y la sincronización los sube a Clerk como a cualquier otro | Lo mismo ya pasa en el PHP; ningún `admin` ni `editor` legacy recibe rol sin decisión humana, y una decisión deja de valer si el rol legacy cambia (R8); se confirma la corrección con los dueños del repo | humano en el chat (2026-12-15, respuesta 7 de la spec de `migracion-auth-roles`); la fila la escribió el implementer | revisar: 2027-03-14 |
| Área: importador, huérfanas de FK `CASCADE` (R10 de `migracion-esquema-produccion`) | `api/src/importador/` | El importador omite, con sus dependientes, las filas del origen huérfanas en una FK `ON DELETE CASCADE` y termina con código 0, como lo habría hecho MariaDB con la FK activa. Un borrado masivo en producción con las FK apagadas acabaría en muchas omisiones sin detener la corrida | Cada omisión sale en el reporte y en `importador_corridas`, sin valores salvo claves primarias; las huérfanas de FK `RESTRICT` siguen dando código 2. Desde `migracion-convivencia-lectura`, el refresco alerta cuando una tabla tiene más filas omitidas (`huerfana_omitida`) que en la corrida correcta anterior (aviso con tabla y conteo, R17): es la señal ante un borrado masivo con FK apagadas | humano en el chat (2026-12-14, respuesta 2 de la spec); la fila la escribió el leader; la alerta la fijó `migracion-convivencia-lectura` (R17) | revisar: 2027-03-14 |
| Área: cuenta de MariaDB de solo lectura en Hostinger (`migracion-convivencia-lectura`, decisión 5) | `refresco`: `LEGACY_DATABASE_URL` contra la MariaDB de producción | La credencial lee datos personales de producción (viajes, operadores, contactos) desde Dokploy, con TLS; si se filtra, expone la base de producción en lectura | Cuenta de solo `SELECT` sobre la base, restringida a la IP de salida de Dokploy, con `ssl-mode=required` o `verify_identity` (fuera del equipo local el refresco no arranca sin TLS); el refresco comprueba `SHOW GRANTS` al arrancar y se niega con cualquier privilegio de escritura (R15). La credencial vive solo en Dokploy (secreta), como hoy la del PHP en Hostinger. Si Hostinger no permite alguna de las tres condiciones, no se despliega hasta decidirlo con el humano | humano en el chat (2026-12-16, recomendación aceptada N61) | revisar: 2027-03-14 |
| Área: gitleaks, dos valores de desarrollo (R30) | `scripts/tracker-local` en `2df1a78` | Los dos pares de usuario y contraseña sintéticos de `compose.dev.yml` se usan con puertos variables de contenedores locales. | La excepción exige las coincidencias exactas de los dos pares y sus variables de destino en ese script. El arranque valida que ambas direcciones sean 127.0.0.1. | Aprobación delegada al leader el 2026-12-16 | revisar: 2027-03-16 |
| Área: gitleaks, regla `credencial-en-url-de-base` (falso positivo) | Las dos plantillas de conexión de `.env.example` en `6a467b6` | El valor es literalmente `<secreto>` y el host `<host-interno>` | Solo se admiten las dos coincidencias exactas con los roles `tracker_api` y `tracker_owner` en esa plantilla. Una contraseña distinta o la misma cadena en otra ruta siguen marcándose | Aprobación delegada al leader el 2026-12-16 | revisar: 2027-03-16 |
| Huella de PHP en pruebas de escritura | Tres fotografías de `api/tests/fixtures/escrituras/bitacora/` contienen el SHA-256 de `informe_auth.php` | Gitleaks interpreta el nombre de archivo como una clave | La excepción exige la regla `generic-api-key`, las tres rutas exactas y el valor SHA-256 comprobado contra el archivo de referencia. Revisar si se actualiza el submódulo. | 2026-12-16, revisión al cambiar el PHP o en el corte |
| Área: gitleaks, regla `generic-api-key` (falso positivo) | `api/tests/fixtures/paridad/…/*.json`: la entrada `bitacora/src/informe/informe_auth.php` de `huellas.php`, en las 57 fotografías de las lecturas que incluyen ese archivo (desde `034da57`) | El valor es la huella sha256 de un archivo de `legacy/`, la misma que publica «Archivos» de `docs/api-legacy.md`. No es un secreto: la regla lo marca porque la clave contiene «auth» y el valor tiene 64 caracteres hex. La clave es la ruta del archivo, y R18 la busca así, así que no se puede renombrar | `.gitleaks.toml` lo permite solo para la regla `generic-api-key`, solo en `^api/tests/fixtures/paridad/.+\.json$` y solo con el texto `informe_auth.php": "` seguido de 64 hex. Comprobado en un repo de prueba: otra clave con «auth», la misma huella fuera de esa carpeta u otra regla siguen marcándose | aprobado por el humano en el chat (aprobación general del 2026-12-14); la fila la escribió el implementer a pedido del leader | revisar: 2027-03-14 |
| Área: gitleaks, regla `credencial-en-url-de-base` (falso positivo) | `api/tests/legacy_grabacion.rs`, prueba de R16 de `migracion-inventario-legacy` (commit `b7e1d5b`) | Dos URL de MariaDB inventadas, con usuario y clave de mentira contra `produccion.example.com`, para comprobar que el script no usa variables de conexión. Siguen en el historial. La versión actual de la prueba va sin clave, así que ya no se marca | `.gitleaks.toml` lo permite solo para esa regla, ese archivo y esa URL exacta (usuario `ajeno`, host `produccion.example.com`). Con otra clave o en otro archivo se sigue marcando | aprobado por el humano en el chat (aprobación general del 2026-12-14); la fila la escribió el implementer a pedido del leader | revisar: 2027-03-14 |
| Área: gitleaks, regla `credencial-en-url-de-base` (falso positivo) | `progress/impl_herramientas-seguridad.md:94` (commit `ca279db`, ya en `main`) | Ejemplo en prosa de lo que la regla detecta: usuario `usuario`, una clave de ejemplo y host `host`. No apunta a ninguna base | `.gitleaks.toml` lo permite solo para esa regla, ese archivo y ese texto exacto. Con otra clave o en otro archivo se sigue marcando | aprobado por el humano en el chat (aprobación general del 2026-12-14); la fila la escribió el implementer a pedido del leader | revisar: 2027-03-14 |
| Área: publicación del repo | `TrackerMex/sistema-viajes-monitoreo` es **público** desde el 2026-12-15. Con él quedan publicados la sección «Fallas encontradas en el PHP de producción», `docs/api-legacy.md` y los informes de `progress/`: dicen con archivo y línea cómo explotar 7 fallas del PHP que sigue en producción, y nombran la cuenta y la base de Hostinger | Mientras el PHP siga en uso, cualquiera puede leer el detalle. El código de `legacy/` ya era público | Cerrar las fallas en producción o retirar el PHP en `migracion-corte` y `migracion-limpieza`; si el equipo lo prefiere, volver privado el repo | aceptado por el humano en el chat el 2026-12-15, cuando se le advirtió que el repo es público y se le ofreció hacerlo privado o subirlo sin el detalle | revisar: 2027-01-15 |

Riesgos cerrados:

- **Variable de sesión `tracker.importando`** (aceptado el 2026-12-14 en
  `migracion-importador`): cerrado el 2026-12-15 por R18 de
  `migracion-auth-roles`. `tocar_updated_at()` (migración `0004`) responde
  `42501` a una sesión cuyo rol no es miembro de `tracker_importador`.

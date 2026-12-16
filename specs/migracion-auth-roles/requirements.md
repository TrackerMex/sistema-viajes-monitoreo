---
feature: "migracion-auth-roles"
status: approved # draft | approved
tags: [harness, spec]
---

# Requisitos — [[migracion-auth-roles]]

> Notación EARS. Cada requisito tiene id único R<n>, inmutable una vez aprobado.
> Ver [[design]] para las decisiones técnicas y [[../../docs/architecture|architecture]]
> para las reglas de arquitectura que la implementación debe respetar.
> Usa el vocabulario y las reglas de [[../../docs/product|product]] (§1 y §6) y
> los estados de [[../../docs/visual-direction|visual-direction]] §6.
> Contexto: la decisión del humano del 2026-12-14 (Clerk solo autentica; rol,
> clientes, regla de oro y RLS siguen en PostgreSQL), `docs/stack.md` §5, §6.1,
> §6.2 y §6.5, [[../../docs/maps/secuencia-login|la secuencia del login]],
> [[../../docs/api-legacy|el inventario del PHP]] (login, sesión y «El rol
> `editor`») y [[../../progress/explore_dump-bitacora-dev|el análisis del volcado]]
> (27 usuarios, todos con bcrypt `2y`: 1 `admin`, 14 `editor`, 12 `lector`).

Esta feature cambia la API (verificación del token, extractor `Usuario` y
guardas), el esquema (roles de PostgreSQL, RLS, vínculos con Clerk y decisiones
de rol), la línea de comandos (`tracker-api accesos` y `tracker-api clerk`) y la
web (inicio de sesión y rutas protegidas por rol). Tiene interfaz: las pantallas
de paso para entrar, sin acceso, sin permiso y doble factor.

Los requisitos marcados **(pregunta N)** dependen de la respuesta del humano a
esa pregunta (al final). Están escritos según la recomendación; si la respuesta
es otra, el leader los ajusta antes de aprobar.

## Términos

- **Clerk:** el servicio que autentica (contraseña, segundo factor, recuperación). No sabe nada del rol ni de los clientes.
- **Instancia:** cada entorno de Clerk (desarrollo o producción). Tiene su propia Frontend API, sus llaves y sus usuarios.
- **Emisor:** la URL de la Frontend API de la instancia, en `CLERK_ISSUER`. Es el `iss` de sus tokens. Su JWKS está en `<emisor>/.well-known/jwks.json`.
- **Token de sesión:** el JWT RS256 de vida corta (60 s) que emite Clerk y que la web pide con `getToken()`.
- **Vínculo:** la fila de `vinculos_clerk` que une un usuario de Clerk (su `sub`, `user_…`) con un `usuarios.id`.
- **Rol legacy:** `usuarios.role` (`admin`, `editor` o `lector`), que el importador copia de MariaDB.
- **Decisión de rol:** la fila de `decisiones_rol` con el rol nuevo que una persona le asignó a un usuario y el rol legacy que tenía en ese momento.
- **Rol efectivo:** el rol nuevo que usa la app (R8): `admin`, `monitorista`, `cliente_editor` o `cliente_lector`.
- **Pendiente de revisión:** un usuario activo sin rol efectivo.
- **Monitoreo:** los roles `admin` y `monitorista`. **Rol cliente:** `cliente_editor` y `cliente_lector`.
- **Clientes del usuario:** los de `usuario_clientes` que están activos (`clientes.activo`), como los lista el login del PHP.
- **Transacción de usuario:** la transacción con que la API consulta la base para una petición con sesión (R15).
- **Escenario:** el de las fotografías de paridad (`api/tests/fixtures/paridad/escenario.sql`).

## Requisitos funcionales

### Verificación del token en la API

- **R1**: WHEN llega `GET /api/v2/auth/yo` con un token válido (R2) de un usuario con rol efectivo THE SYSTEM SHALL responder 200, con `Cache-Control: no-store` y el cuerpo `{ "usuario": { "nombre", "correo", "rol", "clientes": [{ "id", "nombre" }] } }`:
  - `rol` es el rol efectivo;
  - con un rol cliente, `clientes` son los clientes del usuario ordenados por `nombre`;
  - con monitoreo, `clientes` es `[]`: monitoreo no se filtra por cliente.
- **R2**: IF el token de la petición no cumple alguna de estas condiciones THEN THE SYSTEM SHALL responder 401 con `{"error":{"code":"sin_sesion","message":"Tu sesión no es válida o ya venció. Vuelve a iniciar sesión."}}`, el mismo cuerpo en todos los casos, y dejar una traza que nombra el motivo sin el token ni ninguna de sus partes:
  - llega en una sola cabecera `Authorization` con el esquema `Bearer` (sin importar mayúsculas). La cookie `__session` y cualquier otro lugar se ignoran;
  - es un JWS compacto con `alg` `RS256`, ningún otro (tampoco `none` ni `HS256`), y su `kid` está en el JWKS (R3);
  - la firma verifica con la llave de ese `kid`;
  - `exp` es posterior a ahora y `nbf` no es posterior a ahora, con 5 s de tolerancia;
  - `iss` es igual a `CLERK_ISSUER`;
  - `azp`, si viene, es uno de los orígenes de `CLERK_AUTHORIZED_PARTIES`;
  - `sub` y `sid` vienen y no están vacíos;
  - `sts`, si viene, es `active`.

  La prueba cubre al menos estos casos: sin cabecera; esquema `Basic`; el token solo en la cookie `__session`; vencido hace 6 s; `nbf` dentro de 6 s; firmado con otra llave y el mismo `kid`; `kid` desconocido; `alg` `none`; `HS256` con la llave pública como secreto; `iss` de otra instancia; `azp` de otro origen; sin `sub`; `sts` `pending`.
- **R3**: WHILE verifica tokens THE SYSTEM SHALL guardar en memoria las llaves del JWKS de `<CLERK_ISSUER>/.well-known/jwks.json` y pedirlo de nuevo solo en estos casos, con una sola petición en curso a la vez:
  - no tiene llaves, o las que tiene se pidieron hace más de 1 h;
  - llega un token con un `kid` que no tiene. Esto pasa como mucho una vez por minuto, y si la llave aparece, el token se acepta: así, un cambio de llaves de Clerk no deja fuera a nadie.

  Del JWKS usa solo las llaves `RSA` con `kid` y con `use` `sig` y `alg` `RS256` cuando los traen. Con un reloj de prueba:
  - 50 peticiones (20 de ellas simultáneas, con la caché vacía) hacen 1 petición al JWKS, y a los 61 min la siguiente hace otra;
  - 100 tokens con un `kid` desconocido en el mismo minuto hacen como mucho 1 petición más.
- **R4**: IF el JWKS no responde en 3 s, responde con un estado distinto de 200, pesa más de 64 KiB o no se puede leer THEN THE SYSTEM SHALL:
  - seguir verificando con las llaves que ya tiene, si se pidieron hace menos de 24 h, y dejar una traza de aviso;
  - sin llaves de menos de 24 h, responder 503 con `{"error":{"code":"autenticacion_no_disponible","message":"No se pudo comprobar tu sesión. Vuelve a intentarlo en unos minutos."}}` a toda ruta que pide sesión, nunca 401 y sin dejar pasar ninguna petición.

  `GET /api/v2/salud` responde igual que antes (R9 y R10 de `migracion-preparacion`).
- **R5**: IF al arrancar el servidor falta `CLERK_ISSUER` o `CLERK_AUTHORIZED_PARTIES`, o su valor no sirve, THEN THE SYSTEM SHALL no arrancar, con un error que nombra la variable sin repetir su valor, como R11 de `migracion-preparacion`:
  - `CLERK_ISSUER`: una URL `https://` sin ruta, consulta ni fragmento (se quita una `/` final). `http://` solo se acepta con `127.0.0.1`, `[::1]` o `localhost`, para las pruebas;
  - `CLERK_AUTHORIZED_PARTIES`: uno o más orígenes separados por comas, cada uno `esquema://servidor[:puerto]` sin ruta ni `/` final.

  El servidor no lee `CLERK_SECRET_KEY`: para verificar tokens solo hacen falta las llaves públicas.

### Del usuario de Clerk al de PostgreSQL

- **R6**: WHEN el token es válido THE SYSTEM SHALL buscar el vínculo con `vinculos_clerk.clerk_user_id = sub`. IF no hay vínculo, el usuario vinculado no existe en `usuarios`, está inactivo o no tiene rol efectivo THEN THE SYSTEM SHALL responder 403 con `{"error":{"code":"sin_acceso","message":"Tu cuenta no tiene acceso a Tracker. Pide a un administrador de monitoreo que la revise."}}`, el mismo cuerpo en los cuatro casos.
- **R7**: WHEN el token es válido y el usuario tiene rol efectivo THE SYSTEM SHALL entregar a la ruta el extractor `Usuario { id, rol, clientes }` (`docs/conventions.md`): `id` de `usuarios`, el rol efectivo y los ids de los clientes del usuario (vacío para monitoreo). Una ruta con sesión no lee el usuario ni el rol de otro lugar.
- **R8**: **(pregunta 2)** THE SYSTEM SHALL calcular el rol efectivo de un usuario activo con estas reglas, en orden, y usarlo igual en la API (R6, R7), en RLS (R16) y en `tracker-api accesos` (R9, R10):
  1. si tiene una decisión de rol y su rol legacy de hoy es el mismo que tenía al decidirse, el rol de la decisión;
  2. si no, si su rol legacy es `lector` y tiene al menos un cliente, `cliente_lector` (asignación automática);
  3. si no, ninguno: queda pendiente de revisión, con uno de estos motivos: `admin_legacy`, `editor_legacy`, `lector_sin_clientes` o, si tenía una decisión que dejó de valer porque su rol legacy cambió, `rol_legacy_cambio`.

  Un usuario inactivo no tiene rol efectivo. Ningún `editor` ni `admin` legacy recibe rol sin una decisión.
- **R9**: WHEN se ejecuta `tracker-api accesos lista [--pendientes]` THE SYSTEM SHALL imprimir una fila por usuario, ordenada por `id`, con:
  - `id`, nombre, correo y rol legacy;
  - rol efectivo, o `pendiente`, o `inactivo`;
  - el origen: `automatico`, `decision <fecha> <por>` o el motivo de R8;
  - los nombres de sus clientes.

  Con `--pendientes`, solo los pendientes de revisión. Nunca imprime el hash de la contraseña. Con los argumentos inválidos termina con código 1 y el uso, sin conectarse.
- **R10**: WHEN se ejecuta `tracker-api accesos asignar <usuario_id> <rol> --por <nombre> [--nota <texto>]` THE SYSTEM SHALL guardar la decisión con el rol legacy de hoy del usuario, la hora, `--por` y la nota, reemplazar la anterior si la había, e imprimir el rol efectivo de antes y el de después.
  - IF el rol no es uno de los cuatro, falta `--por`, `--por` pasa de 100 caracteres, la nota pasa de 500 o sobra un argumento THEN THE SYSTEM SHALL terminar con código 1 y el uso, sin conectarse.
  - IF el usuario no existe o está inactivo, o el rol es de cliente y el usuario no tiene clientes, THEN THE SYSTEM SHALL terminar con código 2 y un mensaje que lo diga, sin cambiar la base.
- **R11**: **(pregunta 1)** WHILE el rol efectivo es `admin` o `monitorista` THE SYSTEM SHALL responder 403 con `{"error":{"code":"doble_factor_requerido","message":"Para entrar como monitoreo activa el doble factor en tu cuenta."}}` a toda ruta con sesión, también `GET /api/v2/auth/yo`, si el token no trae `fva` con un segundo valor mayor o igual a 0 (el segundo factor verificado en esa sesión). Un rol cliente no lo necesita.
- **R12**: THE SYSTEM SHALL ofrecer a las rutas tres guardas, que se aplican después de R2, R6 y R11 y responden 403 con `{"error":{"code":"sin_permiso","message":"Tu rol no tiene permiso para esta sección."}}` a un rol que no está en su lista:

  | Guarda | Roles que pasan |
  | --- | --- |
  | monitoreo | `admin`, `monitorista` |
  | administración | `admin` |
  | cliente | `cliente_editor`, `cliente_lector` |

  Con una ruta de prueba por guarda:
  - `cliente_lector` y `cliente_editor` reciben 403 en la de monitoreo y en la de administración;
  - `monitorista` recibe 403 en la de administración y en la de cliente;
  - `admin` recibe 403 en la de cliente;
  - cada rol de la lista recibe 200.

  `GET /api/v2/auth/yo` no lleva guarda: la usa cualquier usuario con rol efectivo.
- **R13**: WHEN se importa el escenario con la fecha ancla (`importar completo`) y se llama `GET /api/v2/auth/yo` con un token vinculado a cada usuario de sus casos THE SYSTEM SHALL responder como dice esta tabla. Las diferencias con el PHP van en una lista explícita de la prueba, cada una con su motivo:

  | Caso | PHP (fotografías) | Rust |
  | --- | --- | --- |
  | `lector-un-cliente` | 200 en los logins | 200, `cliente_lector`, con `nombre` y `clientes` iguales a `user.nombre` y `user.clientes` de `bitacora/src/usuarios/login/POST/lector-un-cliente.json` |
  | `usuario-inactivo` | 403 en los logins | 403 `sin_acceso` |
  | `editor-un-cliente` | 403 en la Bitácora; 200 en el Planificador | 403 `sin_acceso` hasta su decisión (motivo `editor_legacy`) |
  | `lector-sin-clientes` | 200 con `clientes: []` | 403 `sin_acceso` hasta su decisión (motivo `lector_sin_clientes`) |
  | `admin` | 200, con sus clientes | 403 `sin_acceso` hasta su decisión; con la decisión `admin`, 200 con `clientes: []` |

### Aislamiento por cliente con RLS

- **R14**: WHEN se aplican las migraciones THE SYSTEM SHALL tener los roles de PostgreSQL `tracker_app` y `tracker_importador`, sin `LOGIN`, de modo que:
  - `tracker_app` no es superusuario, no tiene `BYPASSRLS` y no es dueño de ninguna tabla;
  - `tracker_app` solo tiene `SELECT`, y solo en las 26 tablas de R16 y en `numeros_emergencia_estado`. En `usuarios` tiene todas las columnas menos `password_hash`. No tiene `INSERT`, `UPDATE`, `DELETE` ni `TRUNCATE` en ninguna tabla;
  - el rol que aplica las migraciones es miembro de los dos;
  - aplicar las migraciones en varias bases del mismo servidor, también en paralelo como hacen las pruebas, no falla porque los roles ya existan.
- **R15**: WHEN la API consulta la base para una petición con sesión THE SYSTEM SHALL hacerlo dentro de una transacción que primero hace `SET LOCAL ROLE tracker_app` y fija `tracker.usuario_id` con el `id` del usuario, local a esa transacción. Al terminarla, en la misma conexión del pool, `current_user` vuelve a ser el rol de la conexión y `tracker.usuario_id` queda vacío.
- **R16**: WHEN se aplican las migraciones THE SYSTEM SHALL tener RLS activado, con políticas para `tracker_app`, en estas 26 tablas, donde una fila es visible así:
  - **monitoreo** ve todas las filas;
  - **un rol cliente**, en las 15 tablas con cliente, ve las filas de sus clientes: `clientes` por `id`; `unidades`, `viajes`, `despachos`, `seguimiento_despacho`, `despacho_origen_destino`, `solicitudes_edicion_tramo`, `tramos_catalogo`, `import_plantillas_excel`, `import_lotes`, `informes_guardados`, `directorio_monitoreo`, `contactos`, `notificaciones` y `operadores` por `cliente_id`. Una fila con `cliente_id` NULL solo la ve monitoreo;
  - **en las 8 tablas hijas**, las filas cuyo padre es visible: `viaje_tramos`, `viaje_incidencias`, `viaje_reaperturas` y `notificacion_viajes` por `viaje_id`; `despacho_lectores` por `despacho_id`; `seguimiento_incidencias` por `seguimiento_id`; `import_lote_errores` por `lote_id`; `notificacion_lecturas` por `notificacion_id`;
  - **en `usuarios`, `usuario_clientes` y `usuario_tabs`**, un rol cliente solo ve las filas propias (por `id` o `usuario_id`);
  - **sin `tracker.usuario_id`**, o con el de un usuario inactivo o sin rol efectivo, ninguna fila.

  Además, una prueba falla si alguna tabla de `public` con columna `cliente_id`, o en la que `tracker_app` tenga algún privilegio, no está en esta lista ni en la de excepciones de la prueba. Hoy la única excepción es `numeros_emergencia_estado`, un catálogo sin cliente.
- **R17**: WHEN un usuario consulta cualquiera de las 26 tablas de R16 dentro de su transacción de usuario, con una consulta sin ningún filtro (`SELECT * FROM <tabla>`, y lo mismo con `count(*)`), THE SYSTEM SHALL devolver solo las filas que R16 le deja ver. Con dos clientes A y B, cada uno con al menos una fila en cada tabla (las que el escenario no trae se insertan en la prueba):
  - un `cliente_lector` de A no ve ni cuenta ninguna fila de B;
  - un usuario de A y de B ve las de los dos;
  - un `monitorista` ve todas;
  - un `cliente_lector` cuyo único cliente está inactivo no ve ninguna.
- **R18**: IF una sesión cuyo rol actual no es miembro de `tracker_importador` fija `tracker.importando = 'si'` y actualiza una fila de una tabla con `tocar_updated_at()` THEN THE SYSTEM SHALL rechazar el `UPDATE` con el error `42501` (`insufficient_privilege`), sin cambiar la fila. La prueba lo hace con `tracker_app` y con un rol de prueba que sí tiene `UPDATE`.
  - WHILE el rol actual es miembro de `tracker_importador`, como el del importador, la variable conserva el `updated_at` como hoy (R11 de `migracion-importador`).
  - `importar completo` e `importar incremental` siguen terminando con código 0 y con las huellas cuadradas, con RLS activado.

  Esto cierra el riesgo aceptado de `tracker.importando` de `docs/security.md`.

### Importación y sincronización de usuarios a Clerk

- **R19**: WHEN se ejecuta `tracker-api clerk importar --usuario <id> [--simular]` con un usuario activo de `usuarios` sin vínculo THE SYSTEM SHALL:
  - buscarlo en Clerk por `external_id` igual a su `id` y, si ya existe, guardar el vínculo sin crear otro usuario (resultado `vinculado`);
  - si no existe, crearlo en Clerk (resultado `creado`) con solo su `id` como `external_id`, su correo como única dirección y su hash como `password_digest` con `password_hasher` `bcrypt` (R21), y guardar el vínculo con el id de Clerk, el correo enviado y la huella del hash;
  - con `--simular`, decir qué haría, sin ninguna llamada que cambie Clerk ni la base.

  Así ese usuario entra con su contraseña de siempre. Lo comprueba la prueba real (entregables).
- **R20**: **(preguntas 1 y 6)** WHEN se ejecuta `tracker-api clerk sincronizar [--simular]` THE SYSTEM SHALL comparar `usuarios` con `vinculos_clerk` y hacer en Clerk, usuario por usuario, solo lo que cambió:

  | Caso | Acción en Clerk | Resultado |
  | --- | --- | --- |
  | Activo sin vínculo | la de R19 | `creado` o `vinculado` |
  | Activo, con su usuario de Clerk baneado | quitar el baneo | `reactivado` |
  | Correo distinto del último enviado | añadir el nuevo como dirección principal y verificada, y borrar la anterior | `correo_actualizado` |
  | Huella del hash distinta de la última enviada | enviar el `password_digest` nuevo | `clave_actualizada` |
  | Inactivo, o vínculo cuyo usuario ya no está en `usuarios`, sin banear | banear | `baneado` |
  | Nada de lo anterior | ninguna | `sin_cambios` |

  - Después de cada usuario terminado, actualiza su vínculo.
  - Imprime una línea por usuario con su `id`, su id de Clerk y sus resultados, y al final los conteos por resultado.
  - IF `vinculos_clerk` está vacía THEN THE SYSTEM SHALL terminar con código 1 sin llamar a Clerk, con el mensaje «Primero importa y prueba un usuario con `tracker-api clerk importar --usuario <id>`».
  - Ni el rol, ni los clientes, ni el nombre, ni metadatos viajan a Clerk.
- **R21**: WHEN prepara un `password_digest` THE SYSTEM SHALL aceptar solo un hash bcrypt con prefijo `$2y$`, `$2a$` o `$2b$`, coste de `04` a `15` y 53 caracteres de sal y hash del alfabeto de bcrypt, y enviar el prefijo `$2y$` como `$2b$`, que es el mismo algoritmo. IF el hash no cumple THEN THE SYSTEM SHALL no llamar a Clerk para ese usuario y marcarlo `error clave_no_importable`.
- **R22**: WHEN se corre `tracker-api clerk sincronizar` dos veces seguidas sin cambios en `usuarios` THE SYSTEM SHALL no hacer en la segunda corrida ninguna llamada que cambie Clerk y reportar a todos `sin_cambios`. Si una corrida se corta después de crear un usuario en Clerk y antes de guardar su vínculo, la siguiente lo encuentra por `external_id` y lo vincula sin crear otro.
- **R23**: THE SYSTEM SHALL no escribir en la salida estándar, en la de error ni en las trazas de `tracker-api clerk …` ningún hash de contraseña, correo, `CLERK_SECRET_KEY` ni cuerpo de una respuesta de Clerk. Un error de Clerk se reporta con su estado HTTP y el `code` de su primer error. Una prueba con un Clerk falso, cuyas respuestas llevan un texto marcador, comprueba esto y que cada petición a Clerk lleva solo los campos de R19 y R20.
- **R24**: IF una llamada a Clerk no sale bien THEN THE SYSTEM SHALL:
  - con 429, esperar lo que diga `Retry-After` (como mucho 30 s) y reintentar, hasta 3 veces;
  - con otro estado, marcar ese usuario `error <estado> <code>` sin cambiar su vínculo, seguir con los demás y terminar con código 2. Un 404 al usar un vínculo que ya existe es `error vinculo_no_encontrado` (posible instancia equivocada), y no crea otro usuario;
  - si Clerk no responde (conexión rechazada o 10 s sin respuesta), detenerse con código 1, con los vínculos de los usuarios ya terminados guardados.

  IF ya hay otra corrida de `tracker-api clerk` en curso contra la misma base THEN THE SYSTEM SHALL terminar de inmediato con código 4, sin llamar a Clerk.
- **R25**: IF falta `DATABASE_URL` o `CLERK_SECRET_KEY`, `CLERK_SECRET_KEY` no empieza con `sk_test_` ni con `sk_live_`, `CLERK_API_URL` no es una URL `https://` (o `http://` de `127.0.0.1`, `[::1]` o `localhost`), o los argumentos de `tracker-api clerk` no son válidos, THEN THE SYSTEM SHALL terminar con código 1 antes de conectarse a nada, con un mensaje que nombra la variable sin repetir su valor o que muestra el uso. `CLERK_API_URL` es opcional; por omisión, `https://api.clerk.com`.

### Web

Los textos de R26 a R34 tutean, según la voz de `docs/product.md` §7 **(supuesto)**.

- **R26**: WHILE no hay una sesión de Clerk THE SYSTEM SHALL llevar cualquier ruta de la web, salvo `/entrar`, a `/entrar?redirect=<ruta pedida>`, que muestra el inicio de sesión de Clerk con la localización `es-MX` y el color `--color-acento` (`#5B41F2`) como principal. Al iniciar sesión vuelve a la ruta pedida **(supuesto)**.
- **R27**: WHEN la web llama a `/api/v2/…` THE SYSTEM SHALL mandar en cada petición `Authorization: Bearer <token>`, con el token de `getToken()` de Clerk. IF la API responde 401 THEN THE SYSTEM SHALL cerrar la sesión de Clerk, vaciar la caché de TanStack Query y llevar a `/entrar` con el aviso «Tu sesión no es válida o ya venció. Vuelve a iniciar sesión.», sin volver a llamar a la API en un ciclo **(supuesto)**.
- **R28**: WHEN un usuario con sesión abre `/` THE SYSTEM SHALL llevarlo a `/inicio` si su rol en `GET /api/v2/auth/yo` es de monitoreo, y a `/mis-viajes` si es de cliente. La web toma el rol solo de esa respuesta, nunca de Clerk.
- **R29**: WHILE un rol cliente abre una ruta de monitoreo (las del layout `_monitoreo`) THE SYSTEM SHALL mostrar, en vez de su contenido y sin pedir sus datos a la API, «Esta sección es solo para el centro de monitoreo.» y el enlace «Ir a Mis viajes». Con monitoreo en una ruta de cliente (layout `_cliente`), muestra «Esta sección es solo para clientes.» y el enlace «Ir a Inicio» **(supuesto)**.
- **R30**: WHEN `GET /api/v2/auth/yo` responde 403 `sin_acceso` THE SYSTEM SHALL mostrar en `/sin-acceso` el título «Tu cuenta no tiene acceso», el texto «Iniciaste sesión, pero tu cuenta todavía no tiene un rol en Tracker. Pide a un administrador de monitoreo que la revise.» y el botón «Cerrar sesión», sin enlaces a otras rutas **(supuesto)**.
- **R31**: **(pregunta 1)** WHEN la API responde 403 `doble_factor_requerido` THE SYSTEM SHALL mostrar en `/doble-factor` el título «Activa el doble factor», el texto «Tu rol ve los viajes de todos los clientes, así que tu cuenta pide un segundo paso al iniciar sesión. Actívalo, cierra sesión y vuelve a entrar.» y dos botones: «Activar doble factor», que abre la sección de seguridad de la cuenta de Clerk, y «Volver a entrar», que cierra la sesión y lleva a `/entrar` **(supuesto)**.
- **R32**: WHILE Clerk carga o `GET /api/v2/auth/yo` no ha respondido THE SYSTEM SHALL reservar el espacio de la pantalla sin saltos de layout ni contenido de una ruta protegida, con `aria-busy="true"` y el texto para lector de pantalla «Cargando tu sesión…».
- **R33**: IF Clerk no carga (falta `VITE_CLERK_PUBLISHABLE_KEY` o su script no responde en 10 s) THEN THE SYSTEM SHALL mostrar «No se pudo conectar con el servicio de inicio de sesión. Vuelve a intentarlo en unos minutos.» con el botón «Reintentar». IF `GET /api/v2/auth/yo` falla por la red o responde 5xx THEN THE SYSTEM SHALL mostrar «No se pudo cargar tu sesión. Revisa tu conexión y vuelve a intentar.» con el botón «Reintentar» **(supuesto)**.
- **R34**: WHEN el usuario elige «Cerrar sesión» THE SYSTEM SHALL cerrar la sesión de Clerk, vaciar la caché de TanStack Query y llevar a `/entrar`; volver atrás con el navegador no muestra datos del usuario anterior. Los layouts de monitoreo y de cliente muestran el nombre del usuario, «Mi cuenta» (la cuenta de Clerk: contraseña y doble factor) y «Cerrar sesión» **(supuesto)**.
- **R35**: WHEN se construye la web THE SYSTEM SHALL dejar llegar al navegador solo `VITE_CLERK_PUBLISHABLE_KEY`, además de las variables propias de Vite (`MODE`, `DEV`, `PROD`, `BASE_URL`, `SSR`):
  - una prueba construye la web con `VITE_CLERK_PUBLISHABLE_KEY=pk_test_<marcador 1>` y `CLERK_SECRET_KEY=sk_test_<marcador 2>` en el entorno, y comprueba que la salida tiene el marcador 1 y no tiene el 2, ni `sk_test_`, `sk_live_` ni `CLERK_SECRET_KEY`;
  - ningún archivo de `web/src` lee otra variable de `import.meta.env`.

## Entregables sin requisito EARS (los revisa el reviewer)

- **Prueba real con un usuario, con permiso del humano** (criterio «se prueba primero con un usuario»):
  - se importa producción a una PostgreSQL desechable, con la cuenta de solo lectura;
  - se corre `tracker-api clerk importar --usuario <id>` contra la instancia de desarrollo de Clerk;
  - ese usuario entra en la web local con su contraseña de siempre. Si es monitoreo, activa también el doble factor (R11, R31).

  A `progress/` van solo ids, resultados y códigos: ni correos ni hashes. Si Clerk rechaza el digest o la contraseña no entra, se detiene la feature y se vuelve a la spec.
- **Configuración de Clerk** documentada en `docs/security.md` («Configuración de Clerk»), la que el humano aplica en el panel (pregunta 5):
  - acceso solo por invitación (`restricted`): nadie crea su cuenta desde el inicio de sesión;
  - correo y contraseña como identificador y factor;
  - doble factor (pregunta 1);
  - rechazo de contraseñas filtradas;
  - Device Trust;
  - duración de la sesión.
- **`docs/security.md`:**
  - las entradas externas nuevas (C8): el token de Clerk, el JWKS, `GET /api/v2/auth/yo`, las respuestas de la Backend API y los comandos `tracker-api accesos` y `tracker-api clerk`. Sale la fila de `POST /api/v2/auth/login`;
  - los controles propios que cambian con Clerk (sesión, CSRF, argon2, límite de intentos);
  - la fila del riesgo de `tracker.importando`, que se cierra (R18);
  - los riesgos nuevos de la pregunta 7.
- **`docs/conventions.md`:** las 5 variables de entorno nuevas (ver [[design]]) y los códigos de error `sin_acceso`, `doble_factor_requerido` y `autenticacion_no_disponible`. **`.env.example`:** las variables sin valores reales.
- **`docs/stack.md` §5:** `@clerk/react` (pregunta 3), `@clerk/localizations` y las dependencias nuevas de `api/` y `web/`, con sus versiones. Si se aprueba, `ISC` en `api/deny.toml` (pregunta 4).
- **`docs/architecture.md`:**
  - el módulo `api/src/clerk/`;
  - las rutas web `entrar`, `sin-acceso` y `doble-factor` (en lugar de `login.tsx`);
  - `web/src/lib/auth/`.
- **`docs/PLAN.md`, Fase 1:** la descripción pasa a Clerk (sin `POST /api/v2/auth/login`, cookie propia, CSRF ni `password_hash_v2`).
- **`docs/maps/secuencia-login.md`:**
  - el token viaja en la cabecera;
  - el vínculo está en `vinculos_clerk`;
  - el 403 por doble factor.
- **`docs/api-legacy.md`:** una nota en el login y la sesión de las dos apps: no se portan, Clerk los reemplaza, y el 400 de `session.php` ante un token vencido pasa a 401. La columna Feature no cambia.
- **`db/migrations/README.md`:** la sección `0004`.
- **`AGENTS.md` §9.2 y §9.4:**
  - la fila de Seguridad con Clerk;
  - los comandos `tracker-api accesos lista|asignar` y `tracker-api clerk importar|sincronizar`;
  - que `cargo run` necesita `CLERK_ISSUER` y `CLERK_AUTHORIZED_PARTIES`.
- **Pruebas aprobadas cuya expectativa cambia:** cada una con su motivo en `progress/impl_migracion-auth-roles.md`. La lista de partida está en [[design]].

## Fuera de alcance

- **La instancia de producción de Clerk,** su dominio (`clerk.<dominio>`), las claves en Dokploy, la CSP con los dominios de Clerk y el job que corre `importar incremental` y `clerk sincronizar` cada pocos minutos: van en `migracion-convivencia-lectura`, con el despliegue. Aquí solo se usa la instancia de desarrollo.
- **Importar a Clerk todos los usuarios de producción:** se hace en `migracion-convivencia-lectura`, contra la instancia de producción. Aquí solo va el usuario de prueba.
- **Administrar usuarios, clientes y roles desde la web** (`migracion-administracion`). Hasta entonces, el rol se decide con `tracker-api accesos asignar`, y los usuarios y sus clientes se crean en el PHP.
- **Escrituras:** los `INSERT`, `UPDATE` y `DELETE` de `tracker_app`, sus políticas RLS de escritura y las columnas que puede escribir cada rol (regla de oro en `domain/roles.rs`) llegan con cada feature que escribe.
- **Llevar a MariaDB lo que cambie en Clerk:** una contraseña cambiada o recuperada en Clerk no llega al PHP.
- **Webhooks de Clerk,** organizaciones, SSO e invitaciones.
- **Registrar las decisiones de rol en `bitacora_eventos`,** que aún no existe: mientras tanto quedan en `decisiones_rol`, con quién y cuándo.
- **Las pestañas por usuario** (`usuario_tabs`): se importan, pero la navegación la decide el rol. `migracion-administracion` decide si se conservan.
- **El diseño final de las pantallas de esta feature:** `sistema-de-diseno` las reviste con sus componentes.
- **La autenticación de SSE** (`motor-reglas`) y el enlace público sin sesión (`enlace-publico-seguimiento`).
- **Después del corte:** la FK de `vinculos_clerk` y `decisiones_rol` hacia `usuarios`, pasar el rol a `usuarios` y retirar `password_hash` (`migracion-corte` y `migracion-limpieza`).
- **Corregir la escalada de privilegios del Planificador** (`legacy/` no se edita; ver la pregunta 7).

## Preguntas para el humano

1. **¿Qué plan de Clerk, y el doble factor es obligatorio para `admin` y `monitorista`?** (R11, R20, R31)
   - En el plan gratuito (Hobby) no hay doble factor, passkeys ni baneo de usuarios, y la sesión dura 7 días fijos. Pro cuesta 25 USD al mes y los trae, con duración de sesión configurable. Fuente: clerk.com/pricing, consultado el 2026-12-14. La decisión de `docs/stack.md` contaba con esas funciones gratis.
   - **Recomiendo Pro, con el doble factor obligatorio para monitoreo:** ve los datos de todos los clientes. Lo hace cumplir la API (R11), y una sesión de 12 horas como máximo.
   - Con Hobby, R11 y R31 se quitan, y una baja en el PHP ya no banea en Clerk: solo la API responde 403 (R6).
2. **¿Qué roles legacy se convierten solos?** (R8)
   - **Recomiendo que solo `lector` con clientes pase solo a `cliente_lector`.** `admin`, `editor` y `lector` sin clientes van a la lista de revisión.
   - Incluyo a `admin` porque el Planificador deja a cualquier sesión cambiar su propio rol (falla Grave de `docs/security.md`): un rol `admin` en MariaDB no prueba nada hasta que lo arreglen.
   - Incluyo a `lector` sin clientes porque podría ser un monitorista.
   - ¿Los monitoristas GEO-01…GEO-06 comparten hoy la cuenta `admin`? Recomiendo una cuenta por persona: el doble factor y la bitácora de eventos lo piden. Se crean en el PHP y les asignas `monitorista` con `tracker-api accesos asignar`.
3. **¿Usamos `@clerk/react` en vez de `@clerk/clerk-react`?** El segundo, que nombra la decisión, está deprecado en npm desde Core 3: «Please use @clerk/react instead». **Recomiendo `@clerk/react` 6.22.1**, que admite React 19.3.
4. **¿Aceptas la licencia ISC en `api/deny.toml`?** La API necesita HTTPS para llamar a Clerk. `rustls` y sus dependencias (`rustls-webpki`, `ring`, `untrusted`) son ISC, una licencia permisiva equivalente a MIT. **Recomiendo aceptarla.** La alternativa es usar el OpenSSL del sistema (`native-tls`), que no la pide, pero añade `libssl` a la compilación y a la imagen.
5. **¿Qué haces tú en Clerk ahora?** Recomiendo:
   - crear la aplicación con su instancia de desarrollo;
   - aplicar la «Configuración de Clerk» de los entregables. Device Trust pide un código por correo al entrar desde un navegador nuevo, así que los 27 correos de producción tienen que ser buzones reales: ¿lo son?;
   - darle al implementer, en su entorno local, `CLERK_ISSUER` (no es secreta), `VITE_CLERK_PUBLISHABLE_KEY` y `CLERK_SECRET_KEY`. Esta última nunca va al chat ni al repo;
   - elegir el usuario de la prueba real.

   La instancia de producción, el dominio y las claves en Dokploy van en `migracion-convivencia-lectura`.
6. **¿Se sincroniza también el cambio de contraseña hecho en el PHP?** (R20) No estaba en tu lista (alta, baja y cambio de correo). **Recomiendo que sí**, para que nadie tenga dos contraseñas. Hasta el corte manda la del PHP. Un cambio hecho en Clerk (recuperación, o el cambio forzado por una contraseña filtrada) no vuelve al PHP.
7. **¿Aceptas los riesgos que propone [[design]] («Riesgos propuestos»), con revisión el 2027-03-14?**
   - el token de sesión de Clerk se puede leer desde JavaScript (vive 60 s);
   - se depende de Clerk para entrar a la app nueva;
   - mientras el Planificador tenga su escalada de privilegios, un usuario creado por esa vía se sincroniza a Clerk como cualquier otro.

   **Recomiendo aceptarlos**, y confirmar con los dueños del Planificador que ya corrigieron la falla Grave.

**Respuestas del humano (2026-12-14/15):**

1. Plan de Clerk: **Pro** (25 USD/mes), con doble factor obligatorio para `admin` y `monitorista` (lo hace cumplir la API) y sesión de 12 h como máximo.
2. Roles legacy: **solo `lector` con clientes pasa solo a `cliente_lector`**; `admin`, `editor` y `lector` sin clientes van a la lista de revisión humana. Los monitoristas tendrán **una cuenta por persona**.
3. `@clerk/react` 6.22.1 en vez de `@clerk/clerk-react` (deprecado): **sí**.
4. Licencia ISC en `api/deny.toml`: **aceptada**.
5. Lo que hace el humano en Clerk: crear la aplicación y su instancia de desarrollo, aplicar la «Configuración de Clerk» de esta spec, dar las variables en su entorno local (la clave secreta nunca va al chat ni al repo) y elegir el usuario de la prueba real. Hasta entonces, todo se prueba con tokens y JWKS locales.
6. Sincronizar también el cambio de contraseña hecho en el PHP hasta el corte: **sí**.
7. Los tres riesgos de `design.md` (token legible desde JavaScript, dependencia de Clerk para entrar, usuarios creados por la escalada del Planificador): **aceptados**, con revisión el 2027-03-14.

## Aprobación

- [x] Aprobado por humano (fecha: 2026-12-15) ← aprobado por el humano en el chat de Claude Code; la casilla la marcó el leader a su pedido

Al aprobar: marca la casilla con la fecha y cambia `status: draft` por `status: approved` en el frontmatter.

## Enmienda del 2026-12-16 (la implementa migracion-convivencia-lectura)

Esta feature está `done` y no se reescribe: lo que sigue cambia su comportamiento cuando se implemente [[../migracion-convivencia-lectura/requirements|migracion-convivencia-lectura]], que lo prueba con sus propios requisitos. Los R de aquí conservan su texto y sus pruebas.

- **Bloqueo de fase y códigos de salida (R19, R20, R24 y R25):** `tracker-api clerk importar` y `tracker-api clerk sincronizar` (con y sin `--simular`), después de validar su configuración y antes de llamar a Clerk o de escribir en PostgreSQL, toman el lado compartido del bloqueo de fase de la 11 en una conexión propia, lo sostienen hasta terminar (incluidos los reintentos de R24) y leen la capacidad de escritura nativa. Salen con **5** si está encendida (código nuevo), con **4** también si hay un cambio de fase en curso, y con **1** también si la fase es desconocida; en los tres casos sin llamar a Clerk. Lo cubre R13 de la 11.
- **Cancelar a la mitad (R20, R22):** cortar `clerk sincronizar` no deshace lo hecho en Clerk ni los vínculos ya guardados; un usuario con la respuesta perdida queda incierto y la corrida siguiente lo resuelve por `external_id` antes de repetir, sin crear otro. Es lo que ya garantiza R22; la 11 lo prueba con SIGTERM en su R18.
- **Identidad del servidor (R14, R15):** en producción el servidor se conecta con un rol de login miembro de `tracker_servicio` (rol nuevo de la 11, sin `LOGIN`), que **no hereda** los permisos de `tracker_app` pero puede pasar a él con `SET LOCAL ROLE` (R15 no cambia). `EXECUTE` de `tracker_acceso_por_clerk` se concede también a `tracker_servicio`, porque el servidor la llama antes de abrir la transacción de usuario. Lo cubre R25 de la 11.
- **Uso periódico:** el refresco de la 11 corre `clerk sincronizar` después de cada importación correcta, y no la llama mientras `vinculos_clerk` esté vacía (así no recibe el código 1 de R20 ni alerta). Lo cubre R16 de la 11.

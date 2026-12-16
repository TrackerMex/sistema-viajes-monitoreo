# Exploración — `migracion-portal-cliente` (15): escrituras del Planificador y paridad

> Solo lectura (2026-12-16). Fuentes: `specs/migracion-portal-cliente/`
> (requirements ya con las decisiones del 2026-12-16; design §§2–10),
> `docs/api-legacy.md` (21 endpoints con la feature en la columna Feature),
> `docs/product.md` §6 («Decisiones del 2026-12-16»), `docs/verification.md`
> («Paridad con PHP»), `scripts/grabar-fixtures[.mjs]`, `compose.fixtures.yml`,
> `api/tests/fixtures/paridad/` y el PHP de `legacy/planificador/src/api/`
> (`viajes.php`, 4320 líneas; `planificador.php`) más
> `legacy/bitacora/src/contactos/`. Sin Docker ni ejecución.

## 1. Mapa de escrituras del Planificador

Convención: «PHP» = handler real. «15» = ruta/ R de la spec. Las diferencias a
propósito están en R46 de la 15 y en `product.md` §6 (2026-12-16).

### 1.1 `viajes.php` (alta y programación de viajes)

| PHP (handler:línea) | Escribe | Valida hoy | Responde | 15 |
|---|---|---|---|---|
| `crear` (`handle_crear` L753; helpers `insertar_tramo` L509, `sincronizar_despachos` L595, `upsert_unidad` L686, `detectar_conflictos` L3232, `rango_ocupacion_desde_tramos` L411, `fecha_fin_desde_tramos` L384) | `viajes` (planificado, `created_by_usuario_id`, `notas` del cuerpo); `viaje_tramos` (solo programados + regreso si `requiere`, `pendiente`); `despachos` vía `sincronizar_despachos` (upsert `ON DUPLICATE KEY` por `legacy_key` = `nombreCliente\|folio\|unidad_id\|fecha_inicio\|numTramo`, `fecha_programada` = `fecha_inicio` **del viaje**, `planificador_creado_at=NOW()`); `tramos_catalogo` (`materializar_...`, `veces_usada=0`); `unidades` si es nueva o al re-seleccionar (`upsert_unidad` fuera de la transacción si `unidad_id=0`, L897) | `assert_can_write` (solo bloquea `lector`; `admin` y `editor` escriben, L311); `cliente_id`, `folio`, `fecha_inicio` requeridos; `fecha_inicio >= hoy` y cada datetime parseable `>= hoy` (solo la fecha, hora de hoy vale, reloj del SO de PHP, no el de MariaDB); ≥1 tramo; `operador_id>0` activo del cliente (copia su nombre); `unidad` activa del cliente o upsert por `economico`; conflicto **solo por unidad** salvo `clientes.permite_viajes_simultaneos`. **No valida:** orden de los 4 horarios, encadenado entre tramos, obligatorios origen/destino/horarios, folio único, empalme por operador, máximo de tramos | 201 `handle_obtener_data` + `traslape_detectado/permitido/conflictos`; 409 `json_err_conflicto` | `POST /viajes` R11–R22 |
| `agregar_tramo` (L1366) | `viaje_tramos` (número = `MAX+1` de **todos**, también papelera/cancelados); `viajes.fecha_fin` si crece; `despachos` (sync de ese tramo); `tramos_catalogo` | `assert_can_write`; viaje existe (404) y cliente accesible; datetimes parseables no pasados. **Sin** chequeo de estado, orden, encadenado, empalme ni máximo | 201 `{tramo}` | `POST /viajes/{id}/tramos` R23–R24 |
| `actualizar_despacho` (L2500) | `despachos` (programados) **y todos los `viaje_tramos`** que coincidan por cliente+unidad+`folio viejo`+`tramo_numero` y viaje no cancelado; `viajes.folio` y `despachos.folio` de **todos** los del mismo cliente+unidad+folio viejo si cambia el folio; `despachos.planificador_editado_at/por/campos_editados` (JSON acumulado) | `assert_can_write`; despacho existe y no en papelera (404); cliente accesible; **ventana hoy**: `DATE(planificador_creado_at \|\| fecha_programada) == date("Y-m-d")` del SO (403 si no); folio nuevo no vacío y no repetido en **mismo cliente+unidad** (409). Sin orden ni empalme | `{despacho, tramos_sincronizados, folio_actualizado}` | `PATCH /viajes/{id}` R25–R27 (por viaje+tramo, resolvedor 13, folio solo si todos corregibles) |
| `actualizar` (L1249) — **retiro** | `viajes` (`folio`, `fecha_inicio/fin`, `estado`, `notas`); si `estado=planificado`, reactiva tramos `completado→pendiente` | `assert_can_write`; `viaje_id`; `estado` en catálogo. Sin folio único ni cliente (solo sesión) | `handle_obtener_data` | Sin ruta (decisión 11, fila 71). Folio → R25; estado/notas → 13 |
| `duplicar` (L3087) — **retiro** | Copia `viajes`+`viaje_tramos` desplazando fechas por Δdías desde `fecha_inicio`; folio + `-COPIA` | `assert_can_write`; `viaje_id` y `nueva_fecha_inicio` requeridos; original existe (404). Sin empalme ni fecha pasada | 201 detalle | Sin ruta (decisión 11, fila 69). Sustituto: UI `R61` (`?duplicar=<id>`, folio vacío, validada como alta) |
| `actualizar_unidad` (L2092) | `unidades` (`placas`, `telefonos`, `equipos`; `operador` texto y/u `operador_id` del catálogo activo; `economico` con chequeo de duplicado) | `assert_can_write`; por `unidad_id` o (`cliente_id`+`economico`); cliente accesible; si viene `operador_id>0` debe ser activo del cliente. **Permite** operador texto libre y quitar operador (texto vacío) sin mirar viajes | fila de la unidad | `PATCH /unidades/{id}` R37 |
| (alta de unidad: no hay endpoint; `upsert_unidad` L686 dentro de `crear`, y `get_or_upsert_unidad` en `write_logistica`) | `unidades` insert o `ON DUPLICATE` (reactiva `activo=1`, pisa placas/operador/teléfonos/equipos/`operador_id`) | dentro de `crear`: `economico` requerido si no hay `unidad_id` | — (efecto de `crear`) | `POST /unidades` R35 (endpoint propio nuevo) |
| `verificar_conflictos` (L3365) | — (lee) | `unidad_id`+`fecha_inicio` requeridos; unidad existe (404) y cliente accesible; ocupación por unidad con `inicio/fin_ocupacion` opcionales; `permite_viajes_simultaneos` apaga `tiene_conflicto` | `{tiene_conflicto, traslape_detectado/permitido, conflictos[], unidad_id, economico, fechas}` | `GET /empalmes` R28 (unidad **+ operador**, rango RFC 3339, marca `estimada`) |
| `buscar_rutas_historial` (L3626) | — (lee; fusiona `tramos_catalogo` activo + tramos agrupados por firma, excluye firmas ocultas) | sesión; `q` y `limit` por GET | `{rutas, total}` | `GET /rutas-frecuentes` R29 |
| `ocultar_ruta_historial` (L3907) | `tramos_catalogo`: por `ruta_id` → `activo=0` (idempotente); por datos → **INSERT nuevo `activo=0` sin `firma_ruta`** (la firma queda vacía y no casa con la ruta al buscarla) | catálogo disponible; `cliente_id` si no hay id | `{id, activo:0}` | `POST /rutas-frecuentes/ocultar` R30 (por **firma**, la crea oculta con su firma) |
| `listar_operadores` (L3991) | — (lee `operadores` activos del cliente) | `cliente_id` requerido (400); sin acceso devuelve `[]` total 0 | `{operadores, total}` | `GET /operadores` R31 (+`version`, timestamps) |
| `crear_operador` (L4034) | `operadores` (`cliente_id`, `nombre`, `telefonos`) | `assert_can_write`; nombre requerido; duplicado **exacto** (sin normalizar) activo → error. Sin chequeo de cliente accesible antes del insert en el fragmento leído | `{operador}` | `POST /operadores` R32 (duplicado normalizado 409) |
| `actualizar_operador` (L4094) | `operadores` (`nombre`, `telefonos`) | activo existe (404); nombre no vacío; duplicado exacto excluyéndose. **No** copia el nombre a `unidades.operador` | `{operador}` | `PATCH /operadores/{id}` R33 (+copia a unidades, eventos y versiones) |
| `eliminar_operador` (L4188) | `operadores.activo=0` (si ya inactivo, ok) | existe (404). **Sin** chequeo de asignación a unidad | `{operador_id, activo:0}` | `DELETE /operadores/{id}` R34 (**409 si está asignado**, decisión 10) |

### 1.2 `planificador.php` y contactos de Bitácora

| PHP (handler:línea) | Escribe | Valida hoy | Responde | 15 |
|---|---|---|---|---|
| `read&tipo=directorio_monitoreo` (`handle_read` L541, rama L625) y B `obtener_directorio_monitoreo.php` (L27) | — (leen `directorio_monitoreo`) | sesión; B exige `cliente_id` o `cliente` (400) y parte teléfonos/correos por `[\n,;\|/]`; P filtra por clientes de sesión (sin clientes ⇒ nada; `admin` ⇒ todo) | B: `{success,data:[{...,departamento=area,prioridad\|\|'Normal',telefonos[],correos[]}]}`; P: filas posicionales | `GET /contactos` R38 (unifica; `cliente` opcional) |
| `write#tipo=directorio_monitoreo` (`handle_write_directorio_monitoreo` L978) | `directorio_monitoreo` upsert por `legacy_key` (`cliente_id\|lower(correos\|\|teléfonos\|\|nombre)`): pisa campos y `activo`; **crea el cliente por nombre** (`get_or_create_cliente`) | sesión (cualquier rol, **incluido lector**: `handle_write` L1071 no exige rol de escritura); con 1 cliente fuerza ese cliente; fila sin cliente/nombre se salta en silencio | `{ok, count}` | `POST`/`PATCH /contactos` R39 (por `id`, solo `cliente_editor`, cliente debe existir y ser visible) |
| `delete_contact` (`handle_delete_contact` L1104) | `directorio_monitoreo.activo=0` | POST; sesión; `lector` 403; sin clientes 403 si no admin; cliente propio si no admin; 404 si no borra 1 fila | `{ok, id}` | `DELETE /contactos/{id}` R40 |
| `write#tipo=logistica` (`handle_write_logistica` L822) — **retiro** | **Solo `despachos`** (upsert por `legacy_key`, `source_system=planificador`, `planificador_creado_at=NOW()`), `clientes` (crea por nombre), `unidades` (upsert), `despacho_lectores` (`INSERT IGNORE` por correo). **No crea `viajes` ni `viaje_tramos`** | sesión (cualquier rol); filas posicionales de 18 columnas; salta filas sin económico/operador/cliente; tramo numerado por conteo en memoria por (cliente,folio,unidad,fecha) | `{ok, count}` | Sin ruta (decisión 11, fila 52). El alta de viaje crea sus despachos (R20) |
| `read&tipo=clientes` (L553) — **retiro** | — | sesión; clientes activos de la sesión; **sin clientes asignados devuelve todos los clientes activos** (fuga) | `{ok, data:[{id,nombre}]}` | Sin ruta (fila 47). Sustituto: `GET /api/v2/auth/yo` |
| `read&tipo=logistica` (L668) — **retiro** | — (lee `despachos`) | sesión; filtro por clientes solo si tiene asignados (`admin`/sin clientes ⇒ todos) | filas posicionales | Sin ruta (fila 50). Sustitutos: `GET /api/v2/despachos` y `/viajes` (5) |
| B `obtener_numeros_emergencia.php` (L1) | — (lee `numeros_emergencia_estado`; si la tabla no existe responde éxito vacío) | sesión Bitácora (`informes_get_auth_user`); normaliza mayúsculas y quita espacios del teléfono | `{success, data:[{estado,municipio,tel}], count}` | `GET /numeros-emergencia` R41 (+guarda monitoreo: clientes 403, decisión 9) |

### 1.3 Cobertura R ↔ endpoint y huecos

- **Los 21 endpoints del inventario quedan cubiertos o retirados** (tabla `Rutas`
  del design de la 15): 16 con ruta nueva, 5 con retiro (decisión 11, filas 47,
  50, 52, 69, 71 de la matriz de la 17). Sin R huérfano y sin endpoint sin R,
  salvo estos matices:
  - **R sin endpoint PHP propio:** `POST /unidades` (R35; el alta vivía dentro
    de `crear`/`write logistica`); el empalme **por operador** de R17/R28 (el PHP
    solo mira la unidad); `GET /viajes/{id}` con `dia_captura` (R43) y
    `GET /unidades` con `operador_id`/`version` (R36) son ampliaciones de la 5.
  - **Endpoint sin R propio (correcto, retiro):** `read clientes`,
    `read logistica`, `write logistica`, `duplicar` (sustituto UI R61),
    `actualizar` (sustitutos R25 y 13).
  - **Fuera de la 15 (otros dueños):** `crear_solicitud_edicion` y
    `listar_solicitudes_edicion` (13), `actualizar_tramo`/`completar_tramo`/
    `guardar_gps`/incidencias/eliminaciones en `viajes.php` (13), `unidades`
    lectura (5), `listar`/`obtener` (5), `login` (4).

### 1.4 Lo que la 15 cambia a propósito (decisiones 2026-12-16 y R46)

Todo lo siguiente **ya no es paridad**, es corrección (la prueba espera la
respuesta nueva, R46): solo escribe `cliente_editor` (el PHP dejaba a `admin` y
en `write` también al `lector`); 404 único en vez de 403 ajeno y, en lecturas
por cliente, lista vacía en vez del 403/fuga sin filtro; obligatorios y orden
estricto de horarios (R12–R13), tramos encadenados (R14), regreso posterior a la
descarga (R15) y fecha mínima solo en altas/cambios (R16); empalme por unidad
**y** operador sin excepción `permite_viajes_simultaneos` (R17); folio único
por cliente normalizado (R19; el PHP de `crear` ni lo revisaba y el de
`actualizar_despacho` solo por cliente+unidad); `fecha_inicio` derivada de la
primera salida y `fecha_programada` del despacho = salida del **tramo** (R20,
R22; el PHP usa la del viaje y un upsert que pisa el despacho existente); la
corrección se resuelve por vínculo único y día de captura, no por folio en
abanico (R25–R27); alta de unidad explícita sin upsert silencioso al crear
(R35) pero reactivar una dada de baja como el PHP; renombrar operador copia el
texto a sus unidades (R33); baja de operador asignado 409 (R34); quitar el
operador a una unidad con viajes activos 409 (R37); rutas frecuentes sin
tramos en papelera, sin reactivar ocultas y ocultando **con firma** (R29, R30);
contactos por `id` en vez de `legacy_key` y sin crear clientes por nombre
(R39); números de emergencia solo monitoreo también en la API (R41); eventos
en `bitacora_eventos`, recibos y versiones (R7–R9, inexistentes en el PHP).

## 2. Paridad de escrituras: qué falta para grabar

**Sí, `compose.fixtures.yml` ya levanta el Planificador** (`planificador-fixtures`,
127.0.0.1:8084, `legacy/planificador` tal cual con `php.ini-production` copiado al
arrancar, L84–96) junto a la Bitácora (:8083), sobre MariaDB propia `tmpfs`
(`legacy-db-fixtures`, sin puerto publicado) con el reloj fijo por
`init_connect=SET timestamp=1797012000` (solo cuentas sin SUPER, como `bitacora`),
el mismo `JWT_SECRET` de desarrollo en ambas apps (el token del login del
Planificador sirve en la Bitácora) y el escenario montado en `/escenario`
(01_schema + 02_seed + planificador.sql + escenario.sql).

Lo que **no** hay hoy, y la 15 necesita (la extensión es de la 13, design §9,
«entrega a 14–17 la grabación compartida con restauración por caso y comparación
de filas finales»):

1. **Tipo `escritura` en `scripts/grabar-fixtures.mjs`.** Hoy `grabar()` solo
   acepta `lectura` (sin restaurar entre casos, con chequeo de que nada cambió)
   y `lectura-con-escritura` (restaura **antes de cada caso**, L522–530);
   cualquier otro tipo lanza «no se graba» (L531–533). Hay que agregar la rama
   de escritura con la misma restauración por caso y sin romper las de lectura.
2. **Volcado de filas, no solo tablas cambiadas.** Hoy `efectos` guarda la
   lista de tablas cuyo `CHECKSUM TABLE` cambió (`sumas()`/`cambiadas()`,
   L315–336), no las filas. Para comparar el estado final hay que volcar, antes
   y después de cada caso, las filas de las 7 tablas de R45 (`viajes`,
   `viaje_tramos`, `despachos`, `tramos_catalogo`, `unidades`, `operadores`,
   `directorio_monitoreo`) ordenadas por clave natural, y guardar el diff
   (insertadas/actualizadas/borradas) en la fotografía.
3. **Casos en `casos.json`.** Hoy hay 35 endpoints, **todos** `lectura` o
   `lectura-con-escritura` (cero escrituras grabadas). El script ya soporta
   `caso.cuerpo` (JSON), método desde el `id`, consulta y `normalizar` por
   rutas (`<normalizado>`), y login en ambas apps (`LOGINS`, L368) con tokens
   reutilizables tras restaurar (JWT sin estado, mismo secreto). Faltan las
   entradas `tipo: escritura` de los endpoints de la 15 con sus casos
   (usuario, cuerpo, consulta) y las rutas a normalizar (p. ej. el `id` nuevo
   devuelto, `created_at`, `planificador_creado_at`).
4. **Relojes.** MariaDB va fijo en la fecha ancla (2026-12-11 12:00 -06:00), pero
   el PHP usa el reloj del **sistema** (`new DateTime("today")`, `date()`):
   `crear`/`agregar_tramo` rechazan fechas pasadas según el día real en que se
   grabe. El design de la 15 (§8) ya lo prevé: casos de escritura con fechas de
   **2030** y reloj de la API fijo en la prueba de Rust. Ojo: la ventana «hoy»
   de `actualizar_despacho` también es del SO PHP, así que para corregir hoy en
   la foto el `planificador_creado_at` del escenario debe ser «hoy» **del día en
   que se graba**, o se fija el TZ del contenedor y se graba el mismo día.
5. **Normalización de filas al comparar** (R45): ids autoincrementales (mapear
   por clave natural: cliente+folio+`tramo_numero`, económico, `legacy_key`),
   marcas de tiempo (`created_at`/`updated_at`/`planificador_creado_at`/
   `planificador_editado_at`: PHP=ahora real, Rust=ancla → marcador o exclusión
   por columna), `legacy_key` del despacho (PHP la compone con el **nombre** del
   cliente y la `fecha_inicio` del viaje; la 15 la deja nula, design §6) y
   `fecha_programada` (PHP=fecha del viaje; 15=salida del tramo) solo coinciden
   en viajes de un día: esos campos van como diferencia intencional (R46),
   no como igualdad.
6. **Lo que no se puede fotografiar** y queda como prueba de integración Rust:
   concurrencia (el script es secuencial), límites que el PHP no tiene (cuerpo
   64 KiB, 20 tramos, obligatorios: el PHP los acepta; se graba el caso y la
   prueba espera la respuesta corregida o solo se prueba en Rust, R46).

## 3. Datos del escenario (`api/tests/fixtures/paridad/escenario.sql`)

Ya existe y cubre buena parte de la 15 sin datos reales (correos `.local`,
fechas relativas a la ancla con `@hoy/@ayer/@manana/@en3`):

- **Clientes:** 1 y 2 activos, 3 inactivo sin usuarios. Usuarios: `admin`,
  `editor-un-cliente` (id 5, cliente 2), `lector-un-cliente` (id 4, cliente 2),
  `lector-sin-clientes`, `usuario-inactivo`.
- **Operadores/unidades:** operador 3 «Alberto Nava Ruiz» (cliente 2) y 4 dado de
  baja; unidad 4 `LB-202` activa con operador 3; unidad 5 `LB-209` **inactiva**
  con el operador dado de baja. Del seed: `TN-101/TN-102` (cliente 1) y
  `LB-201` (cliente 2).
- **Viajes/tramos:** 5 (cliente 2, `LB-201`, hoy **en curso** 08:00–18:00, tramo 1
  con reales/GPS y tramo 2 sin despacho), 6 (cliente 2, `LB-202`, hoy→mañana
  **planificado**, tramo 1 con regreso mañana 06:00, tramo 2 `cancelado`, tramo 3
  en papelera), 7 y 8 en papelera, 9 en 3 días, 10 completado ayer, 11 sobre la
  unidad inactiva. Despachos generados por SELECT desde los tramos (uno por
  tramo salvo el 13, que queda sin despacho: sirve para `sin_despacho`), más
  despachos en papelera. Catálogo (`tramos_catalogo`), `directorio_monitoreo` y
  `numeros_emergencia_estado` también tienen filas.

Lo que la 15 necesita **agregar** (sin datos reales):

- El **empalme por operador entre unidades**: hoy ningún operador activo está en
  dos unidades activas del mismo cliente. Agregar una unidad activa del cliente
  2 con el operador 3 y un viaje activo solapado, para probar que el PHP deja
  pasar (solo mira la unidad) y la 15 responde 409 `empalme` por operador (R17).
- Un par de **tramos que se tocan**: un viaje activo que termina a las 18:00 (el
  viaje 5 sirve) para pedir alta/agregado con salida exactamente a las 18:00
  (no empalma) y a las 17:59 (sí, 409/R14).
- Un despacho con **`planificador_creado_at` de ayer** (ventana cerrada,
  `fuera_de_ventana`) y uno de **hoy** con vínculo único (corrección directa);
  los actuales nacen con `NOW()` del escenario (ancla), que sirve para «hoy»
  solo si las fechas de los casos se anclan igual (ver §2.4).
- Una **unidad activa sin operador** con un viaje activo (excepción heredada de
  R37/17) y, si se quiere probar R34, basta la unidad 4 con el operador 3.
- Casos de **20 y 21 tramos** no necesitan filas nuevas: van en el `cuerpo` del
  caso (el límite es del viaje en la petición, design §8).

## 4. Formulario de Planificar: PHP hoy vs. la 15

**Hoy** (`legacy/planificador/src/index.html`, 7744 líneas): `masterForm`
(L1935) con Fecha Inicio (`fecha_registro`, date), Folio (texto libre),
Económico (texto con `datalist`, no select de unidad), Placas (texto), Operador
(`select` del catálogo), Cliente (texto/select según sesión), teléfonos y
equipos dinámicos, y tarjetas de tramo (`.dispatch-card`): Ruta con buscador
del historial (`buscarRutasHistorial`, L6617/7599), Origen, Lugar de carga,
Destino, Instrucciones, 4 `datetime-local` y casilla «requiere regreso» +
fecha-hora opcional (L6683). El modal de edición de tramo (L2982) repite los
campos con variantes 12 h, mensaje de bloqueo si no es de hoy y motivo de
solicitud. Validación al guardar (`guardarViaje`, L5429): económico+operador,
folio, fecha inicio obligatorios y no pasados, cliente determinable, ≥1 tramo
y ningún datetime con **fecha** pasada; **sin** orden entre horarios ni
obligatorios de origen/destino/horarios. Errores por `showToast`; el conflicto
se consulta antes de enviar (`verificarConflictosViaje`, solo si la unidad ya
existe) y se resuelve en servidor solo por unidad.

**La 15** (R50–R67, design §10): TanStack Form + Zod (los incorpora la 13);
campos con etiqueta visible y error bajo el campo; Cliente solo si tiene varios,
Unidad y Operador como `select` del catálogo del cliente; fecha y hora separadas
(Campo fecha/hora) armando RFC 3339 con el offset de `America/Mexico_City`;
`BuscadorRutaFrecuente` con debounce 300 ms y «Ocultar ruta» por resultado;
resumen + validaciones en vivo (`GET /empalmes` con debounce 400 ms);
`Idempotency-Key` por formulario, `If-Match` al corregir/agregar; modos
crear (¿duplicar=), agregar-tramo y corregir (`?viaje=&modo=`, con la matriz
de corregibilidad por tramo y `dia_captura`); guardar sin enviar con `Dialogo`.

**Reglas de horarios a compartir entre Rust y Zod** (dueño: la 13,
`domain/horarios.rs` + casos en `api/tests/fixtures/programacion/casos.json`;
la 15 las consume, design §3): obligatorios (R12), orden estricto
salida< cita< salida carga< descarga (R13), siguiente tramo > descarga anterior
(R14), regreso solo si se requiere y posterior a la descarga (R15), fecha no
anterior a hoy solo en altas y horarios que cambian (R16), 1–20 tramos y
límites de texto/opcionales a `NULL` (design §2). **No** va en Zod: el empalme
(unidad+operador) es del servidor (`GET /empalmes` orientativo + chequeo bajo
bloqueo al escribir, R10/R17), ni los 409 de vínculo/ventana (R26), que la
pantalla solo anticipa con `dia_captura` (R43/R62).

## 5. Riesgos y propuestas para el implementer

1. **El upsert de unidad del PHP va fuera de la transacción** cuando la unidad es
   nueva (`crear` L897, antes de `begin_transaction` L930): si luego hay
   conflicto responde 409 pero la unidad ya quedó creada. La 15 lo corrige (R46:
   «sin escribir antes la unidad»). La foto de ese caso mostrará la unidad
   creada en MariaDB y ausente en Postgres: registrarlo como diferencia, no
   «arreglar» la foto.
2. **`actualizar_despacho` riega por folio** (todos los viajes del mismo
   cliente+unidad+folio). Al grabar su caso, el volcado mostrará varias filas
   tocadas; la 15 toca solo el despacho vinculado (R25/R27). Mismo tratamiento:
   diferencia intencional con caso dedicado, no igualdad de filas.
3. **La ventana «hoy» se decide con relojes distintos**: PHP (SO del contenedor)
   vs. API (reloj inyectado, ancla en pruebas). Fijar `TZ` del contenedor de
   fixtures a `America/Mexico_City` y documentar que las fotos de corrección
   solo son repetibles grabando el mismo día, o sembrar en el escenario
   `planificador_creado_at` explícitos de hoy/ayer relativos a la ancla y
   aceptar que la foto del PHP discrepe en ese caso (R46).
4. **`write logistica` no crea viajes**: si el implementer compara «crear viaje»
   contra esa ruta, comparará contra la nada. La equivalencia de la 15 es con
   `viajes.php?action=crear`; `write logistica` va a retiro (fila 52) sin foto
   de escritura (solo las lecturas ya grabadas de `read tipo=logistica`).
5. **Respuestas del PHP con envelope y campos extra** (`ok`, `traslape_*`,
   `conflictos` con `ocupacion_*` calculada por SQL con `LEAST/GREATEST` y
   centinelas 9999/1000): el mapeo de `docs/api-v2.md` debe traducirlos o
   declararlos omitidos; en `verificar_conflictos`, el `HAVING ocupacion_inicio
   < fin AND ocupacion_fin > inicio` trata los extremos que **se tocan** como
   no-empalme (estricto), igual que `se_empalman` de la 13: probar el borde
   exacto en ambos lados.
6. **Restaurar por caso puede ser lento** (recrea la base desde 4 SQL en cada
   caso de escritura). Con ~30 casos nuevos aceptable; si duele, volcar un solo
   dump del escenario y restaurarlo con `SOURCE` de ese dump (sin tocar
   `compose.fixtures.yml`, que ya monta todo).
7. **`legacy_key` y `fecha_programada` del despacho nunca van a coincidir**
   fuera de viajes de un día: excluirlas del volcado comparado o mapearlas a
   marcador, y cubrir la igualdad en el caso de un día (design §6, R20/R46).
8. **El token del Planificador vale en ambas apps** (`JWT_SECRET` compartido en
   fixtures): al grabar escrituras como `editor-un-cliente` hay que iniciar
   sesión en la app correcta (`LOGINS.planificador` ya existe en el script);
   no reusar el token de Bitácora para casos del Planificador si se quiere
   probar el 401 cruzado.

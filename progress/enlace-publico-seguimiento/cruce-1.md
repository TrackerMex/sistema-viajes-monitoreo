# Revisión cruzada 1 — Creación del enlace (19, parte 1)

Fecha: 2026-12-16. Alcance: `db/migrations/0016_enlaces.sql`, `api/src/domain/enlaces.rs`,
`api/src/casos/enlaces/`, `api/src/db/enlaces.rs`, `api/src/routes/enlaces.rs`, los cambios a
`casos/papelera.rs`, `routes/envio.rs` y `error.rs`, y `api/tests/enlaces_*.rs`, contra la spec
(`requirements.md` R1–R6, R8 y R19), no contra `informe-1.md`. Solo lectura sobre el árbol: las
sondas corrieron en una copia temporal (`/tmp/opencode/enlace19-cruce/`, con su propio
`CARGO_TARGET_DIR`, `DATABASE_URL=postgres://tracker:tracker@localhost:5437/tracker` y
`CARGO_BUILD_JOBS=4`) como pruebas observacionales `enlaces_cruce_probe.rs` (11 sondas, todas
corrieron y dejaron el comportamiento impreso). En esa misma copia,
`enlaces_acceso` (22), `enlaces_validacion` (7) y `enlaces_fase` (3) pasaron verdes, así que
lo de abajo no es un artefacto del entorno.

Resumen: no encontré ningún hallazgo alto o medio. Lo que pedían las sondas de permisos,
token, tiempo y simultaneidad se sostiene, con dos divergencias menores entre la API y su
segunda barrera (RLS) y tres detalles de contrato(documentales/de bajo impacto). El punto de
fase merece una decisión consciente antes del corte (se anota como observación, no como
defecto: cumple la spec).

## Hallazgos

### H1 (baja) — Una vigencia con espacios se acepta, contra la regla literal de R5

- **Dónde:** `api/src/routes/envio.rs:191-195` (el `visit_str` del extractor recorta todo
  string), aplicado en `api/src/routes/enlaces.rs:181-189` antes de `Vigencia::leer`. La regla
  de dominio dice lo contrario: `api/src/domain/enlaces.rs:119` afirma en su propia prueba que
  `" 24h"` no es una vigencia.
- **Reproducción (sonda):** `POST /viajes/5/enlaces` con `{"vigencia": " 24h "}` → **201**;
  igual `"24h "` y `" 7d"`, todas crean el enlace.
- **Requisito:** R5 — «una vigencia distinta de `24h`, `7d` o `30d`» → 400 `datos_invalidos`.
  El recorte es la normalización común de la 13 para todos los campos, así que es consistente
  con el resto de la API; pero la regla de dominio y su prueba quedaron desmentidas por el
  borde. Impacto práctico nulo (acepta una forma casi válida).

### H2 (baja, documental) — Cambiar a una vigencia ya vencida desde la creación da un 400 que R5 no enumera

- **Dónde:** `api/src/db/enlaces.rs:133-134` (`vence_el` se recalcula desde `creado_en` y el
  `WHERE` exige que siga en el futuro) y `api/src/casos/enlaces/actualizar_enlace.rs:33-40`
  (sin fila → 400 `datos_invalidos` sobre `vigencia`).
- **Reproducción (sonda):** crear con `30d`, envejecer 25 días, `PATCH {"vigencia":"24h"}` →
  **400** «Revisa «vigencia»: ese plazo ya pasó desde que se creó el enlace; elige uno más
  largo.». En la misma sonda, `PATCH {"mostrar_mapa":false}` (sin vigencia) → **200** y el
  `GET` posterior muestra el enlace intacto con su vencimiento real.
- **Requisito:** R5 solo enumera el 400 para valores fuera de `{24h, 7d, 30d}` y permisos no
  booleanos; R3 no define este caso. El comportamiento es el correcto en el fondo (no muta
  nada, no mata el enlace, y está probado por `r3_una_vigencia_que_ya_paso_no_mata_el_enlace`),
  pero la spec debería enumerarlo: hoy un lector de R1–R6 no puede deducir ese 400 ni su
  mensaje. Gravedad baja por ser documental.

### H3 (baja) — El token en texto queda en reposo en las filas vencidas sin revocar, y `DELETE` no lo borra

- **Dónde:** `db/migrations/0016_enlaces.sql:25,35` (el token solo se anula junto a
  `revocado_en`) y `api/src/casos/enlaces/revocar_enlace.rs:18-20` con
  `api/src/casos/enlaces/mod.rs:104-123`: `apagar` sí revoca la fila vencida dentro de la
  transacción, pero devuelve «no estaba activo» y `revocar_enlace` responde 404 sin confirmar,
  así que todo se revierte.
- **Reproducción (sonda):** crear `24h`, envejecer 25 h, `DELETE` → **404**; al leer la tabla,
  `token_presente=true`, `revocado_en=NULL`. El token solo desaparece cuando otro alta lo
  reemplaza o la papelera revoca el viaje.
- **Requisito:** R4 («sin enlace activo responde 404») se cumple —un vencido no es activo
  según los Términos— y el token expirado no abre nada (la función exige `vence_el > now()`),
  pero el diseño de la migración promete «al revocar se borra el token» y aquí la fila nunca
  llega a revocarse: el secreto sigue en texto plano en respaldos y volcados hasta el
  reemplazo. Gravedad baja.

### H4 (baja) — Un evento de enlace falsificable por SQL directo: el CHECK acota las claves, no los valores

- **Dónde:** `db/migrations/0016_enlaces.sql:120-131` (`ck_bitacora_eventos_enlace` resta las
  claves permitidas de `antes`/`despues`, sin exigir tipos ni presencia) y la política
  `evento_enlace` (`:135-150`), que valida actor, enlace, viaje y folio, pero no el payload.
- **Reproducción (sonda 2):** en una sesión `tracker_app` de `cliente_editor`, `INSERT` en
  `bitacora_eventos` con `accion='enlace_creado'` y
  `despues='{"mostrar_mapa":"no-es-bool"}'` → **insertado**. Por la API, `db::registrar` siempre
  emite el `para_evento()` tipado, así que esto exige acceso SQL con el rol de la app (error
  de la capa de aplicación o credencial filtrada), no un usuario con sesión.
- **Requisito:** R1/R3/R4 piden registrar el evento sin el token; la forma sí se cumple por la
  API. El hueco es de la segunda barrera: quien tenga la sesión de la app puede ensuciar la
  auditoría de enlaces (y obligar a `pantalla-bitacora` a parsear tipos inesperados).
  Gravedad baja.

### H5 (baja) — La RLS de lectura es más ancha que la API: el editor ve el token con la unidad inactiva

- **Dónde:** `db/migrations/0016_enlaces.sql:76-84` (la política `ver_enlaces` solo exige viaje
  no eliminado y cliente propio) frente a `api/src/db/enlaces.rs:60-83` (`cliente_del_viaje`
  exige además cliente y unidad activos y algún tramo visible, la misma visibilidad que la
  vista pública).
- **Reproducción (sonda 2):** con la unidad 3 inactiva, la sesión de `EDITOR_BAJIO` lee
  `SELECT token FROM enlaces` → 1 fila con token, mientras `GET /viajes/5/enlaces` → **404**.
  La vista pública tampoco abre hasta reactivar la unidad, y al reactivarla el mismo enlace
  vuelve a abrir sin recrearse (ningún requisito lo prohíbe).
- **Requisito:** R6 pide la RLS como «segunda barrera»; aquí la barrera deja pasar (solo a
  quien ya es editor de ese cliente y solo con acceso SQL de la app) un token que la API
  decidió no mostrar. Gravedad baja.

### H6 (informativa) — El reintento idempotente devuelve el estado actual del enlace, no la respuesta original

- **Dónde:** `api/src/casos/enlaces/mod.rs:68-89` (`repetido` relee `activo()` por el
  `enlace_id` del recibo; el comentario de `:4-6` lo declara así).
- **Reproducción (sonda 2):** crear (clave 1) → `PATCH mostrar_operador:true` → reintentar el
  `POST` con la clave 1 → **201 con `mostrar_operador:true`** (mismo token; el envío original
  lo tenía en `false`). Igual el reintento de un `PATCH` tras otro `PATCH` devuelve los
  permisos del segundo.
- **Requisito:** R1 pide «el mismo enlace ya creado sin rotar el token»: el enlace y el token
  son los mismos; lo que cambia es la foto de permisos. Es la decisión comentada en el código,
  pero conviene que conste porque un cliente que reintente tras perder la respuesta puede ver
  valores que no son los de su envío. Gravedad informativa.

## Observación de fase (cumple la spec; decidir antes del corte)

**Desactivar un enlace en solo lectura pide la spec 503 y eso es lo que pasa.** R4: «IF la
capacidad de escritura nativa está apagada THEN responder 503 `solo_lectura`». Se cumple por
tres capas: el extractor `EscrituraNativa` (`api/src/routes/enlaces.rs:304`), la reconfirmación
en la transacción (`api/src/casos/enlaces/revocar_enlace.rs:14`) y la RLS (`encendida` en
`db/migrations/0016_enlaces.sql:106,114`), y está probado en `enlaces_fase.rs` (DELETE → 503,
mientras `GET` y la vista pública siguen en 200). La consecuencia a tener presente: durante la
pausa del corte **no hay forma por API de cortar un enlace ya compartido** —si hay que revocar
uno de emergencia se hace por SQL del operador de base o se espera a reactivar la escritura—.
Es lo que la spec manda; lo anoto porque es el tipo de cosa que se descubre tarde.

## Verificado correcto (con sonda o prueba existente)

- **Permisos por la API.** `cliente_lector` → 403 en las cuatro rutas; sin sesión → 401;
  monitoreo sin segundo factor → 403 `doble_factor_requerido` en las cuatro (prueba existente
  `r6_un_lector_recibe_403_y_sin_sesion_401`); editor de otro cliente → 404 idéntico al de un
  viaje inexistente y sin filtrar el token ajeno (existente); viaje en papelera → 404 en las
  cuatro rutas para editor y monitoreo (existente, `r19_...`). La guarda `QuienComparte`
  (`routes/enlaces.rs:57-68`) exige monitoreo o `cliente_editor` antes que la fase, y la fase
  va antes que el cuerpo (existente en `enlaces_fase.rs`).
- **Permisos por SQL directo.** La RLS aísla por cliente en `SELECT`/`INSERT`/`UPDATE` sin
  filtros en la consulta (existente `r6_rls_aisla_a_los_clientes_con_sql_directo`); ningún rol
  de la API lee `token_hash` (sin privilegio `SELECT` de columna: `UPDATE token_hash` → 42501,
  sonda 2); `tracker_servicio` no puede `SELECT` de `enlaces` (42501) y solo ejecuta la función
  pública; `tracker_app` e `tracker_importador` no pueden ejecutarla (existente
  `r6_ningun_rol_de_la_api_lee_la_huella`). Insertar en un viaje en papelera como editor →
  42501 (sonda 1); extender `vence_el` por SQL directo topa con el CHECK a las 720 h (42501→
  23514 a las 721 h, sonda 1), el mismo techo que la API.
- **Token.** Sale de `ring::rand::SystemRandom` (CSPRNG del sistema operativo), 32 bytes en
  base64url sin relleno (`domain/enlaces.rs:82-86`); `Debug` redactado y `Enlace` sin `Debug`.
  En reposo vive solo en su columna mientras está activo y se busca por `sha256` hex con
  índice único; el recibo de idempotencia guarda únicamente `enlace_id`
  (`casos/enlaces/mod.rs:92`), los eventos solo permisos y vencimiento (`para_evento`,
  `db/enlaces.rs:36-43`), y la traza capturada y el rastro de ambas tablas no contienen el
  token (prueba existente `r1_el_token_no_sale_en_eventos_recibos_trazas_ni_errores`).
- **Tiempo.** Un solo reloj: el `now()` de PostgreSQL en `insertar`, `activo`, `actualizar`
  y `tracker_enlace_publico`; ningún caso de uso usa la hora del servidor de la API. Cambiar
  un permiso de un enlace casi vencido conserva su `vence_el` (sonda 1: 200 con la fecha
  original) y acortar la vigencia a un plazo ya pasado no muta nada (H2).
- **Simultaneidad.** El bloqueo asesor `viaje:{id}` serializa altas, cambios, bajas y la
  papelera (que toma la misma clave en su fase 2, `db/programacion.rs:320`), sin inversión de
  orden: dos altas a la vez dejan un solo enlace (existente); crear contra revocar en
  paralelo → 201 + 204, cero sin revocar, sin 500 (sonda 1); crear contra papelera real por
  API → el alta entra y la papelera lo revoca en su transacción, final: viaje en papelera y
  cero enlaces vivos, sin deadlock (sonda 1); el alta que espera a la papelera vuelve a mirar
  el viaje y no deja enlace vivo (existente). Papelera por tramo no revoca salvo que el tramo
  sea el último (existente) y restaurar nunca revive el enlace (R19, existente).
- **Fase de solo lectura.** `POST`/`PATCH`/`DELETE` → 503 `solo_lectura` (incluido el reintento
  de un envío ya hecho: no se recupera nada), `GET` y la vista pública siguen en 200, y la RLS
  también bloquea el SQL directo (existente `enlaces_fase.rs`, las tres pruebas).
- **`SECURITY DEFINER`.** `tracker_enlace_publico` fija
  `search_path = pg_catalog, public, pg_temp` (`0016_enlaces.sql:168`): una tabla temporal
  `viajes` creada en la sesión de `tracker_servicio` **no** sombrea a la de `public` (sonda 1:
  la función devuelve la fila real). `REVOKE ALL ... FROM PUBLIC` y `GRANT EXECUTE` solo a
  `tracker_servicio` (`:222-223`); llamarla directo como `tracker_app` no está permitido
  (existente). La función recorta por permisos dentro de la base y no devuelve ids, placas,
  teléfonos ni operador sin permiso (existente `r7_r8_la_funcion_...`).
- **Idempotencia.** Misma clave y mismo cuerpo normalizado (defaults explícitos =
  omitidos) → 201 con el mismo token (sonda 1); misma clave en otro viaje u operación → 409
  `conflicto` (sonda 1, por la huella con operación de la 13); reintento tras revocar o tras
  pasar por la papelera → 409, nunca recupera el token (existente).

## Decisiones del leader (2026-12-16)

- **H1 y H2:** quedan como están; R5 ya lo dice.
- **H3, H4, H5 y H6:** se aceptan. El token vencido no abre nada, y lo demás exige acceso directo a la base con el rol de la aplicación.
- **Fase:** R4 no cambia. Cómo cortar un enlace durante la pausa del corte queda en `progress/migracion-corte/dudas.md`.

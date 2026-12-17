# Revisión cruzada de la API de mensajes (23) — solo lectura

Fecha: 2026-12-17. Worktree `mensajes-23`. No se editó código ni se corrieron suites: este informe es el único archivo escrito. Alcance: R1–R9 de `specs/mensajes-viaje/requirements.md` y `design.md`, contra `db/migrations/0018_mensajes_viaje.sql`, `api/src/domain/mensajes.rs`, `api/src/casos/mensajes/`, `api/src/db/mensajes*.rs` (y `avisos_operador.rs`), sus rutas y sus pruebas, después de leer `progress/mensajes-viaje/informe-1.md`.

El worktree está en integración (otro agente trabaja aquí). Lo revisado es el árbol de trabajo tal como estaba al leerlo.

## Hallazgos

### 1. Media-baja — Un móvil mexicano en el formato viejo «+52 1 …» arma un enlace `wa.me` de 13 dígitos

- **Dónde:** `api/src/domain/mensajes.rs:44-63` (`telefono_de_whatsapp`): con `+` delante conserva los dígitos tal cual; la prueba `:115` fija `"52 1 477 123 4567" → "5214771234567"`.
- **Cómo se reproduce:** un operador cuya ficha dice `+52 1 477 123 4567` (formato del México móvil anterior al 2019, todavía común en datos heredados) recibe `wa.me/5214771234567`. El «1» hacía de indicador móvil en el esquema 044/045; WhatsApp para México usa 52 + los 10 dígitos. El chat abriría otro número o ninguno.
- **Qué dice la spec:** R6 exige que el enlace abra el chat del operador; el design §32-33 manda «conservar el prefijo internacional existente» y documentarlo en pruebas.
- **Supuesto sin comprobar:** no verifiqué contra WhatsApp que «521…» no resuelva; es cómo se normaliza ahora México (52 + 10). El caso `"1 956 123 4567"` de la misma prueba sí es correcto: es un número de EE. UU.

### 2. Media-baja — Un cuerpo con NUL termina en 500 en vez de 400

- **Dónde:** `api/src/domain/mensajes.rs:15-20` (`texto_valido` solo recorta y cuenta: un `\u{0}` pasa), `api/src/db/mensajes.rs:127-144` (lo liga a una columna `text` de PostgreSQL, que no admite NUL) y `api/src/casos/mensajes/mod.rs:44-51` (`rechazo` solo convierte `42501` y `RowNotFound`; el resto es 500).
- **Cómo se reproduce:** `POST /api/v2/viajes/{id}/mensajes` con `Idempotency-Key` válida y `{"cuerpo":"hola\u0000mundo"}` → `500 error_interno`. La spec (R3) pide `400 datos_invalidos` para un cuerpo inválido.
- **No lo ejecuté:** deduzco el 500 del camino de error (PostgreSQL rechaza el NUL en `text`), no vi el SQLSTATE exacto. La misma entrada afecta el aviso al operador (`mensaje`).

### 3. Baja — Los teléfonos con prefijos mexicanos obsoletos (01, 044, 045) no permiten mandar el aviso

- **Dónde:** `api/src/domain/mensajes.rs:54-56` rechaza todo número que empiece por 0; las pruebas `:131-144` lo fijan (`"044 477 123 4567"` → `None`).
- **Cómo se reproduce:** una unidad u operador con `044 477 123 4567` en su ficha hace que `POST /avisos-operador` responda `400 datos_invalidos` con «captura uno de 10 a 15 dígitos en su ficha o en la de la unidad»; el diálogo no ofrece corregir el teléfono.
- **Qué dice la spec:** R6 pide un número válido de 10 a 15 dígitos. Rechazar el 044 es correcto para `wa.me` (ningún código de país empieza con 0), pero con datos heredados deja al operador sin aviso. Normalizar 044/045/01 + 10 dígitos a 52 + 10 sería una decisión de producto; hoy no está y la spec no la pide.

### 4. Baja — Las pruebas de teléfono fijan el comportamiento actual, no el esperado

- **Dónde:** `api/src/domain/mensajes.rs:104-127`, sobre todo `:115` (`+52 1…` se conserva) y `:116` (`1 956…` se toma como EE. UU.).
- **Por qué importa:** si el hallazgo 1 es un defecto, la prueba lo protege: cualquier corrección tendrá que cambiar una prueba que hoy dice «pasa». Es el punto 6 del encargo. No hay prueba del NUL (hallazgo 2) ni del número con extensión pegada solo con dígitos (`477 123 4567 12`).

### 5. Baja — Con un cuerpo inválido, un viaje invisible responde 400/415 antes que el 404

- **Dónde:** `api/src/routes/mensajes.rs:318-327` y `:345-355`: `envio: EnvioDeAlta` es un extractor de cuerpo y se valida antes de que el manejador llame a `viaje_de(ruta)` y a los casos.
- **Cómo se reproduce:** `POST /api/v2/viajes/999999/mensajes` (viaje inexistente) con cuerpo `{}` → `400 datos_invalidos` en vez del `404 no_encontrado` de R3; con el cuerpo válido sí da 404.
- **Qué dice la spec:** R3 enumera el orden fase → viaje → cuerpo. No filtra nada, es un orden de errores.

## Comprobado sin falla

- **Aislamiento (R2, R7):** `ver_mensajes` compara `cliente_id` con los clientes activos del usuario y con el viaje; las lecturas exigen a la vez fila propia y viaje visible; la campana filtra por `$1` (clientes o nulo para monitoreo) y reusa la misma visibilidad que la conversación. Las consultas de `db/mensajes.rs` (total, recientes, por id) vuelven a filtrar `viaje_id` y `cliente_id` además de la RLS, y la prueba de SQL directo con rol cliente confirma que no ve avisos del operador ni puede insertarlos (`mensajes_avisos.rs:386-431`).
- **Permisos (R3, R6, R8):** la 0018 usa políticas con `tracker_rol_actual()`/`tracker_es_monitoreo()` y el origen sale del rol, no del cuerpo; `tracker_app` no tiene `UPDATE`/`DELETE` en `viaje_mensajes` ni en los avisos; la función de la regla es `SECURITY DEFINER` con `search_path = pg_catalog, public, pg_temp`, `EXECUTE` revocado de `PUBLIC` y solo para `tracker_servicio`. Cada caso vuelve a comprobar el rol dentro de la transacción (`exigir_rol`) y un rol perdido da 403, no 500 (probado en las tres suites).
- **Repeticiones y carreras (R3, R8):** el recibo se reserva antes de bloquear el viaje y se confirma con el cambio; misma clave con otro cuerpo → 409, misma clave y cuerpo → el mismo mensaje sin duplicar, y dos envíos simultáneos dejan uno. Las marcas usan `greatest(...)`, así que no retroceden, y dos marcas simultáneas no se pisan. Un mensaje que llega durante «marcar todas» queda sin leer (correcto).
- **Avisos:** solo monitoreo los lee; el evento lleva `despues` nulo y no guarda teléfono, URL ni texto; la tabla guarda el teléfono solo donde ningún rol cliente llega.
- **Métodos y caché (R1, R4, R5):** `solo(...)` atiende HEAD con 405 y `Allow` correcto antes de la sesión, y toda la ruta lleva `Cache-Control: no-store`.
- **Eventos (R3, R6, R9):** las restricciones de `bitacora_eventos` cierran los campos de mensaje y aviso (sin texto, teléfono ni URL), y el mensaje de una regla solo lo escribe la función con el rol de servicio.

## Lo que no comprobé

- No ejecuté nada: lo anterior sale de leer código y pruebas, salvo lo que el informe-1 ya reportó como corrido y en verde.
- No verifiqué contra WhatsApp la normalización de los números (hallazgo 1).
- El SQLSTATE del NUL (hallazgo 2) es una deducción.
- La interfaz web (R10–R13) no era de este encargo.

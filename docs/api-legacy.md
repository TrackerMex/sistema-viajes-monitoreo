---
tags: [legacy, inventario]
bitacora: e642ebd
planificador: 9589aa6
---

# Inventario de los endpoints PHP legacy

## Cómo leer este inventario

Todo lo que el PHP de `legacy/` atiende por HTTP, a los commits del frontmatter. Lo comprueban `api/tests/legacy_inventario.rs` (archivos, índice, detalle, escrituras, integraciones, marcas y secretos) y `api/tests/legacy_fotografias.rs` (fotografías). Si un PHP cambia en legacy, su huella en «Archivos» deja de coincidir y la prueba nombra el archivo: hay que revisar sus endpoints y regrabar sus fotografías.

**Secciones**

- «Archivos»: cada `.php` de los dos repos (sin `vendor/`), con su sha256 y su clase:
  - `endpoint`: HTTP lo ejecuta y responde; la última columna dice cuántos endpoints tiene;
  - `biblioteca`: solo la incluyen otros archivos;
  - `sin-uso`: nadie la incluye;
  - `consola`: HTTP no la ejecuta, porque la bloquea un `.htaccess` o exige `PHP_SAPI` `cli`.
- «Literales que no son selectores»: comparaciones de `$action`, `$accion` o `$tipo` con un literal que no elige un endpoint.
- «Índice»: una fila por endpoint, con las columnas de abajo.
- «Endpoints»: el detalle de cada endpoint, con su ID como título.
- «Integraciones»: los servicios externos que llaman el PHP o sus páginas.
- «Llamadas del frontend sin endpoint» y «Resumen de seguridad».

**ID de un endpoint:** `MÉTODO app:ruta[?consulta][#cuerpo]`.

- `ruta` es la del archivo desde la raíz de su repo.
- `consulta` es el selector de la URL: `action=<v>`, `tipo=<v>` o los dos, unidos con `&`. `cuerpo` es el del cuerpo JSON: `accion=<v>`, `action=<v>` o `tipo=<v>`.
- El método del ID es el que exige el código. Si acepta cualquiera, el que usa el frontend, y si ningún frontend lo llama, `GET`. La columna Métodos dice lo que el código acepta de verdad.

**Columnas del índice**

| Columna | Valores |
| --- | --- |
| Tipo | `lectura` (no cambia la base) · `lectura-con-escritura` (cambia la base aunque sirva para consultar) · `escritura` |
| Sesión | `requerida` (sin token, rechazo) · `opcional` (sin token responde, con otro alcance) · `ninguna` · `credenciales` (es un login) |
| Roles | los roles legacy (`admin`, `editor`, `lector`) que pasan las comprobaciones de autorización del código, sin contar el filtro por cliente. Con Sesión `ninguna`, los tres; con `credenciales`, los que reciben token |
| Filtro por cliente | `usuario_clientes` (solo los clientes del usuario) · `por-usuario` (solo lo que creó el usuario) · `parcial` (Notas dice cuándo no filtra) · `ninguno` · `no-aplica` (datos sin cliente, o solo `admin`) |
| Marcas | `—`, o una o más de las de abajo |
| Feature | la feature de `feature_list.json` que lo porta, o `retiro-propuesto` (Notas dice por qué) |
| Fotografías | lectura: cuántos casos se grabaron, o `— servicio-externo` o `— pagina-html` si no se graba. Escritura: `—` |

**Marcas**

- `⚠️ duplicada(<ID>)`: la misma operación existe en otro endpoint, por nombre de `action` entre los dos repos o a mano con la razón en Notas.
- `⚠️ sin-filtro-cliente`: lo alcanza un rol de cliente (`editor` o `lector`) y su filtro es `ninguno` o `parcial`.
- `⚠️ regla-de-oro`: un `editor` o un `lector` puede escribir columnas de monitoreo: reales, GPS, `operador_monitoreo` o incidencias.
- `⚠️ sin-sesion`: responde sin token (Sesión `ninguna` u `opcional`).
- `⚠️ cors-abierto`: el archivo, o una biblioteca que incluye directamente, manda `Access-Control-Allow-Origin: *`.
- `⚠️ diagnostico`: expone configuración del servidor (Notas dice cuál).
- `⚠️ escala-privilegios`: un `editor` o un `lector` puede escribir `usuarios`, su `role`, `usuario_clientes` o `usuario_tabs`.

**Campos del detalle**

- **Entrada**: un parámetro por línea, con dónde va, tipo y si es obligatorio u opcional.
- **Lee** y **Escribe**: tablas, con sus columnas entre paréntesis. En Escribe, `tabla.columna` es un `UPDATE`, `+tabla(…)` un `INSERT`, `REPLACE` o upsert, y `-tabla` un `DELETE`. Un `[roles]` al final dice que el código solo deja escribir eso a esos roles.
- **Respuesta**: cada estado con su condición, la envoltura y el orden de cada lista. Una lista «sin orden», o con empates sin desempate, no se puede comparar por posición.
- **Ejemplo**: en una lectura, la ruta de una de sus fotografías. En una escritura, un JSON armado desde el código con la línea que lo produce.
- **Efectos laterales**: `DDL: …`, `servicio externo: …`, `Sentry`, `correo` o `archivo: …`.
- **Lo llama**: las líneas de los `index.html` de legacy que hacen la petición.
- **Notas**: lo que no cabe en lo anterior, como duplicados, brechas y por qué una marca está o no.

**El rol `editor`**

En la Bitácora, `editor` era monitoreo, pero su login y `session.php` lo rechazan (`bitacora/src/usuarios/login.php:248`, `bitacora/src/usuarios/session.php:226`). En el Planificador, `editor` es el cliente que captura.

Los endpoints de la Bitácora que admiten `editor` solo los alcanza un token emitido por el Planificador, y solo si las dos apps comparten `JWT_SECRET`. El humano no sabe si lo comparten (pregunta 1 de la spec). Por eso esos endpoints llevan sus marcas (`regla-de-oro`, `sin-filtro-cliente`) igual que si lo compartieran, y sus Notas dicen que la brecha queda por confirmar. Las fotografías del caso `editor-un-cliente` usan ese token porque `compose.fixtures.yml` da el mismo `JWT_SECRET` a las dos apps.

**Fotografías**

- Las fotografías son las respuestas del PHP a cada caso de `api/tests/fixtures/paridad/casos.json`. Viven en `api/tests/fixtures/paridad/<app>/<ruta sin .php>/<MÉTODO>[_<clave>-<valor>…]/<caso>.json`.
- Se graban sobre el seed de `legacy/bitacora`, más `api/tests/fixtures/importador/planificador.sql` y `api/tests/fixtures/paridad/escenario.sql`, con el reloj de MariaDB fijo en la fecha ancla (2026-12-11 12:00 en `-06:00`).
- Usuarios de los casos:
  - `admin` (`admin@bitacora.local`, del seed);
  - `lector-un-cliente` (`lector.bajio@bitacora.local`);
  - `editor-un-cliente` (`editor.bajio@bitacora.local`, con token del Planificador);
  - `lector-sin-clientes` (`sin.clientes@bitacora.local`).

  Sus claves están en la cabecera de `escenario.sql`.
- `bash scripts/grabar-fixtures` las regraba contra `compose.fixtures.yml`, y `--verificar` regraba aparte y compara. `no-endpoints.json` guarda lo que responde cada archivo que no es endpoint.
- Cada fotografía lleva las huellas del escenario y del PHP con que se grabó. Si cambian, `cargo test --test legacy_fotografias` lo nombra.

## Archivos

| Archivo | sha256 | Clase | Endpoints o motivo |
| --- | --- | --- | --- |
| `bitacora/config/environment.php` | `a41df2c0ee5c8c7b581ef34a34f8304a184360e1591dac2b048f4f2d4daa9826` | `biblioteca` | incluida por `bitacora/config/security.php`, `bitacora/config/sentry.php`, `bitacora/src/api/actualizar_fecha_sheets.php`, `bitacora/src/auth/jwt.php`, `bitacora/src/db/db.php`, `bitacora/src/migracion/migrar_historico.php`, `bitacora/src/migracion/validar_paralelo.php` |
| `bitacora/config/security.php` | `c745ff0c34649bfec640ed19589df669b0545289d1b91af30be99c8688f4dd12` | `sin-uso` | ningún archivo la incluye |
| `bitacora/config/sentry.php` | `95e1fe47162b77d1c68c79623aa1282927ab725ad8f8a21d0616fc50546b967f` | `biblioteca` | incluida por `bitacora/config/environment.php` |
| `bitacora/health.php` | `3432b80884057113a96ee06cb6c017f87c114ebd68d53d0b3bed5ad0ad0b75a7` | `endpoint` | 1 |
| `bitacora/index.php` | `0a552e772325dc915588c8fa7c600232b491171e36e2fe49e769fe058dda983e` | `endpoint` | 1 |
| `bitacora/src/admin/admin_common.php` | `2d71daa86fbe921f8fc4c59adacc5295204dbbd141f8c7bb3faf463a1c0b34cf` | `biblioteca` | incluida por `bitacora/src/admin/cliente_usuario.php`, `bitacora/src/admin/clientes.php`, `bitacora/src/admin/resumen.php`, `bitacora/src/admin/usuarios.php`, `bitacora/src/importaciones/importar_viajes.php` |
| `bitacora/src/admin/cliente_usuario.php` | `2ff39732f99389de98feb268045c5a0e102692b891a1b3077c7a38040e56c679` | `endpoint` | 1 |
| `bitacora/src/admin/clientes.php` | `2ff9aa728844eb3902da5f672f46bcccdf388a94073b3e2c417d8a0a0bcf325f` | `endpoint` | 2 |
| `bitacora/src/admin/resumen.php` | `7a93e38261bc410b9fdf32ad812e6ce3802923efaf588531b9fcc0e27581a167` | `endpoint` | 1 |
| `bitacora/src/admin/usuarios.php` | `0dbdcf19fbb89bc18847c811504aa5d02a9ef7bd4551b09755a2ee111de23456` | `endpoint` | 2 |
| `bitacora/src/api/actualizar_fecha_sheets.php` | `88ddf8614b53a830c1a1b3cd740e0b76a1b396e75bc486439bc1ab2eaa179f26` | `endpoint` | 1 |
| `bitacora/src/api/viajes.php` | `592d6e9a0e6b7f205897bc1e3470fc3f333289fd72009a6cf181861fe1127aaf` | `endpoint` | 9 |
| `bitacora/src/auth/jwt.php` | `29dfd794c944a5a3e86bd10ca0dc75e2f14f853b594e15c66c4caca6d04cf7ee` | `biblioteca` | incluida por `bitacora/src/admin/admin_common.php`, `bitacora/src/api/viajes.php`, `bitacora/src/despachos/cambiar_estado_viaje.php`, `bitacora/src/despachos/obtener_papelera.php`, `bitacora/src/despachos/reabrir_viaje.php`, `bitacora/src/informe/informe_auth.php`, `bitacora/src/usuarios/login.php`, `bitacora/src/usuarios/session.php` |
| `bitacora/src/contactos/obtener_directorio_monitoreo.php` | `3db6cdbbebb2146bcee3e380d6b9b888dd5125e0162688ad257366544d3dd156` | `endpoint` | 1 |
| `bitacora/src/contactos/obtener_numeros_emergencia.php` | `ddda0a2969c3fd215318bf3aa7b7e87dd275388c005a359d3243359ac4133639` | `endpoint` | 1 |
| `bitacora/src/db/db.php` | `68d8e66a968ce940492733f0f120e7e70eae5f995c8872c341fb02cfe44a8e68` | `biblioteca` | incluida por `bitacora/src/admin/admin_common.php`, `bitacora/src/api/actualizar_fecha_sheets.php`, `bitacora/src/api/viajes.php`, `bitacora/src/contactos/obtener_directorio_monitoreo.php`, `bitacora/src/despachos/cambiar_estado_viaje.php`, `bitacora/src/despachos/obtener_despachos.php`, `bitacora/src/despachos/obtener_papelera.php`, `bitacora/src/despachos/obtener_viajes.php`, `bitacora/src/despachos/reabrir_viaje.php`, `bitacora/src/informe/eliminar_informe.php`, `bitacora/src/informe/guardar_informe.php`, `bitacora/src/informe/obtener_informe_detalle.php`, `bitacora/src/informe/obtener_informes.php`, `bitacora/src/migracion/limpiar_clientes_orfanos.php`, `bitacora/src/migracion/limpiar_historico_google_sheets.php`, `bitacora/src/migracion/migrar_historico.php`, `bitacora/src/migracion/validar_paralelo.php`, `bitacora/src/notificaciones/planificaciones.php`, `bitacora/src/origen_destino/actualizar_origen_destino.php`, `bitacora/src/origen_destino/obtener_origen_destino.php`, `bitacora/src/seguimiento/actualizar_fecha_programada.php`, `bitacora/src/seguimiento/guardar_seguimiento.php`, `bitacora/src/seguimiento/obtener_seguimiento.php`, `bitacora/src/usuarios/crear_usuario_cliente.php`, `bitacora/src/usuarios/login.php`, `bitacora/src/usuarios/session.php` |
| `bitacora/src/despachos/cambiar_estado_viaje.php` | `e54bc993416bad1e507336fdc2507c047a13579bc6a9e2b4561f542e437c9e35` | `endpoint` | 1 |
| `bitacora/src/despachos/obtener_despachos.php` | `0f3b2a25db23795537efad06b3c8d91795d6bae11bb84c05648eb732af054446` | `endpoint` | 1 |
| `bitacora/src/despachos/obtener_papelera.php` | `dc4703f1127dbba8f4dc3ec5a03741805af2d0a757cd763c436140a5424452a1` | `endpoint` | 1 |
| `bitacora/src/despachos/obtener_viajes.php` | `8a6d1e33753466be864139eb5905c8e5baacf23d41aba0297fa01e6b25a16103` | `endpoint` | 1 |
| `bitacora/src/despachos/reabrir_viaje.php` | `48358b22d06b052e9caf56e08297325c62a7f290bb5c881809d91bf5a4289572` | `endpoint` | 1 |
| `bitacora/src/importaciones/importar_viajes.php` | `ca3e6cc40ced897901d2480c051b202817520f60e15a72dbef9900f9317dea6e` | `endpoint` | 5 |
| `bitacora/src/informe/eliminar_informe.php` | `3129c4bff0b104fa106e91bf90576051069220df905205b7fd4c1dd6f3593dd8` | `endpoint` | 1 |
| `bitacora/src/informe/guardar_informe.php` | `8c6f29efb83fe3d396ecccc0c67d009d25bd8525c9b0b33720e852902960c3c4` | `endpoint` | 1 |
| `bitacora/src/informe/informe_auth.php` | `d4abbea155cb9706aac40ea11c3be88ca39a47a94935b54847dab7f821757ec4` | `biblioteca` | incluida por `bitacora/src/api/actualizar_fecha_sheets.php`, `bitacora/src/contactos/obtener_directorio_monitoreo.php`, `bitacora/src/contactos/obtener_numeros_emergencia.php`, `bitacora/src/despachos/obtener_despachos.php`, `bitacora/src/despachos/obtener_viajes.php`, `bitacora/src/informe/eliminar_informe.php`, `bitacora/src/informe/guardar_informe.php`, `bitacora/src/informe/obtener_informe_detalle.php`, `bitacora/src/informe/obtener_informes.php`, `bitacora/src/notificaciones/planificaciones.php`, `bitacora/src/origen_destino/actualizar_origen_destino.php`, `bitacora/src/origen_destino/obtener_origen_destino.php`, `bitacora/src/seguimiento/actualizar_fecha_programada.php`, `bitacora/src/seguimiento/guardar_seguimiento.php`, `bitacora/src/seguimiento/obtener_seguimiento.php` |
| `bitacora/src/informe/obtener_informe_detalle.php` | `69e5edab651be58a000a3d5f4f79ff3c175fcdc12e0afc87fefd8dfd404cf8c7` | `endpoint` | 1 |
| `bitacora/src/informe/obtener_informes.php` | `54e0b9389c5a65feb5d16c3393d7e4994558a5aa222923cb70f66d81c03f83ef` | `endpoint` | 1 |
| `bitacora/src/migracion/limpiar_clientes_orfanos.php` | `a74430b8c6353db42c74735735c2be52f579b7f7840aae2c362d17b6c6618530` | `consola` | `bitacora/src/migracion/.htaccess` (`Require all denied`) |
| `bitacora/src/migracion/limpiar_historico_google_sheets.php` | `a9eb039cdda63cbcf995931615b6532d232aa94d96567974ba220770ea9a4fd6` | `consola` | `bitacora/src/migracion/.htaccess` (`Require all denied`) |
| `bitacora/src/migracion/migrar_historico.php` | `f6298201ba7dd11d039db3aff0267222d37120d2b480f4a33d5293c651e83ea2` | `consola` | `bitacora/src/migracion/.htaccess` (`Require all denied`) |
| `bitacora/src/migracion/validar_paralelo.php` | `2fdc8c75fecbf36eb3aba09d45d22bb3741630d30a2c6574559dad7a962f00fe` | `consola` | `bitacora/src/migracion/.htaccess` (`Require all denied`) |
| `bitacora/src/notificaciones/notificaciones_lib.php` | `7c97c53ba0c5459bf4ffe19e295392479197682bc087300588b28db6dfbd781e` | `biblioteca` | incluida por `bitacora/src/notificaciones/planificaciones.php` |
| `bitacora/src/notificaciones/planificaciones.php` | `c51128f9e66d18b76ec3af08fee6c2092ceae99d8b3b948882886141024585db` | `endpoint` | 4 |
| `bitacora/src/origen_destino/actualizar_origen_destino.php` | `95cf79bbc976c1d32e34228ac09032febc5d480b5387c0830874ae24f01e16af` | `endpoint` | 1 |
| `bitacora/src/origen_destino/obtener_origen_destino.php` | `c7932cb3af27271a201c6b915f403a4466e41b1b0c5e97a0bf7c88d2fd41b489` | `endpoint` | 1 |
| `bitacora/src/seguimiento/actualizar_fecha_programada.php` | `bddfcbc942bb1ef3f95fbfdb39c35b8d70caefc83420daa0aabab465b2103531` | `endpoint` | 1 |
| `bitacora/src/seguimiento/guardar_seguimiento.php` | `0e167811ec236ffe017ccaab169b61c01d0dd1957d1aa9fa07d73a971ce4b30b` | `endpoint` | 1 |
| `bitacora/src/seguimiento/obtener_seguimiento.php` | `aa3735565a8b639a4dd3cfcb4afb9386156d30901dbb70111cf950d5af7e47f5` | `endpoint` | 1 |
| `bitacora/src/usuarios/crear_usuario_cliente.php` | `45e619ef1b3be76d5d3fafdef5b3d5565fdeda0d097b82cd90156fad7fac76a4` | `consola` | `PHP_SAPI !== 'cli'` → 404 (`bitacora/src/usuarios/crear_usuario_cliente.php:4`) |
| `bitacora/src/usuarios/login.php` | `205689bb01b08882a4ca9be7adfa1654dfe858447056cd62b688358c19a0b277` | `endpoint` | 1 |
| `bitacora/src/usuarios/session.php` | `f5208ac5dbc2b34649f503937f54f603b6743069511ea8ffd62feee57c07d923` | `endpoint` | 1 |
| `planificador/src/RequestValidator.php` | `e3612cf7fff309d9d4a742be032e7012222a055402bf3fc1b4580f71ecd9b6e4` | `biblioteca` | incluida por `planificador/src/api/planificador.php`, `planificador/src/api/test.php` |
| `planificador/src/api/planificador.php` | `086ee347dad693d4dd174ced41c5efa83673c94665495679db9019c9f7018dc2` | `endpoint` | 9 |
| `planificador/src/api/sheets.php` | `47a4ab9d263863ae3de38ca0b18676dbb16a74da843e556f24165286acb08054` | `endpoint` | 1 |
| `planificador/src/api/test.php` | `ec3145e8afcf3149d615e1c4dfb7c983ab31caa30f0a7f1943a40ed928cb7455` | `endpoint` | 2 |
| `planificador/src/api/viajes.php` | `5328632e06f56e2edc9341f1136c6e23996c4a2dc7106d36368bcac6ed2ce660` | `endpoint` | 27 |
| `planificador/src/config.php` | `7de3204c369917342fb2e595b05f9c6fa1507ecf25bb96bab11dd8d255619e36` | `biblioteca` | incluida por `planificador/src/api/test.php`, `planificador/src/api/viajes.php`, `planificador/src/db.php` |
| `planificador/src/db.php` | `d9bcbb50f871f3c9bde8810e01a8eda0e3c1f9ec9ad6a7147e9d0c5e38d26f9d` | `biblioteca` | incluida por `planificador/src/api/planificador.php`, `planificador/src/api/viajes.php` |

## Literales que no son selectores

| Archivo:línea | Literal | Motivo |
| --- | --- | --- |
| `bitacora/src/seguimiento/guardar_seguimiento.php:486` | `""` | `$tipo` es el tipo de cada incidencia del cuerpo (`incidencias[].tipo`), no un selector: descarta las incidencias sin tipo |
| `planificador/src/api/viajes.php:1829` | `""` | `$tipo` es el tipo de incidencia que llega en el cuerpo JSON de `agregar_incidencia` (un dato, no un selector); se compara con la cadena vacía para exigir que venga. La expresión de la prueba (`[a-z_]+`) no lo detecta: la fila queda por completitud |

## Índice

| ID | Métodos | Tipo | Sesión | Roles | Filtro por cliente | Marcas | Feature | Fotografías |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `GET bitacora:health.php` | cualquiera | lectura | ninguna | admin, editor, lector | no-aplica | ⚠️ sin-sesion | migracion-preparacion | 4 |
| `GET bitacora:index.php` | cualquiera | lectura | ninguna | admin, editor, lector | no-aplica | ⚠️ sin-sesion | migracion-convivencia-lectura | — pagina-html |
| `POST bitacora:src/admin/cliente_usuario.php` | POST | escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-administracion | — |
| `GET bitacora:src/admin/clientes.php` | GET | lectura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-administracion | 4 |
| `POST bitacora:src/admin/clientes.php` | POST | escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-administracion | — |
| `GET bitacora:src/admin/resumen.php` | cualquiera | lectura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-administracion | 4 |
| `GET bitacora:src/admin/usuarios.php` | GET | lectura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-administracion | 4 |
| `POST bitacora:src/admin/usuarios.php` | POST | escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-administracion | — |
| `POST bitacora:src/api/actualizar_fecha_sheets.php` | POST | escritura | requerida | admin, editor | ninguno | ⚠️ sin-filtro-cliente ⚠️ cors-abierto | migracion-corte | — |
| `POST bitacora:src/api/viajes.php?action=contar_solicitudes_edicion` | POST | lectura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-escritura-monitoreo | 4 |
| `POST bitacora:src/api/viajes.php?action=listar_solicitudes_edicion` | POST | lectura | requerida | admin | no-aplica | ⚠️ cors-abierto ⚠️ duplicada(`GET planificador:src/api/viajes.php?action=listar_solicitudes_edicion`) | migracion-escritura-monitoreo | 7 |
| `POST bitacora:src/api/viajes.php?action=aplicar_solicitud_edicion` | POST | escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-escritura-monitoreo | — |
| `POST bitacora:src/api/viajes.php?action=cambiar_estado_solicitud_edicion` | POST | escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-escritura-monitoreo | — |
| `POST bitacora:src/api/viajes.php?action=agregar_incidencia` | POST | escritura | requerida | admin, editor | usuario_clientes | ⚠️ regla-de-oro ⚠️ cors-abierto ⚠️ duplicada(`POST planificador:src/api/viajes.php?action=agregar_incidencia`) | migracion-escritura-monitoreo | — |
| `POST bitacora:src/api/viajes.php?action=eliminar_incidencia` | POST | escritura | requerida | admin, editor | usuario_clientes | ⚠️ regla-de-oro ⚠️ cors-abierto ⚠️ duplicada(`DELETE planificador:src/api/viajes.php?action=eliminar_incidencia`) | migracion-escritura-monitoreo | — |
| `POST bitacora:src/api/viajes.php?action=guardar_gps` | POST | escritura | requerida | admin, editor | usuario_clientes | ⚠️ regla-de-oro ⚠️ cors-abierto ⚠️ duplicada(`PUT planificador:src/api/viajes.php?action=guardar_gps`) | migracion-escritura-monitoreo | — |
| `POST bitacora:src/api/viajes.php?action=actualizar_tramo` | POST | escritura | requerida | admin, editor | usuario_clientes | ⚠️ regla-de-oro ⚠️ cors-abierto ⚠️ duplicada(`PUT planificador:src/api/viajes.php?action=actualizar_tramo`) | migracion-escritura-monitoreo | — |
| `POST bitacora:src/api/viajes.php?action=completar_tramo` | POST | escritura | requerida | admin, editor | usuario_clientes | ⚠️ cors-abierto ⚠️ duplicada(`PUT planificador:src/api/viajes.php?action=completar_tramo`) | migracion-escritura-monitoreo | — |
| `GET bitacora:src/contactos/obtener_directorio_monitoreo.php` | cualquiera | lectura | requerida | admin, editor, lector | usuario_clientes | ⚠️ cors-abierto | migracion-portal-cliente | 7 |
| `GET bitacora:src/contactos/obtener_numeros_emergencia.php` | cualquiera | lectura | requerida | admin, editor, lector | no-aplica | ⚠️ cors-abierto | migracion-portal-cliente | 4 |
| `POST bitacora:src/despachos/cambiar_estado_viaje.php` | POST | escritura | requerida | admin, editor | usuario_clientes | ⚠️ cors-abierto | migracion-escritura-monitoreo | — |
| `GET bitacora:src/despachos/obtener_despachos.php` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | ⚠️ cors-abierto | migracion-lectura-viajes | 7 |
| `GET bitacora:src/despachos/obtener_papelera.php` | GET | lectura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-escritura-monitoreo | 4 |
| `GET bitacora:src/despachos/obtener_viajes.php` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | ⚠️ cors-abierto | migracion-lectura-viajes | 11 |
| `POST bitacora:src/despachos/reabrir_viaje.php` | POST | escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-escritura-monitoreo | — |
| `POST bitacora:src/importaciones/importar_viajes.php?action=plantillas_listar` | GET, POST | lectura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-importar-informes | 4 |
| `POST bitacora:src/importaciones/importar_viajes.php?action=plantilla_guardar` | GET, POST | escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-importar-informes | — |
| `POST bitacora:src/importaciones/importar_viajes.php?action=sheet_descargar` | GET, POST | lectura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-importar-informes | — servicio-externo |
| `POST bitacora:src/importaciones/importar_viajes.php?action=preview` | GET, POST | lectura-con-escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-importar-informes | 4 |
| `POST bitacora:src/importaciones/importar_viajes.php?action=commit` | GET, POST | escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-importar-informes | — |
| `POST bitacora:src/informe/eliminar_informe.php` | POST | escritura | requerida | admin, editor, lector | por-usuario | ⚠️ cors-abierto | migracion-importar-informes | — |
| `POST bitacora:src/informe/guardar_informe.php` | POST | escritura | requerida | admin, editor, lector | ninguno | ⚠️ sin-filtro-cliente ⚠️ cors-abierto | migracion-importar-informes | — |
| `GET bitacora:src/informe/obtener_informe_detalle.php` | cualquiera | lectura | opcional | admin, editor, lector | parcial | ⚠️ sin-filtro-cliente ⚠️ sin-sesion ⚠️ cors-abierto | migracion-importar-informes | 6 |
| `GET bitacora:src/informe/obtener_informes.php` | cualquiera | lectura | opcional | admin, editor, lector | parcial | ⚠️ sin-filtro-cliente ⚠️ sin-sesion ⚠️ cors-abierto | migracion-importar-informes | 6 |
| `GET bitacora:src/notificaciones/planificaciones.php` | GET | lectura-con-escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-notificaciones | 4 |
| `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_leida` | POST | escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-notificaciones | — |
| `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_leidas` | POST | escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-notificaciones | — |
| `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_todas` | POST | escritura | requerida | admin | no-aplica | ⚠️ cors-abierto | migracion-notificaciones | — |
| `POST bitacora:src/origen_destino/actualizar_origen_destino.php` | POST | escritura | requerida | admin, editor | usuario_clientes | ⚠️ cors-abierto | migracion-escritura-monitoreo | — |
| `GET bitacora:src/origen_destino/obtener_origen_destino.php` | cualquiera | lectura | requerida | admin, editor, lector | usuario_clientes | ⚠️ cors-abierto | migracion-lectura-viajes | 5 |
| `POST bitacora:src/seguimiento/actualizar_fecha_programada.php` | POST | escritura | requerida | admin, editor | usuario_clientes | ⚠️ cors-abierto | migracion-escritura-monitoreo | — |
| `POST bitacora:src/seguimiento/guardar_seguimiento.php` | POST | escritura | requerida | admin, editor | parcial | ⚠️ sin-filtro-cliente ⚠️ regla-de-oro ⚠️ cors-abierto | migracion-escritura-monitoreo | — |
| `GET bitacora:src/seguimiento/obtener_seguimiento.php` | cualquiera | lectura | requerida | admin, editor, lector | usuario_clientes | ⚠️ cors-abierto | migracion-lectura-viajes | 7 |
| `POST bitacora:src/usuarios/login.php` | POST | lectura | credenciales | admin, lector | usuario_clientes | ⚠️ cors-abierto | migracion-auth-roles | 6 |
| `GET bitacora:src/usuarios/session.php` | GET | lectura | requerida | admin, lector | usuario_clientes | ⚠️ cors-abierto | migracion-auth-roles | 5 |
| `POST planificador:src/api/planificador.php?action=login` | GET, POST, PUT, DELETE | lectura | credenciales | admin, editor, lector | usuario_clientes | — | migracion-auth-roles | 5 |
| `GET planificador:src/api/planificador.php?action=read&tipo=clientes` | GET, POST, PUT, DELETE | lectura | requerida | admin, editor, lector | parcial | ⚠️ sin-filtro-cliente | migracion-portal-cliente | 5 |
| `GET planificador:src/api/planificador.php?action=read&tipo=usuarios` | GET, POST, PUT, DELETE | lectura | requerida | admin, editor, lector | parcial | ⚠️ sin-filtro-cliente | retiro-propuesto | 5 |
| `GET planificador:src/api/planificador.php?action=read&tipo=directorio_monitoreo` | GET, POST, PUT, DELETE | lectura | requerida | admin, editor, lector | usuario_clientes | — | migracion-portal-cliente | 5 |
| `GET planificador:src/api/planificador.php?action=read&tipo=logistica` | GET, POST, PUT, DELETE | lectura | requerida | admin, editor, lector | parcial | ⚠️ sin-filtro-cliente | migracion-portal-cliente | 5 |
| `POST planificador:src/api/planificador.php?action=write#tipo=usuarios` | GET, POST, PUT, DELETE | escritura | requerida | admin, editor, lector | ninguno | ⚠️ sin-filtro-cliente ⚠️ escala-privilegios | retiro-propuesto | — |
| `POST planificador:src/api/planificador.php?action=write#tipo=logistica` | GET, POST, PUT, DELETE | escritura | requerida | admin, editor, lector | parcial | ⚠️ sin-filtro-cliente | migracion-portal-cliente | — |
| `POST planificador:src/api/planificador.php?action=write#tipo=directorio_monitoreo` | GET, POST, PUT, DELETE | escritura | requerida | admin, editor, lector | parcial | ⚠️ sin-filtro-cliente | migracion-portal-cliente | — |
| `POST planificador:src/api/planificador.php?action=delete_contact` | POST | escritura | requerida | admin, editor | usuario_clientes | — | migracion-portal-cliente | — |
| `GET planificador:src/api/sheets.php` | cualquiera | lectura | ninguna | admin, editor, lector | no-aplica | ⚠️ sin-sesion | retiro-propuesto | 4 |
| `GET planificador:src/api/test.php?action=read` | GET, POST, PUT, DELETE | lectura | ninguna | admin, editor, lector | no-aplica | ⚠️ sin-sesion ⚠️ diagnostico | retiro-propuesto | 4 |
| `GET planificador:src/api/test.php?action=write` | GET, POST, PUT, DELETE | lectura | ninguna | admin, editor, lector | no-aplica | ⚠️ sin-sesion ⚠️ diagnostico | retiro-propuesto | 4 |
| `GET planificador:src/api/viajes.php?action=listar` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | migracion-lectura-viajes | 8 |
| `GET planificador:src/api/viajes.php?action=obtener` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | migracion-lectura-viajes | 8 |
| `GET planificador:src/api/viajes.php?action=unidades` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | migracion-lectura-viajes | 6 |
| `PUT planificador:src/api/viajes.php?action=actualizar_unidad` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | — | migracion-portal-cliente | — |
| `PUT planificador:src/api/viajes.php?action=actualizar_despacho` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | — | migracion-portal-cliente | — |
| `POST planificador:src/api/viajes.php?action=crear_solicitud_edicion` | POST | escritura | requerida | admin, editor | usuario_clientes | — | migracion-escritura-monitoreo | — |
| `GET planificador:src/api/viajes.php?action=listar_solicitudes_edicion` | GET | lectura | requerida | admin, editor, lector | por-usuario | ⚠️ duplicada(`POST bitacora:src/api/viajes.php?action=listar_solicitudes_edicion`) | migracion-escritura-monitoreo | 4 |
| `DELETE planificador:src/api/viajes.php?action=eliminar_despacho` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | migracion-escritura-monitoreo | — |
| `DELETE planificador:src/api/viajes.php?action=eliminar_registro` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | migracion-escritura-monitoreo | — |
| `GET planificador:src/api/viajes.php?action=verificar_conflictos` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | migracion-portal-cliente | 7 |
| `POST planificador:src/api/viajes.php?action=crear` | POST | escritura | requerida | admin, editor | usuario_clientes | — | migracion-portal-cliente | — |
| `POST planificador:src/api/viajes.php?action=duplicar` | POST | escritura | requerida | admin, editor | usuario_clientes | — | migracion-portal-cliente | — |
| `POST planificador:src/api/viajes.php?action=agregar_tramo` | POST | escritura | requerida | admin, editor | usuario_clientes | — | migracion-portal-cliente | — |
| `PUT planificador:src/api/viajes.php?action=actualizar` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | — | migracion-portal-cliente | — |
| `PUT planificador:src/api/viajes.php?action=actualizar_tramo` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | ⚠️ duplicada(`POST bitacora:src/api/viajes.php?action=actualizar_tramo`) | migracion-escritura-monitoreo | — |
| `PUT planificador:src/api/viajes.php?action=completar_tramo` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | ⚠️ duplicada(`POST bitacora:src/api/viajes.php?action=completar_tramo`) | migracion-escritura-monitoreo | — |
| `PUT planificador:src/api/viajes.php?action=guardar_gps` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | ⚠️ regla-de-oro ⚠️ duplicada(`POST bitacora:src/api/viajes.php?action=guardar_gps`) | migracion-escritura-monitoreo | — |
| `POST planificador:src/api/viajes.php?action=agregar_incidencia` | POST | escritura | requerida | admin, editor | usuario_clientes | ⚠️ regla-de-oro ⚠️ duplicada(`POST bitacora:src/api/viajes.php?action=agregar_incidencia`) | migracion-escritura-monitoreo | — |
| `DELETE planificador:src/api/viajes.php?action=eliminar_incidencia` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | ⚠️ regla-de-oro ⚠️ duplicada(`POST bitacora:src/api/viajes.php?action=eliminar_incidencia`) | migracion-escritura-monitoreo | — |
| `DELETE planificador:src/api/viajes.php?action=eliminar_tramo` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | migracion-escritura-monitoreo | — |
| `DELETE planificador:src/api/viajes.php?action=eliminar_viaje` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | migracion-escritura-monitoreo | — |
| `GET planificador:src/api/viajes.php?action=buscar_rutas` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | migracion-portal-cliente | 7 |
| `DELETE planificador:src/api/viajes.php?action=ocultar_ruta_historial` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | migracion-portal-cliente | — |
| `GET planificador:src/api/viajes.php?action=listar_operadores` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | migracion-portal-cliente | 6 |
| `POST planificador:src/api/viajes.php?action=crear_operador` | POST | escritura | requerida | admin, editor | usuario_clientes | — | migracion-portal-cliente | — |
| `PUT planificador:src/api/viajes.php?action=actualizar_operador` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | — | migracion-portal-cliente | — |
| `DELETE planificador:src/api/viajes.php?action=eliminar_operador` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | migracion-portal-cliente | — |

## Endpoints

### `GET bitacora:health.php`

- **Entrada:** ninguna
- **Lee:** ninguna
- **Escribe:** ninguna
- **Respuesta:**
  - `200` siempre, con cualquier método y sin mirar la base
  - envoltura `{success, service, status}` (`application/json; charset=utf-8`), fija: `success: true`, `service: "bitacora"`, `status: "ok"`
  - orden: no devuelve listas
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/health/GET/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:** Lleva `sin-sesion` aunque es inofensivo: la respuesta es fija (`bitacora/health.php:4`) y no lee la base ni datos de clientes. No incluye ninguna biblioteca y no envía CORS. Tampoco comprueba MariaDB, así que responde `ok` aunque la base esté caída. El `GET /api/v2/salud` de Rust sí revisa la base: equivale en propósito, no en contenido. Ningún `index.html` de legacy lo llama.

### `GET bitacora:index.php`

- **Entrada:** ninguna
- **Lee:** ninguna
- **Escribe:** ninguna
- **Respuesta:**
  - `200` siempre, con cualquier método
  - envoltura: HTML (`text/html; charset=utf-8`, `Cache-Control: no-cache, no-store, must-revalidate`); el cuerpo es el contenido tal cual de `bitacora/src/index.html`
  - orden: no devuelve listas
- **Ejemplo:**

  ```html
  <!doctype html>
  <html lang="es">
      <head>
          <meta charset="UTF-8" />
          <title>BITÁCORA ELECTRÓNICA PARA MONITOREO DE LOGÍSTICA</title>
  ```

  (armado desde `bitacora/index.php:7`)
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:** Inofensivo: sirve la página estática de la app, con su pantalla de login (`bitacora/src/index.html:1`), sin datos. El navegador la abre en `/` (`DirectoryIndex index.php` del Dockerfile). Además, `bitacora/.htaccess:154` le manda toda ruta que no existe, no termina en `.php` y no está en las carpetas del backend: responde también las rutas de la SPA. En `migracion-convivencia-lectura` la reemplaza el binario de Rust, que sirve `web/`.

### `POST bitacora:src/admin/cliente_usuario.php`

- **Entrada:**
  - `clienteNombre` (cuerpo JSON, texto, obligatorio)
  - `usuarioNombre` (cuerpo JSON, texto, opcional, por defecto la parte local del correo)
  - `email` (cuerpo JSON, texto, obligatorio; se pasa a minúsculas y debe ser un correo válido)
  - `passwordTemporal` (cuerpo JSON, texto, obligatorio)
  - `role` (cuerpo JSON, texto `admin`, `editor` o `lector`, opcional, por defecto `lector`)
  - `activo` (cuerpo JSON, booleano, opcional, por defecto `1`)
  - `tabs` (cuerpo JSON, arreglo de enteros o texto separado por comas, opcional, por defecto `0`–`7` para `admin` y `0`–`4` para los demás, `bitacora/src/admin/admin_common.php:68`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, slug)`
- **Escribe:** `clientes.activo`, `+clientes(nombre, slug, activo)`, `+usuarios(email, password_hash, nombre, role, activo)`, `usuarios.password_hash`, `usuarios.nombre`, `usuarios.role`, `usuarios.activo`, `-usuario_tabs`, `+usuario_tabs(usuario_id, tab_index)`, `+usuario_clientes(usuario_id, cliente_id)`
- **Respuesta:**
  - `200` cliente y usuario guardados; `400` cuerpo que no es JSON, `clienteNombre` vacío (`bitacora/src/admin/cliente_usuario.php:22`), `passwordTemporal` vacía (`bitacora/src/admin/cliente_usuario.php:25`), rol inválido (`bitacora/src/admin/admin_common.php:169`) o correo inválido (`bitacora/src/admin/admin_common.php:173`); `401` sin token, token inválido o usuario inactivo; `403` rol distinto de `admin`; `405` método distinto de `POST` (`bitacora/src/admin/cliente_usuario.php:9`), después de validar la sesión; `500` error SQL (todo va en una transacción que se revierte)
  - envoltura `{success, message, data: {clienteId, usuarioId}}`; los errores son `{success: false, message}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "success": true, "message": "Cliente y usuario guardados", "data": { "clienteId": 3, "usuarioId": 8 } }
  ```

  (armado desde `bitacora/src/admin/cliente_usuario.php:39`)
- **Efectos laterales:** Sentry
- **Lo llama:** ninguno
- **Notas:**
  - Siempre deja el cliente activo (`bitacora/src/admin/cliente_usuario.php:30`).
  - El usuario es un upsert por `email` (`bitacora/src/admin/admin_common.php:183`): con un correo que ya existe sobrescribe su contraseña, nombre, rol, `activo` y pestañas.
  - Las pestañas se reemplazan con `DELETE` + `INSERT` (`bitacora/src/admin/admin_common.php:226`, `bitacora/src/admin/admin_common.php:231`). El vínculo con el cliente es un `INSERT IGNORE` (`bitacora/src/admin/admin_common.php:243`).
  - Solo `admin` llega a escribir: no hay escalada de privilegios.
  - Operación parecida: `POST planificador:src/api/planificador.php?action=write#tipo=usuarios`, que crea usuarios sin revisar el rol. No se marca `duplicada`: el Planificador no crea el cliente ni sus pestañas, y su ID lo inventaría otro grupo.

### `GET bitacora:src/admin/clientes.php`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, slug, activo, created_at)`, `unidades(id, cliente_id, activo)`, `usuario_clientes(usuario_id, cliente_id)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` listado de clientes; `401` sin token, token inválido o vencido, o usuario inexistente o inactivo (`bitacora/src/admin/admin_common.php:76`, `bitacora/src/admin/admin_common.php:97`); `403` rol distinto de `admin` (`bitacora/src/admin/admin_common.php:100`); `500` error de consulta o `JWT_SECRET` sin configurar
  - envoltura `{success, data}` con `data` = `[{id, nombre, slug, activo, total_unidades, total_usuarios, created_at}]`; los errores son `{success: false, message}`
  - orden: `data` por `ORDER BY c.nombre ASC` (`bitacora/src/admin/clientes.php:16`); los empates (nombres iguales) quedan sin orden
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/admin/clientes/GET/admin.json`
- **Efectos laterales:** Sentry
- **Lo llama:** ninguno
- **Notas:** Ningún `index.html` de legacy llama a `src/admin/`: no hay pantalla de administración. `total_unidades` cuenta solo unidades activas. `total_usuarios` cuenta las filas de `usuario_clientes` del cliente, aunque el usuario esté inactivo.

### `POST bitacora:src/admin/clientes.php`

- **Entrada:**
  - `id` (cuerpo JSON, entero, opcional, por defecto `0`; si es mayor que 0 actualiza ese cliente, si no da de alta o reactiva por nombre)
  - `nombre` (cuerpo JSON, texto, obligatorio)
  - `activo` (cuerpo JSON, booleano, opcional, por defecto `1`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, slug)`
- **Escribe:** `clientes.nombre`, `clientes.activo`, `+clientes(nombre, slug, activo)`
- **Respuesta:**
  - `200` cliente actualizado (con `id` > 0, aunque ese id no exista: no revisa filas afectadas) o guardado (alta nueva, o reactivación si ya hay un cliente con ese `nombre`); `400` cuerpo que no es JSON (`bitacora/src/admin/admin_common.php:46`) o `nombre` vacío; `401` sin token, token inválido o usuario inactivo; `403` rol distinto de `admin`; `405` método distinto de `GET` y `POST` (`bitacora/src/admin/clientes.php:37`), después de validar la sesión; `500` error SQL
  - envoltura `{success, message, data: {clienteId}}`; los errores son `{success: false, message}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "success": true, "message": "Cliente guardado", "data": { "clienteId": 3 } }
  ```

  (armado desde `bitacora/src/admin/clientes.php:59`; la actualización responde `"Cliente actualizado"` en `bitacora/src/admin/clientes.php:55`)
- **Efectos laterales:** Sentry
- **Lo llama:** ninguno
- **Notas:** El alta genera el `slug` del nombre y le agrega `-2`, `-3`… si ya existe (`get_or_create_cliente_admin`). Si ya hay un cliente con ese `nombre`, solo hace `UPDATE clientes SET activo` (`bitacora/src/admin/admin_common.php:128`). Renombrar con `id` no cambia el `slug`.

### `GET bitacora:src/admin/resumen.php`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo, created_at)`, `clientes(id, nombre, activo, created_at)`, `unidades(activo)`, `despachos(fecha_programada)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` resumen; `401` sin token, token inválido o usuario inactivo; `403` rol distinto de `admin`; `500` error de consulta
  - envoltura `{success, data: {clientesActivos, usuariosActivos, unidadesActivas, despachosHoy, ultimosClientes, ultimosUsuarios}}`; los errores son `{success: false, message}`
  - orden: `ultimosClientes` y `ultimosUsuarios` por `ORDER BY created_at DESC, id DESC LIMIT 5` (`bitacora/src/admin/resumen.php:21`, `bitacora/src/admin/resumen.php:32`)
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/admin/resumen/GET/admin.json`
- **Efectos laterales:** Sentry
- **Lo llama:** ninguno
- **Notas:**
  - No revisa el método: cualquier método con sesión de admin responde lo mismo. `OPTIONS` responde `200` sin cuerpo antes de validar la sesión.
  - `despachosHoy` usa `CURDATE()` de MariaDB (`bitacora/src/admin/resumen.php:12`), que la fecha ancla fija. Cuenta también los despachos en la papelera: no filtra `eliminado_at`.
  - Solo `bitacora/DOKPLOY_DEPLOY.md:45` lo menciona, como URL para revisar el despliegue.

### `GET bitacora:src/admin/usuarios.php`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo, created_at)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre)`, `usuario_tabs(usuario_id, tab_index)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` listado de usuarios; `401` sin token, token inválido o usuario inactivo; `403` rol distinto de `admin`; `500` error de consulta
  - envoltura `{success, data}` con `data` = `[{id, email, nombre, role, activo, clientes: [nombre], tabs: [entero], created_at}]`; no devuelve `password_hash`; los errores son `{success: false, message}`
  - orden: `data` por `ORDER BY u.created_at DESC, u.id DESC` (`bitacora/src/admin/usuarios.php:17`); `clientes` de cada fila por `c.nombre` y `tabs` por `tab_index` (`GROUP_CONCAT … ORDER BY`)
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/admin/usuarios/GET/admin.json`
- **Efectos laterales:** Sentry
- **Lo llama:** ninguno
- **Notas:** `clientes` se arma con `GROUP_CONCAT(… SEPARATOR ', ')` y luego `explode(', ')`. Un nombre de cliente con «, » se parte en dos, y la lista se corta en `group_concat_max_len` (1024 por defecto).

### `POST bitacora:src/admin/usuarios.php`

- **Entrada:**
  - `email` (cuerpo JSON, texto, obligatorio; se pasa a minúsculas y debe ser un correo válido)
  - `passwordTemporal` (cuerpo JSON, texto, opcional, por defecto el valor de `password`; vacía: el alta lleva una clave aleatoria y un usuario existente conserva la suya)
  - `password` (cuerpo JSON, texto, opcional, por defecto vacío)
  - `nombre` (cuerpo JSON, texto, opcional, por defecto el valor de `usuarioNombre`, y si falta, la parte local del correo)
  - `usuarioNombre` (cuerpo JSON, texto, opcional)
  - `role` (cuerpo JSON, texto `admin`, `editor` o `lector`, opcional, por defecto `lector`)
  - `activo` (cuerpo JSON, booleano, opcional, por defecto `1`)
  - `tabs` (cuerpo JSON, arreglo de enteros o texto separado por comas, opcional, por defecto `0`–`7` para `admin` y `0`–`4` para los demás)
  - `clienteIds` (cuerpo JSON, arreglo de enteros, opcional, por defecto `[]`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`
- **Escribe:** `+usuarios(email, password_hash, nombre, role, activo)`, `usuarios.password_hash`, `usuarios.nombre`, `usuarios.role`, `usuarios.activo`, `-usuario_tabs`, `+usuario_tabs(usuario_id, tab_index)`, `+usuario_clientes(usuario_id, cliente_id)`
- **Respuesta:**
  - `200` usuario guardado (alta o edición por correo), también si un `clienteIds` no existe: ese vínculo se omite sin avisar (ver Notas); `400` cuerpo que no es JSON, rol inválido o correo inválido; `401` sin token, token inválido o usuario inactivo; `403` rol distinto de `admin`; `405` método distinto de `GET` y `POST` (`bitacora/src/admin/usuarios.php:39`), después de validar la sesión; `500` error SQL (todo va en una transacción que se revierte)
  - envoltura `{success, message, data: {usuarioId}}`; los errores son `{success: false, message}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "success": true, "message": "Usuario guardado", "data": { "usuarioId": 8 } }
  ```

  (armado desde `bitacora/src/admin/usuarios.php:68`)
- **Efectos laterales:** Sentry
- **Lo llama:** ninguno
- **Notas:**
  - `clienteIds` solo agrega vínculos con `INSERT IGNORE` (`bitacora/src/admin/usuarios.php:54`): no quita los clientes que ya tenía. No hay forma de desasignar un cliente desde `src/admin/`.
  - Un `clienteIds` que no existe se omite sin avisar, y también uno que no es un entero mayor que 0 (`bitacora/src/admin/usuarios.php:57`). Con `INSERT IGNORE` (`bitacora/src/admin/admin_common.php:243`), la llave foránea rota de `usuario_clientes.cliente_id` es el aviso 1452 de MariaDB y no un error. `execute()` no falla (`bitacora/src/admin/admin_common.php:248`), no se crea el vínculo y la respuesta es `200`. Lo comprobé en MariaDB 11.8, dentro de una transacción que revertí.
  - Un usuario existente sin clave nueva conserva su `password_hash`: el `ON DUPLICATE KEY UPDATE` de esa rama no lo toca. La clave aleatoria de `bitacora/src/admin/admin_common.php:207` solo vale para el alta.
  - Solo `admin` llega a escribir: no hay escalada de privilegios.

### `POST bitacora:src/api/actualizar_fecha_sheets.php`

- **Entrada:**
  - `unidad` (cuerpo JSON, texto: económico de la unidad, obligatorio)
  - `fechaActual` (cuerpo JSON, texto: fecha programada actual, obligatorio, sin validar formato)
  - `fechaNueva` (cuerpo JSON, texto: fecha programada nueva, obligatorio, sin validar formato)
- **Lee:** `usuarios(id, email, nombre, role, activo)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` en todo lo que toca al respaldo: `backup_skipped: true` si `GOOGLE_SHEETS_BACKUP_ENABLED` es falso o falta `GOOGLE_APPS_SCRIPT_URL`; `backup_success: false` si Apps Script no responde o no responde JSON; `backup_success` según el `success` del Apps Script si responde; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol `lector`; `500` método distinto de `POST` (también `OPTIONS`), cuerpo no JSON, faltan campos, error de base o `JWT_SECRET` mal configurado (las excepciones sin código salen como 500)
  - envoltura `{success, backup_success, backup_skipped, message}`, más `apps_script_response` (la respuesta completa del Apps Script) cuando responde JSON; en error `success: false` y `message` con el prefijo `Error: `
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "success": true,
    "backup_success": true,
    "backup_skipped": false,
    "message": "Respaldo de Google Sheets actualizado.",
    "apps_script_response": { "success": true }
  }
  ```

  (armado desde `bitacora/src/api/actualizar_fecha_sheets.php:102`)
- **Efectos laterales:**
  - `servicio externo: Google Apps Script`
  - Sentry
- **Lo llama:** `bitacora/src/index.html:12692`
- **Notas:**
  - Tipo `escritura` aunque no cambia MariaDB: su único efecto es mandar la fecha nueva de la unidad a la hoja de Google Sheets por Apps Script (`bitacora/src/api/actualizar_fecha_sheets.php:76`). No hay nada que fotografiar en paridad: sin `GOOGLE_APPS_SCRIPT_URL` solo responde `backup_skipped`.
  - El frontend lo llama justo después de `actualizar_fecha_programada.php`, en paralelo y sin esperar su resultado (`bitacora/src/index.html:12691`).
  - Sesión y rol con `informes_get_write_user` (`bitacora/src/api/actualizar_fecha_sheets.php:25`, `bitacora/src/informe/informe_auth.php:71`): pasan `admin` y `editor`; `lector` recibe 403 (`bitacora/src/informe/informe_auth.php:74`). Para `editor`, solo alcanzable con un token del Planificador si las dos apps comparten `JWT_SECRET` en producción; queda por confirmar.
  - Filtro `ninguno`: no comprueba que `unidad` sea de un cliente del usuario (`bitacora/src/api/actualizar_fecha_sheets.php:34`); manda lo que recibe.
  - `Access-Control-Allow-Origin: *` en `bitacora/src/api/actualizar_fecha_sheets.php:7`. No maneja `OPTIONS`, así que una petición de otro origen con `Authorization` falla en el preflight.

### `POST bitacora:src/api/viajes.php?action=contar_solicitudes_edicion`

- **Entrada:**
  - `action` (URL, texto, obligatorio)
  - cuerpo JSON vacío `{}` (cuerpo JSON, objeto, obligatorio aunque no lleve claves: sin un JSON válido responde 400)
- **Lee:** `usuarios(id, role, email, activo)`, `solicitudes_edicion_tramo(estado)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` total de solicitudes por atender; `400` falta `action` o el cuerpo no es JSON; `401` sin token, token inválido o vencido, token sin `email`, usuario inexistente o inactivo; `403` rol `lector` («Sin permisos de escritura.») o rol distinto de `admin` («Esta acción requiere rol administrador.»); `405` método distinto de `POST` (`OPTIONS` responde 200 vacío); `500` error de base; `503` no existe la tabla `solicitudes_edicion_tramo`
  - envoltura `{ok, total}`; errores `{ok: false, error}`
  - orden: no devuelve listas
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/api/viajes/POST_action-contar_solicitudes_edicion/admin.json`
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:16525`
- **Notas:**
  - Cuenta las solicitudes en `pendiente` y `en_revision` de todos los clientes (`bitacora/src/api/viajes.php:829`).
  - Comprobaciones en este orden: método (`bitacora/src/api/viajes.php:805`), `action` (`bitacora/src/api/viajes.php:812`), sesión (`bitacora/src/api/viajes.php:816`; `lector` → 403 en `bitacora/src/api/viajes.php:240`), cuerpo JSON (`bitacora/src/api/viajes.php:817`), `admin` (`bitacora/src/api/viajes.php:825`) y existencia de la tabla con `SHOW TABLES LIKE 'solicitudes_edicion_tramo'` (`bitacora/src/api/viajes.php:321`).
  - El rol sale de `usuarios` por el correo del token (`bitacora/src/api/viajes.php:227`); el token no dice de qué app viene. `Access-Control-Allow-Origin: *` en `bitacora/src/api/viajes.php:7`.

### `POST bitacora:src/api/viajes.php?action=listar_solicitudes_edicion`

- **Entrada:**
  - `action` (URL, texto, obligatorio)
  - `grupo` (cuerpo JSON, texto `pendientes` o `atendidas`, opcional, por defecto `pendientes`)
  - `estado` (cuerpo JSON, texto `pendiente`, `en_revision`, `aplicada`, `rechazada` o `cancelada` y del grupo elegido, opcional, por defecto vacío: todos los estados del grupo)
  - `cliente_id` (cuerpo JSON, entero, opcional, por defecto `0`: todos los clientes)
  - `pagina` (cuerpo JSON, entero, opcional, por defecto `1`; mínimo 1 y se recorta a `total_paginas`)
  - `por_pagina` (cuerpo JSON, entero, opcional, por defecto `10`; se recorta entre 5 y 50)
- **Lee:** `usuarios(id, role, email, activo, nombre)`, `solicitudes_edicion_tramo`, `despachos(id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, eliminado_at)`, `unidades(id, economico)`, `clientes(id, nombre)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` página de solicitudes; `400` falta `action`, cuerpo no JSON, `grupo` inválido, `estado` inválido o fuera del grupo; `401` sin token, token inválido o vencido, token sin `email`, usuario inexistente o inactivo; `403` rol `lector` o rol distinto de `admin`; `405` método distinto de `POST`; `500` error de base; `503` no existe la tabla `solicitudes_edicion_tramo`
  - envoltura `{ok, solicitudes, paginacion: {pagina, por_pagina, total, total_paginas}, resumen: {por_atender, atendidas}}`; cada solicitud `{id, despacho_id, cliente_id, estado, motivo, comentario_admin, created_at, reviewed_at, applied_at, solicitado_por, revisado_por, folio, tramo_numero, unidad, cliente, campos, tiene_conflicto}` y cada campo `{campo, label, valor_al_solicitar, valor_actual, valor_solicitado, valor_aplicado, conflicto}`; errores `{ok: false, error}`
  - orden: `solicitudes` con `grupo=pendientes`: `ORDER BY FIELD(s.estado, 'pendiente', 'en_revision'), s.created_at ASC`; con `grupo=atendidas`: `ORDER BY COALESCE(s.applied_at, s.reviewed_at, s.created_at) DESC`; ninguno desempata por `id`, así que los empates salen sin orden garantizado; `campos` sigue el orden de las claves de `campos_solicitados`
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/api/viajes/POST_action-listar_solicitudes_edicion/admin.json`
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:17327`
- **Notas:**
  - Mismas comprobaciones de sesión, `admin` y tabla que `contar_solicitudes_edicion` (`bitacora/src/api/viajes.php:819`).
  - `resumen` cuenta todas las solicitudes (o solo las de `cliente_id`), sin mirar `grupo` ni `estado` (`bitacora/src/api/viajes.php:515`).
  - Por cada fila hace una consulta del despacho (`bitacora/src/api/viajes.php:511`). Si el despacho está en la papelera (`despachos.eliminado_at`) o no existe, salen `folio`, `unidad` y `cliente` en `null`, `tramo_numero` en 0 y ningún `conflicto` (`bitacora/src/api/viajes.php:380`). Los campos de `campos_solicitados` que no están en `solicitud_edicion_campos_config` (`bitacora/src/api/viajes.php:330`) se omiten. `solicitado_por` vale `Usuario eliminado` si no hay usuario.
  - `duplicada` por nombre, pero no es la misma operación: la del Planificador lista solo las solicitudes del propio usuario, hasta 100, sin paginar (`planificador/src/api/viajes.php:2475`).

### `POST bitacora:src/api/viajes.php?action=aplicar_solicitud_edicion`

- **Entrada:**
  - `action` (URL, texto, obligatorio)
  - `solicitud_id` (cuerpo JSON, entero, obligatorio)
  - `valores` (cuerpo JSON, objeto campo → valor, opcional, por defecto `{}`; reemplaza el valor solicitado de ese campo)
  - `comentario_admin` (cuerpo JSON, texto, opcional)
  - `confirmar_conflicto` (cuerpo JSON, booleano, opcional, por defecto `false`)
- **Lee:** `usuarios(id, role, email, activo)`, `solicitudes_edicion_tramo`, `despachos(id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, eliminado_at)`, `unidades(id, economico)`, `clientes(id, nombre)`, `viaje_tramos(id, viaje_id, tramo_numero)`, `viajes(id, cliente_id, unidad_id, folio, estado)`
- **Escribe:** `despachos.ruta`, `despachos.origen`, `despachos.lugar_carga`, `despachos.destino`, `despachos.instrucciones`, `despachos.salida_patio_programada`, `despachos.cita_carga`, `despachos.salida_carga_programada`, `despachos.descarga_programada`, `despachos.folio`, `viaje_tramos.ruta`, `viaje_tramos.origen`, `viaje_tramos.lugar_carga`, `viaje_tramos.destino`, `viaje_tramos.instrucciones`, `viaje_tramos.salida_patio`, `viaje_tramos.cita_carga`, `viaje_tramos.salida_carga`, `viaje_tramos.descarga_programada`, `viajes.folio`, `solicitudes_edicion_tramo.estado`, `solicitudes_edicion_tramo.valores_aplicados`, `solicitudes_edicion_tramo.comentario_admin`, `solicitudes_edicion_tramo.revisado_por_usuario_id`, `solicitudes_edicion_tramo.reviewed_at`, `solicitudes_edicion_tramo.applied_at`
- **Respuesta:**
  - `200` solicitud aplicada; `400` falta `action`, cuerpo no JSON, falta `solicitud_id`, `valores` no es objeto, el folio quedaría vacío o la solicitud no tiene campos aplicables; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol `lector` o rol distinto de `admin`; `404` solicitud no encontrada; `405` método distinto de `POST`; `409` la solicitud ya fue resuelta, el despacho ya no está disponible, hay conflicto sin `confirmar_conflicto` o el folio nuevo ya existe para la unidad; `500` error de base (el mensaje trae el texto de MariaDB); `503` no existe la tabla `solicitudes_edicion_tramo`
  - envoltura `{ok, solicitud_id, estado, tramos_sincronizados}`; errores `{ok: false, error}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "solicitud_id": 3, "estado": "aplicada", "tramos_sincronizados": 1 }
  ```

  (armado desde `bitacora/src/api/viajes.php:759`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:17510`
- **Notas:**
  - Todo en una transacción (`bitacora/src/api/viajes.php:560`) con `SELECT … FOR UPDATE` de la solicitud y del despacho.
  - Copia los campos programados al despacho (`bitacora/src/api/viajes.php:667`) y a los tramos que coinciden por cliente, unidad, folio viejo y `tramo_numero` en viajes no cancelados (`bitacora/src/api/viajes.php:677`), sin mirar la fecha ni la papelera: con folios repetidos en otras fechas toca tramos de otros viajes.
  - Un cambio de folio se aplica a todos los despachos y viajes de ese cliente, unidad y folio, de cualquier fecha (`bitacora/src/api/viajes.php:711`).
  - Las sentencias preparadas dentro de la transacción no revisan si `prepare` falló; un fallo ahí es un `Error` de PHP que no atrapa `catch (Exception)` y termina en 500 sin cuerpo JSON.

### `POST bitacora:src/api/viajes.php?action=cambiar_estado_solicitud_edicion`

- **Entrada:**
  - `action` (URL, texto, obligatorio)
  - `solicitud_id` (cuerpo JSON, entero, obligatorio)
  - `estado` (cuerpo JSON, texto `en_revision` o `rechazada`, obligatorio)
  - `comentario_admin` (cuerpo JSON, texto, obligatorio si `estado` es `rechazada`, opcional si no)
- **Lee:** `usuarios(id, role, email, activo)`, `solicitudes_edicion_tramo(id, estado)`
- **Escribe:** `solicitudes_edicion_tramo.estado`, `solicitudes_edicion_tramo.comentario_admin`, `solicitudes_edicion_tramo.revisado_por_usuario_id`, `solicitudes_edicion_tramo.reviewed_at`
- **Respuesta:**
  - `200` estado cambiado; `400` falta `action`, cuerpo no JSON, falta `solicitud_id`, `estado` inválido o rechazo sin `comentario_admin`; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol `lector` o rol distinto de `admin`; `405` método distinto de `POST`; `409` la solicitud ya fue resuelta o no existe; `500` error de base; `503` no existe la tabla `solicitudes_edicion_tramo`
  - envoltura `{ok, solicitud_id, estado}`; errores `{ok: false, error}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "solicitud_id": 4, "estado": "rechazada" }
  ```

  (armado desde `bitacora/src/api/viajes.php:801`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:17469`
- **Notas:** Solo cambia solicitudes en `pendiente` o `en_revision` (`bitacora/src/api/viajes.php:787`); si no toca ninguna fila responde 409, también cuando el id no existe (`bitacora/src/api/viajes.php:798`).

### `POST bitacora:src/api/viajes.php?action=agregar_incidencia`

- **Entrada:**
  - `action` (URL, texto, obligatorio)
  - `tramo_id` (cuerpo JSON, entero, obligatorio)
  - `tipo` (cuerpo JSON, texto, obligatorio)
  - `severidad` (cuerpo JSON, texto `alta`, `media` o `baja`, opcional, por defecto `media`; otro valor se guarda como `media`)
  - `fecha` (cuerpo JSON, fecha y hora `AAAA-MM-DDTHH:MM`, `AAAA-MM-DD HH:MM` u otro texto que entienda `DateTime`, obligatorio)
  - `direccion` (cuerpo JSON, texto, opcional)
  - `notas` (cuerpo JSON, texto, opcional)
- **Lee:** `usuarios(id, role, email, activo)`, `viaje_tramos`, `viajes(id, cliente_id)`, `usuario_clientes(usuario_id, cliente_id)`
- **Escribe:** `+viaje_incidencias(viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, creado_por)`
- **Respuesta:**
  - `200` incidencia creada; `400` falta `action`, cuerpo no JSON, falta `tramo_id`, falta `tipo` o `fecha` inválida; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol `lector`, o el cliente del tramo no está en `usuario_clientes` del usuario (no `admin`); `404` tramo no encontrado; `405` método distinto de `POST`; `409` el tramo está `completado` o `cancelado`; `500` error de base
  - envoltura `{ok, incidencia: {id, viaje_id, tramo_id, tramo_numero, tramo_origen, tramo_destino, ruta_tramo, tipo, severidad, fecha, direccion, notas}}`; errores `{ok: false, error}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "incidencia": {
      "id": 2,
      "viaje_id": 2,
      "tramo_id": 5,
      "tramo_numero": 2,
      "tramo_origen": "Querétaro",
      "tramo_destino": "Celaya",
      "ruta_tramo": "QRO-CEL",
      "tipo": "Retraso en carga",
      "severidad": "media",
      "fecha": "2026-12-11 10:30:00",
      "direccion": null,
      "notas": "Andén ocupado"
    }
  }
  ```

  (armado desde `bitacora/src/api/viajes.php:907`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:24200`
- **Notas:**
  - `regla-de-oro`: `get_current_user_or_fail` solo rechaza `lector` (`bitacora/src/api/viajes.php:240`), así que `editor` crea incidencias de los tramos de sus clientes. La Bitácora le niega el login a `editor` (`bitacora/src/usuarios/login.php:248`): solo alcanzable con un token del Planificador si las dos apps comparten `JWT_SECRET` en producción; el humano no lo sabe, queda por confirmar.
  - El acceso por cliente lo revisa `get_tramo_with_access_or_fail` (`bitacora/src/api/viajes.php:274`); no mira la papelera (`eliminado_at`) del tramo ni del viaje.

### `POST bitacora:src/api/viajes.php?action=eliminar_incidencia`

- **Entrada:**
  - `action` (URL, texto, obligatorio; el frontend agrega `_method=DELETE`, que el PHP ignora)
  - `incidencia_id` (cuerpo JSON, entero, obligatorio)
- **Lee:** `usuarios(id, role, email, activo)`, `viaje_incidencias(id, tramo_id)`, `viaje_tramos`, `viajes(id, cliente_id)`, `usuario_clientes(usuario_id, cliente_id)`
- **Escribe:** `-viaje_incidencias`
- **Respuesta:**
  - `200` incidencia borrada; `400` falta `action`, cuerpo no JSON o falta `incidencia_id`; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol `lector`, o el cliente del tramo no está en `usuario_clientes` del usuario (no `admin`); `404` incidencia o tramo no encontrado; `405` método distinto de `POST`; `500` error de base
  - envoltura `{ok, incidencia_id}`; errores `{ok: false, error}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "incidencia_id": 2 }
  ```

  (armado desde `bitacora/src/api/viajes.php:961`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:24255`
- **Notas:**
  - `regla-de-oro`: `editor` pasa (`bitacora/src/api/viajes.php:240`) y borra incidencias de sus clientes. Solo alcanzable con un token del Planificador si las dos apps comparten `JWT_SECRET` en producción; el humano no lo sabe, queda por confirmar.
  - Borrado físico (`bitacora/src/api/viajes.php:951`), sin revisar el estado del tramo: borra incidencias de tramos cerrados, que `agregar_incidencia` deja «solo para consulta» (`bitacora/src/api/viajes.php:859`).
  - El método real es `POST`: `bitacora/src/index.html:9114` agrega `_method` y `bitacora/src/api/viajes.php:805` no lo lee. El del Planificador es `DELETE` o `POST` con `?_method=DELETE`.

### `POST bitacora:src/api/viajes.php?action=guardar_gps`

- **Entrada:**
  - `action` (URL, texto, obligatorio; el frontend agrega `_method=PUT`, que el PHP ignora)
  - `tramo_id` (cuerpo JSON, entero, obligatorio)
  - `gps_estado` (cuerpo JSON, cualquier valor JSON; el frontend manda una lista `[{key, status, ok}]`; opcional, por defecto `[]`; se guarda como texto JSON)
- **Lee:** `usuarios(id, role, email, activo)`, `viaje_tramos`, `viajes(id, cliente_id)`, `usuario_clientes(usuario_id, cliente_id)`
- **Escribe:** `viaje_tramos.gps_estado`, `viaje_tramos.gps_timestamp`
- **Respuesta:**
  - `200` GPS guardado; `400` falta `action`, cuerpo no JSON, falta `tramo_id` o `gps_estado` no se puede codificar; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol `lector`, o el cliente del tramo no está en `usuario_clientes` del usuario (no `admin`); `404` tramo no encontrado; `405` método distinto de `POST`; `500` error de base
  - envoltura `{ok, tramo_id, gps_estado, gps_timestamp, tramo: {id, gps_estado, gps_timestamp}}`; `gps_estado` va como texto JSON, no como lista; `gps_timestamp` es el `NOW()` de MariaDB
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "tramo_id": 5,
    "gps_estado": "[{\"key\":\"salida_patio\",\"status\":\"ok\",\"ok\":true}]",
    "gps_timestamp": "2026-12-11 12:00:00",
    "tramo": {
      "id": 5,
      "gps_estado": "[{\"key\":\"salida_patio\",\"status\":\"ok\",\"ok\":true}]",
      "gps_timestamp": "2026-12-11 12:00:00"
    }
  }
  ```

  (armado desde `bitacora/src/api/viajes.php:991`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:23898`
- **Notas:**
  - `regla-de-oro`: `editor` pasa (`bitacora/src/api/viajes.php:240`) y escribe `gps_*` de los tramos de sus clientes. Solo alcanzable con un token del Planificador si las dos apps comparten `JWT_SECRET` en producción; el humano no lo sabe, queda por confirmar.
  - No revisa el estado del tramo ni la papelera. Sin `gps_estado` guarda `[]`; el del Planificador responde 400 si falta.
  - El método real es `POST` (`bitacora/src/api/viajes.php:805`); el `_method=PUT` del frontend no cuenta.

### `POST bitacora:src/api/viajes.php?action=actualizar_tramo`

- **Entrada:**
  - `action` (URL, texto, obligatorio; el frontend agrega `_method=PUT`, que el PHP ignora)
  - `tramo_id` (cuerpo JSON, entero, obligatorio)
  - `salida_patio_real` (cuerpo JSON, fecha y hora, o vacío o `null` para borrarla, opcional: solo se escribe si la clave viene)
  - `cita_carga_real` (cuerpo JSON, fecha y hora, o vacío o `null`, opcional)
  - `salida_carga_real` (cuerpo JSON, fecha y hora, o vacío o `null`, opcional)
  - `descarga_real` (cuerpo JSON, fecha y hora, o vacío o `null`, opcional)
  - `vacio_real` (cuerpo JSON, fecha y hora, o vacío o `null`, opcional)
  - `regreso_origen_real` (cuerpo JSON, fecha y hora, o vacío o `null`, opcional)
  - `estado` (cuerpo JSON, texto `pendiente`, `en_curso`, `completado` o `cancelado`, opcional)
  - `operador_monitoreo` (cuerpo JSON, texto `GEO-01` a `GEO-06`, o vacío o `null` para borrarlo, opcional)
- **Lee:** `usuarios(id, role, email, activo)`, `viaje_tramos`, `viajes(id, cliente_id)`, `usuario_clientes(usuario_id, cliente_id)`
- **Escribe:** `viaje_tramos.salida_patio_real`, `viaje_tramos.cita_carga_real`, `viaje_tramos.salida_carga_real`, `viaje_tramos.descarga_real`, `viaje_tramos.vacio_real`, `viaje_tramos.regreso_origen_real`, `viaje_tramos.estado`, `viaje_tramos.operador_monitoreo`, `viajes.estado`
- **Respuesta:**
  - `200` tramo actualizado; `400` falta `action`, cuerpo no JSON, falta `tramo_id`, `estado` inválido, `operador_monitoreo` inválido o ningún campo para actualizar; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol `lector`, o el cliente del tramo no está en `usuario_clientes` del usuario (no `admin`); `404` tramo no encontrado; `405` método distinto de `POST`; `500` error de base
  - envoltura `{ok, tramo_id, tramo: {id, viaje_id, estado, gps_estado, gps_timestamp, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, operador_monitoreo}, tramo_activado, viaje_estado}`; errores `{ok: false, error}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "tramo_id": 5,
    "tramo": {
      "id": 5,
      "viaje_id": 2,
      "estado": "en_curso",
      "gps_estado": null,
      "gps_timestamp": null,
      "salida_patio_real": "2026-12-11 08:05:00",
      "cita_carga_real": null,
      "salida_carga_real": null,
      "descarga_real": null,
      "vacio_real": null,
      "requiere_regreso_origen": 0,
      "regreso_origen_programado": null,
      "regreso_origen_real": null,
      "operador_monitoreo": "GEO-02"
    },
    "tramo_activado": null,
    "viaje_estado": "en_curso"
  }
  ```

  (armado desde `bitacora/src/api/viajes.php:1102`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:14546`, `bitacora/src/index.html:26020`, `bitacora/src/index.html:26186`, `bitacora/src/index.html:26255`
- **Notas:**
  - `regla-de-oro`: `editor` pasa (`bitacora/src/api/viajes.php:240`) y escribe los `*_real`, `operador_monitoreo` y `estado` de los tramos de sus clientes (`bitacora/src/api/viajes.php:1023`). Solo alcanzable con un token del Planificador si las dos apps comparten `JWT_SECRET` en producción; el humano no lo sabe, queda por confirmar. El del Planificador responde 403 si un no `admin` manda un real (`planificador/src/api/viajes.php:1661`), y además escribe los campos programados y de texto, que este no toca.
  - Sin `estado` explícito, recalcula el estado del tramo con los reales (`bitacora/src/api/viajes.php:1060`): `en_curso` si hay alguno, `pendiente` si se borran todos; `completado` y `cancelado` no cambian. Después sincroniza `viajes.estado` con sus tramos (`bitacora/src/api/viajes.php:1100`), salvo si el viaje está `cancelado`.
  - `tramo_activado` siempre sale `null`: la rama de `bitacora/src/api/viajes.php:1088` no se alcanza.
  - `tramo.operador_monitoreo` de la respuesta trae el valor anterior, no el guardado (`bitacora/src/api/viajes.php:1047` no actualiza el arreglo que se devuelve).
  - No revisa si el tramo está cerrado ni en la papelera.

### `POST bitacora:src/api/viajes.php?action=completar_tramo`

- **Entrada:**
  - `action` (URL, texto, obligatorio; el frontend agrega `_method=PUT`, que el PHP ignora)
  - `tramo_id` (cuerpo JSON, entero, obligatorio)
- **Lee:** `usuarios(id, role, email, activo)`, `viaje_tramos`, `viajes(id, cliente_id)`, `usuario_clientes(usuario_id, cliente_id)`
- **Escribe:** `viaje_tramos.estado`, `viajes.estado`
- **Respuesta:**
  - `200` tramo completado; `400` falta `action`, cuerpo no JSON o falta `tramo_id`; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol `lector`, o el cliente del tramo no está en `usuario_clientes` del usuario (no `admin`); `404` tramo no encontrado; `405` método distinto de `POST`; `500` error de base (se deshace la transacción)
  - envoltura `{ok, tramo_completado: {id, estado}, tramo_activado, viaje_estado}`; `tramo_activado` es `{id, estado: "en_curso"}` o `null`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "tramo_completado": { "id": 5, "estado": "completado" },
    "tramo_activado": { "id": 6, "estado": "en_curso" },
    "viaje_estado": "en_curso"
  }
  ```

  (armado desde `bitacora/src/api/viajes.php:1143`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:26019`
- **Notas:**
  - Sin `regla-de-oro` porque `estado` no es una columna de monitoreo según la definición, pero `editor` también pasa (`bitacora/src/api/viajes.php:240`) y cierra tramos de sus clientes; solo alcanzable con un token del Planificador si las dos apps comparten `JWT_SECRET` en producción; queda por confirmar.
  - En una transacción (`bitacora/src/api/viajes.php:1116`): marca el tramo `completado` sin revisar su estado anterior (también uno `cancelado`), activa el siguiente tramo `pendiente` si ningún otro está `en_curso` (`bitacora/src/api/viajes.php:101`) y sincroniza `viajes.estado` (`bitacora/src/api/viajes.php:160`).
  - La búsqueda del siguiente tramo no filtra la papelera (`bitacora/src/api/viajes.php:122`): puede activar un tramo eliminado.

### `GET bitacora:src/contactos/obtener_directorio_monitoreo.php`

- **Entrada:**
  - `cliente_id` (URL, entero, opcional; hace falta este o `cliente`)
  - `cliente` (URL, texto, nombre exacto del cliente, opcional; solo se usa si falta `cliente_id`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `directorio_monitoreo(id, cliente_id, nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones, activo)`, `clientes(id, nombre)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` contactos activos del cliente pedido, o lista vacía si el cliente no es del usuario o el usuario no tiene clientes; `400` sin `cliente_id` ni `cliente` (`bitacora/src/contactos/obtener_directorio_monitoreo.php:47`) y también en un error SQL (código por defecto `400`, `bitacora/src/contactos/obtener_directorio_monitoreo.php:104`); `401` sin token, token inválido o vencido, o usuario inactivo; `500` `JWT_SECRET` sin configurar
  - envoltura `{success, message, data}` con `data` = `[{id, cliente_id, cliente, nombre, cargo, departamento, prioridad, telefonos: [texto], correos: [texto], acciones, observaciones}]`. `departamento` es la columna `area`; `prioridad` vacía sale `Normal`; `telefonos` y `correos` se parten por salto de línea, `,`, `;`, la barra vertical o `/`.
  - orden: `data` por `ORDER BY dm.nombre ASC` (`bitacora/src/contactos/obtener_directorio_monitoreo.php:65`); los empates quedan sin orden
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/contactos/obtener_directorio_monitoreo/GET/admin.json`
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:11694`, `bitacora/src/index.html:11737`
- **Notas:**
  - El filtro por cliente usa `informes_sql_clientes` (`bitacora/src/contactos/obtener_directorio_monitoreo.php:34`): `admin` ve todos, un no admin solo sus clientes de `usuario_clientes`, y uno sin clientes nada (`1 = 0`).
  - No revisa el método y no responde a `OPTIONS` aparte.
  - Lee la misma tabla que `GET planificador:src/api/planificador.php?action=read&tipo=directorio_monitoreo` (`planificador/src/api/planificador.php:625`), pero responde otra cosa. El Planificador devuelve filas posicionales de todos los clientes del usuario, incluye `activo` y no parte los teléfonos. Por eso no se marca `duplicada`.
  - Ruta nueva: `GET /api/v2/contactos`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `GET bitacora:src/contactos/obtener_numeros_emergencia.php`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `numeros_emergencia_estado(estado, municipio, numero)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` catálogo; también `200`, con `data: []`, si la tabla no existe (`bitacora/src/contactos/obtener_numeros_emergencia.php:49`); `401` sin token, token inválido o vencido, o usuario inactivo; `500` error de consulta, o `db.php` no encontrado (`bitacora/src/contactos/obtener_numeros_emergencia.php:43`)
  - envoltura `{success, message, data, count}` con `data` = `[{estado, municipio, tel}]`. `estado` y `municipio` salen en mayúsculas, `tel` sin espacios, y se omiten las filas con los tres campos vacíos.
  - orden: `data` por `ORDER BY estado, municipio` (`bitacora/src/contactos/obtener_numeros_emergencia.php:57`); los empates quedan sin orden
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/contactos/obtener_numeros_emergencia/GET/admin.json`
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:15643`, `bitacora/src/index.html:15657`
- **Notas:**
  - **Inclusión dinámica.** La conexión no se incluye con `__DIR__ . '…'`. El archivo prueba cuatro rutas (`bitacora/src/contactos/obtener_numeros_emergencia.php:28` y siguientes) y hace `require_once $dbFile` con la primera que existe (`bitacora/src/contactos/obtener_numeros_emergencia.php:46`). En el repo solo existe la primera, `src/db/db.php`. Las rutas son fijas, no vienen de la petición, así que no hay inclusión de archivos arbitrarios.
  - Ojo con las huellas de R18: la expresión de inclusiones directas no ve `db.php` aquí. Sí ve `informe_auth.php` (`bitacora/src/contactos/obtener_numeros_emergencia.php:8`). `db.php` no envía CORS.
  - Catálogo global sin cliente: filtro `no-aplica`.
  - El frontend agrega `_=<marca de tiempo>` contra la caché (`bitacora/src/index.html:15657`). El PHP no lo lee.
  - Feature: monitoreo lo muestra en el modal de contactos de emergencia, junto al directorio. Se porta con `contactos/*.php`, como propone `design.md`. Si `migracion-portal-cliente` no incluye esa vista de monitoreo, el implementer puede pasarlo a `migracion-lectura-viajes`.
  - Ruta nueva: `GET /api/v2/numeros-emergencia`, solo para monitoreo; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `POST bitacora:src/despachos/cambiar_estado_viaje.php`

- **Entrada:**
  - `viaje_id` (cuerpo JSON, entero, obligatorio)
  - `estado` (cuerpo JSON, texto `planificado` | `en_curso` | `completado` | `cancelado`, obligatorio)
- **Lee:** `usuarios(id, email, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `viajes(id, estado, cliente_id)`, `viaje_tramos(viaje_id, estado, eliminado_at)`
- **Escribe:** `viajes.estado`, `viaje_tramos.estado`
- **Respuesta:**
  - `200` estado cambiado, o el viaje ya estaba en ese estado (no escribe nada); `400` el cuerpo no es JSON, falta `viaje_id` o `estado` no es válido; `401` sin token, token inválido o expirado, token sin correo, o usuario inexistente o inactivo; `403` rol `lector`, o un no `admin` sin el cliente del viaje en `usuario_clientes`; `404` el viaje no existe; `405` método distinto de `POST`; `409` cancelar un viaje cuyos tramos activos ya están todos completados; `500` error de base de datos
  - envoltura `{ok, viaje_id, estado, estado_previo}`; `{ok, viaje_id, estado, msg}` si no cambió; error `{ok: false, error}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "viaje_id": 2, "estado": "completado", "estado_previo": "en_curso" }
  ```

  (armado desde `bitacora/src/despachos/cambiar_estado_viaje.php:183`)
- **Efectos laterales:**
  - Sentry
- **Lo llama:** `bitacora/src/index.html:25859`
- **Notas:**
  - Cascada a los tramos: con `completado`, los tramos `pendiente` y `en_curso` pasan a `completado`; con `cancelado`, todo tramo que no esté `completado` pasa a `cancelado` (`bitacora/src/despachos/cambiar_estado_viaje.php:159`, `bitacora/src/despachos/cambiar_estado_viaje.php:169`). Con `planificado` o `en_curso` los tramos no cambian. Esos dos `UPDATE` no filtran `viaje_tramos.eliminado_at`, así que también tocan tramos que están en la papelera.
  - No revisa `viajes.eliminado_at` (`bitacora/src/despachos/cambiar_estado_viaje.php:94`): cambia el estado de un viaje que está en la papelera.
  - `viajes.updated_at` y `viaje_tramos.updated_at` cambian solos por su `ON UPDATE CURRENT_TIMESTAMP`; el código no los escribe.
  - Admite `editor`: solo rechaza `lector` (`bitacora/src/despachos/cambiar_estado_viaje.php:67`). Como la Bitácora le niega el login a `editor` (`bitacora/src/usuarios/login.php:248`), un `editor` solo llega aquí con un token del Planificador, y eso solo si las dos apps comparten `JWT_SECRET` en producción; el humano no lo sabe, queda por confirmar. Con ese token, un cliente que captura podría completar o cancelar sus propios viajes y, en cascada, sus tramos. `viaje_tramos.estado` no es una columna de monitoreo según la definición de la spec, por eso este endpoint no lleva `regla-de-oro`. Si cambiar el estado de ejecución es de monitoreo, lo decide `migracion-escritura-monitoreo`.
  - **No lleva `duplicada` puesta a mano.** `PUT planificador:src/api/viajes.php?action=actualizar` (`planificador/src/api/viajes.php:1249`, enrutado en `planificador/src/api/viajes.php:4276`) también puede escribir `viajes.estado` (`planificador/src/api/viajes.php:1302`), con los mismos roles (`admin` y `editor`, `planificador/src/api/viajes.php:1251`) y el mismo filtro por cliente (`planificador/src/api/viajes.php:1273`). Pero es otra operación:
    - edita además `folio`, `fecha_inicio`, `fecha_fin` y `notas`;
    - no pasa el estado a los tramos: lo único que hace con ellos, si recibe `revertir_tramos`, es devolver los `completado` a `pendiente` (`planificador/src/api/viajes.php:1342`);
    - no tiene el 409 que impide cancelar un viaje con todos sus tramos completados;
    - responde el viaje completo (`planificador/src/api/viajes.php:1363`);
    - ningún `index.html` de legacy llama a `action=actualizar`.

    Los dos endpoints se comparan igual en `migracion-escritura-monitoreo`, porque escriben la misma columna.
  - Sentry recibe algo solo cuando falla la conexión a la base (`bitacora/src/db/db.php:85`).

### `GET bitacora:src/despachos/obtener_despachos.php`

- **Entrada:**
  - `cliente_ids` (URL, lista de enteros separados por comas, opcional; sin él, `admin` ve todos los clientes y un no `admin` ve los suyos; si viene y queda vacío, la lista sale vacía)
  - `lector_email` (URL, texto, opcional; solo despachos con ese lector asignado en `despacho_lectores`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `despachos(id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada)`, `clientes(id, nombre, activo)`, `unidades(id, economico, placas, equipos, operador, telefonos, activo)`, `despacho_lectores(despacho_id, usuario_id)`
- **Escribe:** `ninguna`
- **Respuesta:**
  - `200` listado (vacío para un no `admin` sin clientes); `401` sin token (`Sesion requerida`), token inválido o expirado, token sin correo, o usuario inexistente o inactivo; `500` método distinto de `GET`, `JWT_SECRET` mal configurado o error de base de datos
  - envoltura `{success, message, data, count}`; en un error, `{success: false, message: "Error: …", data: [], count: 0}`
  - orden: `data` por `d.fecha_programada DESC, c.nombre ASC, u.economico ASC, d.tramo_numero ASC` (`bitacora/src/despachos/obtener_despachos.php:131`), sin desempate (dos folios de la misma unidad, fecha y tramo pueden salir en cualquier orden); `lector_emails` es un texto con los correos ordenados (`GROUP_CONCAT … ORDER BY lector.email`)
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/despachos/obtener_despachos/GET/admin.json`
- **Efectos laterales:**
  - Sentry
- **Lo llama:** `bitacora/src/index.html:11663`
- **Notas:**
  - La autenticación es la de `informes_get_auth_user` (`bitacora/src/informe/informe_auth.php:36`, `bitacora/src/informe/informe_auth.php:60`): solo exige token válido y usuario activo, sin revisar el rol. Por eso pasa `editor`, que en la Bitácora no puede iniciar sesión (`bitacora/src/usuarios/login.php:248`) y solo llega con un token del Planificador, si comparten `JWT_SECRET` (por confirmar).
  - Filtro por cliente: un no `admin` solo ve sus clientes de `usuario_clientes` (`bitacora/src/informe/informe_auth.php:85`); su `cliente_ids` se cruza con ellos, y si el cruce queda vacío la consulta lleva `1 = 0` (`bitacora/src/despachos/obtener_despachos.php:83`). El frontend de un no `admin` manda sus clientes, o `cliente_ids=0` si no tiene.
  - No pagina ni filtra por fecha: devuelve todos los despachos de los clientes visibles, también los de la papelera, porque no filtra `despachos.eliminado_at` (`bitacora/src/despachos/obtener_despachos.php:72`). Solo excluye clientes y unidades inactivos.
  - Sentry recibe algo solo cuando falla la conexión a la base (`bitacora/src/db/db.php:85`).

### `GET bitacora:src/despachos/obtener_papelera.php`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `viajes(id, folio, estado, fecha_inicio, fecha_fin, cliente_id, unidad_id, eliminado_at, eliminado_motivo, eliminado_por_usuario_id)`, `clientes(id, nombre)`, `unidades(id, economico, placas, operador)`, `viaje_tramos(viaje_id)`
- **Escribe:** `ninguna`
- **Respuesta:**
  - `200` listado; `401` sin token, token inválido o expirado, token sin correo, o usuario inexistente o inactivo; `403` cualquier rol que no sea `admin`; `500` método distinto de `GET` o error de base de datos
  - envoltura `{success, message, data, count}`; en un error, `{success: false, message: "Error: …", data: [], count: 0}`
  - orden: `data` por `v.eliminado_at DESC` (`bitacora/src/despachos/obtener_papelera.php:89`), sin desempate
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/despachos/obtener_papelera/GET/admin.json`
- **Efectos laterales:**
  - Sentry
- **Lo llama:** `bitacora/src/index.html:17536`
- **Notas:**
  - Solo `admin` (`bitacora/src/despachos/obtener_papelera.php:64`); no filtra por cliente y lista la papelera de todos.
  - Solo lista viajes en la papelera (`viajes.eliminado_at`). Un tramo en la papelera dentro de un viaje vigente no sale aquí. `total_tramos` cuenta todos los tramos del viaje, también los cancelados y los que están en la papelera (`bitacora/src/despachos/obtener_papelera.php:83`).
  - `eliminado_por` toma el nombre de quien borró, o su correo, o `Desconocido` si no hay usuario (`bitacora/src/despachos/obtener_papelera.php:116`).
  - Un método distinto de `GET` responde 500, no 405 (`bitacora/src/despachos/obtener_papelera.php:27`, `bitacora/src/despachos/obtener_papelera.php:129`).
  - Se asigna a `migracion-escritura-monitoreo`, que porta la papelera con sus escrituras (`docs/PROMPTS.md`, fase 3).
  - Sentry recibe algo solo cuando falla la conexión a la base (`bitacora/src/db/db.php:85`).

### `GET bitacora:src/despachos/obtener_viajes.php`

- **Entrada:**
  - `cliente_ids` (URL, lista de enteros separados por comas, opcional; sin él, `admin` ve todos los clientes y un no `admin` ve los suyos; si viene y queda vacío, la lista sale vacía)
  - `vista` (URL, texto, opcional; `kpis` incluye viajes y tramos cancelados, y exige `cliente_ids` también a `admin`)
  - `fecha_desde` (URL, fecha `AAAA-MM-DD`, opcional)
  - `fecha_hasta` (URL, fecha `AAAA-MM-DD`, opcional)
  - `unidad_id` (URL, entero, opcional)
  - `estado` (URL, texto `planificado` | `en_curso` | `completado` | `cancelado`, opcional; cualquier otro valor se ignora; con `cancelado` también salen los tramos cancelados)
  - `con_tramos` (URL, `0` o `1`, opcional, por defecto `1`)
  - `limit` (URL, entero de 1 a 500, opcional, por defecto `200`)
  - `offset` (URL, entero ≥ 0, opcional, por defecto `0`)
  - `q` (URL, texto de hasta 100 caracteres, opcional; busca en folio, unidad, placas, operador, cliente y los textos de los tramos)
  - `solo_activos` (URL, `1`, opcional)
  - `con_incidencias` (URL, `1`, opcional)
  - `con_retraso` (URL, `1`, opcional)
  - `orden` (URL, texto `reciente` | `salida_asc` | `salida_desc` | `estado` | `incidencias`, opcional, por defecto `reciente`)
  - `incluir_resumen` (URL, `1`, opcional; agrega `resumen` y `facetas`)
  - `ahora` (URL, fecha y hora `AAAA-MM-DD HH:MM[:SS]`, opcional, por defecto el `NOW()` de MariaDB)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `viajes(id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at, eliminado_at)`, `clientes(id, nombre, activo)`, `unidades(id, economico, placas, operador, telefonos, equipos, activo)`, `viaje_tramos(id, viaje_id, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, operador_monitoreo, gps_estado, gps_timestamp, salida_patio, salida_patio_real, cita_carga, cita_carga_real, salida_carga, salida_carga_real, descarga_programada, descarga_real, vacio_real, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, estado, created_at, updated_at, eliminado_at)`, `despachos(id, cliente_id, unidad_id, folio, tramo_numero, fecha_programada)`, `tramos_catalogo(cliente_id, firma_ruta, veces_usada, es_favorito, activo)`, `viaje_incidencias(id, viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, created_at)`
- **Escribe:** `ninguna`
- **Respuesta:**
  - `200` listado (vacío para un no `admin` sin clientes o con un `cliente_ids` ajeno); `401` sin token (`Sesion requerida`), token inválido o expirado, token sin correo, o usuario inexistente o inactivo; `500` método distinto de `GET`, `JWT_SECRET` mal configurado o error de base de datos
  - envoltura `{success, message, data, count, total, limit, offset, orden}`, más `resumen` y `facetas` con `incluir_resumen=1`; en un error, `{success: false, message: "Error: …", data: [], count: 0, total: 0}`
  - orden de `data`: según `orden` (`bitacora/src/despachos/obtener_viajes.php:372`); el de por defecto, `reciente`, es `v.fecha_inicio DESC, v.created_at DESC, v.id DESC`, y todos desempatan por `v.id`
  - orden de `data[].tramos`: `vt.viaje_id ASC, vt.tramo_numero ASC` (`bitacora/src/despachos/obtener_viajes.php:545`)
  - orden de `data[].tramos[].incidencias`: `tramo_id ASC, fecha ASC` (`bitacora/src/despachos/obtener_viajes.php:713`), sin desempate entre incidencias con la misma fecha
  - orden de `facetas.unidades`: `u.economico, c.nombre` (`bitacora/src/despachos/obtener_viajes.php:803`)
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/despachos/obtener_viajes/GET/admin.json`
- **Efectos laterales:**
  - Sentry
- **Lo llama:** `bitacora/src/index.html:14923`, `bitacora/src/index.html:18859`
- **Notas:**
  - Es el listado principal del centro de monitoreo y pagina en dos fases: primero los ids de la página con `LIMIT`/`OFFSET` (`limit` acotado a 1–500, `bitacora/src/despachos/obtener_viajes.php:170`), luego el detalle de esos viajes. `total` cuenta todo lo filtrado. El frontend recorre todas las páginas con `limit=500` (`bitacora/src/index.html:14923`) y pide `vista=kpis` para los KPI (`bitacora/src/index.html:14958`).
  - La autenticación es la de `informes_get_auth_user` (`bitacora/src/informe/informe_auth.php:36`, `bitacora/src/informe/informe_auth.php:60`): solo exige token válido y usuario activo, sin revisar el rol. Por eso pasa `editor`, que solo llega con un token del Planificador si las dos apps comparten `JWT_SECRET` (por confirmar).
  - Filtro por cliente: un no `admin` solo ve sus clientes de `usuario_clientes` (`bitacora/src/despachos/obtener_viajes.php:158`), y su `cliente_ids` se cruza con ellos; si no queda ninguno, la consulta lleva `1 = 0` (`bitacora/src/despachos/obtener_viajes.php:262`). `admin` ve todos los clientes salvo que mande `cliente_ids`. Con `vista=kpis` sin `cliente_ids`, también `admin` recibe la lista vacía.
  - Excluye viajes en la papelera, de clientes inactivos o de unidades inactivas. Salvo con `estado=cancelado`, también excluye los viajes que no tienen ningún tramo activo, es decir, no cancelado y fuera de la papelera (`bitacora/src/despachos/obtener_viajes.php:288`).
  - Consulta `INFORMATION_SCHEMA.COLUMNS` para saber si existe `viaje_tramos.requiere_regreso_origen` (`bitacora/src/despachos/obtener_viajes.php:195`).
  - Depende de la hora:
    - los retrasos se calculan contra `@bitacora_ahora`, que vale `ahora` o el `NOW()` de MariaDB (`bitacora/src/despachos/obtener_viajes.php:185`);
    - `created_at` y `updated_at` se corrigen 6 horas hacia atrás si quedan más de 2 minutos en el futuro respecto a `NOW()` (`bitacora/src/despachos/obtener_viajes.php:427`).

    `SET @bitacora_ahora` es una variable de sesión: no escribe en la base.
  - El `despacho_id` de cada tramo sale de un `LEFT JOIN despachos` por cliente, unidad, folio, número de tramo y fecha (`bitacora/src/despachos/obtener_viajes.php:534`), sin filtrar `despachos.eliminado_at`.
  - `veces_usada`, `es_favorito` y `es_ruta_frecuente` vienen de `tramos_catalogo`, buscado por la firma de la ruta. Una ruta es frecuente desde 5 usos (`bitacora/src/despachos/obtener_viajes.php:138`).
  - `q` busca con `LIKE` sobre la intercalación `utf8mb4_unicode_ci`, que ignora mayúsculas y acentos (`bitacora/src/despachos/obtener_viajes.php:316`). En PostgreSQL, `ILIKE` no ignora acentos; el caso `admin-busqueda` lo deja grabado.
  - Sentry recibe algo solo cuando falla la conexión a la base (`bitacora/src/db/db.php:85`).

### `POST bitacora:src/despachos/reabrir_viaje.php`

- **Entrada:**
  - `viaje_id` (cuerpo JSON, entero, obligatorio)
  - `motivo` (cuerpo JSON, texto de 10 a 500 caracteres, obligatorio)
  - `tramo_ids` (cuerpo JSON, lista de enteros, obligatorio salvo si el viaje está `cancelado`, por defecto `[]`)
- **Lee:** `usuarios(id, email, role, activo)`, `viajes(id, estado)`, `viaje_tramos(id, viaje_id, estado, salida_patio_real, cita_carga_real, salida_carga_real, descarga_real, vacio_real, regreso_origen_real, eliminado_at)`
- **Escribe:** `viaje_tramos.estado`, `viajes.estado`, `+viaje_reaperturas(viaje_id, usuario_id, estado_previo, motivo, tramo_ids)`
- **Respuesta:**
  - `200` viaje o tramos reabiertos; `400` el cuerpo no es JSON, falta `viaje_id`, `motivo` fuera de 10–500 caracteres, `tramo_ids` no es lista, no se eligieron tramos en un viaje no cancelado, o el viaje no queda con ningún tramo activo; `401` sin token, token inválido o expirado, token sin correo, o usuario inexistente o inactivo; `403` cualquier rol que no sea `admin`; `404` el viaje no existe; `405` método distinto de `POST`; `409` algún tramo pedido no es del viaje, está en la papelera o no está en un estado reabrible; `503` falta la tabla `viaje_reaperturas`; `500` error de base de datos
  - envoltura `{ok, message, reapertura_id, viaje_id, estado_previo, estado, tramo_ids, tramos}`; error `{ok: false, error}`
  - orden: `tramo_ids` ascendente (`bitacora/src/despachos/reabrir_viaje.php:219`); `tramos` sin orden (el del `SELECT … FOR UPDATE`, que no tiene `ORDER BY`)
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "message": "Viaje reabierto correctamente.",
    "reapertura_id": 1,
    "viaje_id": 4,
    "estado_previo": "cancelado",
    "estado": "en_curso",
    "tramo_ids": [11],
    "tramos": [{ "id": 11, "estado": "en_curso" }]
  }
  ```

  (armado desde `bitacora/src/despachos/reabrir_viaje.php:309`)
- **Efectos laterales:**
  - Sentry
- **Lo llama:** `bitacora/src/index.html:25031`
- **Notas:**
  - Solo `admin` (`bitacora/src/despachos/reabrir_viaje.php:74`), sin filtro por cliente.
  - Qué tramos se pueden reabrir:
    - si el viaje no está cancelado, solo los tramos `completado`, que vuelven a `en_curso`;
    - si el viaje está `cancelado`, también los tramos `cancelado`: vuelven a `en_curso` si tienen algún real capturado y a `pendiente` si no.

    Todo tramo pedido debe ser del viaje y estar fuera de la papelera (`bitacora/src/despachos/reabrir_viaje.php:156`); si alguno no cumple, responde 409 (`bitacora/src/despachos/reabrir_viaje.php:196`).
  - El estado nuevo del viaje sale de sus tramos activos (`bitacora/src/despachos/reabrir_viaje.php:242`, `bitacora/src/despachos/reabrir_viaje.php:248`):
    - un viaje cancelado con todos sus tramos completados queda `completado`;
    - uno cancelado sin tramos completados ni en curso queda `planificado`;
    - cualquier otro queda `en_curso`.
  - No revisa `viajes.eliminado_at` (`bitacora/src/despachos/reabrir_viaje.php:112`): reabre un viaje que está en la papelera.
  - `$estados_reabribles` tiene los cuatro valores del ENUM de `viajes.estado` (`bitacora/src/despachos/reabrir_viaje.php:127`), así que el 409 de `bitacora/src/despachos/reabrir_viaje.php:128` no puede ocurrir.
  - No hay otra reapertura de viajes en los dos repos (búsqueda de `reabrir` y `reapertura` en el PHP), así que no lleva `duplicada`.
  - Sentry recibe algo solo cuando falla la conexión a la base (`bitacora/src/db/db.php:85`).

### `POST bitacora:src/importaciones/importar_viajes.php?action=plantillas_listar`

- **Entrada:**
  - `action` (URL, texto, obligatorio; si falta en la URL se toma del cuerpo JSON)
  - `cliente_id` (cuerpo JSON, o URL si el método es `GET`; entero, obligatorio)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `import_plantillas_excel(id, cliente_id, nombre, mapeo_json, encabezados_json, activo, updated_at)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` plantillas activas del cliente; `400` falta `action`, falta `cliente_id` o cuerpo JSON inválido en `POST`; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol distinto de `admin`; `404` cliente inexistente o inactivo, o `action` desconocida; `405` método distinto de `GET`, `POST` u `OPTIONS`; `500` error de base o `JWT_SECRET` mal configurado
  - envoltura `{success, message, data}`; `data` es una lista de `{id, cliente_id, nombre, mapeo, encabezados, updated_at}` (`mapeo` y `encabezados` ya decodificados); los errores lanzados como excepción (401, 403, 500) llevan `message` con el prefijo `Error: ` y `data: null`
  - orden: `ORDER BY updated_at DESC, id DESC`
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/importaciones/importar_viajes/POST_action-plantillas_listar/admin.json`
- **Efectos laterales:**
  - `DDL: CREATE TABLE IF NOT EXISTS import_plantillas_excel`
  - `DDL: CREATE TABLE IF NOT EXISTS import_lotes`
  - `DDL: CREATE TABLE IF NOT EXISTS import_lote_errores`
  - Sentry
- **Lo llama:** `bitacora/src/index.html:9713`
- **Notas:** Solo `admin`: `require_admin_user` (`bitacora/src/admin/admin_common.php:73`) se llama en `bitacora/src/importaciones/importar_viajes.php:776`, antes de leer la acción, y responde 401 (`bitacora/src/admin/admin_common.php:76`, `bitacora/src/admin/admin_common.php:97`) o 403 (`bitacora/src/admin/admin_common.php:100`); el rol sale de `usuarios` por el correo del token. Las cinco acciones comparten ese enrutador. El selector va en la URL en el frontend; el código también lo acepta en el cuerpo JSON si falta en la URL (`bitacora/src/importaciones/importar_viajes.php:781`), es decir, `#action=plantillas_listar` hace lo mismo. Con `GET`, todos los parámetros se leen de la URL (`bitacora/src/importaciones/importar_viajes.php:780`). `import_ensure_tables` corre en cada petición autenticada (`bitacora/src/importaciones/importar_viajes.php:777`); con `01_schema.sql` las tres tablas ya existen y no cambia nada. `Access-Control-Allow-Origin: *` lo envían el propio archivo (`bitacora/src/importaciones/importar_viajes.php:9`) y `bitacora/src/admin/admin_common.php:9`. `OPTIONS` responde 200 vacío antes de autenticar (`bitacora/src/importaciones/importar_viajes.php:31`).
  - Ruta nueva: `GET /api/v2/importaciones/plantillas`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md).

### `POST bitacora:src/importaciones/importar_viajes.php?action=plantilla_guardar`

- **Entrada:**
  - `action` (URL, texto, obligatorio; si falta en la URL se toma del cuerpo JSON)
  - `cliente_id` (cuerpo JSON, entero, obligatorio)
  - `nombre` (cuerpo JSON, texto, opcional, por defecto `Plantilla principal`)
  - `mapeo` (cuerpo JSON, objeto campo → encabezado, obligatorio, no vacío)
  - `encabezados` (cuerpo JSON, lista de textos, opcional, por defecto `[]`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `import_plantillas_excel(id, cliente_id, nombre)`
- **Escribe:** `+import_plantillas_excel(cliente_id, nombre, mapeo_json, encabezados_json, created_by_usuario_id, activo)`, `import_plantillas_excel.mapeo_json`, `import_plantillas_excel.encabezados_json`, `import_plantillas_excel.created_by_usuario_id`, `import_plantillas_excel.activo`
- **Respuesta:**
  - `200` plantilla creada o actualizada; `400` falta `action`, falta `cliente_id`, `mapeo` vacío o no es objeto, o cuerpo JSON inválido; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol distinto de `admin`; `404` cliente inexistente o inactivo; `405` método no permitido; `500` error de base (el `message` trae el texto de MariaDB)
  - envoltura `{success, message, data: {id}}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "success": true, "message": "Plantilla guardada", "data": { "id": 1 } }
  ```

  (armado desde `bitacora/src/importaciones/importar_viajes.php:843`)
- **Efectos laterales:**
  - `DDL: CREATE TABLE IF NOT EXISTS import_plantillas_excel`
  - `DDL: CREATE TABLE IF NOT EXISTS import_lotes`
  - `DDL: CREATE TABLE IF NOT EXISTS import_lote_errores`
  - Sentry
- **Lo llama:** `bitacora/src/index.html:10188`
- **Notas:** Upsert por la llave única `(cliente_id, nombre)`: guardar con el mismo nombre reemplaza el mapeo, reactiva la plantilla y sobrescribe `created_by_usuario_id` con quien guardó último (`bitacora/src/importaciones/importar_viajes.php:826`). El frontend siempre manda `nombre` = `Plantilla principal` (`bitacora/src/index.html:10196`), así que en la práctica hay una plantilla por cliente. Mismo enrutador y autenticación (solo `admin`) que `plantillas_listar`.
  - Ruta nueva: `PUT /api/v2/importaciones/plantillas`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md).

### `POST bitacora:src/importaciones/importar_viajes.php?action=sheet_descargar`

- **Entrada:**
  - `action` (URL, texto, obligatorio; si falta en la URL se toma del cuerpo JSON)
  - `url` (cuerpo JSON, texto, obligatorio; debe empezar con `https://docs.google.com/spreadsheets/d/` y un ID de 20 o más caracteres)
- **Lee:** `usuarios(id, email, nombre, role, activo)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` Sheet descargado como `.xlsx`; `400` link inválido, falta `action` o cuerpo JSON inválido; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol distinto de `admin`, o Google responde 401/403 (el Sheet no está compartido por enlace); `404` Google responde 404; `405` método no permitido; `413` el archivo pasa de 25 MB; `422` Google responde otro estado o el cuerpo no es un `.xlsx` (no empieza con `PK`); `500` el servidor no tiene cURL; `502` no conecta con Google, redirección fuera de `*.google.com`/`*.googleusercontent.com` o más de 6 saltos
  - envoltura `{success, message, data: {sheet_id, file_name, size, content_base64}}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "success": true,
    "message": "Sheet descargado",
    "data": {
      "sheet_id": "<id del Sheet>",
      "file_name": "Google Sheets: programacion.xlsx",
      "size": 18342,
      "content_base64": "UEsDBBQ..."
    }
  }
  ```

  (armado desde `bitacora/src/importaciones/importar_viajes.php:862`)
- **Efectos laterales:**
  - `DDL: CREATE TABLE IF NOT EXISTS import_plantillas_excel`
  - `DDL: CREATE TABLE IF NOT EXISTS import_lotes`
  - `DDL: CREATE TABLE IF NOT EXISTS import_lote_errores`
  - `servicio externo: Google Sheets`
  - Sentry
- **Lo llama:** `bitacora/src/index.html:9845`
- **Notas:** Arma la URL de exportación `https://docs.google.com/spreadsheets/d/<id>/export?format=xlsx` (`bitacora/src/importaciones/importar_viajes.php:851`) y la descarga con cURL siguiendo a mano las redirecciones, solo hacia hosts `https` de Google (`bitacora/src/importaciones/importar_viajes.php:286`, `bitacora/src/importaciones/importar_viajes.php:304`). No manda credenciales: solo funciona con Sheets compartidos como «Cualquier persona con el enlace». El frontend interpreta el `.xlsx` en el navegador y luego llama a `preview`. Sin fotografías: la respuesta depende de Google. Mismo enrutador y autenticación (solo `admin`) que `plantillas_listar`.
  - Sin ruta propia. Sustitución: el archivo entra solo como `.xlsx` local (`POST /api/v2/importaciones/hojas`), sin peticiones salientes ni credenciales ajenas. Su retiro se resuelve en el acta de [`migracion-corte`](../specs/migracion-corte/requirements.md) (pregunta 5, fila 28); hasta entonces no está retirado.

### `POST bitacora:src/importaciones/importar_viajes.php?action=preview`

- **Entrada:**
  - `action` (URL, texto, obligatorio; si falta en la URL se toma del cuerpo JSON)
  - `cliente_id` (cuerpo JSON, entero, obligatorio)
  - `plantilla_id` (cuerpo JSON, entero, opcional, por defecto `0`, que se guarda como `NULL`)
  - `archivo_nombre` (cuerpo JSON, texto, opcional, por defecto vacío)
  - `hoja_nombre` (cuerpo JSON, texto, opcional, por defecto vacío)
  - `rows` (cuerpo JSON, lista de objetos, obligatorio, de 1 a 2000 filas)
  - `rows[].source_row` (cuerpo JSON, entero, opcional, por defecto la posición + 2)
  - `rows[].folio` (cuerpo JSON, texto, opcional; si falta se genera `IMP-<unidad>-<AAAAMMDD>-<6 hex>`)
  - `rows[].unidad` (cuerpo JSON, texto, obligatorio por fila: es el `economico` de `unidades`)
  - `rows[].fecha_inicio` (cuerpo JSON, fecha o serial de Excel, obligatorio por fila; acepta también `rows[].fecha`)
  - `rows[].fecha_fin` (cuerpo JSON, fecha, opcional, por defecto `fecha_inicio`)
  - `rows[].tramo_numero` (cuerpo JSON, entero, opcional, por defecto consecutivo por viaje dentro del archivo)
  - `rows[].origen` (cuerpo JSON, texto, obligatorio por fila si falta `lugar_carga`)
  - `rows[].lugar_carga` (cuerpo JSON, texto, obligatorio por fila si falta `origen`)
  - `rows[].destino` (cuerpo JSON, texto, obligatorio por fila)
  - `rows[].ruta` (cuerpo JSON, texto, opcional)
  - `rows[].placas` (cuerpo JSON, texto, opcional)
  - `rows[].id_equipos` (cuerpo JSON, texto, opcional; acepta también `rows[].equipos`)
  - `rows[].operador` (cuerpo JSON, texto, opcional)
  - `rows[].telefono` (cuerpo JSON, texto, opcional)
  - `rows[].salida_patio` (cuerpo JSON, fecha y hora, hora sola `HH:MM` o fracción de día, opcional)
  - `rows[].cita_carga` (cuerpo JSON, fecha y hora, hora sola o fracción de día, opcional)
  - `rows[].salida_carga` (cuerpo JSON, fecha y hora, hora sola o fracción de día, opcional)
  - `rows[].descarga_programada` (cuerpo JSON, fecha y hora, hora sola o fracción de día, opcional)
  - `rows[].requiere_regreso_origen` (cuerpo JSON, booleano o `1`/`si`/`sí`/`true`/`yes`/`x`, opcional, por defecto `0`)
  - `rows[].regreso_origen_programado` (cuerpo JSON, fecha y hora, opcional)
  - `rows[].instrucciones` (cuerpo JSON, texto, opcional)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `viajes(id, cliente_id, unidad_id, folio, fecha_inicio, eliminado_at)`, `unidades(id, economico)`, `viaje_tramos(id, viaje_id, tramo_numero)`
- **Escribe:** `+import_lotes(cliente_id, plantilla_id, usuario_id, archivo_nombre, hoja_nombre, total_filas, filas_validas, filas_error, filas_duplicadas, estado, resumen_json)`, `+import_lote_errores(lote_id, fila, campo, mensaje, valor_original, severidad)`
- **Respuesta:**
  - `200` vista previa generada (aunque haya filas con error); `400` falta `action`, falta `cliente_id`, `rows` vacío o no es lista, más de 2000 filas, o cuerpo JSON inválido; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol distinto de `admin`; `404` cliente inexistente o inactivo; `405` método no permitido; `500` error de base (el `message` trae el texto de MariaDB)
  - envoltura `{success, message, data: {valid_rows, errors, warnings, summary: {total_rows, valid_rows, error_rows, duplicate_rows}, lote_id}}`; cada `valid_rows[]` es la fila normalizada y, si ya existe, lleva `_existing_tramo_id` y `_en_papelera`; `errors[]` es `{row, campo, message, value}`; `warnings[]` es `{row, campo, message, viaje_id, tramo_id}`
  - orden: `valid_rows`, `errors` y `warnings` siguen el orden de `rows` recibido (sin `ORDER BY`)
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/importaciones/importar_viajes/POST_action-preview/admin.json`
- **Efectos laterales:**
  - `DDL: CREATE TABLE IF NOT EXISTS import_plantillas_excel`
  - `DDL: CREATE TABLE IF NOT EXISTS import_lotes`
  - `DDL: CREATE TABLE IF NOT EXISTS import_lote_errores`
  - Sentry
- **Lo llama:** `bitacora/src/index.html:10365`
- **Notas:** Es `lectura-con-escritura`: sirve para consultar (valida las filas contra la base y detecta las ya importadas) pero cada llamada guarda un lote con estado `preview` y sus errores y avisos (`bitacora/src/importaciones/importar_viajes.php:888`, `bitacora/src/importaciones/importar_viajes.php:889`). Si se prefiere tratarlo como `escritura`, Fotografías pasa a `—` y el Ejemplo se arma desde `bitacora/src/importaciones/importar_viajes.php:891`. Una fila cuenta como ya importada si coincide cliente, folio, económico, `fecha_inicio` y `tramo_numero`, también si el viaje está en la papelera (`bitacora/src/importaciones/importar_viajes.php:495`). Consulta `INFORMATION_SCHEMA.COLUMNS` para saber si existe `viajes.eliminado_at` (`bitacora/src/importaciones/importar_viajes.php:96`). Las fechas y horas se interpretan con el reloj y la zona de PHP (UTC en la imagen sin `php.ini`) solo cuando llegan como serial de Excel o texto libre. Mismo enrutador y autenticación (solo `admin`) que `plantillas_listar`.
  - Ruta nueva: `POST /api/v2/importaciones/vistas-previas` (con el libro real en multipart; la inspección de hojas es `POST /api/v2/importaciones/hojas`); mapeo y diferencias en [`docs/api-v2.md`](api-v2.md).

### `POST bitacora:src/importaciones/importar_viajes.php?action=commit`

- **Entrada:**
  - `action` (URL, texto, obligatorio; si falta en la URL se toma del cuerpo JSON)
  - `cliente_id` (cuerpo JSON, entero, obligatorio)
  - `plantilla_id` (cuerpo JSON, entero, opcional, por defecto `0`, que se guarda como `NULL`)
  - `archivo_nombre` (cuerpo JSON, texto, opcional, por defecto vacío)
  - `hoja_nombre` (cuerpo JSON, texto, opcional, por defecto vacío)
  - `rows` (cuerpo JSON, lista de objetos, obligatorio, de 1 a 2000 filas; mismos campos por fila que `preview`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `viajes(id, cliente_id, unidad_id, folio, fecha_inicio, eliminado_at)`, `unidades(id, cliente_id, economico)`, `viaje_tramos(id, viaje_id, tramo_numero)`, `tramos_catalogo(id, cliente_id, firma_ruta)`
- **Escribe:** `+unidades(cliente_id, economico, placas, operador, telefonos, equipos, activo)`, `unidades.placas`, `unidades.operador`, `unidades.telefonos`, `unidades.equipos`, `unidades.activo`, `+viajes(cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, notas, estado, created_by_usuario_id)`, `+viaje_tramos(viaje_id, tramo_numero, origen, lugar_carga, destino, ruta, instrucciones, salida_patio, cita_carga, salida_carga, descarga_programada, requiere_regreso_origen, regreso_origen_programado, estado)`, `tramos_catalogo.veces_usada`, `tramos_catalogo.ruta`, `tramos_catalogo.origen`, `tramos_catalogo.lugar_carga`, `tramos_catalogo.destino`, `+tramos_catalogo(cliente_id, etiqueta, ruta, origen, lugar_carga, destino, firma_ruta, veces_usada, activo)`, `+import_lotes(cliente_id, plantilla_id, usuario_id, archivo_nombre, hoja_nombre, total_filas, filas_validas, filas_error, filas_duplicadas, estado, resumen_json)`, `import_lotes.viajes_creados`, `import_lotes.tramos_creados`, `+import_lote_errores(lote_id, fila, campo, mensaje, valor_original, severidad)`
- **Respuesta:**
  - `200` importación aplicada; `400` falta `action`, falta `cliente_id`, `rows` vacío, más de 2000 filas, cuerpo JSON inválido, o ninguna fila válida nueva; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol distinto de `admin`; `404` cliente inexistente o inactivo; `405` método no permitido; `500` error de base, con `rollback` de la transacción (el `message` trae el texto de MariaDB)
  - envoltura `{success, message, data: {lote_id, summary: {total_rows, valid_rows, error_rows, duplicate_rows, viajes_creados, tramos_creados, viajes_afectados}}}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "success": true,
    "message": "Importacion aplicada correctamente",
    "data": {
      "lote_id": 2,
      "summary": {
        "total_rows": 1,
        "valid_rows": 1,
        "error_rows": 0,
        "duplicate_rows": 0,
        "viajes_creados": 1,
        "tramos_creados": 1,
        "viajes_afectados": 1
      }
    }
  }
  ```

  (armado desde `bitacora/src/importaciones/importar_viajes.php:924`)
- **Efectos laterales:**
  - `DDL: CREATE TABLE IF NOT EXISTS import_plantillas_excel`
  - `DDL: CREATE TABLE IF NOT EXISTS import_lotes`
  - `DDL: CREATE TABLE IF NOT EXISTS import_lote_errores`
  - Sentry
- **Lo llama:** `bitacora/src/index.html:10424`
- **Notas:** Vuelve a validar las filas (no reutiliza el lote de `preview`), omite las ya importadas (`bitacora/src/importaciones/importar_viajes.php:894`) y en una transacción busca o crea la unidad, busca o crea el viaje (estado `planificado`, notas `Importado desde Excel`) y crea el tramo (estado `pendiente`); por cada tramo creado actualiza o agrega la ruta en `tramos_catalogo` (`bitacora/src/importaciones/importar_viajes.php:738`). Solo escribe columnas programadas de `viaje_tramos`, ninguna de monitoreo. Si la unidad ya existe, sobrescribe `placas`, `operador`, `telefonos` y `equipos` con los valores no vacíos del archivo y la reactiva (`activo = 1`) aunque se hubiera dado de baja (`bitacora/src/importaciones/importar_viajes.php:593`, `bitacora/src/importaciones/importar_viajes.php:600`). `plantilla_id` no se valida contra el cliente. Consulta `INFORMATION_SCHEMA.COLUMNS` y `INFORMATION_SCHEMA.TABLES` para decidir qué columnas escribe (`bitacora/src/importaciones/importar_viajes.php:96`, `bitacora/src/importaciones/importar_viajes.php:122`); con el esquema del escenario existen todas. Mismo enrutador y autenticación (solo `admin`) que `plantillas_listar`.
  - Ruta nueva: `POST /api/v2/importaciones/vistas-previas/{id}/confirmaciones`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md).

### `POST bitacora:src/informe/eliminar_informe.php`

- **Entrada:**
  - `id` (cuerpo JSON o formulario, entero, obligatorio)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `informes_guardados(id, created_by_usuario_id)`
- **Escribe:** `-informes_guardados`
- **Respuesta:**
  - `200` informe eliminado; `400` falta `id` o no es numérico (`bitacora/src/informe/eliminar_informe.php:33`); `401` sin token, token inválido o vencido, o usuario inactivo; `404` el informe no existe o, si no es admin, no lo creó ese usuario (`bitacora/src/informe/eliminar_informe.php:80`); `405` método distinto de `POST` (`bitacora/src/informe/eliminar_informe.php:19`), antes de validar la sesión; `500` error SQL
  - envoltura `{success, message}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "success": true, "message": "Informe eliminado correctamente" }
  ```

  (armado desde `bitacora/src/informe/eliminar_informe.php:75`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:18130`
- **Notas:**
  - Ruta nueva: `DELETE /api/v2/informes/{id}`, como retiro lógico con versión (no borrado físico); mapeo y diferencias en [`docs/api-v2.md`](api-v2.md).
  - No revisa el rol: usa `informes_get_auth_user` (`bitacora/src/informe/eliminar_informe.php:22`) y no `informes_get_write_user`, que responde 403 a `lector` (`bitacora/src/informe/informe_auth.php:71`). Un `lector` borra informes.
  - El filtro es por creador: un no admin solo borra los que creó (`bitacora/src/informe/eliminar_informe.php:41`). La rama que filtraría por `usuario_clientes` solo corre si falta la columna `created_by_usuario_id`, y en el esquema existe.
  - Consulta `INFORMATION_SCHEMA.COLUMNS` (`bitacora/src/informe/informe_auth.php:14`).

### `POST bitacora:src/informe/guardar_informe.php`

- **Entrada:**
  - `titulo` (cuerpo JSON o formulario, texto, obligatorio)
  - `datos_informe` (cuerpo JSON o formulario, arreglo u objeto, que se guarda como JSON, o texto, obligatorio)
  - `fecha_despacho` (cuerpo JSON o formulario, texto `AAAA-MM-DD`, `DD-MM-AAAA` o `DD-MM-AA`, opcional, por defecto la fecha de hoy del reloj de PHP, `bitacora/src/informe/guardar_informe.php:37`)
  - `total_despachos`, `a_tiempo`, `con_retraso`, `en_ruta`, `programados`, `total_incidencias` (cuerpo JSON o formulario, enteros, opcionales, por defecto `0`)
  - `operador_monitoreo` (cuerpo JSON o formulario, texto, opcional, por defecto `Desconocido`)
  - `cliente_id` (cuerpo JSON o formulario, entero, opcional, por defecto `NULL`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `informes_guardados(id, fecha_despacho, cliente_id, created_by_usuario_id)`
- **Escribe:** `+informes_guardados(cliente_id, created_by_usuario_id, titulo, fecha_despacho, total_despachos, a_tiempo, con_retraso, en_ruta, programados, total_incidencias, datos_informe, operador_monitoreo)`, `informes_guardados.cliente_id`, `informes_guardados.created_by_usuario_id`, `informes_guardados.titulo`, `informes_guardados.total_despachos`, `informes_guardados.a_tiempo`, `informes_guardados.con_retraso`, `informes_guardados.en_ruta`, `informes_guardados.programados`, `informes_guardados.total_incidencias`, `informes_guardados.datos_informe`, `informes_guardados.operador_monitoreo`
- **Respuesta:**
  - `200` informe insertado (`action: inserted`) o actualizado (`action: updated`); `400` falta `titulo` o `datos_informe` (`bitacora/src/informe/guardar_informe.php:34`); `401` sin token, token inválido o vencido, o usuario inactivo; `405` método distinto de `POST` (`bitacora/src/informe/guardar_informe.php:19`), antes de validar la sesión; `500` error SQL (con `rollback`)
  - envoltura `{success, message, action, id, fecha_despacho}`; los errores son `{success: false, message}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "success": true,
    "message": "Informe guardado correctamente",
    "action": "inserted",
    "id": 4,
    "fecha_despacho": "2026-12-11"
  }
  ```

  (armado desde `bitacora/src/informe/guardar_informe.php:219`; la actualización responde en `bitacora/src/informe/guardar_informe.php:158`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:16281`
- **Notas:**
  - Ruta nueva: `POST /api/v2/informes` y `PUT /api/v2/informes/{id}`; el servidor recalcula la copia y compara la versión. Mapeo y diferencias en [`docs/api-v2.md`](api-v2.md).
  - Filtro `ninguno`: el upsert solo busca y pisa informes del mismo `fecha_despacho`, `cliente_id` y `created_by_usuario_id` del usuario (`bitacora/src/informe/guardar_informe.php:74`), así que no pisa informes ajenos. Pero `cliente_id` sale del cuerpo (`bitacora/src/informe/guardar_informe.php:62`) sin revisar que sea un cliente del usuario: un usuario de un cliente guarda informes a nombre de otro.
  - No revisa el rol: usa `informes_get_auth_user` (`bitacora/src/informe/guardar_informe.php:22`), no `informes_get_write_user`. Un `lector` guarda informes.
  - `informes_guardados.operador_monitoreo` no es una columna de monitoreo según la regla de oro (solo cuentan las de `viaje_tramos` y `seguimiento_despacho`), pero un `lector` puede poner ahí el nombre que quiera.
  - Hay un solo informe por día, cliente y creador: guardar otro el mismo día lo sobrescribe.

### `GET bitacora:src/informe/obtener_informe_detalle.php`

- **Entrada:**
  - `id` (URL, entero, obligatorio)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `informes_guardados(id, cliente_id, created_by_usuario_id, titulo, fecha_creacion, fecha_despacho, total_despachos, a_tiempo, con_retraso, en_ruta, programados, total_incidencias, datos_informe, operador_monitoreo)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` informe encontrado; `404` en cualquier error (`bitacora/src/informe/obtener_informe_detalle.php:95`): falta `id` o no es válido, el informe no existe o el usuario no lo creó, token inválido o vencido, usuario inactivo, o error SQL. Nunca responde `401`.
  - envoltura `{success, message, data}`: `data` es la fila completa (`SELECT *`, `bitacora/src/informe/obtener_informe_detalle.php:36`) más `datos_informe_decoded` si `datos_informe` es JSON válido; en error, `data: null`
  - orden: no devuelve listas propias (las de `datos_informe_decoded` salen como se guardaron)
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/informe/obtener_informe_detalle/GET/admin.json`
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:17868`
- **Notas:**
  - Ruta nueva: `GET /api/v2/informes/{id}`; el cliente solo ve la proyección cerrada. Mapeo y diferencias en [`docs/api-v2.md`](api-v2.md).
  - Filtro `parcial`. Sesión opcional: `informes_get_auth_user($conn, false)` (`bitacora/src/informe/obtener_informe_detalle.php:34`).
  - **Sin token no filtra**: cualquiera lee cualquier informe de cualquier cliente con solo su `id`. Es la falla Alta de `docs/security.md`.
  - Con token de un no admin filtra por creador, `created_by_usuario_id` (`bitacora/src/informe/obtener_informe_detalle.php:40`), no por `usuario_clientes`: un `lector` no ve los informes de su cliente que creó monitoreo.
  - Con token de `admin` no filtra.
  - No revisa el método. Consulta `INFORMATION_SCHEMA.COLUMNS` (`bitacora/src/informe/informe_auth.php:14`).

### `GET bitacora:src/informe/obtener_informes.php`

- **Entrada:**
  - `cliente_ids` (URL, lista de enteros separados por comas, opcional; solo filtra para `admin` y sin sesión; presente pero sin ids válidos, p. ej. `0`, devuelve lista vacía)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `informes_guardados(id, cliente_id, created_by_usuario_id, titulo, fecha_creacion, fecha_despacho, total_despachos, a_tiempo, con_retraso, en_ruta, programados, total_incidencias, operador_monitoreo, datos_informe)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` listado; también `200`, con `data: []` y el mensaje «No hay informes guardados», si la tabla no existe (`bitacora/src/informe/obtener_informes.php:53`); `500` en cualquier excepción, también token inválido o vencido y usuario inactivo (`bitacora/src/informe/obtener_informes.php:153`). Nunca responde `401`.
  - envoltura `{success, message, data, count}`; cada fila trae las columnas leídas con los contadores como enteros, más `datos_informe_decoded` si `datos_informe` es JSON válido
  - orden: `data` por `ORDER BY fecha_creacion DESC` con `LIMIT 100` (`bitacora/src/informe/obtener_informes.php:100`, `bitacora/src/informe/obtener_informes.php:101`); los empates de `fecha_creacion` quedan sin orden. No pagina: no hay `offset`.
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/informe/obtener_informes/GET/admin.json`
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:17650`
- **Notas:**
  - Ruta nueva: `GET /api/v2/informes`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md).
  - Filtro `parcial`. Sesión opcional: `informes_get_auth_user($conn, false)` (`bitacora/src/informe/obtener_informes.php:62`).
  - **Sin token no filtra**: devuelve los informes de todos los clientes, salvo que quien llama mande `cliente_ids` por su cuenta (`bitacora/src/informe/obtener_informes.php:85`). Es la falla Alta de `docs/security.md`.
  - Con token de un no admin filtra por creador, `created_by_usuario_id` (`bitacora/src/informe/obtener_informes.php:69`), e ignora `cliente_ids`. El frontend manda `cliente_ids` para los no admin, sin efecto.
  - Con token de `admin` no filtra, salvo `cliente_ids`.
  - No revisa el método. Consulta `SHOW TABLES` e `INFORMATION_SCHEMA.COLUMNS`.

### `GET bitacora:src/notificaciones/planificaciones.php`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `notificaciones_estado(clave, valor)`, `notificacion_viajes(viaje_id)`, `viajes(id, cliente_id, created_by_usuario_id, fecha_inicio, fecha_fin, created_at, eliminado_at)`, `clientes(id, nombre, activo)`, `notificaciones(id, tipo, cliente_id, creador_usuario_id, lote_fecha, total_viajes, fecha_viaje_desde, fecha_viaje_hasta, registrado_at)`, `notificacion_lecturas(usuario_id, notificacion_id, viajes_leidos)`
- **Escribe:** `+notificaciones_estado(clave, valor)`, `+notificaciones(tipo, cliente_id, creador_usuario_id, lote_fecha, total_viajes, fecha_viaje_desde, fecha_viaje_hasta, ultimo_viaje_id, registrado_at)`, `notificaciones.total_viajes`, `notificaciones.fecha_viaje_desde`, `notificaciones.fecha_viaje_hasta`, `notificaciones.ultimo_viaje_id`, `notificaciones.registrado_at`, `+notificacion_viajes(viaje_id, notificacion_id)`
- **Respuesta:**
  - `200` lista (también si la detección falla: se anota con `error_log` y se listan las ya detectadas); `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol distinto de `admin`; `500` error de SQL al listar o `JWT_SECRET` mal configurado
  - envoltura `{success, message, data, no_leidas}` (`message` vacío si sale bien); en error, `{success, message}`. Cada elemento de `data` es `{id, cliente_id, cliente, creador, lote_fecha, total_viajes, viajes_nuevos, leida, fecha_viaje_desde, fecha_viaje_hasta, registrado_at}`
  - orden: `data` por `n.registrado_at DESC, n.id DESC`, máximo 30 y solo de los últimos 14 días; `no_leidas` cuenta toda la ventana
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/notificaciones/planificaciones/GET/admin.json`
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:16596`, `bitacora/src/index.html:16652`
- **Notas:** Antes de listar, `notif_detectar_planificaciones` (`bitacora/src/notificaciones/planificaciones.php:65`) toma un candado `GET_LOCK('bitacora_notif_planificacion', 0)` (`bitacora/src/notificaciones/notificaciones_lib.php:57`). Si otra petición lo tiene, no detecta. Si no, busca viajes con `id` mayor que la línea base de `notificaciones_estado` (y que el último notificado menos 500), no borrados, de clientes activos y creados por un no `admin` o sin creador (`bitacora/src/notificaciones/notificaciones_lib.php:110`). Los agrupa por cliente, creador y día de registro y hace el upsert de `notificaciones` y el `INSERT` de `notificacion_viajes`. `registrado_at` resta 6 h a un `created_at` que viene adelantado más de 2 min. El `id = LAST_INSERT_ID(id)` del upsert no cambia el id. El `INSERT IGNORE` de la línea base no hace nada si `01_schema.sql` ya la dejó (`bitacora/docker/db/01_schema.sql:689`). `OPTIONS` responde 200 vacío sin sesión (preflight, `bitacora/src/notificaciones/planificaciones.php:19`), y cualquier otro método con sesión de `admin` responde 405.

### `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_leida`

- **Entrada:**
  - `accion` (cuerpo JSON, texto, obligatorio: `marcar_leida`)
  - `id` (cuerpo JSON, entero > 0, obligatorio)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `notificaciones(id, tipo, cliente_id, creador_usuario_id, lote_fecha, total_viajes, fecha_viaje_desde, fecha_viaje_hasta, registrado_at)`, `clientes(id, nombre)`, `notificacion_lecturas(usuario_id, notificacion_id, viajes_leidos)`
- **Escribe:** `+notificacion_lecturas(usuario_id, notificacion_id, viajes_leidos)`, `notificacion_lecturas.viajes_leidos`, `notificacion_lecturas.leida_at`
- **Respuesta:**
  - `200` marcada, con la lista ya actualizada (también si el `id` no existe: no inserta nada); `400` falta `id` o no es positivo; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol distinto de `admin`; `500` error de SQL
  - envoltura `{success, message, data, no_leidas}`, igual que el `GET`
  - orden: `data` por `n.registrado_at DESC, n.id DESC`, máximo 30 y solo de los últimos 14 días
- **Ejemplo:**

  ```json
  {
    "success": true,
    "message": "",
    "data": [
      {
        "id": 1,
        "cliente_id": 2,
        "cliente": "Logística Bajío",
        "creador": "Editor Bajío",
        "lote_fecha": "2026-12-11",
        "total_viajes": 2,
        "viajes_nuevos": 0,
        "leida": true,
        "fecha_viaje_desde": "2026-12-11",
        "fecha_viaje_hasta": "2026-12-12",
        "registrado_at": "2026-12-11 09:00:00"
      }
    ],
    "no_leidas": 0
  }
  ```

  (armado desde `bitacora/src/notificaciones/planificaciones.php:87`; cada elemento, desde `bitacora/src/notificaciones/notificaciones_lib.php:237`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:17009`
- **Notas:** Guarda en `notificacion_lecturas` cuántos viajes tenía el lote al leerlo (`bitacora/src/notificaciones/notificaciones_lib.php:287`). No vuelve a detectar planificaciones: solo el `GET` detecta. Una `accion` desconocida o ausente responde 400 «Acción no válida.».

### `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_leidas`

- **Entrada:**
  - `accion` (cuerpo JSON, texto, obligatorio: `marcar_leidas`)
  - `ids` (cuerpo JSON, lista de enteros > 0, obligatorio, al menos uno válido; solo cuentan los primeros 100)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `notificaciones(id, tipo, cliente_id, creador_usuario_id, lote_fecha, total_viajes, fecha_viaje_desde, fecha_viaje_hasta, registrado_at)`, `clientes(id, nombre)`, `notificacion_lecturas(usuario_id, notificacion_id, viajes_leidos)`
- **Escribe:** `+notificacion_lecturas(usuario_id, notificacion_id, viajes_leidos)`, `notificacion_lecturas.viajes_leidos`, `notificacion_lecturas.leida_at`
- **Respuesta:**
  - `200` marcadas, con la lista ya actualizada; `400` sin ids válidos; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol distinto de `admin`; `500` error de SQL
  - envoltura `{success, message, data, no_leidas}`, igual que el `GET`
  - orden: `data` por `n.registrado_at DESC, n.id DESC`, máximo 30 y solo de los últimos 14 días
- **Ejemplo:**

  ```json
  { "success": true, "message": "", "data": [], "no_leidas": 0 }
  ```

  (armado desde `bitacora/src/notificaciones/planificaciones.php:87`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:16953`
- **Notas:** Lo usa el aviso emergente para marcar las notificaciones que muestra. No detecta planificaciones.

### `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_todas`

- **Entrada:**
  - `accion` (cuerpo JSON, texto, obligatorio: `marcar_todas`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `notificaciones(id, tipo, cliente_id, creador_usuario_id, lote_fecha, total_viajes, fecha_viaje_desde, fecha_viaje_hasta, registrado_at)`, `clientes(id, nombre)`, `notificacion_lecturas(usuario_id, notificacion_id, viajes_leidos)`
- **Escribe:** `+notificacion_lecturas(usuario_id, notificacion_id, viajes_leidos)`, `notificacion_lecturas.viajes_leidos`, `notificacion_lecturas.leida_at`
- **Respuesta:**
  - `200` marcadas, con la lista ya actualizada; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol distinto de `admin`; `500` error de SQL
  - envoltura `{success, message, data, no_leidas}`, igual que el `GET`
  - orden: `data` por `n.registrado_at DESC, n.id DESC`, máximo 30 y solo de los últimos 14 días
- **Ejemplo:**

  ```json
  { "success": true, "message": "", "data": [], "no_leidas": 0 }
  ```

  (armado desde `bitacora/src/notificaciones/planificaciones.php:87`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:16992`
- **Notas:** Marca todas las notificaciones de la ventana de 14 días (`bitacora/src/notificaciones/notificaciones_lib.php:282`), no solo las 30 listadas. No detecta planificaciones.

### `POST bitacora:src/origen_destino/actualizar_origen_destino.php`

- **Entrada:**
  - `folio` (cuerpo JSON, texto, obligatorio)
  - `unidad` (cuerpo JSON, texto: el económico, obligatorio)
  - `fechaProgramada` (cuerpo JSON, fecha `YYYY-MM-DD` o texto que entienda `DateTime`, obligatorio)
  - `origen` (cuerpo JSON, texto, opcional, por defecto `""`)
  - `lugarCarga` o `lugar_carga` (cuerpo JSON, texto, opcional, por defecto `""`)
  - `destino` (cuerpo JSON, texto, opcional, por defecto `""`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `despachos(cliente_id, unidad_id, folio, fecha_programada)`, `unidades(id, economico)`
- **Escribe:** `+despacho_origen_destino(folio, unidad, fecha_programada, origen, lugar_carga, destino)`, `despacho_origen_destino.origen`, `despacho_origen_destino.lugar_carga`, `despacho_origen_destino.destino`
- **Respuesta:**
  - `200` guardado; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol `lector`, o (si no es `admin`) ningún despacho de sus clientes tiene ese folio, económico y fecha; `500` método distinto de `POST` (se revisa antes que la sesión), cuerpo no JSON, faltan `folio`, `unidad` o `fechaProgramada`, o error de SQL
  - envoltura `{success, message, id}` (`id` = `insert_id` de la conexión, o 0)
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "success": true, "message": "Origen, carga y destino actualizados correctamente.", "id": 1 }
  ```

  (armado desde `bitacora/src/origen_destino/actualizar_origen_destino.php:150`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:12535`
- **Notas:** Para un no `admin` exige un despacho de sus clientes con ese folio, económico y fecha (`bitacora/src/origen_destino/actualizar_origen_destino.php:80`), y el upsert usa esa misma llave `(folio, unidad, fecha_programada)` (`bitacora/docker/db/01_schema.sql:389`). La tabla no tiene `cliente_id`: si dos clientes comparten folio y económico el mismo día, comparten la fila. Un campo vacío sobrescribe el valor guardado con `""`. `origen`, `lugar_carga` y `destino` son datos programados; la feature decide si monitoreo conserva este ajuste o se vuelve una solicitud de edición. `db_column_exists_od` consulta `INFORMATION_SCHEMA.COLUMNS` (`despacho_origen_destino.lugar_carga`). `editor` solo llega con un token del Planificador si las dos apps comparten `JWT_SECRET`.

### `GET bitacora:src/origen_destino/obtener_origen_destino.php`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `despacho_origen_destino(folio, unidad, fecha_programada, origen, lugar_carga, destino)`, `despachos(cliente_id, unidad_id, folio, fecha_programada)`, `unidades(id, economico)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` lista (vacía para un usuario sin clientes); `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `500` error de SQL o `JWT_SECRET` mal configurado
  - envoltura `{success, message, data, count}`; cada elemento de `data` es `{folio, unidad, fecha_programada, origen, lugar_carga, destino}`
  - orden: `data` por `fecha_programada DESC, unidad ASC` (el desempate entre folios del mismo día y unidad queda sin orden)
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/origen_destino/obtener_origen_destino/GET/admin.json`
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:14066`
- **Notas:** Para un no `admin` solo devuelve las filas con un despacho de sus clientes con el mismo folio, económico y fecha (`EXISTS`, `bitacora/src/origen_destino/obtener_origen_destino.php:45`); sin clientes, `1 = 0`. Las filas sin despacho que coincida solo las ve `admin`. No mira `despachos.eliminado_at`. No revisa el método. El frontend agrega `?_=<ms>`, que el PHP ignora. `db_column_exists_od` consulta `INFORMATION_SCHEMA.COLUMNS` (`bitacora/src/origen_destino/obtener_origen_destino.php:55`). `editor` solo llega con un token del Planificador si las dos apps comparten `JWT_SECRET`.

### `POST bitacora:src/seguimiento/actualizar_fecha_programada.php`

- **Entrada:**
  - `folio` (cuerpo JSON, texto, obligatorio)
  - `unidad` (cuerpo JSON, texto: el económico, obligatorio)
  - `fechaProgramadaActual` (cuerpo JSON, fecha `YYYY-MM-DD` o texto que entienda `DateTime`, obligatorio)
  - `fechaProgramadaNueva` (cuerpo JSON, fecha `YYYY-MM-DD` o texto que entienda `DateTime`, obligatorio)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `seguimiento_despacho(id, cliente_id, despacho_id, folio, unidad, fecha_programada)`, `despachos(id, cliente_id)`
- **Escribe:** `seguimiento_despacho.fecha_programada`
- **Respuesta:**
  - `200` fecha actualizada; `200` «La fecha no cambió» si las dos fechas son iguales (sale antes de buscar el registro, `bitacora/src/seguimiento/actualizar_fecha_programada.php:58`); `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol `lector`; `500` método distinto de `POST` (se revisa antes que la sesión), cuerpo no JSON, faltan campos, el registro no existe o no es de un cliente del usuario, ya existe un seguimiento con la fecha nueva, ninguna fila afectada o error de SQL (las excepciones sin código salen 500 por `informes_exception_code`)
  - envoltura `{success, message}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "success": true, "message": "Fecha programada actualizada de 2026-12-11 a 2026-12-12" }
  ```

  (armado desde `bitacora/src/seguimiento/actualizar_fecha_programada.php:141`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:12666`
- **Notas:** El acceso se comprueba con `informes_sql_clientes` sobre `COALESCE(s.cliente_id, d.cliente_id)` (`bitacora/src/seguimiento/actualizar_fecha_programada.php:71`) y el `UPDATE` usa la misma llave única `(folio, unidad, fecha_programada)`, así que toca la fila comprobada. Un registro de otro cliente responde 500 «No se encontró el registro…», no 403. Solo cambia `seguimiento_despacho.fecha_programada`: no toca `despachos.fecha_programada`, y el frontend actualiza Google Sheets después con otro endpoint. `editor` es monitoreo en la Bitácora y su login lo rechaza: solo llega aquí con un token del Planificador si las dos apps comparten `JWT_SECRET`.

### `POST bitacora:src/seguimiento/guardar_seguimiento.php`

- **Entrada:**
  - `folio` (cuerpo JSON, texto, obligatorio)
  - `unidad` (cuerpo JSON, texto: el económico, obligatorio)
  - `fechaProgramada` (cuerpo JSON, fecha `YYYY-MM-DD` o texto que entienda `DateTime`, obligatorio)
  - `despachoId` o `despacho_id` (cuerpo JSON, entero ≥ 1, opcional, por defecto 0)
  - `clienteId` o `cliente_id` (cuerpo JSON, entero, opcional, por defecto 0: solo acota la búsqueda del despacho)
  - `unidadId` o `unidad_id` (cuerpo JSON, entero, opcional, por defecto 0: solo acota la búsqueda del despacho)
  - `tramoNumero` (cuerpo JSON, entero, opcional, por defecto 0)
  - `operadorMonitoreoId` (cuerpo JSON, texto, opcional, por defecto `""`)
  - `gpsValidacionEstado` (cuerpo JSON, texto, opcional, por defecto `""`)
  - `gpsValidacionTimestamp` (cuerpo JSON, fecha y hora, opcional, por defecto `null`)
  - `realCarga` (cuerpo JSON, fecha y hora, opcional, por defecto `null`)
  - `realSalida` (cuerpo JSON, fecha y hora, opcional, por defecto `null`)
  - `realDescarga` (cuerpo JSON, fecha y hora, opcional, por defecto `null`)
  - `realVacio` (cuerpo JSON, fecha y hora, opcional, por defecto `null`)
  - `requiereRegresoOrigen` (cuerpo JSON, booleano o entero, opcional, por defecto 0)
  - `regresoOrigenProgramado` (cuerpo JSON, fecha y hora, opcional, por defecto `null`)
  - `regresoOrigenReal` (cuerpo JSON, fecha y hora, opcional, por defecto `null`)
  - `citaCarga` (cuerpo JSON, fecha y hora, opcional, por defecto `null`)
  - `citaSalida` (cuerpo JSON, fecha y hora, opcional, por defecto `null`)
  - `citaDescarga` (cuerpo JSON, fecha y hora, opcional, por defecto `null`)
  - `confirmacionEntrega` (cuerpo JSON, texto, opcional, por defecto `null`)
  - `estatus` (cuerpo JSON, texto, opcional, por defecto `""`)
  - `estatus_especial` (cuerpo JSON, texto, opcional, por defecto `null`)
  - `observaciones` (cuerpo JSON, texto, opcional, por defecto `""`)
  - `incidencias` (cuerpo JSON, lista de `{tipo, severidad, fecha, direccion}`, opcional, por defecto `[]`; reemplaza todas las del seguimiento)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `despachos(id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero)`, `unidades(id, economico)`, `seguimiento_despacho(id, despacho_id, folio, unidad, fecha_programada)`
- **Escribe:** `+seguimiento_despacho(cliente_id, despacho_id, folio, unidad, fecha_programada, operador_monitoreo, gps_estado, gps_timestamp, real_carga, real_salida, real_descarga, real_vacio, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, cita_carga, cita_salida, cita_descarga, confirmacion_entrega, estatus, estatus_especial, observaciones)`, `seguimiento_despacho.cliente_id`, `seguimiento_despacho.despacho_id`, `seguimiento_despacho.operador_monitoreo`, `seguimiento_despacho.gps_estado`, `seguimiento_despacho.gps_timestamp`, `seguimiento_despacho.real_carga`, `seguimiento_despacho.real_salida`, `seguimiento_despacho.real_descarga`, `seguimiento_despacho.real_vacio`, `seguimiento_despacho.requiere_regreso_origen`, `seguimiento_despacho.regreso_origen_programado`, `seguimiento_despacho.regreso_origen_real`, `seguimiento_despacho.cita_carga`, `seguimiento_despacho.cita_salida`, `seguimiento_despacho.cita_descarga`, `seguimiento_despacho.confirmacion_entrega`, `seguimiento_despacho.estatus`, `seguimiento_despacho.estatus_especial`, `seguimiento_despacho.observaciones`, `-seguimiento_incidencias`, `+seguimiento_incidencias(seguimiento_id, tipo, severidad, fecha, direccion)`
- **Respuesta:**
  - `200` guardado; `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `403` rol `lector`, o (si no es `admin`) el despacho resuelto no existe o no es de un cliente del usuario; `500` método distinto de `POST` (se revisa antes que la sesión), cuerpo no JSON, faltan `folio`, `unidad` o `fechaProgramada`, o error de SQL (p. ej. el upsert choca con la llave `uq_seguimiento_despacho`)
  - envoltura `{success, message, id}` (`id` = `seguimiento_despacho.id`; `null` en error)
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "success": true, "message": "Seguimiento guardado correctamente", "id": 1 }
  ```

  (armado desde `bitacora/src/seguimiento/guardar_seguimiento.php:528`)
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:14035`, `bitacora/src/index.html:14329`
- **Notas:**
  - Regla de oro: `informes_get_write_user` solo rechaza `lector` (`bitacora/src/informe/informe_auth.php:73`), así que un `editor` escribe `operador_monitoreo`, `gps_*`, los `real_*`, `regreso_origen_real` y las incidencias de seguimiento. Solo alcanzable con un token del Planificador si las dos apps comparten `JWT_SECRET` en producción; el humano no lo sabe, queda por confirmar.
  - Filtro `parcial`: para un no `admin` comprueba que el despacho resuelto sea de uno de sus clientes (`bitacora/src/seguimiento/guardar_seguimiento.php:292`), pero no filtra la fila que el upsert toca. Cuando llega `despachoId`, `resolve_despacho` devuelve ese despacho sin cotejarlo con `folio`, `unidad` y `fechaProgramada` (`bitacora/src/seguimiento/guardar_seguimiento.php:74`), y el `INSERT … ON DUPLICATE KEY UPDATE` choca por la llave única `(folio, unidad, fecha_programada)` (`bitacora/docker/db/01_schema.sql:346`). Con el `despachoId` de un despacho propio sin seguimiento y el folio, unidad y fecha del seguimiento de otro cliente, sobrescribe esa fila (le pone `cliente_id` y `despacho_id` propios) y borra y reemplaza sus incidencias (`bitacora/src/seguimiento/guardar_seguimiento.php:446`). Lo mismo pasa sin `despachoId` si dos clientes comparten folio y económico el mismo día: la llave no incluye el cliente.
  - Con varios tramos el mismo día (mismo folio, unidad y fecha), todos guardan sobre la misma fila por esa llave: el último `despachoId` gana o el upsert falla con `uq_seguimiento_despacho`.
  - No revisa `despachos.eliminado_at`: guarda seguimiento de despachos en la papelera.
  - `db_column_exists` consulta `INFORMATION_SCHEMA.COLUMNS` (`seguimiento_despacho.requiere_regreso_origen`, `bitacora/src/seguimiento/guardar_seguimiento.php:298`); con el esquema del escenario, la columna existe.
  - El frontend agrega `?_=<ms>` a la URL; el PHP lo ignora.

### `GET bitacora:src/seguimiento/obtener_seguimiento.php`

- **Entrada:**
  - `cliente_ids` (URL, lista de enteros separados por comas, opcional; si viene sin ningún id válido, p. ej. `0`, la respuesta sale vacía)
  - `despacho_ids` (URL, lista de enteros separados por comas, opcional; si viene sin ningún id válido, la respuesta sale vacía)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `seguimiento_despacho(id, cliente_id, despacho_id, folio, unidad, fecha_programada, operador_monitoreo, gps_estado, gps_timestamp, real_carga, real_salida, real_descarga, real_vacio, requiere_regreso_origen, regreso_origen_programado, regreso_origen_real, cita_carga, cita_salida, cita_descarga, confirmacion_entrega, estatus, estatus_especial, observaciones)`, `despachos(id, cliente_id, tramo_numero)`, `seguimiento_incidencias(seguimiento_id, tipo, severidad, fecha, direccion)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` lista (vacía para un usuario sin clientes); `401` sin token, token inválido o vencido, usuario inexistente o inactivo; `500` error de SQL o `JWT_SECRET` mal configurado
  - envoltura `{success, message, data, count}`; cada elemento de `data` es una fila con las columnas leídas, más `tramo_numero` (0 sin despacho) e `incidencias` (texto `tipo | severidad | fecha | direccion` unido con `;;`, o `null`)
  - orden: `data` por `s.fecha_programada DESC, s.unidad ASC` (el desempate entre folios del mismo día y unidad queda sin orden); dentro de `incidencias`, sin orden (`GROUP_CONCAT` sin `ORDER BY`)
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/seguimiento/obtener_seguimiento/GET/admin.json`
- **Efectos laterales:** Sentry
- **Lo llama:** `bitacora/src/index.html:14038`, `bitacora/src/index.html:14261`
- **Notas:** El filtro es `informes_sql_clientes` sobre `COALESCE(s.cliente_id, d_match.cliente_id)` (`bitacora/src/seguimiento/obtener_seguimiento.php:73`): un no `admin` sin clientes recibe `1 = 0`, y una fila sin cliente ni despacho solo la ve `admin`. `cliente_ids` y `despacho_ids` se suman con `AND` a ese filtro, así que no lo amplían. El frontend manda `cliente_ids` (o `0`) para los no `admin`, `despacho_ids` con los despachos cargados y `?_=<ms>`, que el PHP ignora. No revisa el método. `db_column_exists` consulta `INFORMATION_SCHEMA.COLUMNS` (`bitacora/src/seguimiento/obtener_seguimiento.php:98`). `editor` solo llega con un token del Planificador si las dos apps comparten `JWT_SECRET`.

### `POST bitacora:src/usuarios/login.php`

- **Entrada:**
  - `username` (cuerpo JSON, texto, obligatorio salvo que venga `email`; se pasa a minúsculas)
  - `email` (cuerpo JSON, texto, opcional; solo se usa si `username` falta o viene vacío)
  - `password` (cuerpo JSON, texto, obligatorio; se recorta con `trim`)
- **Lee:** `usuarios(id, email, password_hash, nombre, role, activo)`, `usuario_tabs(usuario_id, tab_index)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `unidades(economico, cliente_id, activo)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` clave correcta de un usuario `admin` o `lector` activo; `401` correo inexistente o clave incorrecta (`bitacora/src/usuarios/login.php:237`); `403` usuario con `activo` ≠ 1 (`bitacora/src/usuarios/login.php:242`) o rol `editor` (`bitacora/src/usuarios/login.php:249`); `422` falta el correo o la clave (`bitacora/src/usuarios/login.php:212`); `400` método distinto de `POST` (`bitacora/src/usuarios/login.php:188`), cuerpo que no es JSON, falla de la base o `JWT_SECRET` mal configurado: todo error sin código propio sale 400 (`bitacora/src/usuarios/login.php:283`); `500` error fatal de PHP (`bitacora/src/usuarios/login.php:32`); `200` vacío a `OPTIONS`; `302` a `https://` si `FORCE_HTTPS` está activo y la petición llega sin HTTPS (`bitacora/config/environment.php:69`)
  - envoltura `{success, message, user: {id, username, nombre, role, cliente, clientes: [{id, nombre}], unidades: [], tabs: []}, token, expires_at}`. Con error solo trae `{success: false, message}`, sin `user` ni `token`
  - orden: `user.clientes` por `clientes.nombre ASC`; `user.unidades` por `unidades.economico ASC` (`DISTINCT`), y `["*"]` para `admin`; `user.tabs` por `usuario_tabs.tab_index ASC` (`bitacora/src/usuarios/login.php:69`), o la lista fija por rol
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/usuarios/login/POST/admin.json`
- **Efectos laterales:**
  - Sentry (solo con `SENTRY_DSN` configurado y si falla la conexión a la base: `bitacora/src/db/db.php:85`)
- **Lo llama:** `bitacora/src/index.html:11293`
- **Notas:**
  - Al `editor` lo rechaza con 403 después de comprobar su clave: en la Bitácora `editor` es monitoreo y no tiene login. Por eso el caso `editor-un-cliente` saca su token del login del Planificador.
  - `lector` no lee `usuario_tabs`: siempre recibe `[0, 1, 2, 3, 4]`. `admin` recibe sus filas de `usuario_tabs` tal cual, o `[0..7]` si no tiene ninguna. `session.php` le suma además 5, 6 y 7 (ver ese endpoint).
  - `user.cliente` es el nombre del único cliente, o los nombres unidos con `", "`. Solo cuenta clientes activos, y unidades activas de esos clientes. Un `lector` sin clientes entra con `clientes: []`, `unidades: []` y `cliente: ""`.
  - El token es HS256 con `sub`, `email`, `role`, `iat`, `nbf` y `exp`, y dura 8 h (`bitacora/src/auth/jwt.php:28`). No trae `iss` ni `aud`: con el mismo `JWT_SECRET`, la Bitácora acepta un token del Planificador y al revés.
  - La clave se recorta (`bitacora/src/usuarios/login.php:208`): una clave con espacios al principio o al final no se compara tal cual. Dato de paridad para `migracion-auth-roles`.
  - El inactivo recibe 403 en el login y 401 en `session.php`.
  - No escribe nada: ni último acceso ni intentos fallidos.
  - CORS `*` en `bitacora/src/usuarios/login.php:11`, enviado antes de todo, también en los errores.
  - **No se porta (`migracion-auth-roles`):** Clerk reemplaza el login. La app nueva no tiene `POST /api/v2/auth/login`; el usuario entra con la misma contraseña, porque su hash bcrypt se importa a Clerk (`tracker-api clerk`), y la sesión la da `GET /api/v2/auth/yo`.

### `GET bitacora:src/usuarios/session.php`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_tabs(usuario_id, tab_index)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `unidades(economico, cliente_id, activo)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` token válido de un `admin` o `lector` activo, con un token nuevo; `401` sin token (`bitacora/src/usuarios/session.php:191`), token sin `email`, o usuario inexistente o inactivo (`bitacora/src/usuarios/session.php:220`); `403` rol `editor` (`bitacora/src/usuarios/session.php:227`); `400` método distinto de `GET` (`bitacora/src/usuarios/session.php:182`), token mal formado, con firma incorrecta o vencido, falla de la base o `JWT_SECRET` mal configurado (`bitacora/src/usuarios/session.php:258`); `500` error fatal de PHP; `200` vacío a `OPTIONS`; `302` con `FORCE_HTTPS` activo y sin HTTPS (`bitacora/config/environment.php:69`)
  - envoltura `{success, message, user: {id, username, nombre, role, cliente, clientes: [{id, nombre}], unidades: [], tabs: []}, token, expires_at}`. Con error trae `user`, `token` y `expires_at` en `null`
  - orden: `user.clientes` por `clientes.nombre ASC`; `user.unidades` por `unidades.economico ASC` (`DISTINCT`), y `["*"]` para `admin`; `user.tabs` por `usuario_tabs.tab_index ASC`; a un `admin` le suma 5, 6 y 7 si faltan y vuelve a ordenar
- **Ejemplo:** `api/tests/fixtures/paridad/bitacora/src/usuarios/session/GET/admin.json`
- **Efectos laterales:**
  - Sentry (solo con `SENTRY_DSN` configurado y si falla la conexión a la base: `bitacora/src/db/db.php:85`)
- **Lo llama:** `bitacora/src/index.html:9050`
- **Notas:**
  - Sesión deslizante: cada llamada firma un token nuevo de 8 h (`bitacora/src/usuarios/session.php:249`), y el frontend lo guarda y lo renueva antes de que venza.
  - Un token inválido o vencido responde **400, no 401**. `jwt_decode_payload` lanza la excepción con código 401 (`bitacora/src/auth/jwt.php:47`, `bitacora/src/auth/jwt.php:67`), pero el `catch` solo mira `http_response_code()`. `migracion-auth-roles` decide si conserva ese 400.
  - Busca al usuario por el `email` del token y lee el rol de la base. Un token del Planificador sirve si las dos apps comparten `JWT_SECRET`, pero `editor` igual recibe 403.
  - A un `admin` con filas en `usuario_tabs` le suma las tabs 5, 6 y 7 (`bitacora/src/usuarios/session.php:85`). El login no lo hace, así que la misma cuenta puede ver tabs distintas tras el login y tras `session.php`.
  - CORS `*` en `bitacora/src/usuarios/session.php:10`.
  - **No se porta (`migracion-auth-roles`):** Clerk reemplaza la sesión deslizante (renueva su token solo). Su equivalente es `GET /api/v2/auth/yo`, y un token inválido o vencido responde **401** `sin_sesion`, no el 400 de aquí.

### `POST planificador:src/api/planificador.php?action=login`

- **Entrada:**
  - `username` (cuerpo JSON, texto, obligatorio salvo que venga `email`; se pasa a minúsculas)
  - `email` (cuerpo JSON, texto, opcional: se usa si falta `username`)
  - `password` (cuerpo JSON, texto, obligatorio)
- **Lee:** `usuarios(id, email, password_hash, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `usuario_tabs(usuario_id, tab_index)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` correo y clave correctos y usuario activo, de cualquier rol; `400` el cuerpo no es JSON, o falta el correo o la clave; `401` correo inexistente o clave incorrecta; `403` usuario desactivado (solo con la clave correcta), o `Origin`/`Referer` no permitidos (`RequestValidator`, producción); `405` método fuera de `GET`, `POST`, `PUT`, `DELETE` (producción); `500` `JWT_SECRET` vacío o de menos de 32 caracteres, o falla de la base
  - envoltura `{ok, user: {id, email, nombre, role, clientes: [{id, nombre}], cliente, tabs}, token, expires_at}`; los errores, `{ok: false, error}`
  - orden: `user.clientes` por `nombre ASC` (`admin`: todos los clientes activos; los demás: sus clientes activos de `usuario_clientes`); `user.tabs` por `tab_index ASC`, o las del rol si no tiene filas (`lector`: 3 a 7; los demás: 0 a 7)
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/planificador/POST_action-login/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:3799`
- **Notas:**
  - No revisa el rol: da token también a `editor` (en el Planificador, un cliente que captura), a diferencia del login de la Bitácora, que lo rechaza (`bitacora/src/usuarios/login.php:247`). `user.cliente` es el nombre del cliente solo si tiene exactamente uno.
  - Token HS256 de 8 horas (`planificador/src/api/planificador.php:85`) con `sub`, `email` y `role`; las demás acciones releen el usuario y su rol de la base por el correo del token. Se firma con `JWT_SECRET`, o con `API_KEY` si falta (`planificador/src/api/planificador.php:74`). Si la Bitácora usa el mismo `JWT_SECRET`, acepta este token: así se obtiene el de `editor-un-cliente`. `token` y `expires_at` (reloj de PHP) se normalizan.
  - Común a todo `planificador.php`: sin `action` en la URL corre `write` (`planificador/src/api/planificador.php:1151`). `RequestValidator::validateRequest` (`planificador/src/api/planificador.php:1148`) responde 204 a `OPTIONS` y, en producción, rechaza un `Origin` fuera de `ALLOWED_ORIGINS` o un `Referer` de otro host (403) y otros métodos (405). Refleja el `Origin` permitido (`planificador/src/RequestValidator.php:72`), nunca `*`: no es `cors-abierto`. Además `json_response` borra todos los encabezados con `header_remove()` (`planificador/src/api/planificador.php:44`), así que solo el preflight lleva `Access-Control-Allow-Origin`; una petición real desde otro origen falla en el navegador. El script no manda `Origin` ni `Referer`, así que las fotografías salen con `cors` nulo.
  - `password_verify` solo corre si el correo existe: la diferencia de tiempo delata qué correos existen.
  - **No se porta (`migracion-auth-roles`):** Clerk reemplaza el login, también para los clientes que capturan (rol `cliente_editor` en la app nueva).

### `GET planificador:src/api/planificador.php?action=read&tipo=clientes`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `usuario_tabs(usuario_id, tab_index)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` lista de clientes; `401` sin token, token inválido o vencido, o usuario inexistente o inactivo; `403` `Origin`/`Referer` no permitidos (producción); `405` método no permitido (producción); `500` `JWT_SECRET` mal configurado o falla de la base
  - envoltura `{ok, data: [{id, nombre}]}`; los errores, `{ok: false, error}`
  - orden: `nombre ASC`; solo clientes con `activo = 1`
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/planificador/GET_action-read_tipo-clientes/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - Filtro `parcial`: con clientes, solo los suyos (`planificador/src/api/planificador.php:554`). No filtra cuando el usuario no es `admin` y no tiene ningún cliente activo en `usuario_clientes`: `allowed_cliente_ids` (`planificador/src/api/planificador.php:526`) devuelve una lista vacía, igual que para `admin`, y la consulta va sin filtro (`planificador/src/api/planificador.php:567`). Ese usuario ve todos los clientes activos.
  - Ningún frontend lo llama: la lista de clientes del usuario ya llega en `user.clientes` del login.
  - Sin ruta propia. Sustitución: los clientes del usuario en `GET /api/v2/auth/yo`. Lo prueba `auth_usuario.rs::r1_yo_devuelve_nombre_correo_rol_y_clientes_sin_cache`. Su retiro se resuelve en el acta de [`migracion-corte`](../specs/migracion-corte/requirements.md) (pregunta 5, fila 47 de su matriz); hasta entonces no está retirado.

### `GET planificador:src/api/planificador.php?action=read&tipo=usuarios`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `usuario_tabs(usuario_id, tab_index)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` lista de lectores; `401` sin token, token inválido o vencido, o usuario inexistente o inactivo; `403` `Origin`/`Referer` no permitidos (producción); `405` método no permitido (producción); `500` falla de la consulta (el mensaje lleva el error de MariaDB, `planificador/src/api/planificador.php:605`)
  - envoltura `{ok, data}` con filas posicionales `[correo, "", rol, cliente, pestañas, "TRUE" o "FALSE", nombre]`; una fila por lector y cliente; la clave siempre va vacía; `pestañas` es el `GROUP_CONCAT` de `tab_index` o `"3,4,5,6,7"` si no tiene filas
  - orden: `c.nombre ASC, u.email ASC` (sin filtro, el lector sin clientes sale con cliente `""` al principio); pestañas en `tab_index` ascendente
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/planificador/GET_action-read_tipo-usuarios/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - Filtro `parcial`: con clientes, solo los lectores de sus clientes (`planificador/src/api/planificador.php:580`). No filtra cuando el usuario no es `admin` y no tiene clientes activos (`allowed_cliente_ids` vacío): ve el correo, el nombre, el cliente y el estado de todos los lectores de todos los clientes (`planificador/src/api/planificador.php:602`).
  - Solo lista `role = 'lector'` (`planificador/src/api/planificador.php:592`) y no filtra `activo`: los lectores inactivos salen con `"FALSE"`.
  - `retiro-propuesto`: ningún frontend lo llama (`planificador/src/index.html` solo usa `read` con `logistica` y `directorio_monitoreo`). Es lo que quedó de la hoja «Usuarios» de Google Sheets. La administración de usuarios se porta en `migracion-administracion` desde `bitacora/src/admin/`, solo para `admin` y con roles en el servidor; este contrato (filas posicionales con la clave vacía, lectores de todos los clientes para quien no tiene clientes) no tiene equivalente.

### `GET planificador:src/api/planificador.php?action=read&tipo=directorio_monitoreo`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `usuario_tabs(usuario_id, tab_index)`, `directorio_monitoreo(id, cliente_id, nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones, activo)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` lista de contactos (vacía para un no `admin` sin clientes); `401` sin token, token inválido o vencido, o usuario inexistente o inactivo; `403` `Origin`/`Referer` no permitidos (producción); `405` método no permitido (producción); `500` falla de la consulta (con el error de MariaDB)
  - envoltura `{ok, data}` con filas posicionales `[cliente, nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones, "TRUE", id]`; solo contactos con `activo = 1`; los nulos salen `""`
  - orden: `c.nombre ASC, dm.nombre ASC`
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/planificador/GET_action-read_tipo-directorio_monitoreo/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:6381`
- **Notas:**
  - Este sí filtra bien: un no `admin` sin clientes recibe una lista vacía (`1 = 0`, `planificador/src/api/planificador.php:630`). No revisa `clientes.activo`.
  - Lee la misma tabla que `GET bitacora:src/contactos/obtener_directorio_monitoreo.php`, pero con otra forma (filas posicionales) y otro orden: no se marca `duplicada`.
  - Ruta nueva: `GET /api/v2/contactos`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `GET planificador:src/api/planificador.php?action=read&tipo=logistica`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `usuario_tabs(usuario_id, tab_index)`, `despachos(id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, planificador_creado_at, planificador_editado_at, planificador_campos_editados, eliminado_at)`, `unidades(id, economico, placas, equipos, operador, telefonos)`, `despacho_lectores(despacho_id, usuario_id)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` lista de despachos; `401` sin token, token inválido o vencido, o usuario inexistente o inactivo; `403` `Origin`/`Referer` no permitidos (producción); `405` método no permitido (producción); `500` falla de la consulta o del `ALTER TABLE` (con el error de MariaDB)
  - envoltura `{ok, data}` con filas posicionales de 25 valores: `[fecha_programada, folio, economico, placas, equipos, operador, telefonos, ruta, origen, lugar_carga, destino, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, instrucciones, cliente, lectores, unidad_id, cliente_id, despacho_id, tramo_numero, planificador_creado_at, planificador_editado_at, planificador_campos_editados]`; los nulos salen `""`, los ids como enteros y `planificador_campos_editados` nulo como `"[]"`; `lectores` son los correos de `despacho_lectores` en orden alfabético unidos con `" / "`; excluye `eliminado_at` no nulo; sin paginar
  - orden: `d.fecha_programada DESC, u.economico ASC, d.tramo_numero ASC` (el desempate entre despachos con la misma fecha, económico y tramo, de distinto folio o cliente, no está definido)
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/planificador/GET_action-read_tipo-logistica/admin.json`
- **Efectos laterales:**
  - DDL: ALTER TABLE despachos
- **Lo llama:** `planificador/src/index.html:3855`, `planificador/src/index.html:4031`, `planificador/src/index.html:6957`
- **Notas:**
  - Filtro `parcial`: con clientes, solo los suyos (`planificador/src/api/planificador.php:675`). No filtra cuando el usuario no es `admin` y no tiene clientes activos (`allowed_cliente_ids` vacío): ve los despachos de todos los clientes, con unidades, operadores y teléfonos.
  - `ensure_planificador_edit_columns` (`planificador/src/api/planificador.php:672`) hace `SHOW COLUMNS FROM despachos` (`planificador/src/api/planificador.php:254`) y agrega con `ALTER TABLE` las columnas `planificador_*` que falten. Con `planificador.sql` en el escenario ya existen y no cambia nada: por eso es `lectura`.
  - Lee `despachos`, la tabla vieja de un renglón por tramo, no `viajes`/`viaje_tramos`. Sin paginar: en producción devuelve todos los despachos no borrados.
  - Sin ruta propia. Sustitución: `GET /api/v2/viajes`, `GET /api/v2/viajes/{id}` y `GET /api/v2/despachos`. Lo prueba `lectura_paridad.rs::r22_r23_e4_cada_fotografia_con_su_usuario_y_las_correcciones_de_v2`. Su retiro se resuelve en el acta de [`migracion-corte`](../specs/migracion-corte/requirements.md) (pregunta 5, fila 50 de su matriz); hasta entonces no está retirado.

### `POST planificador:src/api/planificador.php?action=write#tipo=usuarios`

- **Entrada:**
  - `tipo` (cuerpo JSON, texto, obligatorio: `usuarios`)
  - `rows` (cuerpo JSON, arreglo de 1 a 1000 filas posicionales, obligatorio)
  - `rows[][0]` correo (cuerpo JSON, texto, obligatorio; sin él la fila se salta)
  - `rows[][1]` clave (cuerpo JSON, texto, obligatorio; sin ella la fila se salta; solo se usa al crear)
  - `rows[][2]` rol (cuerpo JSON, texto, opcional, por defecto `lector`; sin validar, salvo el `ENUM` de la columna)
  - `rows[][3]` nombre del cliente (cuerpo JSON, texto, obligatorio salvo que quien llama tenga exactamente un cliente, que entonces se usa siempre)
  - `rows[][4]` pestañas (cuerpo JSON, texto con números separados por comas, opcional, por defecto `3,4,5,6,7`)
  - `rows[][5]` activo (cuerpo JSON, texto, opcional, por defecto `TRUE`; `FALSE` desactiva)
  - `rows[][6]` nombre (cuerpo JSON, texto, opcional, por defecto la parte del correo antes de `@`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, slug, activo)`, `usuario_tabs(usuario_id, tab_index)`
- **Escribe:** `+usuarios(email, password_hash, nombre, role, activo)`, `usuarios.nombre`, `usuarios.role`, `usuarios.activo`, `+clientes(nombre, slug, activo)`, `+usuario_clientes(usuario_id, cliente_id)`, `-usuario_tabs`, `+usuario_tabs(usuario_id, tab_index)`
- **Respuesta:**
  - `200` filas procesadas (las incompletas se saltan sin error); `400` el cuerpo no es JSON, `rows` no es arreglo, está vacío o tiene más de 1000 filas (se revisa antes que el token), o `tipo` no soportado; `401` sin token, token inválido o vencido, o usuario inexistente o inactivo; `403` `Origin`/`Referer` no permitidos (producción); `405` método no permitido (producción); `500` falla de la base, p. ej. un rol fuera del `ENUM` (todo en una transacción que se deshace)
  - envoltura `{ok, count}`; los errores, `{ok: false, error}` (con el error de MariaDB, `planificador/src/api/planificador.php:780`)
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "count": 1 }
  ```

  (armado desde `planificador/src/api/planificador.php:1097`)
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - Falla Grave ya anotada en `docs/security.md`: cualquier sesión, aun `lector`, crea usuarios con la clave que quiera y, por el `ON DUPLICATE KEY UPDATE` (`planificador/src/api/planificador.php:773`), cambia `role`, `activo` y `nombre` de cualquier usuario existente, también el suyo y los de `admin`. Además: liga a ese usuario con un cliente (`planificador/src/api/planificador.php:798`), le borra y reescribe las pestañas (`planificador/src/api/planificador.php:804`) y crea el cliente si no existe (`planificador/src/api/planificador.php:767`).
  - Filtro `ninguno`: nunca revisa que el usuario que toca sea de sus clientes. Si quien llama tiene exactamente un cliente, el cliente de la fila se fuerza al suyo (`planificador/src/api/planificador.php:753`), pero el upsert por correo alcanza a cualquier usuario. Con 0 o 2 o más clientes, el cliente sale de la fila: quien llama puede crear un usuario ligado a cualquier cliente y entrar con él a sus datos.
  - Método del ID: el código acepta cualquiera de los cuatro, y el frontend llama `action=write` con `POST` (`planificador/src/index.html:6342`). Sin `action` en la URL, un `POST` con este cuerpo también llega aquí.
  - `retiro-propuesto`: ningún frontend lo llama y, tal como está, es una escalada de privilegios. Nada lo reemplaza: la administración de usuarios se porta en `migracion-administracion`, solo para `admin` y con roles decididos en el servidor, no por el cuerpo de la petición.

### `POST planificador:src/api/planificador.php?action=write#tipo=logistica`

- **Entrada:**
  - `tipo` (cuerpo JSON, texto, obligatorio: `logistica`)
  - `rows` (cuerpo JSON, arreglo de 1 a 1000 filas posicionales, obligatorio)
  - `rows[][0]` fecha programada (cuerpo JSON, texto `AAAA-MM-DD` o `DD/MM/AAAA`, opcional, por defecto hoy por el reloj de PHP)
  - `rows[][1]` folio (cuerpo JSON, texto, opcional, por defecto `""`)
  - `rows[][2]` económico (cuerpo JSON, texto, obligatorio; sin él la fila se salta)
  - `rows[][3]` placas (cuerpo JSON, texto, opcional)
  - `rows[][4]` equipos (cuerpo JSON, texto, opcional)
  - `rows[][5]` operador (cuerpo JSON, texto, obligatorio; sin él la fila se salta)
  - `rows[][6]` teléfonos (cuerpo JSON, texto, opcional)
  - `rows[][7]` ruta (cuerpo JSON, texto, opcional)
  - `rows[][8]` origen (cuerpo JSON, texto, opcional)
  - `rows[][9]` lugar de carga (cuerpo JSON, texto, opcional)
  - `rows[][10]` destino (cuerpo JSON, texto, opcional)
  - `rows[][11]` salida de patio programada (cuerpo JSON, fecha y hora, opcional, por defecto nula)
  - `rows[][12]` cita de carga (cuerpo JSON, fecha y hora, opcional, por defecto nula)
  - `rows[][13]` salida de carga programada (cuerpo JSON, fecha y hora, opcional, por defecto nula)
  - `rows[][14]` descarga programada (cuerpo JSON, fecha y hora, opcional, por defecto nula)
  - `rows[][15]` instrucciones (cuerpo JSON, texto, opcional)
  - `rows[][16]` nombre del cliente (cuerpo JSON, texto, obligatorio salvo que quien llama tenga exactamente un cliente, que entonces se usa siempre)
  - `rows[][17]` correo de un lector (cuerpo JSON, texto, opcional)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, slug, activo)`, `usuario_tabs(usuario_id, tab_index)`, `unidades(id, cliente_id, economico)`, `despachos(id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero)`
- **Escribe:** `+clientes(nombre, slug, activo)`, `+unidades(cliente_id, economico, placas, operador, telefonos, equipos, activo)`, `unidades.placas`, `unidades.operador`, `unidades.telefonos`, `unidades.equipos`, `unidades.activo`, `+despachos(cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, planificador_creado_at)`, `despachos.ruta`, `despachos.origen`, `despachos.lugar_carga`, `despachos.destino`, `despachos.instrucciones`, `despachos.salida_patio_programada`, `despachos.cita_carga`, `despachos.salida_carga_programada`, `despachos.descarga_programada`, `despachos.legacy_key`, `+despacho_lectores(despacho_id, usuario_id)`
- **Respuesta:**
  - `200` filas guardadas (las incompletas se saltan sin error); `400` el cuerpo no es JSON, `rows` no es arreglo, está vacío o tiene más de 1000 filas (se revisa antes que el token), o `tipo` no soportado; `401` sin token, token inválido o vencido, o usuario inexistente o inactivo; `403` `Origin`/`Referer` no permitidos (producción); `405` método no permitido (producción); `500` falla de la base o del `ALTER TABLE` (con el error de MariaDB, `planificador/src/api/planificador.php:927`; transacción deshecha)
  - envoltura `{ok, count}`; los errores, `{ok: false, error}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "count": 3 }
  ```

  (armado desde `planificador/src/api/planificador.php:1097`)
- **Efectos laterales:**
  - DDL: ALTER TABLE despachos
- **Lo llama:** ninguno
- **Notas:**
  - Filtro `parcial`: si quien llama no es `admin` y tiene exactamente un cliente, el de la fila se fuerza al suyo (`planificador/src/api/planificador.php:851`). Con 0 o 2 o más clientes, el cliente sale de la fila sin revisarlo (`planificador/src/api/planificador.php:849`) y `get_or_create_cliente` lo crea si no existe (`planificador/src/api/planificador.php:860`). El upsert sobrescribe los horarios programados de despachos y el operador y las placas de unidades de ese otro cliente.
  - No revisa el rol: un `lector` escribe. Solo la interfaz se lo impide (`planificador/src/index.html:3665`).
  - `tramo_numero` lo calcula la petición, contando filas con el mismo cliente, folio, unidad y fecha: reenviar una sola fila siempre pisa el tramo 1.
  - Escribe solo columnas programadas de `despachos`; ninguna columna de monitoreo.
  - Ningún frontend lo llama hoy: el Planificador crea viajes con `api/viajes.php?action=crear`. Por eso `migracion-portal-cliente` no le da ruta propia.
  - Sin ruta propia. Sustitución: `POST /api/v2/viajes`, que crea el viaje, sus tramos y sus despachos en una operación. Lo prueba `portal_cliente_programar.rs::r11_r20_r21_r22_guarda_el_viaje_completo_en_una_operacion`. Sin carga por lote: la de Excel es de `migracion-importar-informes`. Su retiro se resuelve en el acta de [`migracion-corte`](../specs/migracion-corte/requirements.md) (pregunta 5, fila 52 de su matriz); hasta entonces no está retirado.

### `POST planificador:src/api/planificador.php?action=write#tipo=directorio_monitoreo`

- **Entrada:**
  - `tipo` (cuerpo JSON, texto, obligatorio: `directorio_monitoreo`)
  - `rows` (cuerpo JSON, arreglo de 1 a 1000 filas posicionales, obligatorio)
  - `rows[][0]` nombre del cliente (cuerpo JSON, texto, obligatorio salvo que quien llama tenga exactamente un cliente, que entonces se usa siempre)
  - `rows[][1]` nombre del contacto (cuerpo JSON, texto, obligatorio; sin él la fila se salta)
  - `rows[][2]` cargo (cuerpo JSON, texto, opcional)
  - `rows[][3]` área (cuerpo JSON, texto, opcional)
  - `rows[][4]` prioridad (cuerpo JSON, texto, opcional)
  - `rows[][5]` teléfonos (cuerpo JSON, texto, opcional)
  - `rows[][6]` correos (cuerpo JSON, texto, opcional; se pasan a minúsculas)
  - `rows[][7]` acciones (cuerpo JSON, texto, opcional)
  - `rows[][8]` observaciones (cuerpo JSON, texto, opcional)
  - `rows[][9]` activo (cuerpo JSON, texto, opcional, por defecto `TRUE`; `FALSE` desactiva)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, slug, activo)`, `usuario_tabs(usuario_id, tab_index)`
- **Escribe:** `+clientes(nombre, slug, activo)`, `+directorio_monitoreo(cliente_id, nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones, activo, legacy_key)`, `directorio_monitoreo.nombre`, `directorio_monitoreo.cargo`, `directorio_monitoreo.area`, `directorio_monitoreo.prioridad`, `directorio_monitoreo.telefonos`, `directorio_monitoreo.correos`, `directorio_monitoreo.acciones`, `directorio_monitoreo.observaciones`, `directorio_monitoreo.activo`
- **Respuesta:**
  - `200` filas guardadas (las incompletas se saltan sin error); `400` el cuerpo no es JSON, `rows` no es arreglo, está vacío o tiene más de 1000 filas (se revisa antes que el token), o `tipo` no soportado; `401` sin token, token inválido o vencido, o usuario inexistente o inactivo; `403` cliente que no es suyo (solo si tiene 2 o más clientes), o `Origin`/`Referer` no permitidos (producción); `405` método no permitido (producción); `500` falla de la base (con el error de MariaDB, `planificador/src/api/planificador.php:1060`; transacción deshecha)
  - envoltura `{ok, count}`; los errores, `{ok: false, error}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "count": 1 }
  ```

  (armado desde `planificador/src/api/planificador.php:1097`)
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:6340`, `planificador/src/index.html:6441`
- **Notas:**
  - Filtro `parcial`: con exactamente un cliente, el de la fila se fuerza al suyo (`planificador/src/api/planificador.php:989`); con 2 o más, responde 403 si el cliente no es suyo (`planificador/src/api/planificador.php:1009`; el cliente nuevo que alcanzó a crear se deshace con la transacción). No revisa nada cuando quien llama no es `admin` y no tiene clientes: escribe en el directorio de cualquier cliente, y crea el cliente si no existe.
  - No revisa el rol: un `lector` escribe. Solo la interfaz se lo impide (`planificador/src/index.html:3665`).
  - El `ON DUPLICATE KEY UPDATE` (`planificador/src/api/planificador.php:1033`) necesita una llave única en `legacy_key`, que `01_schema.sql` más `planificador.sql` no tienen (`db/migrations/README.md`: «Sin UNIQUE hasta ver el volcado»): en el escenario, cada guardado inserta filas nuevas, y el frontend manda la lista completa (`planificador/src/index.html:6441`), así que duplica contactos. En producción, a confirmar.
  - Ruta nueva: `POST /api/v2/contactos` y `PATCH /api/v2/contactos/{id}`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `POST planificador:src/api/planificador.php?action=delete_contact`

- **Entrada:**
  - `id` (cuerpo JSON, entero mayor que 0, obligatorio)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `usuario_tabs(usuario_id, tab_index)`, `directorio_monitoreo(id, cliente_id, activo)`
- **Escribe:** `directorio_monitoreo.activo`
- **Respuesta:**
  - `200` contacto desactivado; `400` el cuerpo no es JSON o `id` no es un entero positivo; `401` sin token, token inválido o vencido; `403` rol `lector`, usuario no `admin` sin clientes (o inactivo con token válido), o `Origin`/`Referer` no permitidos (producción); `404` contacto inexistente, ya inactivo o de un cliente que no es suyo; `405` método distinto de `POST` (se revisa primero); `500` falla de la base
  - envoltura `{ok, id}`; los errores, `{ok: false, error}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "id": 2 }
  ```

  (armado desde `planificador/src/api/planificador.php:1144`)
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:6884`
- **Notas:**
  - Borrado lógico: `activo = 0` (`planificador/src/api/planificador.php:1127`). Para un no `admin` agrega `cliente_id IN (…)` de sus clientes (`planificador/src/api/planificador.php:1129`): un contacto de otro cliente da 404, no 403.
  - Ruta nueva: `DELETE /api/v2/contactos/{id}`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `GET planificador:src/api/sheets.php`

- **Entrada:** ninguna
- **Lee:** ninguna
- **Escribe:** ninguna
- **Respuesta:**
  - `410` siempre, con cualquier método y sin mirar parámetros ni token (`planificador/src/api/sheets.php:9`)
  - envoltura `{ok: false, error}`
  - orden: no devuelve listas
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/sheets/GET/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - `sin-sesion` inofensivo: responde un texto fijo («Google Sheets ya no esta disponible…», `planificador/src/api/sheets.php:13`), sin datos ni base.
  - `retiro-propuesto`: es el aviso de que Google Sheets se reemplazó por la base de datos. Nada lo reemplaza: no hay nada que portar.
  - **Choque con R22:** R22 pide que cada lectura con fotografías tenga al menos una con estado 2xx, y este endpoint siempre responde 410. El implementer decide: una excepción en la prueba para un endpoint que siempre responde un 4xx fijo, o no grabarlo (el vocabulario de Fotografías no tiene un motivo para eso).

### `GET planificador:src/api/test.php?action=read`

- **Entrada:**
  - `tipo` (URL, texto, opcional, por defecto `logistica`; debe ser `logistica`, `contactos`, `usuarios` o `directorio_monitoreo`)
- **Lee:** ninguna
- **Escribe:** ninguna
- **Respuesta:**
  - `200` si pasa la validación; `400` `tipo` fuera de la lista; `403` el `Origin` (o `http://localhost` si no llega) no está en `ALLOWED_ORIGINS`, o `Referer` de otro host (producción); `405` método fuera de `GET`, `POST`, `PUT`, `DELETE` (producción); en producción los errores solo dicen `An error occurred`
  - envoltura `{ok, message, action, tipo, environment, api_key_configured, config: {spreadsheet_id_length, credentials_file_exists, allowed_origins}}`; los errores, `{ok: false, error}`
  - orden: `config.allowed_origins` en el orden de `ALLOWED_ORIGINS`
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/test/GET_action-read/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - `diagnostico`: sin sesión publica el entorno (`planificador/src/api/test.php:33`), si hay `API_KEY` configurada (`planificador/src/api/test.php:34`), la longitud de `SPREADSHEET_ID` (`planificador/src/api/test.php:36`), si existe el archivo de credenciales de Google (`planificador/src/api/test.php:37`) y la lista de orígenes permitidos (`planificador/src/api/test.php:38`). No toca la base (no incluye `db.php`). Ya está en `docs/security.md` (Baja).
  - Sin `action` corre `read` (`planificador/src/api/test.php:9`). Si no llega `Origin`, finge `http://localhost` (`planificador/src/api/test.php:12`): la respuesta lleva `Access-Control-Allow-Origin: http://localhost` (reflejado, no `*`) cuando ese origen está permitido, como con el valor por defecto de `ALLOWED_ORIGINS` (`planificador/src/config.php:76`). Si producción lo quitó, responde 403 sin `Origin`, pero basta mandar un `Origin` permitido.
  - `retiro-propuesto`: es una prueba de la época de Google Sheets que no lee ni escribe nada; ya se quitó en la rama `dev` del Planificador. Nada lo reemplaza: la salud de la app nueva la da `GET /api/v2/salud`, sin exponer configuración.

### `GET planificador:src/api/test.php?action=write`

- **Entrada:** ninguna
- **Lee:** ninguna
- **Escribe:** ninguna
- **Respuesta:**
  - `200` si pasa la validación; `403` el `Origin` (o `http://localhost` si no llega) no está en `ALLOWED_ORIGINS`, o `Referer` de otro host (producción); `405` método fuera de `GET`, `POST`, `PUT`, `DELETE` (producción); en producción los errores solo dicen `An error occurred`
  - envoltura `{ok, message, action, environment}`; los errores, `{ok: false, error}`
  - orden: no devuelve listas
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/test/GET_action-write/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - A pesar del nombre, no escribe: responde un mensaje fijo y el entorno (`planificador/src/api/test.php:42`). `diagnostico` por publicar el entorno sin sesión; el resto, como en `GET planificador:src/api/test.php?action=read`.
  - `retiro-propuesto`: misma razón que `GET planificador:src/api/test.php?action=read`; nada lo reemplaza.

### `GET planificador:src/api/viajes.php?action=listar`

- **Entrada:**
  - `cliente_id` (URL, entero, opcional; si viene, se exige acceso a ese cliente)
  - `unidad_id` (URL, entero, opcional)
  - `fecha_desde` (URL, fecha `YYYY-MM-DD` o `DD/MM/YYYY`, opcional)
  - `fecha_hasta` (URL, fecha, opcional)
  - `estado` (URL, texto, opcional; solo `planificado`, `en_curso`, `completado` o `cancelado`; otro valor se ignora)
  - `limit` (URL, entero, opcional, por defecto `50`, máximo `200`)
  - `offset` (URL, entero, opcional, por defecto `0`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `viajes(id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id, created_at, updated_at)`, `unidades(id, economico, operador)`, `viaje_tramos(id, viaje_id, estado, salida_patio, descarga_programada)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` lista; `401` sin token, token inválido o vencido, o usuario inexistente o inactivo; `403` un no `admin` sin clientes asignados, o `cliente_id` de un cliente ajeno; `404` método distinto de `GET`; `500` `JWT_SECRET` no configurado o error de base
  - envoltura `{ok, viajes, total, limit, offset}`; cada viaje con los campos de `map_viaje_row` más `total_tramos`, `primera_salida` y `ultima_descarga`; error `{ok: false, error}`
  - orden: `viajes` por `ORDER BY v.fecha_inicio DESC, v.created_at DESC`, sin desempate por `id`
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/viajes/GET_action-listar/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:5936`
- **Notas:**
  - Pagina con `limit`/`offset` (`planificador/src/api/viajes.php:1050`): lleva el caso `admin-pagina-2`.
  - No filtra la papelera ni los cancelados: no mira `v.eliminado_at` (`planificador/src/api/viajes.php:1103`), así que un cliente ve sus viajes eliminados.
  - `admin` ve todo, también viajes de clientes inactivos (`planificador/src/api/viajes.php:330`); un no `admin` solo ve los clientes activos de `usuario_clientes` (`planificador/src/api/viajes.php:281`) y, sin ninguno, recibe 403 (`planificador/src/api/viajes.php:334`).
  - `total` se cuenta sin los `JOIN` de la lista (`planificador/src/api/viajes.php:1131`).
  - `primera_salida` y `ultima_descarga` ignoran tramos `cancelado` (`planificador/src/api/viajes.php:1102`), pero no los que están en la papelera.
  - El enrutador acepta `POST` con `?_method=PUT|DELETE` (`planificador/src/api/viajes.php:4238`) y pide sesión antes de elegir la acción (`planificador/src/api/viajes.php:4243`): cualquier acción sin token responde 401. No manda `Access-Control-Allow-Origin` ni usa `RequestValidator`: no es `cors-abierto`.

### `GET planificador:src/api/viajes.php?action=obtener`

- **Entrada:**
  - `viaje_id` (URL, entero, obligatorio)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `viajes`, `unidades(id, economico, operador)`, `viaje_tramos`, `viaje_incidencias(id, viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, creado_por, created_at)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` viaje con tramos e incidencias; `400` falta `viaje_id`; `401` sin token o sesión inválida; `403` viaje de un cliente ajeno; `404` viaje inexistente, o método distinto de `GET`; `500` error de base
  - envoltura `{ok, viaje}`; `viaje` con los campos de `map_viaje_row` y `tramos` (campos de `map_tramo_row`, cada uno con `incidencias`)
  - orden: `tramos` por `ORDER BY tramo_numero ASC`; `incidencias` por `ORDER BY tramo_id ASC, fecha ASC`, sin desempate
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/viajes/GET_action-obtener/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:6035`
- **Notas:**
  - Responde 404 antes de revisar el cliente (`planificador/src/api/viajes.php:1179`, `planificador/src/api/viajes.php:1183`): un cliente distingue los ids que existen de los que no.
  - No filtra la papelera: devuelve viajes y tramos con `eliminado_at` (`planificador/src/api/viajes.php:1166`, `planificador/src/api/viajes.php:1189`). Los tramos traen los reales y el GPS (lectura).
  - Antes de leer incidencias hace `SHOW TABLES LIKE 'viaje_incidencias'` (`planificador/src/api/viajes.php:1209`).

### `GET planificador:src/api/viajes.php?action=unidades`

- **Entrada:**
  - `cliente_id` (URL, entero, obligatorio)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `unidades(id, cliente_id, economico, placas, operador, telefonos, equipos, activo)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` lista; `400` falta `cliente_id`; `401` sin token o sesión inválida; `403` cliente ajeno (también un no `admin` sin clientes); `404` método distinto de `GET`; `500` error de base
  - envoltura `{ok, unidades}`; cada unidad `{id, economico, placas, operador, telefonos, equipos}`
  - orden: `ORDER BY economico ASC`
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/viajes/GET_action-unidades/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:5880`
- **Notas:**
  - Solo unidades `activo = 1`. No devuelve `operador_id`.
  - `admin` puede pedir cualquier `cliente_id`, aunque no exista: 200 con lista vacía (`planificador/src/api/viajes.php:2064`).

### `PUT planificador:src/api/viajes.php?action=actualizar_unidad`

- **Entrada:**
  - `unidad_id` (cuerpo JSON, entero, opcional; sin él se busca por `cliente_id` + `economico`)
  - `cliente_id` (cuerpo JSON, entero, opcional; obligatorio sin `unidad_id`)
  - `economico` (cuerpo JSON, texto, opcional; obligatorio sin `unidad_id`)
  - `placas` (cuerpo JSON, texto, opcional; vacío guarda `NULL`)
  - `telefonos` (cuerpo JSON, texto, opcional; vacío guarda `NULL`)
  - `equipos` (cuerpo JSON, texto, opcional; vacío guarda `NULL`)
  - `operador_id` (cuerpo JSON, entero, opcional; mayor que 0 y del catálogo activo del cliente de la unidad)
  - `operador` (cuerpo JSON, texto, opcional; solo se usa si no viene `operador_id`)
  - `economico_nuevo` (cuerpo JSON, texto, opcional; no vacío)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `unidades(id, cliente_id, economico, placas, operador, operador_id, telefonos, equipos, activo)`, `operadores(id, cliente_id, nombre, activo)`
- **Escribe:** `unidades.placas`, `unidades.telefonos`, `unidades.equipos`, `unidades.operador`, `unidades.operador_id`, `unidades.economico`
- **Respuesta:**
  - `200` unidad actualizada; `400` JSON inválido, falta `unidad_id` o (`cliente_id` + `economico`), `operador_id` ≤ 0, operador de otro cliente o inactivo, `economico_nuevo` vacío, o ningún campo que cambiar; `401` sin token o sesión inválida; `403` rol `lector` o unidad de un cliente ajeno; `404` unidad no encontrada, o método distinto; `409` otra unidad activa del cliente ya tiene ese `economico`; `500` falta la tabla `operadores` o error de base
  - envoltura `{ok, unidad}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "unidad": {
      "id": 3,
      "cliente_id": 2,
      "economico": "LB-201",
      "placas": "GTO2015",
      "operador": "Carlos Ramírez Vega",
      "operador_id": 2,
      "telefonos": "4775550101",
      "equipos": "GPS-77120"
    }
  }
  ```

  (armado desde `planificador/src/api/viajes.php:2254`)
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:4840`
- **Notas:**
  - Busca la unidad sin mirar `activo`: también edita unidades inactivas.
  - El duplicado de `economico_nuevo` solo mira unidades activas (`planificador/src/api/viajes.php:2205`), pero el `UNIQUE (cliente_id, economico)` incluye las inactivas: chocar con una inactiva da 500 con el error de MariaDB.
  - Con `operador_id` hace `SHOW TABLES LIKE 'operadores'` (`planificador/src/api/viajes.php:2150`).
  - Ruta nueva: `PATCH /api/v2/unidades/{id}`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `PUT planificador:src/api/viajes.php?action=actualizar_despacho`

- **Entrada:**
  - `despacho_id` (cuerpo JSON, entero, obligatorio)
  - `folio` (cuerpo JSON, texto, opcional; no vacío)
  - `ruta` (cuerpo JSON, texto, opcional)
  - `origen` (cuerpo JSON, texto, opcional)
  - `lugar_carga` (cuerpo JSON, texto, opcional)
  - `destino` (cuerpo JSON, texto, opcional)
  - `instrucciones` (cuerpo JSON, texto, opcional)
  - `salida_patio_programada` (cuerpo JSON, fecha y hora, opcional)
  - `cita_carga` (cuerpo JSON, fecha y hora, opcional)
  - `salida_carga_programada` (cuerpo JSON, fecha y hora, opcional)
  - `descarga_programada` (cuerpo JSON, fecha y hora, opcional)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `despachos(id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, planificador_creado_at, planificador_editado_at, planificador_campos_editados, eliminado_at)`, `viaje_tramos(id, viaje_id, tramo_numero)`, `viajes(id, cliente_id, unidad_id, folio, estado)`
- **Escribe:** `despachos.ruta`, `despachos.origen`, `despachos.lugar_carga`, `despachos.destino`, `despachos.instrucciones`, `despachos.salida_patio_programada`, `despachos.cita_carga`, `despachos.salida_carga_programada`, `despachos.descarga_programada`, `despachos.folio`, `despachos.planificador_editado_at`, `despachos.planificador_editado_por_usuario_id`, `despachos.planificador_campos_editados`, `viaje_tramos.ruta`, `viaje_tramos.origen`, `viaje_tramos.lugar_carga`, `viaje_tramos.destino`, `viaje_tramos.instrucciones`, `viaje_tramos.salida_patio`, `viaje_tramos.cita_carga`, `viaje_tramos.salida_carga`, `viaje_tramos.descarga_programada`, `viajes.folio`
- **Respuesta:**
  - `200` despacho actualizado; `400` JSON inválido, falta `despacho_id`, `folio` vacío, o ningún campo; `401` sin token o sesión inválida; `403` rol `lector`, despacho de un cliente ajeno, o tramo no capturado hoy (también para `admin`); `404` despacho inexistente o en la papelera, o método distinto; `409` el folio nuevo ya existe para la unidad; `500` error de base o del `ALTER TABLE`
  - envoltura `{ok, despacho, tramos_sincronizados, folio_actualizado}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "despacho": {
      "id": 12,
      "folio": "LB-0300",
      "tramo_numero": 1,
      "ruta": "LEO-AGS",
      "origen": "Patio León",
      "lugar_carga": "Planta Silao",
      "destino": "Almacén Aguascalientes",
      "instrucciones": null,
      "salida_patio_programada": "2026-12-12 06:00:00",
      "cita_carga": "2026-12-12 07:00:00",
      "salida_carga_programada": "2026-12-12 08:30:00",
      "descarga_programada": "2026-12-12 12:00:00",
      "planificador_editado_at": "2026-12-11 12:00:00",
      "planificador_campos_editados": "[\"ruta\"]"
    },
    "tramos_sincronizados": 1,
    "folio_actualizado": false
  }
  ```

  (armado desde `planificador/src/api/viajes.php:2780`)
- **Efectos laterales:**
  - DDL: ALTER TABLE despachos
- **Lo llama:** `planificador/src/index.html:5194`
- **Notas:**
  - Edición directa solo el día de la captura: compara la fecha de `planificador_creado_at` (o `fecha_programada`), que pone MariaDB, con `date("Y-m-d")` de PHP (`planificador/src/api/viajes.php:2540`). Al grabar escrituras con el reloj de MariaDB fijo y el de PHP real, el resultado depende del día. Pasado el día, el frontend usa `crear_solicitud_edicion`.
  - Sincroniza `viaje_tramos` por (cliente, unidad, folio, `tramo_numero`) sin fecha (`planificador/src/api/viajes.php:2654`): toca el tramo de todos los viajes no cancelados con ese folio y unidad.
  - Un folio nuevo cambia todos los despachos y viajes de la unidad con el folio viejo (`planificador/src/api/viajes.php:2691`, `planificador/src/api/viajes.php:2710`).
  - Solo escribe columnas programadas: ninguna de monitoreo.
  - `ensure_planificador_edit_columns` hace `SHOW COLUMNS FROM despachos` y el `ALTER` solo si faltan columnas (`planificador/src/api/viajes.php:2503`); en el escenario no hace nada.
  - Ruta nueva: `PATCH /api/v2/viajes/{id}`, solo el día de captura; después, una solicitud de edición de la 13; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `POST planificador:src/api/viajes.php?action=crear_solicitud_edicion`

- **Entrada:**
  - `despacho_id` (cuerpo JSON, entero, obligatorio)
  - `motivo` (cuerpo JSON, texto, obligatorio, de 5 a 500 bytes)
  - `cambios` (cuerpo JSON, objeto, obligatorio, no vacío; claves permitidas: `folio`, `ruta`, `origen`, `lugar_carga`, `destino`, `instrucciones`, `salida_patio_programada`, `cita_carga`, `salida_carga_programada`, `descarga_programada`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `despachos(id, cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, planificador_creado_at, eliminado_at)`, `solicitudes_edicion_tramo(id, despacho_id, estado)`
- **Escribe:** `+solicitudes_edicion_tramo(despacho_id, cliente_id, solicitado_por_usuario_id, motivo, campos_solicitados, valores_actuales)`
- **Respuesta:**
  - `201` solicitud creada; `400` JSON inválido, falta `despacho_id`, `motivo` fuera de 5–500 bytes, `cambios` vacío, campo no permitido, `folio` vacío, o valores iguales a los actuales; `401` sin token o sesión inválida; `403` rol `lector` o despacho de un cliente ajeno; `404` despacho inexistente o en la papelera, o método distinto; `409` el tramo se capturó hoy (todavía se edita directo) o ya tiene una solicitud `pendiente` o `en_revision`; `500` error de base, o falta la tabla `solicitudes_edicion_tramo`
  - envoltura `{ok, solicitud: {id, estado, despacho_id, campos}}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "solicitud": {
      "id": 4,
      "estado": "pendiente",
      "despacho_id": 6,
      "campos": ["cita_carga"]
    }
  }
  ```

  (armado desde `planificador/src/api/viajes.php:2448`)
- **Efectos laterales:**
  - DDL: ALTER TABLE despachos
- **Lo llama:** `planificador/src/index.html:5193`
- **Notas:**
  - El cliente (`editor`) pide; la aplica un `admin` desde la Bitácora (`bitacora/src/api/viajes.php:819`). Por eso va con las solicitudes de `migracion-escritura-monitoreo`.
  - Sin la tabla, el código pide 503 (`planificador/src/api/viajes.php:2297`), pero el `catch` del enrutador solo deja pasar 400, 401, 403, 404, 409 y 500 (`planificador/src/api/viajes.php:4317`): responde 500.
  - La ventana del día usa `date("Y-m-d")` de PHP (`planificador/src/api/viajes.php:2356`); `motivo` se mide en bytes con `strlen` (`planificador/src/api/viajes.php:2322`).

### `GET planificador:src/api/viajes.php?action=listar_solicitudes_edicion`

- **Entrada:** ninguna
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `solicitudes_edicion_tramo(id, despacho_id, cliente_id, solicitado_por_usuario_id, estado, motivo, campos_solicitados, valores_actuales, valores_aplicados, comentario_admin, created_at, reviewed_at, applied_at)`, `despachos(id, unidad_id, folio, tramo_numero)`, `unidades(id, economico)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` lista (vacía si el usuario no ha pedido nada); `401` sin token o sesión inválida; `404` método distinto de `GET`; `500` falta la tabla `solicitudes_edicion_tramo` (el código pide 503) o error de base
  - envoltura `{ok, solicitudes}`; cada una `{id, despacho_id, estado, motivo, campos_solicitados, valores_actuales, valores_aplicados, comentario_admin, created_at, reviewed_at, applied_at, folio, tramo_numero, unidad, cliente}`, con los tres campos JSON ya interpretados (`[]` si están vacíos o no son JSON)
  - orden: `ORDER BY s.created_at DESC` con `LIMIT 100`, sin desempate
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/viajes/GET_action-listar_solicitudes_edicion/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - Filtra por quien pidió (`planificador/src/api/viajes.php:2475`), también para `admin`; no mira `usuario_clientes`. Un usuario que perdió un cliente sigue viendo sus solicitudes de ese cliente.
  - `duplicada` por nombre con la de la Bitácora, que hace otra cosa: es solo para `admin` y lista las de todos (`bitacora/src/api/viajes.php:819`, `bitacora/src/api/viajes.php:842`). La diferencia se decide en `migracion-escritura-monitoreo`.
  - Hace `SHOW TABLES LIKE 'solicitudes_edicion_tramo'` (`planificador/src/api/viajes.php:2297`). Ningún frontend la llama.

### `DELETE planificador:src/api/viajes.php?action=eliminar_despacho`

- **Entrada:**
  - `despacho_id` (cuerpo JSON, entero, obligatorio)
  - `motivo` (cuerpo JSON, texto, opcional, por defecto `NULL`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `despachos(id, cliente_id, unidad_id, folio, tramo_numero, eliminado_at)`, `viaje_tramos(id, viaje_id, tramo_numero, estado, eliminado_at)`, `viajes(id, cliente_id, unidad_id, folio, estado)`
- **Escribe:** `despachos.eliminado_at`, `despachos.eliminado_por_usuario_id`, `despachos.eliminado_motivo`, `viaje_tramos.estado`, `viaje_tramos.eliminado_at`, `viaje_tramos.eliminado_por_usuario_id`, `viaje_tramos.eliminado_motivo`, `viajes.estado`, `viajes.eliminado_at`, `viajes.eliminado_por_usuario_id`, `viajes.eliminado_motivo`
- **Respuesta:**
  - `200` eliminado (también si el despacho ya estaba en la papelera); `400` JSON inválido o falta `despacho_id`; `401` sin token o sesión inválida; `403` rol `lector` o despacho de un cliente ajeno; `404` despacho inexistente, o método distinto; `500` error de base
  - envoltura `{ok, despacho_id, eliminado, tramos_cancelados, viajes_eliminados}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "despacho_id": 6,
    "eliminado": true,
    "tramos_cancelados": 1,
    "viajes_eliminados": 0
  }
  ```

  (armado desde `planificador/src/api/viajes.php:2943`)
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:5273`
- **Notas:**
  - En legacy lo usa el cliente (`editor`) desde el Planificador, sin ventana de día. AGENTS.md §9.1 reserva la papelera a monitoreo: no es `regla-de-oro` según R12 (no toca columnas de monitoreo), pero `migracion-escritura-monitoreo` decide quién puede hacerlo.
  - Cancela el tramo de todos los viajes no cancelados con la misma unidad, folio y `tramo_numero`, sin mirar la fecha (`planificador/src/api/viajes.php:2857`); si al viaje no le quedan tramos activos, lo cancela y lo manda a la papelera (`planificador/src/api/viajes.php:2918`).
  - El frontend no manda `motivo`.

### `DELETE planificador:src/api/viajes.php?action=eliminar_registro`

- **Entrada:**
  - `cliente_id` (cuerpo JSON, entero, obligatorio)
  - `unidad_id` (cuerpo JSON, entero, obligatorio)
  - `folio` (cuerpo JSON, texto, obligatorio)
  - `motivo` (cuerpo JSON, texto, opcional, por defecto `NULL`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `viajes(id, cliente_id, unidad_id, folio, estado, eliminado_at)`
- **Escribe:** `despachos.eliminado_at`, `despachos.eliminado_por_usuario_id`, `despachos.eliminado_motivo`, `viajes.estado`, `viajes.eliminado_at`, `viajes.eliminado_por_usuario_id`, `viajes.eliminado_motivo`, `viaje_tramos.estado`, `viaje_tramos.eliminado_at`, `viaje_tramos.eliminado_por_usuario_id`, `viaje_tramos.eliminado_motivo`
- **Respuesta:**
  - `200` eliminado (con `ya_eliminado: true` si ya estaba en la papelera); `400` JSON inválido o falta `cliente_id`, `unidad_id` o `folio`; `401` sin token o sesión inválida; `403` rol `lector` o cliente ajeno; `404` no hay registro activo ni eliminado antes, o método distinto; `500` error de base
  - envoltura `{ok, folio, despachos_eliminados, viajes_cancelados, tramos_cancelados, ya_eliminado}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "folio": "LB-0201",
    "despachos_eliminados": 2,
    "viajes_cancelados": 1,
    "tramos_cancelados": 2,
    "ya_eliminado": false
  }
  ```

  (armado desde `planificador/src/api/viajes.php:3078`)
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:5327`
- **Notas:**
  - Cancela y manda a la papelera todo el folio de la unidad: todos sus despachos, viajes no cancelados y sus tramos (`planificador/src/api/viajes.php:2979`, `planificador/src/api/viajes.php:3015`, `planificador/src/api/viajes.php:3029`). Lo hace el cliente (`editor`); ver la nota de `eliminar_despacho`.
  - El filtro por cliente va en cada `UPDATE` (`cliente_id = ?`), después de `assert_cliente_access` (`planificador/src/api/viajes.php:2968`).

### `GET planificador:src/api/viajes.php?action=verificar_conflictos`

- **Entrada:**
  - `unidad_id` (URL, entero, obligatorio)
  - `fecha_inicio` (URL, fecha, obligatorio)
  - `fecha_fin` (URL, fecha, opcional, por defecto `fecha_inicio`)
  - `excluir_viaje_id` (URL, entero, opcional)
  - `inicio_ocupacion` (URL, fecha y hora, opcional, por defecto `fecha_inicio 00:00:00`)
  - `fin_ocupacion` (URL, fecha y hora, opcional, por defecto el fin del día de `fecha_fin`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo, permite_viajes_simultaneos)`, `unidades(id, cliente_id, economico)`, `viajes(id, unidad_id, folio, fecha_inicio, fecha_fin, estado, eliminado_at)`, `viaje_tramos(viaje_id, salida_patio, cita_carga, salida_carga, descarga_programada, requiere_regreso_origen, regreso_origen_programado, estado, eliminado_at)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` resultado (con o sin conflictos); `400` falta `unidad_id` o `fecha_inicio`; `401` sin token o sesión inválida; `403` unidad de un cliente ajeno; `404` unidad inexistente, o método distinto de `GET`; `500` error de base
  - envoltura `{ok, tiene_conflicto, traslape_detectado, traslape_permitido, conflictos, unidad_id, economico, fecha_inicio, fecha_fin}`; cada conflicto `{viaje_id, folio, fecha_inicio, fecha_fin, estado, economico, ocupacion_inicio, ocupacion_fin}`
  - orden: `conflictos` sin orden (`GROUP BY` sin `ORDER BY`)
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/viajes/GET_action-verificar_conflictos/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:5749`
- **Notas:**
  - Cuenta solo viajes `planificado` o `en_curso` fuera de la papelera, con tramos no cancelados (`planificador/src/api/viajes.php:3294`), que se traslapan en horas con la ocupación pedida (`planificador/src/api/viajes.php:3307`).
  - `tiene_conflicto` es falso si el cliente permite viajes simultáneos, aunque haya traslape (`planificador/src/api/viajes.php:3413`). Lee esa política con `SHOW COLUMNS FROM clientes` (`planificador/src/api/viajes.php:108`).
  - No mira `unidades.activo`. `conflictos` necesita `orden_libre`.
  - Ruta nueva: `GET /api/v2/empalmes`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `POST planificador:src/api/viajes.php?action=crear`

- **Entrada:**
  - `cliente_id` (cuerpo JSON, entero, obligatorio)
  - `folio` (cuerpo JSON, texto, obligatorio)
  - `fecha_inicio` (cuerpo JSON, fecha, obligatorio; no anterior a hoy)
  - `tramos` (cuerpo JSON, arreglo de objetos, obligatorio, al menos uno; cada uno con `origen`, `lugar_carga`, `destino`, `ruta`, `instrucciones`, `salida_patio`, `cita_carga`, `salida_carga`, `descarga_programada`, `requiere_regreso_origen` y `regreso_origen_programado`; ningún horario en el pasado)
  - `notas` (cuerpo JSON, texto, opcional)
  - `unidad_id` (cuerpo JSON, entero, opcional; `0` o ausente registra o reusa la unidad por `economico`)
  - `economico` (cuerpo JSON, texto, opcional; obligatorio sin `unidad_id`)
  - `placas` (cuerpo JSON, texto, opcional)
  - `operador` (cuerpo JSON, texto, opcional; lo reemplaza el nombre del catálogo si viene `operador_id`)
  - `telefonos` (cuerpo JSON, texto, opcional)
  - `equipos` (cuerpo JSON, texto, opcional)
  - `operador_id` (cuerpo JSON, entero, opcional; del catálogo activo del cliente)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo, permite_viajes_simultaneos)`, `operadores(id, cliente_id, nombre, activo)`, `unidades(id, cliente_id, economico, operador, activo)`, `viajes`, `viaje_tramos`, `viaje_incidencias(id, viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, creado_por, created_at)`, `tramos_catalogo(id, cliente_id, firma_ruta)`
- **Escribe:** `+unidades(cliente_id, economico, placas, operador, telefonos, equipos, operador_id, activo)`, `unidades.placas`, `unidades.operador`, `unidades.telefonos`, `unidades.equipos`, `unidades.operador_id`, `unidades.activo`, `+viajes(cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id)`, `+viaje_tramos(viaje_id, tramo_numero, origen, lugar_carga, destino, ruta, instrucciones, salida_patio, cita_carga, salida_carga, descarga_programada, requiere_regreso_origen, regreso_origen_programado, estado)`, `+tramos_catalogo(cliente_id, etiqueta, ruta, origen, lugar_carga, destino, instrucciones, origen_tipo, firma_ruta, veces_usada, ultima_vez_usada, es_favorito, activo)`, `tramos_catalogo.ruta`, `tramos_catalogo.origen`, `tramos_catalogo.lugar_carga`, `tramos_catalogo.destino`, `tramos_catalogo.instrucciones`, `tramos_catalogo.veces_usada`, `tramos_catalogo.ultima_vez_usada`, `tramos_catalogo.activo`, `+despachos(cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, planificador_creado_at)`, `despachos.ruta`, `despachos.origen`, `despachos.lugar_carga`, `despachos.destino`, `despachos.instrucciones`, `despachos.salida_patio_programada`, `despachos.cita_carga`, `despachos.salida_carga_programada`, `despachos.descarga_programada`, `despachos.legacy_key`
- **Respuesta:**
  - `201` viaje creado; `400` JSON inválido, falta `cliente_id`, `folio` o `fecha_inicio`, `fecha_inicio` u horario de un tramo en el pasado, sin tramos, operador o unidad que no son del cliente, o falta `economico` para una unidad nueva; `401` sin token o sesión inválida; `403` rol `lector` o cliente ajeno; `404` método distinto; `409` la unidad tiene otro viaje activo en ese horario y el cliente no permite viajes simultáneos; `500` falta la tabla `operadores`, error de base o del `ALTER TABLE`
  - envoltura `{ok, viaje, traslape_detectado, traslape_permitido, conflictos}` (`viaje` como en `obtener`); el 409 es `{ok: false, conflicto, tiene_conflicto, traslape_detectado, traslape_permitido, error, conflictos}`
  - orden: `viaje.tramos` por `tramo_numero ASC`; `incidencias` por `tramo_id ASC, fecha ASC`; `conflictos` sin orden
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "viaje": {
      "id": 5,
      "cliente_id": 2,
      "cliente_nombre": "Logística Bajío",
      "unidad_id": 3,
      "economico": "LB-201",
      "operador": "Carlos Ramírez Vega",
      "folio": "LB-0300",
      "fecha_inicio": "2026-12-12",
      "fecha_fin": "2026-12-12",
      "estado": "planificado",
      "notas": null,
      "created_by_usuario_id": 5,
      "created_at": "2026-12-11 12:00:00",
      "updated_at": "2026-12-11 12:00:00",
      "tramos": [
        {
          "id": 12,
          "viaje_id": 5,
          "tramo_numero": 1,
          "origen": "Patio León",
          "destino": "Almacén Aguascalientes",
          "salida_patio": "2026-12-12 06:00:00",
          "salida_patio_real": null,
          "estado": "pendiente",
          "incidencias": []
        }
      ]
    },
    "traslape_detectado": false,
    "traslape_permitido": false,
    "conflictos": []
  }
  ```

  (armado desde `planificador/src/api/viajes.php:1040`)
- **Efectos laterales:**
  - DDL: ALTER TABLE despachos
- **Lo llama:** `planificador/src/index.html:5649`
- **Notas:**
  - «Hoy» sale del reloj de PHP (`new DateTime("today")` en `America/Mexico_City`, `planificador/src/api/viajes.php:785`), no del de MariaDB.
  - La unidad nueva (o reusada por `economico`, que se reactiva) se guarda antes de revisar conflictos y fuera de la transacción (`planificador/src/api/viajes.php:897`, `planificador/src/api/viajes.php:914`, `planificador/src/api/viajes.php:930`): un 409 deja la unidad escrita.
  - El upsert de `despachos` (`planificador/src/api/viajes.php:623`) pisa un despacho que ya tenga la misma llave (cliente, unidad, folio, fecha, tramo) y no limpia su `eliminado_at`.
  - Solo escribe columnas programadas: ninguna de monitoreo. Usa `SHOW TABLES`/`SHOW COLUMNS` para `clientes`, `operadores`, `viaje_tramos`, `tramos_catalogo` y `viaje_incidencias`.
  - Ruta nueva: `POST /api/v2/viajes`; el alta de unidad que iba dentro es `POST /api/v2/unidades`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `POST planificador:src/api/viajes.php?action=duplicar`

- **Entrada:**
  - `viaje_id` (cuerpo JSON, entero, obligatorio)
  - `nueva_fecha_inicio` (cuerpo JSON, fecha, obligatorio)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo, permite_viajes_simultaneos)`, `viajes`, `unidades(id, economico, operador)`, `viaje_tramos`, `viaje_incidencias(id, viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, creado_por, created_at)`
- **Escribe:** `+viajes(cliente_id, unidad_id, folio, fecha_inicio, fecha_fin, estado, notas, created_by_usuario_id)`, `+viaje_tramos(viaje_id, tramo_numero, origen, lugar_carga, destino, ruta, instrucciones, salida_patio, cita_carga, salida_carga, descarga_programada, requiere_regreso_origen, regreso_origen_programado, estado)`
- **Respuesta:**
  - `201` copia creada; `400` JSON inválido, falta `viaje_id` o `nueva_fecha_inicio`; `401` sin token o sesión inválida; `403` rol `lector` o viaje de un cliente ajeno; `404` viaje original inexistente, o método distinto; `409` traslape de la unidad y el cliente no permite viajes simultáneos; `500` error de base
  - envoltura `{ok, viaje, traslape_detectado, traslape_permitido, conflictos}`; el 409 como en `crear`
  - orden: `viaje.tramos` por `tramo_numero ASC`; `conflictos` sin orden
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "viaje": {
      "id": 6,
      "cliente_id": 2,
      "unidad_id": 3,
      "folio": "LB-0201-COPIA",
      "fecha_inicio": "2026-12-14",
      "fecha_fin": "2026-12-14",
      "estado": "planificado",
      "tramos": [{ "id": 13, "tramo_numero": 1, "estado": "pendiente", "incidencias": [] }]
    },
    "traslape_detectado": false,
    "traslape_permitido": false,
    "conflictos": []
  }
  ```

  (armado desde `planificador/src/api/viajes.php:3229`)
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - Ningún frontend la llama; `migracion-portal-cliente` la nombra («duplicar viaje»), por eso no es `retiro-propuesto`.
  - No valida que `nueva_fecha_inicio` no esté en el pasado (`crear` sí) y revisa conflictos solo por fechas, sin horas (`planificador/src/api/viajes.php:3137`).
  - No crea `despachos` ni historial de rutas, y los tramos copiados pierden `requiere_regreso_origen` y `regreso_origen_programado` (`planificador/src/api/viajes.php:3197`). El folio nuevo es el original más `-COPIA` (`planificador/src/api/viajes.php:3174`).
  - Sin ruta propia. Sustitución: «Duplicar viaje» en Mis viajes abre Planificar ya lleno y envía `POST /api/v2/viajes`, con todas sus validaciones. Lo prueban `web/src/routes/_cliente/-planificar/FormularioViaje.test.tsx` («R61: duplicar viaje») y `web/e2e/planificar.spec.ts` («R50 R61»). Su retiro se resuelve en el acta de [`migracion-corte`](../specs/migracion-corte/requirements.md) (pregunta 5, fila 69 de su matriz); hasta entonces no está retirado.

### `POST planificador:src/api/viajes.php?action=agregar_tramo`

- **Entrada:**
  - `viaje_id` (cuerpo JSON, entero, obligatorio)
  - `tramo` (cuerpo JSON, objeto, opcional, por defecto `{}`; los campos de un tramo de `crear`, ningún horario en el pasado)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `clientes(id, nombre, activo)`, `viajes(id, cliente_id, unidad_id, folio, fecha_inicio, fecha_fin)`, `viaje_tramos`, `tramos_catalogo(id, cliente_id, firma_ruta)`
- **Escribe:** `+viaje_tramos(viaje_id, tramo_numero, origen, lugar_carga, destino, ruta, instrucciones, salida_patio, cita_carga, salida_carga, descarga_programada, requiere_regreso_origen, regreso_origen_programado, estado)`, `+tramos_catalogo(cliente_id, etiqueta, ruta, origen, lugar_carga, destino, instrucciones, origen_tipo, firma_ruta, veces_usada, ultima_vez_usada, es_favorito, activo)`, `tramos_catalogo.ruta`, `tramos_catalogo.origen`, `tramos_catalogo.lugar_carga`, `tramos_catalogo.destino`, `tramos_catalogo.instrucciones`, `tramos_catalogo.veces_usada`, `tramos_catalogo.ultima_vez_usada`, `tramos_catalogo.activo`, `viajes.fecha_fin`, `+despachos(cliente_id, unidad_id, folio, fecha_programada, tramo_numero, ruta, origen, lugar_carga, destino, instrucciones, salida_patio_programada, cita_carga, salida_carga_programada, descarga_programada, source_system, legacy_key, planificador_creado_at)`, `despachos.ruta`, `despachos.origen`, `despachos.lugar_carga`, `despachos.destino`, `despachos.instrucciones`, `despachos.salida_patio_programada`, `despachos.cita_carga`, `despachos.salida_carga_programada`, `despachos.descarga_programada`, `despachos.legacy_key`
- **Respuesta:**
  - `201` tramo agregado; `400` JSON inválido, falta `viaje_id`, `tramo` no es objeto, u horario en el pasado; `401` sin token o sesión inválida; `403` rol `lector` o viaje de un cliente ajeno; `404` viaje inexistente, o método distinto; `500` error de base o del `ALTER TABLE`
  - envoltura `{ok, tramo}` (campos de `map_tramo_row`)
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "tramo": {
      "id": 13,
      "viaje_id": 5,
      "tramo_numero": 2,
      "origen": "Almacén Aguascalientes",
      "lugar_carga": "Almacén Aguascalientes",
      "destino": "Patio León",
      "ruta": "AGS-LEO",
      "instrucciones": null,
      "gps_estado": null,
      "gps_timestamp": null,
      "salida_patio": "2026-12-12 14:00:00",
      "salida_patio_real": null,
      "cita_carga": "2026-12-12 14:30:00",
      "cita_carga_real": null,
      "salida_carga": "2026-12-12 15:00:00",
      "salida_carga_real": null,
      "descarga_programada": "2026-12-12 18:00:00",
      "descarga_real": null,
      "vacio_real": null,
      "requiere_regreso_origen": 0,
      "regreso_origen_programado": null,
      "regreso_origen_real": null,
      "estado": "pendiente",
      "created_at": "2026-12-11 12:00:00",
      "updated_at": "2026-12-11 12:00:00"
    }
  }
  ```

  (armado desde `planificador/src/api/viajes.php:1480`)
- **Efectos laterales:**
  - DDL: ALTER TABLE despachos
- **Lo llama:** `planificador/src/index.html:6250`
- **Notas:**
  - Sin transacción (`planificador/src/api/viajes.php:1432`, `planificador/src/api/viajes.php:1463`): si falla la sincronización de despachos, el tramo queda guardado.
  - No revisa el estado ni la papelera del viaje, ni los conflictos de la unidad. Alarga `viajes.fecha_fin` si el tramo termina después (`planificador/src/api/viajes.php:1453`).
  - Ruta nueva: `POST /api/v2/viajes/{id}/tramos`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `PUT planificador:src/api/viajes.php?action=actualizar`

- **Entrada:**
  - `viaje_id` (cuerpo JSON, entero, obligatorio)
  - `folio` (cuerpo JSON, texto, opcional; se guarda recortado, sin validar que no quede vacío)
  - `fecha_inicio` (cuerpo JSON, fecha `AAAA-MM-DD` o `DD/MM/AAAA`, opcional; inválida → 400)
  - `fecha_fin` (cuerpo JSON, fecha, opcional; vacía o inválida → `NULL`)
  - `estado` (cuerpo JSON, texto `planificado|en_curso|completado|cancelado`, opcional)
  - `notas` (cuerpo JSON, texto, opcional; vacía → `NULL`)
  - `revertir_tramos` (cuerpo JSON, booleano, opcional, por defecto `false`)
  - `_method` (URL, texto, opcional: `PUT` cuando la petición va por `POST`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `viajes`, `unidades(id, economico, operador)`, `viaje_tramos`, `viaje_incidencias(id, viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas, creado_por, created_at)`
- **Escribe:** `viajes.folio`, `viajes.fecha_inicio`, `viajes.fecha_fin`, `viajes.estado`, `viajes.notas`, `viaje_tramos.estado`
- **Respuesta:**
  - `200` viaje actualizado, devuelto completo; `400` JSON inválido, falta `viaje_id`, `fecha_inicio` o `estado` inválidos, o ningún campo para actualizar; `401` sin token, token inválido o vencido, o usuario inactivo; `403` rol `lector` o viaje de un cliente fuera de `usuario_clientes`; `404` viaje no encontrado, o método distinto de `PUT` (enrutador, `planificador/src/api/viajes.php:4308`); `500` error de SQL
  - envoltura `{ok, viaje}`; `viaje` con los campos de `map_viaje_row` más `tramos[]`, y cada tramo con `incidencias[]`
  - orden: `tramos` por `ORDER BY tramo_numero ASC`; `incidencias` por `ORDER BY tramo_id ASC, fecha ASC`
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "viaje": {
      "id": 1,
      "cliente_id": 1,
      "cliente_nombre": "Transportes del Norte",
      "unidad_id": 1,
      "economico": "TN-101",
      "operador": "Juan Pérez Martínez",
      "folio": "TN-0101",
      "fecha_inicio": "2026-12-12",
      "fecha_fin": "2026-12-13",
      "estado": "planificado",
      "notas": "Viaje redondo QRO-MTY-QRO",
      "created_by_usuario_id": 1,
      "created_at": "2026-12-11 12:00:00",
      "updated_at": "2026-12-11 12:00:00",
      "tramos": [
        {
          "id": 1,
          "viaje_id": 1,
          "tramo_numero": 1,
          "origen": "Patio Querétaro",
          "lugar_carga": "Parque Industrial Benito Juárez, Qro",
          "destino": "CEDIS Monterrey",
          "ruta": "QRO-MTY",
          "instrucciones": "Cargar 22 tarimas. Sellos en caja.",
          "gps_estado": null,
          "gps_timestamp": null,
          "salida_patio": "2026-12-12 06:00:00",
          "salida_patio_real": null,
          "cita_carga": "2026-12-12 08:00:00",
          "cita_carga_real": null,
          "salida_carga": "2026-12-12 10:00:00",
          "salida_carga_real": null,
          "descarga_programada": "2026-12-12 20:00:00",
          "descarga_real": null,
          "vacio_real": null,
          "requiere_regreso_origen": 0,
          "regreso_origen_programado": null,
          "regreso_origen_real": null,
          "estado": "pendiente",
          "created_at": "2026-12-11 12:00:00",
          "updated_at": "2026-12-11 12:00:00",
          "incidencias": []
        }
      ]
    }
  }
  ```

  (armado desde `planificador/src/api/viajes.php:1363`)
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - Ningún `index.html` de legacy la llama: el Planificador edita lo programado con `actualizar_despacho` o `crear_solicitud_edicion` (`planificador/src/index.html:5193`). Por eso `migracion-portal-cliente` no le da ruta propia.
  - No se marca `duplicada` con `POST bitacora:src/despachos/cambiar_estado_viaje.php`: no es la misma operación. Aquí se editan folio, fechas, notas y estado sin cascada, y con `revertir_tramos` los tramos `completado` vuelven a `pendiente` (`planificador/src/api/viajes.php:1342`). Allá solo cambia el estado, completa o cancela los tramos en cascada (`bitacora/src/despachos/cambiar_estado_viaje.php:160`, `bitacora/src/despachos/cambiar_estado_viaje.php:170`) y responde 409 si se cancela un viaje con todos sus tramos completados (`bitacora/src/despachos/cambiar_estado_viaje.php:143`).
  - Un `editor` (cliente) puede poner el viaje en `en_curso`, `completado` o `cancelado` y revertir tramos completados. `viajes.estado` y `viaje_tramos.estado` no son columnas de monitoreo según la definición de la spec, así que no lleva `regla-de-oro` (ver «Hallazgos de seguridad»).
  - No sincroniza `despachos`, a diferencia de `agregar_tramo` (`planificador/src/api/viajes.php:1463`): cambiar `folio` o `fecha_inicio` rompe la unión con `despachos` que hace `bitacora/src/despachos/obtener_viajes.php`.
  - No revisa `viajes.eliminado_at`: también edita viajes que están en la papelera.
  - Sin ruta propia. Sustitución: `PATCH /api/v2/viajes/{id}` para el folio y lo programado, y las rutas de monitoreo `PUT /api/v2/viajes/{id}/estado` y `POST /api/v2/viajes/{id}/notas` para estado y notas. Lo prueban `portal_cliente_tramos.rs::r25_corrige_el_viaje_sus_tramos_y_sus_despachos_en_una_operacion` y `monitoreo_escritura.rs`. Su retiro se resuelve en el acta de [`migracion-corte`](../specs/migracion-corte/requirements.md) (pregunta 5, fila 71 de su matriz); hasta entonces no está retirado.

### `PUT planificador:src/api/viajes.php?action=actualizar_tramo`

- **Entrada:**
  - `tramo_id` (cuerpo JSON, entero, obligatorio)
  - `origen` (cuerpo JSON, texto, opcional; vacío → `NULL`)
  - `lugar_carga` (cuerpo JSON, texto, opcional; vacío → `NULL`)
  - `destino` (cuerpo JSON, texto, opcional; vacío → `NULL`)
  - `ruta` (cuerpo JSON, texto, opcional; vacío → `NULL`)
  - `instrucciones` (cuerpo JSON, texto, opcional; vacío → `NULL`)
  - `salida_patio` (cuerpo JSON, fecha y hora, opcional; vacío → `NULL`)
  - `cita_carga` (cuerpo JSON, fecha y hora, opcional; vacío → `NULL`)
  - `salida_carga` (cuerpo JSON, fecha y hora, opcional; vacío → `NULL`)
  - `descarga_programada` (cuerpo JSON, fecha y hora, opcional; vacío → `NULL`)
  - `regreso_origen_programado` (cuerpo JSON, fecha y hora, opcional; se ignora si la columna no existe)
  - `salida_patio_real` (cuerpo JSON, fecha y hora, opcional; solo `admin`)
  - `cita_carga_real` (cuerpo JSON, fecha y hora, opcional; solo `admin`)
  - `salida_carga_real` (cuerpo JSON, fecha y hora, opcional; solo `admin`)
  - `descarga_real` (cuerpo JSON, fecha y hora, opcional; solo `admin`)
  - `vacio_real` (cuerpo JSON, fecha y hora, opcional; solo `admin`)
  - `regreso_origen_real` (cuerpo JSON, fecha y hora, opcional; solo `admin`; se ignora si la columna no existe)
  - `requiere_regreso_origen` (cuerpo JSON, booleano, opcional)
  - `estado` (cuerpo JSON, texto `pendiente|en_curso|completado|cancelado`, opcional)
  - `_method` (URL, texto, opcional: `PUT` cuando la petición va por `POST`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `viaje_tramos`, `viajes(id, cliente_id)`
- **Escribe:** `viaje_tramos.origen`, `viaje_tramos.lugar_carga`, `viaje_tramos.destino`, `viaje_tramos.ruta`, `viaje_tramos.instrucciones`, `viaje_tramos.salida_patio`, `viaje_tramos.cita_carga`, `viaje_tramos.salida_carga`, `viaje_tramos.descarga_programada`, `viaje_tramos.regreso_origen_programado`, `viaje_tramos.salida_patio_real[admin]`, `viaje_tramos.cita_carga_real[admin]`, `viaje_tramos.salida_carga_real[admin]`, `viaje_tramos.descarga_real[admin]`, `viaje_tramos.vacio_real[admin]`, `viaje_tramos.regreso_origen_real[admin]`, `viaje_tramos.requiere_regreso_origen`, `viaje_tramos.estado`
- **Respuesta:**
  - `200` tramo actualizado; `400` JSON inválido, falta `tramo_id`, `estado` inválido o ningún campo para actualizar; `401` sin token, token inválido o vencido, o usuario inactivo; `403` rol `lector`, tramo de un cliente fuera de `usuario_clientes`, o un no `admin` manda un campo real (`planificador/src/api/viajes.php:1664`); `404` tramo no encontrado, o método distinto de `PUT`; `500` error de SQL
  - envoltura `{ok, tramo}`, con los campos de `map_tramo_row`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "tramo": {
      "id": 4,
      "viaje_id": 2,
      "tramo_numero": 2,
      "origen": "Bodega Celaya",
      "lugar_carga": "Bodega Celaya",
      "destino": "Centro de Distribución Irapuato",
      "ruta": "CEL-IRA",
      "instrucciones": "Entregar en andén 6.",
      "gps_estado": null,
      "gps_timestamp": null,
      "salida_patio": "2026-12-11 12:00:00",
      "salida_patio_real": "2026-12-11 12:10:00",
      "cita_carga": "2026-12-11 13:00:00",
      "cita_carga_real": "2026-12-11 13:05:00",
      "salida_carga": "2026-12-11 14:00:00",
      "salida_carga_real": null,
      "descarga_programada": "2026-12-11 18:00:00",
      "descarga_real": null,
      "vacio_real": null,
      "requiere_regreso_origen": 0,
      "regreso_origen_programado": null,
      "regreso_origen_real": null,
      "estado": "en_curso",
      "created_at": "2026-12-11 12:00:00",
      "updated_at": "2026-12-11 12:00:00"
    }
  }
  ```

  (armado desde `planificador/src/api/viajes.php:1744`)
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - `duplicada` por nombre: en la Bitácora el mismo `action` escribe solo los reales (`bitacora/src/api/viajes.php:1009`) y lo admite `editor`; aquí escribe lo programado y deja los reales solo a `admin`. La diferencia se decide en `migracion-escritura-monitoreo`.
  - Antes de escribir `regreso_origen_*` y `requiere_regreso_origen` consulta `SHOW COLUMNS FROM viaje_tramos` (`planificador/src/api/viajes.php:1690`).
  - Un `editor` puede cambiar `estado` (también a `completado` o `cancelado`) y lo programado de un tramo ya en curso o completado: no hay candado por estado. `estado` no es columna de monitoreo, así que no lleva `regla-de-oro`.
  - No sincroniza `despachos` ni revisa `viaje_tramos.eliminado_at`.

### `PUT planificador:src/api/viajes.php?action=completar_tramo`

- **Entrada:**
  - `tramo_id` (cuerpo JSON, entero, obligatorio)
  - `_method` (URL, texto, opcional: `PUT` cuando la petición va por `POST`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `viaje_tramos`, `viajes(id, cliente_id)`
- **Escribe:** `viaje_tramos.estado`, `+tramos_catalogo(cliente_id, etiqueta, ruta, origen, lugar_carga, destino, instrucciones, origen_tipo, firma_ruta, veces_usada, ultima_vez_usada, es_favorito, activo)`, `tramos_catalogo.veces_usada`, `tramos_catalogo.ultima_vez_usada`, `tramos_catalogo.instrucciones`, `tramos_catalogo.ruta`, `tramos_catalogo.activo`
- **Respuesta:**
  - `200` tramo completado; `400` JSON inválido, falta `tramo_id`, o el tramo ya estaba `completado` o `cancelado`; `401` sin token, token inválido o vencido, o usuario inactivo; `403` rol `lector` o tramo de un cliente fuera de `usuario_clientes`; `404` tramo no encontrado, o método distinto de `PUT`; `500` error de SQL
  - envoltura `{ok, tramo_completado, tramo_activado}`; los dos con los campos de `map_tramo_row`; `tramo_activado` es `null` si no hay un tramo siguiente `pendiente`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "tramo_completado": {
      "id": 4,
      "viaje_id": 2,
      "tramo_numero": 2,
      "origen": "Bodega Celaya",
      "lugar_carga": "Bodega Celaya",
      "destino": "Centro de Distribución Irapuato",
      "ruta": "CEL-IRA",
      "instrucciones": "Entregar en andén 4.",
      "gps_estado": null,
      "gps_timestamp": null,
      "salida_patio": "2026-12-11 12:00:00",
      "salida_patio_real": "2026-12-11 12:10:00",
      "cita_carga": "2026-12-11 13:00:00",
      "cita_carga_real": "2026-12-11 13:05:00",
      "salida_carga": "2026-12-11 14:00:00",
      "salida_carga_real": null,
      "descarga_programada": "2026-12-11 18:00:00",
      "descarga_real": null,
      "vacio_real": null,
      "requiere_regreso_origen": 0,
      "regreso_origen_programado": null,
      "regreso_origen_real": null,
      "estado": "completado",
      "created_at": "2026-12-11 12:00:00",
      "updated_at": "2026-12-11 12:00:00"
    },
    "tramo_activado": {
      "id": 5,
      "viaje_id": 2,
      "tramo_numero": 3,
      "origen": "Centro de Distribución Irapuato",
      "lugar_carga": "Centro de Distribución Irapuato",
      "destino": "Patio Querétaro",
      "ruta": "IRA-QRO",
      "instrucciones": null,
      "gps_estado": null,
      "gps_timestamp": null,
      "salida_patio": "2026-12-11 19:00:00",
      "salida_patio_real": null,
      "cita_carga": "2026-12-11 19:30:00",
      "cita_carga_real": null,
      "salida_carga": "2026-12-11 20:00:00",
      "salida_carga_real": null,
      "descarga_programada": "2026-12-11 23:00:00",
      "descarga_real": null,
      "vacio_real": null,
      "requiere_regreso_origen": 0,
      "regreso_origen_programado": null,
      "regreso_origen_real": null,
      "estado": "en_curso",
      "created_at": "2026-12-11 12:00:00",
      "updated_at": "2026-12-11 12:00:00"
    }
  }
  ```

  (armado desde `planificador/src/api/viajes.php:1596`)
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - En una transacción: completa el tramo, pasa a `en_curso` el siguiente tramo `pendiente` y registra la ruta en el historial con `upsert_historial_ruta` (`planificador/src/api/viajes.php:1571`). El upsert reactiva (`activo = 1`) una ruta que el cliente había ocultado. Antes consulta `SHOW TABLES` y `SHOW COLUMNS` de `tramos_catalogo`; sin esas columnas no escribe el historial.
  - Un `editor` (cliente) puede completar tramos sin que monitoreo registre los reales. No escribe columnas de monitoreo, así que no lleva `regla-de-oro` (ver «Hallazgos de seguridad»).
  - `duplicada` por nombre con la Bitácora: las diferencias se deciden en `migracion-escritura-monitoreo`.

### `PUT planificador:src/api/viajes.php?action=guardar_gps`

- **Entrada:**
  - `tramo_id` (cuerpo JSON, entero, obligatorio)
  - `gps_estado` (cuerpo JSON, objeto o texto, obligatorio; un objeto se guarda serializado como JSON)
  - `gps_timestamp` (cuerpo JSON, fecha y hora, opcional, por defecto la hora del servidor en `America/Mexico_City`)
  - `_method` (URL, texto, opcional: `PUT` cuando la petición va por `POST`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `viaje_tramos`, `viajes(id, cliente_id)`
- **Escribe:** `viaje_tramos.gps_estado`, `viaje_tramos.gps_timestamp`
- **Respuesta:**
  - `200` GPS guardado; `400` JSON inválido, falta `tramo_id` o `gps_estado`; `401` sin token, token inválido o vencido, o usuario inactivo; `403` rol `lector` o tramo de un cliente fuera de `usuario_clientes`; `404` tramo no encontrado, o método distinto de `PUT`; `500` error de SQL
  - envoltura `{ok, tramo}`, con los campos de `map_tramo_row`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "tramo": {
      "id": 4,
      "viaje_id": 2,
      "tramo_numero": 2,
      "origen": "Bodega Celaya",
      "lugar_carga": "Bodega Celaya",
      "destino": "Centro de Distribución Irapuato",
      "ruta": "CEL-IRA",
      "instrucciones": "Entregar en andén 4.",
      "gps_estado": "{\"estado\":\"reportando\"}",
      "gps_timestamp": "2026-12-11 12:00:00",
      "salida_patio": "2026-12-11 12:00:00",
      "salida_patio_real": "2026-12-11 12:10:00",
      "cita_carga": "2026-12-11 13:00:00",
      "cita_carga_real": "2026-12-11 13:05:00",
      "salida_carga": "2026-12-11 14:00:00",
      "salida_carga_real": null,
      "descarga_programada": "2026-12-11 18:00:00",
      "descarga_real": null,
      "vacio_real": null,
      "requiere_regreso_origen": 0,
      "regreso_origen_programado": null,
      "regreso_origen_real": null,
      "estado": "en_curso",
      "created_at": "2026-12-11 12:00:00",
      "updated_at": "2026-12-11 12:00:00"
    }
  }
  ```

  (armado desde `planificador/src/api/viajes.php:1807`)
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - `regla-de-oro`: en el Planificador `editor` es el cliente que captura y llega con su propio token. No hace falta que las dos apps compartan `JWT_SECRET`. Solo `lector` recibe 403.
  - Diferencia con la Bitácora: allá `gps_timestamp` siempre es `NOW()` (`bitacora/src/api/viajes.php:975`); aquí el cliente puede mandar la hora que quiera.

### `POST planificador:src/api/viajes.php?action=agregar_incidencia`

- **Entrada:**
  - `tramo_id` (cuerpo JSON, entero, obligatorio)
  - `tipo` (cuerpo JSON, texto, obligatorio)
  - `severidad` (cuerpo JSON, texto `alta|media|baja`, opcional, por defecto `media`)
  - `fecha` (cuerpo JSON, fecha y hora, obligatorio)
  - `direccion` (cuerpo JSON, texto, opcional; vacío → `NULL`)
  - `notas` (cuerpo JSON, texto, opcional; vacío → `NULL`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `viaje_tramos(id, viaje_id)`, `viajes(id, cliente_id)`, `viaje_incidencias`
- **Escribe:** `+viaje_incidencias(viaje_id, tramo_id, tipo, severidad, fecha, direccion, notas)`
- **Respuesta:**
  - `201` incidencia creada; `400` JSON inválido, o falta `tramo_id`, `tipo` o `fecha`, o `severidad` inválida; `401` sin token, token inválido o vencido, o usuario inactivo; `403` rol `lector` o tramo de un cliente fuera de `usuario_clientes`; `404` tramo no encontrado, o método distinto de `POST`; `500` error de SQL (también si `fecha` no se puede interpretar: `to_datetime` da `NULL` y `viaje_incidencias.fecha` es `NOT NULL`)
  - envoltura `{ok, incidencia}`; `incidencia` con `{id, tramo_id, viaje_id, tipo, severidad, fecha, direccion, notas, created_at}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "incidencia": {
      "id": 2,
      "tramo_id": 4,
      "viaje_id": 2,
      "tipo": "Tráfico intenso",
      "severidad": "media",
      "fecha": "2026-12-11 12:40:00",
      "direccion": "Carr. 45 km 32, Celaya, Gto.",
      "notas": "Retraso estimado 20 min",
      "created_at": "2026-12-11 12:00:00"
    }
  }
  ```

  (armado desde `planificador/src/api/viajes.php:1887`)
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - `regla-de-oro`: en el Planificador `editor` es el cliente y llega con su propio token, sin depender de un `JWT_SECRET` compartido.
  - No guarda `creado_por`: lo calcula (`planificador/src/api/viajes.php:1855`) pero el `INSERT` no lo usa (`planificador/src/api/viajes.php:1859`). La Bitácora sí lo guarda (`bitacora/src/api/viajes.php:884`).
  - No rechaza tramos cerrados: la Bitácora responde 409 para un tramo `completado` o `cancelado` (`bitacora/src/api/viajes.php:860`). Las diferencias se deciden en `migracion-escritura-monitoreo`.

### `DELETE planificador:src/api/viajes.php?action=eliminar_incidencia`

- **Entrada:**
  - `incidencia_id` (cuerpo JSON, entero, obligatorio)
  - `_method` (URL, texto, opcional: `DELETE` cuando la petición va por `POST`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `viaje_incidencias(id, viaje_id)`, `viajes(id, cliente_id)`
- **Escribe:** `-viaje_incidencias`
- **Respuesta:**
  - `200` incidencia borrada; `400` JSON inválido o falta `incidencia_id`; `401` sin token, token inválido o vencido, o usuario inactivo; `403` rol `lector` o incidencia de un cliente fuera de `usuario_clientes`; `404` incidencia no encontrada, o método distinto de `DELETE`; `500` error de SQL
  - envoltura `{ok, eliminado}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "eliminado": true }
  ```

  (armado desde `planificador/src/api/viajes.php:1944`)
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - `regla-de-oro`: un `editor` (cliente del Planificador, con su propio token) borra incidencias que registró monitoreo. Es un borrado físico y no deja rastro.

### `DELETE planificador:src/api/viajes.php?action=eliminar_tramo`

- **Entrada:**
  - `tramo_id` (cuerpo JSON, entero, obligatorio)
  - `_method` (URL, texto, opcional: `DELETE` cuando la petición va por `POST`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `viaje_tramos(id, viaje_id, estado)`, `viajes(id, cliente_id)`
- **Escribe:** `viaje_tramos.estado`
- **Respuesta:**
  - `200` tramo cancelado, o ya estaba cancelado (con `msg`); `400` JSON inválido o falta `tramo_id`; `401` sin token, token inválido o vencido, o usuario inactivo; `403` rol `lector` o tramo de un cliente fuera de `usuario_clientes`; `404` tramo no encontrado, o método distinto de `DELETE`; `500` error de SQL
  - envoltura `{ok, tramo_id, estado}`, más `msg` si ya estaba cancelado (`planificador/src/api/viajes.php:1977`)
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "tramo_id": 5, "estado": "cancelado" }
  ```

  (armado desde `planificador/src/api/viajes.php:1993`)
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - Pese al nombre, no usa la papelera (`eliminado_at`): pone `estado = 'cancelado'`, también a un tramo `completado` con reales registrados. Va en `migracion-escritura-monitoreo` porque esa feature cubre el cambio de estado.

### `DELETE planificador:src/api/viajes.php?action=eliminar_viaje`

- **Entrada:**
  - `viaje_id` (cuerpo JSON, entero, obligatorio)
  - `_method` (URL, texto, opcional: `DELETE` cuando la petición va por `POST`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `viajes(id, estado, cliente_id)`
- **Escribe:** `viajes.estado`, `viaje_tramos.estado`
- **Respuesta:**
  - `200` viaje cancelado, o ya estaba cancelado (con `msg`); `400` JSON inválido o falta `viaje_id`; `401` sin token, token inválido o vencido, o usuario inactivo; `403` rol `lector` o viaje de un cliente fuera de `usuario_clientes`; `404` viaje no encontrado, o método distinto de `DELETE`; `500` error de SQL
  - envoltura `{ok, viaje_id, estado}`, más `msg` si ya estaba cancelado (`planificador/src/api/viajes.php:2023`)
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "viaje_id": 1, "estado": "cancelado" }
  ```

  (armado desde `planificador/src/api/viajes.php:2055`)
- **Efectos laterales:** ninguno
- **Lo llama:** ninguno
- **Notas:**
  - Pese al nombre, no usa la papelera (`eliminado_at`): cancela el viaje y todos sus tramos no cancelados, también los `completado` (`planificador/src/api/viajes.php:2043`).
  - No se marca `duplicada` con `POST bitacora:src/despachos/cambiar_estado_viaje.php` (`estado = cancelado`), porque no hacen lo mismo. Allá se respetan los tramos completados (`bitacora/src/despachos/cambiar_estado_viaje.php:170`) y se responde 409 si todos lo están (`bitacora/src/despachos/cambiar_estado_viaje.php:143`). Aquí se pierde el estado de los tramos ya hechos. Va en `migracion-escritura-monitoreo` porque esa feature cubre el cambio de estado.

### `GET planificador:src/api/viajes.php?action=buscar_rutas`

- **Entrada:**
  - `cliente_id` (URL, entero, obligatorio)
  - `q` (URL, texto, opcional, por defecto vacío; filtra por `ruta`, `etiqueta`, `origen`, `lugar_carga` o `destino` sin distinguir mayúsculas)
  - `limit` (URL, entero, opcional, por defecto `10`, acotado a 1–10)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `tramos_catalogo(id, cliente_id, etiqueta, ruta, origen, lugar_carga, destino, veces_usada, ultima_vez_usada, es_favorito, activo, created_at, updated_at)`, `viaje_tramos(viaje_id, ruta, origen, lugar_carga, destino, estado, created_at, updated_at)`, `viajes(id, cliente_id, created_at, updated_at)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` lista de rutas, que puede ir vacía; `400` falta `cliente_id`; `401` sin token, token inválido o vencido, o usuario inactivo; `403` cliente fuera de `usuario_clientes` (también un no `admin` sin clientes); `404` método distinto de `GET`; `500` error de SQL
  - envoltura `{ok, rutas, total}`; cada ruta `{id, ruta, origen, lugar_carga, destino, veces_usada, ultima_vez_usada, etiqueta}`, con `id` 0 si la ruta sale de `viaje_tramos`
  - orden: dos consultas, el catálogo con `ORDER BY prioridad ASC, es_favorito DESC, veces_usada DESC, ultima_vez_usada DESC` y `viaje_tramos` agrupado con `ORDER BY prioridad ASC, veces_usada DESC, ultima_vez_usada DESC`. Después se quitan las repetidas por `ruta|origen|lugar_carga|destino` y un `usort` ordena por prioridad de coincidencia con `q`, por procedencia (favorito del catálogo, resto del catálogo, `viaje_tramos`), por `veces_usada` desc y por `ultima_vez_usada` desc; se cortan `limit` rutas. Entre empates queda el orden de las consultas, que no está garantizado
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/viajes/GET_action-buscar_rutas/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:7599`
- **Notas:**
  - Consulta `SHOW TABLES` y `SHOW COLUMNS` de `tramos_catalogo` para elegir las columnas (`planificador/src/api/viajes.php:3688`).
  - Las rutas que salen de `viaje_tramos` excluyen tramos cancelados y las firmas ocultas (filas del catálogo con `activo = 0`), pero no los viajes ni los tramos en papelera: el `WHERE` no mira `eliminado_at` (`planificador/src/api/viajes.php:3778`).
  - `ultima_vez_usada` de las rutas agregadas sale de `updated_at`/`created_at` (`planificador/src/api/viajes.php:3817`): depende de la hora de carga del escenario (fecha ancla).
  - Ruta nueva: `GET /api/v2/rutas-frecuentes`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `DELETE planificador:src/api/viajes.php?action=ocultar_ruta_historial`

- **Entrada:**
  - `id` (cuerpo JSON, entero, opcional, por defecto `0`; si es mayor que 0 oculta esa fila del catálogo)
  - `cliente_id` (cuerpo JSON, entero, obligatorio si `id` es 0)
  - `ruta` (cuerpo JSON, texto, opcional; si `id` es 0 hace falta al menos uno entre `ruta`, `origen`, `lugar_carga` y `destino`)
  - `origen` (cuerpo JSON, texto, opcional)
  - `lugar_carga` (cuerpo JSON, texto, opcional)
  - `destino` (cuerpo JSON, texto, opcional)
  - `_method` (URL, texto, opcional: `DELETE` cuando la petición va por `POST`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `tramos_catalogo(id, cliente_id, activo)`
- **Escribe:** `tramos_catalogo.activo`, `+tramos_catalogo(cliente_id, etiqueta, ruta, origen, lugar_carga, destino, activo)`
- **Respuesta:**
  - `200` ruta oculta, o ya lo estaba (con `msg`, `planificador/src/api/viajes.php:3937`); `400` JSON inválido, falta `cliente_id` o no hay datos de ruta; `401` sin token, token inválido o vencido, o usuario inactivo; `403` rol `lector` o cliente fuera de `usuario_clientes`; `404` ruta no encontrada, o método distinto de `DELETE`; `500` sin tabla `tramos_catalogo` o error de SQL
  - envoltura `{ok, id, activo}`, más `msg` si ya estaba oculta
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "id": 12, "activo": 0 }
  ```

  (armado desde `planificador/src/api/viajes.php:3988`; con `id` > 0 la respuesta sale de `planificador/src/api/viajes.php:3947`)
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:7687`
- **Notas:**
  - Con `id` 0, la ruta viene de `viaje_tramos` y no tiene fila en el catálogo. Entonces se crea una fila ya inactiva con la etiqueta `… (oculta <uniqid>)` (`planificador/src/api/viajes.php:3967`) y sin `firma_ruta`, así que `upsert_historial_ruta` no la encuentra después.
  - Ruta nueva: `POST /api/v2/rutas-frecuentes/ocultar`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `GET planificador:src/api/viajes.php?action=listar_operadores`

- **Entrada:**
  - `cliente_id` (URL, entero, obligatorio)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `operadores(id, cliente_id, nombre, telefonos, activo, created_at, updated_at)`
- **Escribe:** ninguna
- **Respuesta:**
  - `200` lista de operadores activos del cliente, que puede ir vacía; `400` falta `cliente_id`; `401` sin token, token inválido o vencido, o usuario inactivo; `403` cliente fuera de `usuario_clientes` (también un no `admin` sin clientes); `404` método distinto de `GET`; `500` error de SQL
  - envoltura `{ok, operadores, total}`; cada operador `{id, nombre, telefonos, created_at, updated_at}`
  - orden: `ORDER BY nombre ASC`
- **Ejemplo:** `api/tests/fixtures/paridad/planificador/src/api/viajes/GET_action-listar_operadores/admin.json`
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:7170`, `planificador/src/index.html:7215`
- **Notas:**
  - Consulta `SHOW TABLES LIKE 'operadores'`: si la tabla no existe responde una lista vacía (`planificador/src/api/viajes.php:3999`). Con `planificador.sql` en el escenario, la tabla existe.
  - Ruta nueva: `GET /api/v2/operadores`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `POST planificador:src/api/viajes.php?action=crear_operador`

- **Entrada:**
  - `cliente_id` (cuerpo JSON, entero, obligatorio)
  - `nombre` (cuerpo JSON, texto, obligatorio)
  - `telefonos` (cuerpo JSON, texto, opcional; vacío → `NULL`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `operadores(id, cliente_id, nombre, activo)`
- **Escribe:** `+operadores(cliente_id, nombre, telefonos)`
- **Respuesta:**
  - `201` operador creado; `400` JSON inválido, o falta `cliente_id` o `nombre`; `401` sin token, token inválido o vencido, o usuario inactivo; `403` rol `lector` o cliente fuera de `usuario_clientes`; `404` método distinto de `POST`; `409` ya hay un operador activo con ese nombre en el cliente; `500` error de SQL
  - envoltura `{ok, operador}`; `operador` con `{id, nombre, telefonos}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "operador": { "id": 5, "nombre": "Operador de prueba", "telefonos": null }
  }
  ```

  (armado desde `planificador/src/api/viajes.php:4082`)
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:7372`
- **Notas:**
  - El frontend la llama por `POST` sin `_method`.
  - Ruta nueva: `POST /api/v2/operadores`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `PUT planificador:src/api/viajes.php?action=actualizar_operador`

- **Entrada:**
  - `operador_id` (cuerpo JSON, entero, obligatorio)
  - `nombre` (cuerpo JSON, texto, opcional; no puede quedar vacío)
  - `telefonos` (cuerpo JSON, texto, opcional; vacío → `NULL`)
  - `_method` (URL, texto, opcional: `PUT` cuando la petición va por `POST`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `operadores(id, cliente_id, nombre, telefonos, activo)`
- **Escribe:** `operadores.nombre`, `operadores.telefonos`
- **Respuesta:**
  - `200` operador actualizado; `400` JSON inválido, falta `operador_id`, `nombre` vacío o ningún campo para actualizar; `401` sin token, token inválido o vencido, o usuario inactivo; `403` rol `lector` u operador de un cliente fuera de `usuario_clientes`; `404` operador no encontrado o inactivo, o método distinto de `PUT`; `409` otro operador activo del cliente ya tiene ese nombre; `500` error de SQL
  - envoltura `{ok, operador}`; `operador` con `{id, nombre, telefonos}`
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  {
    "ok": true,
    "operador": { "id": 2, "nombre": "Operador de prueba", "telefonos": "4770000000" }
  }
  ```

  (armado desde `planificador/src/api/viajes.php:4179`)
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:7371`
- **Notas:**
  - Ruta nueva: `PATCH /api/v2/operadores/{id}`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

### `DELETE planificador:src/api/viajes.php?action=eliminar_operador`

- **Entrada:**
  - `operador_id` (cuerpo JSON, entero, obligatorio)
  - `_method` (URL, texto, opcional: `DELETE` cuando la petición va por `POST`)
- **Lee:** `usuarios(id, email, nombre, role, activo)`, `clientes(id, nombre, activo)`, `usuario_clientes(usuario_id, cliente_id)`, `operadores(id, cliente_id, activo)`
- **Escribe:** `operadores.activo`
- **Respuesta:**
  - `200` operador desactivado, o ya lo estaba (con `msg`, `planificador/src/api/viajes.php:4215`); `400` JSON inválido o falta `operador_id`; `401` sin token, token inválido o vencido, o usuario inactivo; `403` rol `lector` u operador de un cliente fuera de `usuario_clientes`; `404` operador no encontrado, o método distinto de `DELETE`; `500` error de SQL
  - envoltura `{ok, operador_id, activo}`, más `msg` si ya estaba desactivado
  - orden: no devuelve listas
- **Ejemplo:**

  ```json
  { "ok": true, "operador_id": 2, "activo": 0 }
  ```

  (armado desde `planificador/src/api/viajes.php:4229`)
- **Efectos laterales:** ninguno
- **Lo llama:** `planificador/src/index.html:7437`
- **Notas:**
  - Es un borrado lógico (`activo = 0`, `planificador/src/api/viajes.php:4222`). No limpia `unidades.operador_id`, así que las unidades siguen apuntando al operador desactivado.
  - Ruta nueva: `DELETE /api/v2/operadores/{id}`; mapeo y diferencias en [`docs/api-v2.md`](api-v2.md#portal-del-cliente-feature-15).

## Integraciones

| Servicio | Host o variable | Desde (archivo:línea) | Para qué | Qué datos salen | Endpoints |
| --- | --- | --- | --- | --- | --- |
| Sentry | `SENTRY_DSN` | `bitacora/config/sentry.php:157`, `bitacora/config/sentry.php:164` | Reportar errores de PHP. La única llamada explícita es por una falla de conexión a la base (`bitacora/src/db/db.php:85`); además, el SDK captura los errores que nadie atrapa al iniciarse. `sentry_log` solo lo llama `Logger` (`bitacora/config/security.php:158`), en un archivo que nadie incluye | la excepción y su traza, el contexto filtrado por `sentry_filter_context` (quita claves con password, token, correo, teléfono, gps, lat…), `environment`, `release` y las etiquetas `app` y `runtime`. Sin datos personales (`send_default_pii` en `false`, `bitacora/config/sentry.php:169`) y sin cuerpo de la petición | `POST bitacora:src/usuarios/login.php`, `GET bitacora:src/usuarios/session.php` y todo endpoint de la Bitácora que incluye `config/environment.php` (directo, o por `src/db/db.php` o `src/auth/jwt.php`) |
| Google Sheets API | `sheets.googleapis.com`, `GOOGLE_SHEETS_API_KEY`, `GOOGLE_SHEETS_SPREADSHEET_ID` | `bitacora/src/migracion/migrar_historico.php:161`, `bitacora/src/migracion/migrar_historico.php:174`, `bitacora/src/migracion/validar_paralelo.php:87`, `bitacora/src/migracion/validar_paralelo.php:95` | Leer la hoja histórica para migrarla a MariaDB y para comparar las dos en paralelo | en la URL: la clave de API (`?key=`), el ID de la hoja y el rango. Recibe las filas de la hoja | ninguno: son archivos `consola`, que bloquea `bitacora/src/migracion/.htaccess`. R9 no exige esta fila; la dejo para `migracion-corte` |
| Google Apps Script (respaldo en Google Sheets) | `GOOGLE_APPS_SCRIPT_URL`, `GOOGLE_SHEETS_BACKUP_ENABLED` | `bitacora/src/api/actualizar_fecha_sheets.php:50`, `bitacora/src/api/actualizar_fecha_sheets.php:76` | Cambiar en la hoja de respaldo la fecha programada de una unidad cuando monitoreo la cambia en la Bitácora; `GOOGLE_SHEETS_BACKUP_ENABLED` (por defecto encendido, `bitacora/src/api/actualizar_fecha_sheets.php:42`) lo apaga | JSON por `POST` con `unidad`, `fechaActual` y `fechaNueva`; sin token ni credenciales; sigue hasta 5 redirecciones, espera 15 s | `POST bitacora:src/api/actualizar_fecha_sheets.php` |
| Google Sheets | `docs.google.com` (sigue redirecciones solo a `*.google.com` y `*.googleusercontent.com` por `https`; en `bitacora/src/importaciones/importar_viajes.php:280` aparece escapado dentro de una regex, y `https?://([a-z0-9.-]+)` lo lee como host `docs`) | `bitacora/src/importaciones/importar_viajes.php:851`, `bitacora/src/importaciones/importar_viajes.php:316` | Descargar como `.xlsx` un Google Sheet compartido por enlace para importar su programación de viajes | El ID del Sheet (en la URL de exportación) y un User-Agent fijo; sin credenciales, cookies ni datos de la base | `POST bitacora:src/importaciones/importar_viajes.php?action=sheet_descargar` |
| Google Sheets | `SPREADSHEET_ID` | `planificador/src/config.php:62` | ID de la hoja de cálculo del flujo anterior a la base de datos. Hoy ningún archivo de este grupo llama a Google: `sheets.php` responde 410 | Nada hacia Google. `test.php` publica la longitud del ID (`planificador/src/api/test.php:36`) | `GET planificador:src/api/test.php?action=read` |
| Google (cuenta de servicio) | `GOOGLE_CREDENTIALS_PATH` | `planificador/src/config.php:64` | Ruta del JSON de credenciales de Google del flujo de Sheets; por defecto `credentials/google.json` en la raíz del repo | Nada hacia Google. `test.php` publica si el archivo existe (`planificador/src/api/test.php:37`) | `GET planificador:src/api/test.php?action=read` |
| Make (webhook de incidencias) | `hook.us2.make.com` | `bitacora/src/index.html:10674`, `bitacora/src/index.html:10677` | Avisar de una incidencia de seguimiento: el navegador la manda a un escenario de Make al agregarla en la pestaña de seguimiento (`addIncidencia`, `bitacora/src/index.html:13955`). No pasa por el PHP. La ruta del webhook está en el HTML público y no se copia aquí | `POST` JSON sin autenticación con `titulo`, `descripcion` (unidad, folio, fecha programada, nombre y teléfono del operador, ruta, origen, destino, severidad, estatus y dirección), `fecha` y `direccion`; los errores se ignoran | ninguno: lo dispara el navegador antes de guardar; la incidencia llega después a la base con `POST bitacora:src/seguimiento/guardar_seguimiento.php` |

## Llamadas del frontend sin endpoint

Llamadas de los `index.html` de legacy a un selector o archivo que el PHP no tiene. Las demás llamadas de `bitacora/src/index.html`, `planificador/src/index.html` y `planificador/index.html` tienen su endpoint: se revisaron los `phpApiPath(…)`, `trackerViajesApiUrl(…)`, `viajesApiUrl(…)` y las URL armadas a mano con `?action=`.

| Archivo:línea | Llamada | Qué responde el PHP | Nota |
| --- | --- | --- | --- |
| `planificador/src/index.html:5379` | `DELETE api/viajes.php?action=eliminar_unidad` | 404 «Accion 'eliminar_unidad' no reconocida…», del `default` del enrutador (`planificador/src/api/viajes.php:4308`) | La llamada está comentada, y el botón solo muestra un aviso (`planificador/src/index.html:5373`). Hoy no se hace: no hay nada que portar ni retirar |

## Resumen de seguridad

Los endpoints con marcas de seguridad, para `docs/security.md`. Las tres fallas de «Fallas encontradas en el PHP de producción» de `docs/security.md` están aquí con su marca: `escala-privilegios`, los informes `sin-sesion` y el `diagnostico` de `test.php`.

**`⚠️ sin-sesion` (7)**

- `GET bitacora:health.php`: responde `200` sin mirar la base. Inofensivo.
- `GET bitacora:index.php`: la página de la Bitácora. Inofensivo.
- `GET bitacora:src/informe/obtener_informes.php` y `GET bitacora:src/informe/obtener_informe_detalle.php`: sin token, responden los informes de todos los clientes. Se ve en sus fotografías `sin-sesion.json`, iguales a las de `admin` (Alta en `docs/security.md`).
- `GET planificador:src/api/sheets.php`: responde `410` siempre. Inofensivo.
- `GET planificador:src/api/test.php?action=read` y `GET planificador:src/api/test.php?action=write`: también `diagnostico`.

**`⚠️ escala-privilegios` (1)**

- `POST planificador:src/api/planificador.php?action=write#tipo=usuarios`: cualquier sesión crea usuarios y cambia el `role` de cualquiera, también a `admin` (Grave en `docs/security.md`). Además liga a cualquier usuario con un cliente y le reescribe las pestañas (`planificador/src/api/planificador.php:798`, `planificador/src/api/planificador.php:804`).

**`⚠️ diagnostico` (2)**

- `GET planificador:src/api/test.php?action=read` y `GET planificador:src/api/test.php?action=write`: sin sesión, el entorno, si hay clave API y credenciales, la longitud del ID de la hoja y los orígenes permitidos (Baja en `docs/security.md`).

**`⚠️ regla-de-oro` (8)**

- Con un token del Planificador, solo si las dos apps comparten `JWT_SECRET` (por confirmar):
  - `POST bitacora:src/api/viajes.php?action=actualizar_tramo`
  - `POST bitacora:src/api/viajes.php?action=guardar_gps`
  - `POST bitacora:src/api/viajes.php?action=agregar_incidencia`
  - `POST bitacora:src/api/viajes.php?action=eliminar_incidencia`
  - `POST bitacora:src/seguimiento/guardar_seguimiento.php`
- Con el token del propio cliente, en el Planificador. Ningún frontend las llama hoy, pero responden a cualquier `editor`:
  - `PUT planificador:src/api/viajes.php?action=guardar_gps`
  - `POST planificador:src/api/viajes.php?action=agregar_incidencia`
  - `DELETE planificador:src/api/viajes.php?action=eliminar_incidencia`

**`⚠️ cors-abierto` (43)**

- Todos los endpoints de la Bitácora salvo `GET bitacora:health.php` y `GET bitacora:index.php`. Ya está en `docs/security.md` como CORS `*` con token Bearer.
- El Planificador no manda `*`:
  - `src/api/planificador.php` refleja el `Origin` si está en `ALLOWED_ORIGINS` (`planificador/src/RequestValidator.php:61`);
  - `src/api/viajes.php` no manda el encabezado.

**Otras fallas vistas al inventariar**

No tienen marca propia y no están en `docs/security.md`. El detalle está en las Notas de cada endpoint.

| Gravedad | Dónde | Qué pasa |
| --- | --- | --- |
| Alta | `POST planificador:src/api/planificador.php?action=write#tipo=logistica`, `POST planificador:src/api/planificador.php?action=write#tipo=directorio_monitoreo` | `handle_write` no mira el rol (`planificador/src/api/planificador.php:1071`): un `lector` escribe despachos, unidades y contactos. En `logistica`, con 0 o 2 o más clientes, el cliente sale de la fila y se crea si no existe (`planificador/src/api/planificador.php:273`), y el upsert pisa datos de otro cliente. En `directorio_monitoreo`, un no `admin` sin clientes escribe en cualquiera (`planificador/src/api/planificador.php:1009`) |
| Alta, por confirmar en producción | raíz web del Planificador | La imagen sirve todo el repo (`planificador/dockerfile:33`), y `planificador/.htaccess:2` no niega `logs/`, los archivos de entorno ni `credentials/`. `config.php` escribe el log de PHP en `logs/error.log` (`planificador/src/config.php:41`). En Hostinger el repo se clona en el directorio público (`planificador/DEPLOYMENT_HOSTINGER.md:24`) |
| Alta, si comparten `JWT_SECRET` | `POST bitacora:src/seguimiento/guardar_seguimiento.php` | Un `editor` sobrescribe el seguimiento de otro cliente: `resolve_despacho` no coteja folio, unidad y fecha (`bitacora/src/seguimiento/guardar_seguimiento.php:74`). El upsert pisa la fila ajena y borra sus incidencias (`bitacora/src/seguimiento/guardar_seguimiento.php:446`) |
| Alta | `POST bitacora:src/informe/guardar_informe.php` | XSS almacenado: `titulo` se guarda tal cual (`bitacora/src/informe/guardar_informe.php:31`) y la pestaña de informes lo pinta con `innerHTML` sin escapar (`bitacora/src/index.html:17845`). Un usuario de un cliente ejecuta script en la sesión del admin que abre la lista |
| Media | `POST bitacora:src/informe/guardar_informe.php`, `POST bitacora:src/informe/eliminar_informe.php` | Un `lector` crea, sobrescribe y borra informes: usan `informes_get_auth_user` y no `informes_get_write_user` (`bitacora/src/informe/informe_auth.php:71`). `cliente_id` no se coteja con `usuario_clientes` (`bitacora/src/informe/guardar_informe.php:62`) |
| Media | `GET planificador:src/api/planificador.php?action=read&tipo=logistica`, `GET planificador:src/api/planificador.php?action=read&tipo=clientes`, `GET planificador:src/api/planificador.php?action=read&tipo=usuarios` | Un no `admin` sin clientes activos ve lo mismo que `admin` (`planificador/src/api/planificador.php:526`). Se ve en sus fotografías `lector-sin-clientes.json`, iguales a las de `admin` |
| Media, si comparten `JWT_SECRET` | `POST bitacora:src/despachos/cambiar_estado_viaje.php` | Solo rechaza `lector` (`bitacora/src/despachos/cambiar_estado_viaje.php:67`): un `editor` completa o cancela viajes, y el cambio pasa a sus tramos |
| Media | `PUT planificador:src/api/viajes.php?action=completar_tramo`, `PUT planificador:src/api/viajes.php?action=actualizar_tramo`, `PUT planificador:src/api/viajes.php?action=actualizar`, `DELETE planificador:src/api/viajes.php?action=eliminar_tramo`, `DELETE planificador:src/api/viajes.php?action=eliminar_viaje`, `DELETE planificador:src/api/viajes.php?action=eliminar_despacho`, `DELETE planificador:src/api/viajes.php?action=eliminar_registro` | El cliente (`editor`) completa tramos, cambia estados, cancela y manda a la papelera, que AGENTS.md §9.1 reserva a monitoreo, y no deja bitácora. Queda fuera de `regla-de-oro`, que solo mira reales, GPS, `operador_monitoreo` e incidencias |
| Media | `POST bitacora:src/usuarios/login.php`, `POST planificador:src/api/planificador.php?action=login` | No limitan intentos (`bitacora/src/usuarios/login.php:216`, `planificador/src/api/planificador.php:464`). `RateLimiter` existe (`bitacora/config/security.php:63`), pero nadie incluye ese archivo |
| Baja | casi todos los endpoints | Los errores devuelven el texto de MariaDB (`$conn->error`, `$stmt->error` o `$e->getMessage()`), p. ej. `bitacora/src/api/viajes.php:1153` y `planificador/src/api/viajes.php:4316` |
| Baja | Planificador | `header_remove()` borra los encabezados de seguridad que pone `config.php` (`planificador/src/api/viajes.php:12`, `planificador/src/api/planificador.php:36`) |
| Baja | las dos apps | Sin `JWT_SECRET`, los tokens se firman con `API_KEY` (`bitacora/src/auth/jwt.php:20`, `planificador/src/api/viajes.php:180`, `planificador/src/api/planificador.php:74`). Los tokens no llevan `iss` ni `aud`: uno de una app vale en la otra si comparten el secreto |
| Baja | `GET planificador:src/api/viajes.php?action=obtener` y otras acciones del Planificador, `POST bitacora:src/seguimiento/actualizar_fecha_programada.php` | Oráculos de existencia entre clientes: responden distinto si el id no existe o si es de otro cliente (`planificador/src/api/viajes.php:1179`, `bitacora/src/seguimiento/actualizar_fecha_programada.php:90`) |
| Baja | `POST bitacora:src/importaciones/importar_viajes.php?action=plantilla_guardar`, `…?action=preview`, `…?action=commit` | El enrutador acepta `GET` en todas las acciones, también en las que escriben (`bitacora/src/importaciones/importar_viajes.php:780`) |
| Baja | `POST planificador:src/api/viajes.php?action=agregar_incidencia` | Calcula `creado_por` (`planificador/src/api/viajes.php:1855`), pero el `INSERT` no lo incluye (`planificador/src/api/viajes.php:1859`): no se sabe quién registró la incidencia |
| Baja | Make (ver «Integraciones») | La URL del webhook está en el HTML público de la Bitácora y recibe sin autenticación el nombre y el teléfono del operador |
| Baja | `bitacora/src/migracion/` | Los archivos `consola` dependen solo de `bitacora/src/migracion/.htaccess:2`. Con un servidor que ignore `.htaccess`, `bitacora/src/migracion/limpiar_clientes_orfanos.php:15` borra filas con un `GET ?confirm=…` y `validar_paralelo.php` no pide token |
| Baja | `GET bitacora:src/usuarios/session.php` | Firma un token nuevo en cada llamada y no hay revocación (`bitacora/src/usuarios/session.php:249`): un token robado se renueva mientras el usuario siga activo |

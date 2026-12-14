---
tags: [legacy, inventario]
bitacora: e642ebd
planificador: 9589aa6
---

# Inventario de los endpoints PHP legacy

## Cómo leer este inventario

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
| `GET bitacora:health.php` | cualquiera | lectura | ninguna | admin, editor, lector | no-aplica | — | pendiente | 4 |
| `GET bitacora:index.php` | cualquiera | lectura | ninguna | admin, editor, lector | no-aplica | — | pendiente | — pagina-html |
| `POST bitacora:src/admin/cliente_usuario.php` | POST | escritura | requerida | admin | no-aplica | — | pendiente | — |
| `GET bitacora:src/admin/clientes.php` | GET | lectura | requerida | admin | no-aplica | — | pendiente | 4 |
| `POST bitacora:src/admin/clientes.php` | POST | escritura | requerida | admin | no-aplica | — | pendiente | — |
| `GET bitacora:src/admin/resumen.php` | cualquiera | lectura | requerida | admin | no-aplica | — | pendiente | 4 |
| `GET bitacora:src/admin/usuarios.php` | GET | lectura | requerida | admin | no-aplica | — | pendiente | 4 |
| `POST bitacora:src/admin/usuarios.php` | POST | escritura | requerida | admin | no-aplica | — | pendiente | — |
| `POST bitacora:src/api/actualizar_fecha_sheets.php` | POST | escritura | requerida | admin, editor | ninguno | — | pendiente | — |
| `POST bitacora:src/api/viajes.php?action=contar_solicitudes_edicion` | POST | lectura | requerida | admin | no-aplica | — | pendiente | 4 |
| `POST bitacora:src/api/viajes.php?action=listar_solicitudes_edicion` | POST | lectura | requerida | admin | no-aplica | — | pendiente | 7 |
| `POST bitacora:src/api/viajes.php?action=aplicar_solicitud_edicion` | POST | escritura | requerida | admin | no-aplica | — | pendiente | — |
| `POST bitacora:src/api/viajes.php?action=cambiar_estado_solicitud_edicion` | POST | escritura | requerida | admin | no-aplica | — | pendiente | — |
| `POST bitacora:src/api/viajes.php?action=agregar_incidencia` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `POST bitacora:src/api/viajes.php?action=eliminar_incidencia` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `POST bitacora:src/api/viajes.php?action=guardar_gps` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `POST bitacora:src/api/viajes.php?action=actualizar_tramo` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `POST bitacora:src/api/viajes.php?action=completar_tramo` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `GET bitacora:src/contactos/obtener_directorio_monitoreo.php` | cualquiera | lectura | requerida | admin, editor, lector | usuario_clientes | — | pendiente | 7 |
| `GET bitacora:src/contactos/obtener_numeros_emergencia.php` | cualquiera | lectura | requerida | admin, editor, lector | no-aplica | — | pendiente | 4 |
| `POST bitacora:src/despachos/cambiar_estado_viaje.php` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `GET bitacora:src/despachos/obtener_despachos.php` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | pendiente | 7 |
| `GET bitacora:src/despachos/obtener_papelera.php` | GET | lectura | requerida | admin | no-aplica | — | pendiente | 4 |
| `GET bitacora:src/despachos/obtener_viajes.php` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | pendiente | 11 |
| `POST bitacora:src/despachos/reabrir_viaje.php` | POST | escritura | requerida | admin | no-aplica | — | pendiente | — |
| `POST bitacora:src/importaciones/importar_viajes.php?action=plantillas_listar` | GET, POST | lectura | requerida | admin | no-aplica | — | pendiente | 4 |
| `POST bitacora:src/importaciones/importar_viajes.php?action=plantilla_guardar` | GET, POST | escritura | requerida | admin | no-aplica | — | pendiente | — |
| `POST bitacora:src/importaciones/importar_viajes.php?action=sheet_descargar` | GET, POST | lectura | requerida | admin | no-aplica | — | pendiente | — servicio-externo |
| `POST bitacora:src/importaciones/importar_viajes.php?action=preview` | GET, POST | lectura-con-escritura | requerida | admin | no-aplica | — | pendiente | 4 |
| `POST bitacora:src/importaciones/importar_viajes.php?action=commit` | GET, POST | escritura | requerida | admin | no-aplica | — | pendiente | — |
| `POST bitacora:src/informe/eliminar_informe.php` | POST | escritura | requerida | admin, editor, lector | por-usuario | — | pendiente | — |
| `POST bitacora:src/informe/guardar_informe.php` | POST | escritura | requerida | admin, editor, lector | ninguno | — | pendiente | — |
| `GET bitacora:src/informe/obtener_informe_detalle.php` | cualquiera | lectura | opcional | admin, editor, lector | parcial | — | pendiente | 6 |
| `GET bitacora:src/informe/obtener_informes.php` | cualquiera | lectura | opcional | admin, editor, lector | parcial | — | pendiente | 6 |
| `GET bitacora:src/notificaciones/planificaciones.php` | GET | lectura-con-escritura | requerida | admin | no-aplica | — | pendiente | 4 |
| `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_leida` | POST | escritura | requerida | admin | no-aplica | — | pendiente | — |
| `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_leidas` | POST | escritura | requerida | admin | no-aplica | — | pendiente | — |
| `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_todas` | POST | escritura | requerida | admin | no-aplica | — | pendiente | — |
| `POST bitacora:src/origen_destino/actualizar_origen_destino.php` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `GET bitacora:src/origen_destino/obtener_origen_destino.php` | cualquiera | lectura | requerida | admin, editor, lector | usuario_clientes | — | pendiente | 5 |
| `POST bitacora:src/seguimiento/actualizar_fecha_programada.php` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `POST bitacora:src/seguimiento/guardar_seguimiento.php` | POST | escritura | requerida | admin, editor | parcial | — | pendiente | — |
| `GET bitacora:src/seguimiento/obtener_seguimiento.php` | cualquiera | lectura | requerida | admin, editor, lector | usuario_clientes | — | pendiente | 7 |
| `POST bitacora:src/usuarios/login.php` | POST | lectura | credenciales | admin, lector | usuario_clientes | — | pendiente | 6 |
| `GET bitacora:src/usuarios/session.php` | GET | lectura | requerida | admin, lector | usuario_clientes | — | pendiente | 5 |
| `POST planificador:src/api/planificador.php?action=login` | GET, POST, PUT, DELETE | lectura | credenciales | admin, editor, lector | usuario_clientes | — | pendiente | 5 |
| `GET planificador:src/api/planificador.php?action=read&tipo=clientes` | GET, POST, PUT, DELETE | lectura | requerida | admin, editor, lector | parcial | — | pendiente | 5 |
| `GET planificador:src/api/planificador.php?action=read&tipo=usuarios` | GET, POST, PUT, DELETE | lectura | requerida | admin, editor, lector | parcial | — | pendiente | 5 |
| `GET planificador:src/api/planificador.php?action=read&tipo=directorio_monitoreo` | GET, POST, PUT, DELETE | lectura | requerida | admin, editor, lector | usuario_clientes | — | pendiente | 5 |
| `GET planificador:src/api/planificador.php?action=read&tipo=logistica` | GET, POST, PUT, DELETE | lectura | requerida | admin, editor, lector | parcial | — | pendiente | 5 |
| `POST planificador:src/api/planificador.php?action=write#tipo=usuarios` | GET, POST, PUT, DELETE | escritura | requerida | admin, editor, lector | ninguno | — | pendiente | — |
| `POST planificador:src/api/planificador.php?action=write#tipo=logistica` | GET, POST, PUT, DELETE | escritura | requerida | admin, editor, lector | parcial | — | pendiente | — |
| `POST planificador:src/api/planificador.php?action=write#tipo=directorio_monitoreo` | GET, POST, PUT, DELETE | escritura | requerida | admin, editor, lector | parcial | — | pendiente | — |
| `POST planificador:src/api/planificador.php?action=delete_contact` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `GET planificador:src/api/sheets.php` | cualquiera | lectura | ninguna | admin, editor, lector | no-aplica | — | pendiente | 4 |
| `GET planificador:src/api/test.php?action=read` | GET, POST, PUT, DELETE | lectura | ninguna | admin, editor, lector | no-aplica | — | pendiente | 4 |
| `GET planificador:src/api/test.php?action=write` | GET, POST, PUT, DELETE | lectura | ninguna | admin, editor, lector | no-aplica | — | pendiente | 4 |
| `GET planificador:src/api/viajes.php?action=listar` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | pendiente | 8 |
| `GET planificador:src/api/viajes.php?action=obtener` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | pendiente | 8 |
| `GET planificador:src/api/viajes.php?action=unidades` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | pendiente | 6 |
| `PUT planificador:src/api/viajes.php?action=actualizar_unidad` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `PUT planificador:src/api/viajes.php?action=actualizar_despacho` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `POST planificador:src/api/viajes.php?action=crear_solicitud_edicion` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `GET planificador:src/api/viajes.php?action=listar_solicitudes_edicion` | GET | lectura | requerida | admin, editor, lector | por-usuario | — | pendiente | 4 |
| `DELETE planificador:src/api/viajes.php?action=eliminar_despacho` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `DELETE planificador:src/api/viajes.php?action=eliminar_registro` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `GET planificador:src/api/viajes.php?action=verificar_conflictos` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | pendiente | 7 |
| `POST planificador:src/api/viajes.php?action=crear` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `POST planificador:src/api/viajes.php?action=duplicar` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `POST planificador:src/api/viajes.php?action=agregar_tramo` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `PUT planificador:src/api/viajes.php?action=actualizar` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `PUT planificador:src/api/viajes.php?action=actualizar_tramo` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `PUT planificador:src/api/viajes.php?action=completar_tramo` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `PUT planificador:src/api/viajes.php?action=guardar_gps` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `POST planificador:src/api/viajes.php?action=agregar_incidencia` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `DELETE planificador:src/api/viajes.php?action=eliminar_incidencia` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `DELETE planificador:src/api/viajes.php?action=eliminar_tramo` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `DELETE planificador:src/api/viajes.php?action=eliminar_viaje` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `GET planificador:src/api/viajes.php?action=buscar_rutas` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | pendiente | 7 |
| `DELETE planificador:src/api/viajes.php?action=ocultar_ruta_historial` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `GET planificador:src/api/viajes.php?action=listar_operadores` | GET | lectura | requerida | admin, editor, lector | usuario_clientes | — | pendiente | 6 |
| `POST planificador:src/api/viajes.php?action=crear_operador` | POST | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `PUT planificador:src/api/viajes.php?action=actualizar_operador` | PUT, o POST con ?_method=PUT | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |
| `DELETE planificador:src/api/viajes.php?action=eliminar_operador` | DELETE, o POST con ?_method=DELETE | escritura | requerida | admin, editor | usuario_clientes | — | pendiente | — |

## Endpoints

### `GET bitacora:health.php`

### `GET bitacora:index.php`

### `POST bitacora:src/admin/cliente_usuario.php`

### `GET bitacora:src/admin/clientes.php`

### `POST bitacora:src/admin/clientes.php`

### `GET bitacora:src/admin/resumen.php`

### `GET bitacora:src/admin/usuarios.php`

### `POST bitacora:src/admin/usuarios.php`

### `POST bitacora:src/api/actualizar_fecha_sheets.php`

### `POST bitacora:src/api/viajes.php?action=contar_solicitudes_edicion`

### `POST bitacora:src/api/viajes.php?action=listar_solicitudes_edicion`

### `POST bitacora:src/api/viajes.php?action=aplicar_solicitud_edicion`

### `POST bitacora:src/api/viajes.php?action=cambiar_estado_solicitud_edicion`

### `POST bitacora:src/api/viajes.php?action=agregar_incidencia`

### `POST bitacora:src/api/viajes.php?action=eliminar_incidencia`

### `POST bitacora:src/api/viajes.php?action=guardar_gps`

### `POST bitacora:src/api/viajes.php?action=actualizar_tramo`

### `POST bitacora:src/api/viajes.php?action=completar_tramo`

### `GET bitacora:src/contactos/obtener_directorio_monitoreo.php`

### `GET bitacora:src/contactos/obtener_numeros_emergencia.php`

### `POST bitacora:src/despachos/cambiar_estado_viaje.php`

### `GET bitacora:src/despachos/obtener_despachos.php`

### `GET bitacora:src/despachos/obtener_papelera.php`

### `GET bitacora:src/despachos/obtener_viajes.php`

### `POST bitacora:src/despachos/reabrir_viaje.php`

### `POST bitacora:src/importaciones/importar_viajes.php?action=plantillas_listar`

### `POST bitacora:src/importaciones/importar_viajes.php?action=plantilla_guardar`

### `POST bitacora:src/importaciones/importar_viajes.php?action=sheet_descargar`

### `POST bitacora:src/importaciones/importar_viajes.php?action=preview`

### `POST bitacora:src/importaciones/importar_viajes.php?action=commit`

### `POST bitacora:src/informe/eliminar_informe.php`

### `POST bitacora:src/informe/guardar_informe.php`

### `GET bitacora:src/informe/obtener_informe_detalle.php`

### `GET bitacora:src/informe/obtener_informes.php`

### `GET bitacora:src/notificaciones/planificaciones.php`

### `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_leida`

### `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_leidas`

### `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_todas`

### `POST bitacora:src/origen_destino/actualizar_origen_destino.php`

### `GET bitacora:src/origen_destino/obtener_origen_destino.php`

### `POST bitacora:src/seguimiento/actualizar_fecha_programada.php`

### `POST bitacora:src/seguimiento/guardar_seguimiento.php`

### `GET bitacora:src/seguimiento/obtener_seguimiento.php`

### `POST bitacora:src/usuarios/login.php`

### `GET bitacora:src/usuarios/session.php`

### `POST planificador:src/api/planificador.php?action=login`

### `GET planificador:src/api/planificador.php?action=read&tipo=clientes`

### `GET planificador:src/api/planificador.php?action=read&tipo=usuarios`

### `GET planificador:src/api/planificador.php?action=read&tipo=directorio_monitoreo`

### `GET planificador:src/api/planificador.php?action=read&tipo=logistica`

### `POST planificador:src/api/planificador.php?action=write#tipo=usuarios`

### `POST planificador:src/api/planificador.php?action=write#tipo=logistica`

### `POST planificador:src/api/planificador.php?action=write#tipo=directorio_monitoreo`

### `POST planificador:src/api/planificador.php?action=delete_contact`

### `GET planificador:src/api/sheets.php`

### `GET planificador:src/api/test.php?action=read`

### `GET planificador:src/api/test.php?action=write`

### `GET planificador:src/api/viajes.php?action=listar`

### `GET planificador:src/api/viajes.php?action=obtener`

### `GET planificador:src/api/viajes.php?action=unidades`

### `PUT planificador:src/api/viajes.php?action=actualizar_unidad`

### `PUT planificador:src/api/viajes.php?action=actualizar_despacho`

### `POST planificador:src/api/viajes.php?action=crear_solicitud_edicion`

### `GET planificador:src/api/viajes.php?action=listar_solicitudes_edicion`

### `DELETE planificador:src/api/viajes.php?action=eliminar_despacho`

### `DELETE planificador:src/api/viajes.php?action=eliminar_registro`

### `GET planificador:src/api/viajes.php?action=verificar_conflictos`

### `POST planificador:src/api/viajes.php?action=crear`

### `POST planificador:src/api/viajes.php?action=duplicar`

### `POST planificador:src/api/viajes.php?action=agregar_tramo`

### `PUT planificador:src/api/viajes.php?action=actualizar`

### `PUT planificador:src/api/viajes.php?action=actualizar_tramo`

### `PUT planificador:src/api/viajes.php?action=completar_tramo`

### `PUT planificador:src/api/viajes.php?action=guardar_gps`

### `POST planificador:src/api/viajes.php?action=agregar_incidencia`

### `DELETE planificador:src/api/viajes.php?action=eliminar_incidencia`

### `DELETE planificador:src/api/viajes.php?action=eliminar_tramo`

### `DELETE planificador:src/api/viajes.php?action=eliminar_viaje`

### `GET planificador:src/api/viajes.php?action=buscar_rutas`

### `DELETE planificador:src/api/viajes.php?action=ocultar_ruta_historial`

### `GET planificador:src/api/viajes.php?action=listar_operadores`

### `POST planificador:src/api/viajes.php?action=crear_operador`

### `PUT planificador:src/api/viajes.php?action=actualizar_operador`

### `DELETE planificador:src/api/viajes.php?action=eliminar_operador`

## Integraciones

## Llamadas del frontend sin endpoint

## Resumen de seguridad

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
| `bitacora/config/environment.php` | `pendiente` | `biblioteca` | incluida por `bitacora/config/security.php`, `bitacora/config/sentry.php`, `bitacora/src/api/actualizar_fecha_sheets.php`, `bitacora/src/auth/jwt.php`, `bitacora/src/db/db.php`, `bitacora/src/migracion/migrar_historico.php`, `bitacora/src/migracion/validar_paralelo.php` |
| `bitacora/config/security.php` | `pendiente` | `sin-uso` | ningún archivo la incluye |
| `bitacora/config/sentry.php` | `pendiente` | `biblioteca` | incluida por `bitacora/config/environment.php` |
| `bitacora/health.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/index.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/admin/admin_common.php` | `pendiente` | `biblioteca` | incluida por `bitacora/src/admin/cliente_usuario.php`, `bitacora/src/admin/clientes.php`, `bitacora/src/admin/resumen.php`, `bitacora/src/admin/usuarios.php`, `bitacora/src/importaciones/importar_viajes.php` |
| `bitacora/src/admin/cliente_usuario.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/admin/clientes.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/admin/resumen.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/admin/usuarios.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/api/actualizar_fecha_sheets.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/api/viajes.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/auth/jwt.php` | `pendiente` | `biblioteca` | incluida por `bitacora/src/admin/admin_common.php`, `bitacora/src/api/viajes.php`, `bitacora/src/despachos/cambiar_estado_viaje.php`, `bitacora/src/despachos/obtener_papelera.php`, `bitacora/src/despachos/reabrir_viaje.php`, `bitacora/src/informe/informe_auth.php`, `bitacora/src/usuarios/login.php`, `bitacora/src/usuarios/session.php` |
| `bitacora/src/contactos/obtener_directorio_monitoreo.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/contactos/obtener_numeros_emergencia.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/db/db.php` | `pendiente` | `biblioteca` | incluida por `bitacora/src/admin/admin_common.php`, `bitacora/src/api/actualizar_fecha_sheets.php`, `bitacora/src/api/viajes.php`, `bitacora/src/contactos/obtener_directorio_monitoreo.php`, `bitacora/src/despachos/cambiar_estado_viaje.php`, `bitacora/src/despachos/obtener_despachos.php`, `bitacora/src/despachos/obtener_papelera.php`, `bitacora/src/despachos/obtener_viajes.php`, `bitacora/src/despachos/reabrir_viaje.php`, `bitacora/src/informe/eliminar_informe.php`, `bitacora/src/informe/guardar_informe.php`, `bitacora/src/informe/obtener_informe_detalle.php`, `bitacora/src/informe/obtener_informes.php`, `bitacora/src/migracion/limpiar_clientes_orfanos.php`, `bitacora/src/migracion/limpiar_historico_google_sheets.php`, `bitacora/src/migracion/migrar_historico.php`, `bitacora/src/migracion/validar_paralelo.php`, `bitacora/src/notificaciones/planificaciones.php`, `bitacora/src/origen_destino/actualizar_origen_destino.php`, `bitacora/src/origen_destino/obtener_origen_destino.php`, `bitacora/src/seguimiento/actualizar_fecha_programada.php`, `bitacora/src/seguimiento/guardar_seguimiento.php`, `bitacora/src/seguimiento/obtener_seguimiento.php`, `bitacora/src/usuarios/crear_usuario_cliente.php`, `bitacora/src/usuarios/login.php`, `bitacora/src/usuarios/session.php` |
| `bitacora/src/despachos/cambiar_estado_viaje.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/despachos/obtener_despachos.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/despachos/obtener_papelera.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/despachos/obtener_viajes.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/despachos/reabrir_viaje.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/importaciones/importar_viajes.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/informe/eliminar_informe.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/informe/guardar_informe.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/informe/informe_auth.php` | `pendiente` | `biblioteca` | incluida por `bitacora/src/api/actualizar_fecha_sheets.php`, `bitacora/src/contactos/obtener_directorio_monitoreo.php`, `bitacora/src/contactos/obtener_numeros_emergencia.php`, `bitacora/src/despachos/obtener_despachos.php`, `bitacora/src/despachos/obtener_viajes.php`, `bitacora/src/informe/eliminar_informe.php`, `bitacora/src/informe/guardar_informe.php`, `bitacora/src/informe/obtener_informe_detalle.php`, `bitacora/src/informe/obtener_informes.php`, `bitacora/src/notificaciones/planificaciones.php`, `bitacora/src/origen_destino/actualizar_origen_destino.php`, `bitacora/src/origen_destino/obtener_origen_destino.php`, `bitacora/src/seguimiento/actualizar_fecha_programada.php`, `bitacora/src/seguimiento/guardar_seguimiento.php`, `bitacora/src/seguimiento/obtener_seguimiento.php` |
| `bitacora/src/informe/obtener_informe_detalle.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/informe/obtener_informes.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/migracion/limpiar_clientes_orfanos.php` | `pendiente` | `consola` | `bitacora/src/migracion/.htaccess` (`Require all denied`) |
| `bitacora/src/migracion/limpiar_historico_google_sheets.php` | `pendiente` | `consola` | `bitacora/src/migracion/.htaccess` (`Require all denied`) |
| `bitacora/src/migracion/migrar_historico.php` | `pendiente` | `consola` | `bitacora/src/migracion/.htaccess` (`Require all denied`) |
| `bitacora/src/migracion/validar_paralelo.php` | `pendiente` | `consola` | `bitacora/src/migracion/.htaccess` (`Require all denied`) |
| `bitacora/src/notificaciones/notificaciones_lib.php` | `pendiente` | `biblioteca` | incluida por `bitacora/src/notificaciones/planificaciones.php` |
| `bitacora/src/notificaciones/planificaciones.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/origen_destino/actualizar_origen_destino.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/origen_destino/obtener_origen_destino.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/seguimiento/actualizar_fecha_programada.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/seguimiento/guardar_seguimiento.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/seguimiento/obtener_seguimiento.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/usuarios/crear_usuario_cliente.php` | `pendiente` | `consola` | `PHP_SAPI !== 'cli'` → 404 (`bitacora/src/usuarios/crear_usuario_cliente.php:4`) |
| `bitacora/src/usuarios/login.php` | `pendiente` | `endpoint` | pendiente |
| `bitacora/src/usuarios/session.php` | `pendiente` | `endpoint` | pendiente |
| `planificador/src/RequestValidator.php` | `pendiente` | `biblioteca` | incluida por `planificador/src/api/planificador.php`, `planificador/src/api/test.php` |
| `planificador/src/api/planificador.php` | `pendiente` | `endpoint` | pendiente |
| `planificador/src/api/sheets.php` | `pendiente` | `endpoint` | pendiente |
| `planificador/src/api/test.php` | `pendiente` | `endpoint` | pendiente |
| `planificador/src/api/viajes.php` | `pendiente` | `endpoint` | pendiente |
| `planificador/src/config.php` | `pendiente` | `biblioteca` | incluida por `planificador/src/api/test.php`, `planificador/src/api/viajes.php`, `planificador/src/db.php` |
| `planificador/src/db.php` | `pendiente` | `biblioteca` | incluida por `planificador/src/api/planificador.php`, `planificador/src/api/viajes.php` |

## Literales que no son selectores

## Índice

## Endpoints

## Integraciones

## Llamadas del frontend sin endpoint

## Resumen de seguridad

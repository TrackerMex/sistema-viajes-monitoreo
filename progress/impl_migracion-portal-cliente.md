# Implementación — migracion-portal-cliente

El detalle de cada parte está en `progress/migracion-portal-cliente/`:
`informe-programacion.md` (R1–R27, R43, R48, R49), `informe-catalogos.md`
(R28–R41, R44–R47) y los informes de las pantallas.

## Pruebas aprobadas cuya expectativa cambió (API, programación)

| Prueba | Qué cambió | Motivo |
|---|---|---|
| `auth_rls.rs`, listas de permisos y políticas | `unidades`, `operadores` y `directorio_monitoreo` tienen `INSERT` y `UPDATE` por columna y sus políticas; `bitacora_eventos` tiene una política más | R7 y R48: el editor escribe sus catálogos y firma sus eventos |
| `convivencia_rol_api.rs`, permisos del migrador restringido | Un rol más, `tracker_programacion`, dueño de nueve funciones | R48 |
| `lectura_recursos.rs::r12_tramo_completo_catalogo_unicode_e_incidencias_por_fecha_e_id` | Los tramos del detalle traen `dia_captura`; los del listado no | R43 |
| `lectura_recursos.rs::r7_r8_r9_eventos_del_viaje_con_autor_nota_regla_y_desempate` | El detalle trae `version` también para `cliente_editor`; sigue sin salir para `cliente_lector` | R9: el editor la manda en `If-Match` |
| `lectura_paridad.rs::r22_r23_e4_cada_fotografia_con_su_usuario_y_las_correcciones_de_v2` | Comprueba y aparta `dia_captura` y la `version` del editor antes de comparar con la fotografía | R9 y R43: el PHP no los da |
| `lectura_comun.rs::r1_otro_metodo_es_405_sin_consultar_la_base` | `Allow` es la lista de métodos de cada ruta, ya no siempre `GET`. Cubre las diez rutas del portal, y pide sin sesión los métodos anunciados para comprobar que existen | R49: `/viajes`, `/viajes/{id}` y `/unidades` ahora también escriben |
| `esquema_paridad.rs::r1_las_mismas_claves_unicas_e_indices_con_su_nombre` | Admite `idx_viajes_cliente_folio_normalizado` | R19: índice propio de la app nueva, con su prueba en `esquema_indices.rs` |

Los cambios de `GET /api/v2/unidades` (R36) están en los commits de la parte de
catálogos.

## Entrega

| Qué | Dónde |
|---|---|
| Contrato y migración `0015` | `833d711`; corregida en `6e79fd6` (R21, R30) |
| Programar, agregar tramos y corregir | `6535b43`, `3e9b6c8`, `fc955a2` |
| Catálogos, empalmes y números de emergencia | `5f9ab39`, `dfb3736` |
| Planificar viaje, Unidades y Contactos | `f0b5a48`, `cb2d831`, `24968d1` |
| Pruebas que faltaban y trazabilidad | `8ec3f39`, `6e79fd6`, `d98b46a` |

Resultado en el PostgreSQL propio (5435), sobre `6e79fd6`: `cargo test` completo, 630 pasan, 0 fallan y 6 ignoradas. `./init.sh` y Playwright completos se corren sobre la versión unida con la 14, la 24 y la 12, porque esta rama se separó antes de que entrara la 14.

Los viajes en curso muestran «Sin GPS» hasta que exista la 20.

## Correcciones tras la revisión independiente

| Hallazgos de [la revisión](review_migracion-portal-cliente.md) | Qué cambió | Commit |
|---|---|---|
| Fecha de inicio y captura (1, 2, 3, 6, 7) | Cambiar la fecha de inicio mueve los horarios que nadie tocó; una recarga por conflicto conserva lo capturado; el resumen dice el día de cada hora | `d42c0a4` |
| API y migración (4, 5, 8, 9, 10, 17) | Guardas con `pg_temp` al final y sin permiso de tablas temporales; el despacho solo recibe lo que cambió; 403 o 404 al perder el acceso a media petición | `57f68e0` |
| Detalles de la web | Recargar conserva lo escrito en Contactos, y Mis viajes solo ofrece lo que la API acepta | `bd75fd5` |
| Revisión cruzada de Planificar | Horarios alineados y con etiqueta, errores que se quitan al corregir y aviso si se pierde el permiso al enviar | `54f9436` |

La `0015` cambió en su sitio: una base que tuviera la versión anterior se vuelve a crear. El detalle está en `progress/migracion-portal-cliente/informe-revision-api.md` e `informe-revision-planificar.md`.

**Límite aceptado:** si llega otra copia de datos con el formulario abierto, el marco de la 11 vuelve a montar la pantalla y la captura se pierde. No ocurre en la práctica: mientras hay copias nuevas el portal está en solo lectura, y en el corte el refresco se detiene antes de abrir la escritura.

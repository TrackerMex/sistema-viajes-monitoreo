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

**Límite aceptado:** si llega otra copia de datos con el formulario abierto, el marco de la 11 vuelve a montar la pantalla y la captura se pierde. Con el portal abierto no puede pasar: `importar` y `refrescar` se rechazan mientras la escritura está encendida. Queda una ventana, una sola vez, en el corte: una pestaña que capturó en solo lectura y se entera a la vez de la última copia y de la apertura pierde esa captura. Nada enviado se pierde.

## Segunda vuelta

Hallazgos A–I de la segunda revisión, más J y K, que agregó el leader al ver las capturas.

| Punto | Qué cambió | Commit |
|---|---|---|
| A (R4) | Un campo de monitoreo en un alta vuelve a dar 403. Es la misma línea que `d909921` de otra rama | `78b7c2a` |
| B | Trazabilidad con `57f68e0`, y con las pruebas y los commits de esta vuelta | con este informe |
| C (R9, R58) | Si otra persona cambió el mismo dato, un aviso dice cuál y su valor nuevo, también cuando el viaje se refresca por detrás. Lo capturado se conserva | `4f15cd5` |
| D (R3, R9) | Un conflicto solo se vuelve 404 si se perdió el cliente de la petición, no otro | `cdbf526` |
| E (R62) | Sin cambios no se envía nada y se explica | `4f15cd5` |
| F (R60) | «Cerrar sesión» pregunta si hay cambios sin enviar; si la aplicación expulsa a la persona, no pregunta | `4f15cd5` |
| G (R50) | Sin el permiso, «Planificar viaje» pregunta antes de quitar lo capturado | `4f15cd5` |
| H (R58) | Si el viaje ya no existe, no ofrece reintentar; ofrece «Ir a Mis viajes» | `4f15cd5` |
| I (R66) | Prueba de «Recargar datos» del operador: nota las dos roturas de la revisión | `efac357` |
| J (R65–R67) | En pantallas angostas cada fila de Unidades, Operadores y Contactos es una tarjeta, con sus acciones completas | `5b36cc2` |
| K (R67) | Una palabra, un teléfono o un económico no se parten; una cadena larga sin espacios sí, sin desbordar | `5b36cc2` |

**Error que no estaba en la revisión (R62, `357a3d1`).** Al corregir un viaje al que le falta un número de tramo, el cambio se comparaba con otro tramo. Con los tramos 1, 3 y 4, lo corregido en el 4 se mandaba al 3; con 1 y 3, lo corregido en el 3 se perdía. Apareció al hacer E.

**Decisiones:**

- **C:** si el aviso llegó por detrás y la persona no lo ha visto, el primer «Guardar correcciones» la lleva al aviso en vez de guardar. El segundo sí guarda.
- **J:** las tarjetas llegan hasta 1024 px en Unidades y Operadores, y hasta 1280 px en Contactos, no solo hasta 768. A 768 las tablas no caben: las acciones seguían cortadas.
- **J:** es la misma tabla acomodada con CSS, con sus roles escritos. No se repite nada en el DOM y los nombres accesibles no cambian.

**Una prueba que fallaba según la carga (`e8430be`, de la 14).** El primer `./init.sh` terminó con 101 en `clerk_operador.rs::r17_el_tramite_conserva_el_bloqueo_de_fase_y_el_de_clerk_hasta_terminar`: un segundo trámite debía dar 4 y dio 0.

- **Causa:** la prueba daba 2.5 s fijos para arrancar y terminar ese segundo proceso. Con la máquina cargada no alcanzaron (el archivo tardó 40 s; normalmente, 13) y el primer trámite ya había soltado su bloqueo.
- **Descartado:** no fue otra corrida sobre la misma base (nadie más usa 5435), ni un error del producto.
- **Cómo se comprobó:** sola pasó 10 de 10, y con su archivo, 4 de 4. Con la ventana en 0.3 s falló igual 3 de 3. Con el segundo trámite retrasado 4 s, la versión anterior falla y la nueva pasa.
- **Arreglo:** el Clerk simulado retiene su respuesta hasta que la prueba la suelta. `con_cambio_a_la_mitad` tenía la misma carrera y usa lo mismo. Las expectativas no cambiaron.

### Resultados

Sobre `e8430be`, con la base `tracker_impl15` en 5435. Después solo cambiaron documentos.

| Qué | Resultado |
|---|---|
| `./init.sh` completo | Salida 0 |
| `cargo test` | 838 pasan, 0 fallan, 6 ignoradas |
| Clippy, tipos, lint, formato y auditoría | Sin errores |
| Vitest | 1063 pasan (97 archivos), con las guardianas de diseño |
| Playwright completo (`E2E_PUERTO=4178`) | 443 pasan, 53 omitidas por ancho, 0 fallan |

Playwright reescribió 21 capturas. Se restauraron: en las de Planificar solo cambiaba la fecha del día. Las de los catálogos son nuevas y están en `progress/migracion-portal-cliente/capturas/`.

### Riesgos

- Un texto de más de 20 letras sin espacios se puede partir. Si varios datos de un contacto fueran así de largos a la vez, la tabla se desplazaría dentro de su marco.
- En las capturas de página completa a 390 px, la barra inferior sale a media imagen: es efecto de la captura, no de la pantalla.
- El grafo de mapas está desactualizado; `init.sh` solo avisa.

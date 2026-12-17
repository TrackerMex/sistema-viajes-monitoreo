# Informe · Correcciones de la revisión: API y migración 0015

Los hallazgos 4, 5, 8, 9, 10 y 17 están corregidos, cada uno con su prueba, salvo el 17, que es de documentos. No hay commit: todo queda en el árbol de trabajo.

**La 0015 cambió.** Una base que ya la tenía aplicada hay que volver a crearla.

## Hallazgo 4: tablas temporales (R48)

**Funciones que no cerraban con `pg_temp`.** Eran siete, y la prueba nueva las encontró antes de corregir:

| Migración | Función |
|---|---|
| 0004 | `tracker_usuario_actual`, `tracker_rol_actual`, `tracker_acceso_por_clerk`, `tracker_es_monitoreo`, `tracker_clientes_del_usuario` |
| 0005 | `tracker_origen_visible` |
| 0010 | `tracker_huella_papelera`, que no tenía ningún `search_path` |

`tocar_updated_at` (0001, 0002 y 0004) tampoco lo fija y la dejé igual: es un disparador que no consulta tablas ni decide permisos. Las funciones de la 0006, la 0011, la 0012 y la 0014 ya estaban bien.

**Quién necesita tablas temporales.** Solo el importador (`importador/destino.rs`), que corre como el dueño de la base y conserva el permiso. `tracker_servicio` y `tracker_app` no las usan, así que no hizo falta concederlo a nadie. La prueba de instalación con un dueño que no es superusuario comprueba que, de los nueve roles, solo él lo tiene.

**Si quien migra no puede retirar el permiso, la 0015 falla.** PostgreSQL solo avisaría y seguiría.

**Queda un cuidado para producción.** El permiso es de la base, no de un objeto: al restaurar un volcado en otra base hay que volver a retirarlo. Está anotado en `db/migrations/README.md` y en `docs/security.md`. Aun sin eso, las guardas ya no se engañan: la prueba devuelve el permiso a propósito y repite la reproducción de la revisión con un `cliente_editor` y un `admin` falsos.

## Hallazgo 5: un despacho que difiere de su tramo (R7, R25)

- `tracker_prog_actualizar_despacho` recibe los nombres de las columnas que cambian y solo escribe esas.
- El evento y `planificador_campos_editados` comparan el despacho consigo mismo. Si ya tenía esos valores, no se toca ni deja evento.
- **`fecha_programada`** se mueve cuando la petición cambia la salida de patio, porque es parte del vínculo. Ahora va en el evento si cambia. No entra en `planificador_campos_editados`, que el PHP reserva para lo que se captura.

## Hallazgo 8: pruebas que no fallaban

Rompí la 0015 de las dos formas que describe la revisión y la restauré desde una copia:

| Cambio | Resultado |
|---|---|
| No escribir `cita_carga` en el despacho | Fallan dos pruebas de R25 |
| Quitar el filtro de cliente de `alta_del_portal` | Falla la de R47: el alta ajena sin `RETURNING` entra |

## Hallazgo 9: 403 antes que 400 (R4, R5)

Los campos reservados se buscan en el texto recibido, antes de leerlo, en las diez rutas del portal que aceptan cuerpo. Un decimal o una clave repetida junto a un campo reservado da 403. Sin campo reservado, o si el cuerpo no es JSON, sigue el 400. Las rutas de monitoreo no cambian.

## Hallazgo 10: perder el acceso a media petición (R1, R3, R6)

**Un `42501` no dice de quién es la culpa**: es igual si el usuario perdió su rol que si a una migración le faltó un permiso. Por eso no se mira el código. Cuando una escritura del editor falla, `catalogos::del_editor` vuelve a leer su rol y sus clientes:

| Acceso vigente | Respuesta |
|---|---|
| Otro rol | 403 `sin_permiso` |
| Sin rol o cuenta inactiva | 403 `sin_acceso` |
| Perdió uno de sus clientes | 404 «No encontramos ese cliente.» |
| El mismo que al empezar | El error original: un permiso que falta sigue siendo 500 |

También lo hace con el 409 de conflicto: sin el rol, un `UPDATE` no da error, solo no toca filas, y antes respondía «Alguien cambió estos datos». La prueba recorre las doce escrituras del editor, detenidas antes de escribir y después de escribir. Otra quita un permiso de la base y exige el 500 en las doce.

La traza sigue anotando «error de PostgreSQL» cuando el `42501` viene de un cambio de rol.

## Hallazgo 17: documentos

- `design.md`: `viaje_corregido` en §5, el `search_path` con `pg_temp`, y lo nuevo de los hallazgos 4, 5, 9 y 10. También faltaba `tracker_prog_actualizar_fechas` en la lista de funciones.
- `design.md` y `traceability.md` quedan en `status: approved`.
- Trazabilidad de R1, R3, R4, R5, R6, R7, R25, R27, R47 y R48, con `________` en lugar del hash.

## Fuera de mi parte

`POST /despachos/{id}/solicitudes-edicion`, de la 13, tiene el mismo defecto del hallazgo 9: un campo de monitoreo con decimal da 400. Lo vi en el código y no lo cambié.

## Resultados

- **Suite completa de la API:** 768 pasan, 1 falla y 6 ignoradas. Incluye las del encargo.
- **La que falló** es `entorno_dev`, que mira la base de `DATABASE_URL` y la mía estaba vacía. Con las 15 migraciones aplicadas pasan sus 7 pruebas; no repetí el resto.
- **Clippy** con `-D warnings` y **formato**, limpios.
- **Contrato:** el OpenAPI sale idéntico al guardado en `web/`, así que no hay tipos que regenerar.
- No corrí `./init.sh`.

La base `tracker_rev15`, en el PostgreSQL del 5435, tiene la 0015 nueva. La base `tracker` de ese servidor sigue con la anterior.

# Informe de la revisión de API (23, tracker-oc2)

Sin commit. Se esperó a `union-lista.md` (unión de la 15 en `5330f8a`)
antes de editar. Contrato regenerado primero al terminar la API:
`web/src/lib/api/openapi.json` y `tipos.ts` ya traen `hasta`
(`contrato-marcas-listo.md`). Base `tracker_dev_23` en 5434 y compilación
en `/home/pakotako/.cache/tracker-copias/mensajes-23`, como pide el
encargo común. No se tocó `web/src/**` fuera de `lib/api` regenerado ni
la spec.

## 1. `hasta` en las marcas (R8)

- Ruta (`api/src/routes/mensajes.rs`): `MarcaDeMensajes` suma `hasta` y
  nace `MarcaDeTodasMensajes { hasta }` con `deny_unknown_fields`;
  `marcar-todas` ahora exige cuerpo. `hasta_valido` responde 400
  `datos_invalidos` («debe ser mayor que cero») si es < 1; ausente,
  texto o cuerpo vacío caen en el mismo 400 por el lector JSON existente.
  Campo de más sigue siendo 400.
- Caso (`notificaciones_mensajes.rs`): `Marca::Una(viaje, hasta)` y
  `Marca::Todas(hasta)`.
- DB (`api/src/db/mensajes_lecturas.rs`): la marca de cada viaje queda en
  `least(ultimo_pendiente, hasta)` y el `ON CONFLICT` sigue con
  `greatest`, así que nunca retrocede. Un mensaje posterior a `hasta`
  sigue sin leer; un `hasta` mayor que todo marca hasta el último que
  existe hoy y el que llegue después cuenta de nuevo. La respuesta es la
  misma de antes (`MensajesSinLeer`).

Prueba nueva `r8_la_marca_llega_solo_hasta_el_mensaje_visto`
(`mensajes_campana.rs`): hasta el segundo deja el tercero sin leer;
hasta viejo no retrocede; hasta gigante marca todo lo que existe y el
mensaje siguiente vuelve a contar; el `hasta` de un mensaje de otro viaje
no marca lo que no toca; `marcar-todas` respeta el tope; y ausente, 0,
negativo o texto dan 400 en las dos rutas. El ayudante `marcar` de las
pruebas anteriores inyecta un tope inalcanzable cuando el cuerpo no trae
`hasta`, y las expectativas de cuerpo vacío/`{}` de
`r8_capacidad_apagada…` pasaron a 400 por el contrato nuevo.

## 2. Teléfono de 11 dígitos sin `+` (R6)

En `telefono_de_whatsapp` (`api/src/domain/mensajes.rs`) el caso de 11
dígitos desde 1 ahora exige `con_codigo`: sin `+` responde `None`
(`14771234567`, `1 477 123 4567`, `Cel 1: 477 123 4567`,
`1 956 123 4567`); con `+1` sigue valiendo. Comentario de la función
corregido. La prueba de dominio que esperaba `1 956 123 4567` como válido
pasó a la lista de inválidos.

## 3. Pruebas que faltaban (punto 7 de la revisión) y sus roturas

Cada rotura se hizo sobre una copia de respaldo en
`/home/pakotako/.cache/tracker-copias/respaldo-rev-api/`, se restauró al
terminar y se verificó con `diff` que el árbol quedó idéntico.

| Prueba nueva | Rotura repetida | Resultado |
|---|---|---|
| `a18_el_telefono_nunca_sale_de_un_operador_de_otro_cliente` (`mensajes_avisos.rs`): la unidad apunta a un operador de otro cliente; el aviso usa el teléfono de la unidad, nunca el ajeno | Quitar `AND o.cliente_id = u.cliente_id` del JOIN en `db/avisos_operador.rs` | Cae: salía el teléfono del otro cliente |
| `a26_la_base_no_deja_leer_ni_mover_las_marcas_de_otra_persona` (`mensajes_campana.rs`): SQL directo como `tracker_app` — SELECT de marcas ajenas da 0 y UPDATE ajeno afecta 0 filas | Abrir la política `ver_lectura_propia` a `USING (true)` en la 0018 | Cae: se leían marcas ajenas |
| `a32_si_la_fase_se_apaga_a_media_peticion_el_503_es_el_de_las_marcas` (`mensajes_campana.rs`): llamada al caso con la fase ya apagada; el error es 503 `solo_lectura` con el texto propio de las marcas de la 12 | Quitar `.map_err(AppError::para_notificaciones)` en el caso | Cae: salía el texto genérico |
| `r6_ni_el_texto_ni_el_telefono_llegan_a_las_trazas_aun_si_la_base_falla` (`mensajes_avisos.rs`): aviso bueno + trigger que hace fallar el evento del segundo; ni el texto único ni el teléfono (crudo o normalizado) salen en trazas ni en la respuesta de error, y el fallo sí queda en la traza | Filtrar teléfono y mensaje a un `warn` en `avisar_operador.rs` | Cae: el texto salió en la traza |

Las cuatro pruebas pasan con el código restaurado.

## 4. `recibos.rs`: el 403 deja rastro (punto 14)

En `Recibo::confirmar` (`api/src/db/recibos.rs`), la rama que convierte
un 42501 en `SinPermiso` ahora deja una línea `warn` con
`operacion = "confirmar_recibo"`, la restricción y la tabla del error de
base, sin datos de la petición. La respuesta sigue siendo 403.

## Verificación

- `mensajes_campana` 15/15, `mensajes_avisos` 13/13, `mensajes_viaje`
  31/31, `administracion_usuarios` 18/18 (suite usuaria de recibos) y las
  pruebas `r6_*`/`r7_*` de dominio en verde. Todo con
  `DATABASE_URL=…@localhost:5434/tracker_dev_23` y
  `CARGO_TARGET_DIR=/home/pakotako/.cache/tracker-copias/mensajes-23`.
- `cargo clippy` (lib, binarios y las tres suites de mensajes) con
  `-D warnings`: limpio.
- `pnpm generar:api` corrido; `docs/{api-v2,security}.md` actualizados en
  lo de mensajes (el cuerpo de `marcar-todas`, el `hasta` obligatorio y
  el teléfono de 11 dígitos sin `+`).
- Las roturas usan respaldo en disco, no `/tmp`, y al terminar cada
  archivo restaurado es idéntico al anterior (`diff` en limpio).

Sin cambios pendientes de mi parte: las marcas de la web pasan su propio
`hasta` (encargo de la web).

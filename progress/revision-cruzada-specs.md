# Revisión cruzada de specs — 12, 14, 5, 6, 7, 8, 9, 10, 13, 19, 23, 24, 20

> Solo lectura: no se editó ninguna spec ni código. Cada hallazgo cita archivo,
> R-id y texto corto. «Le toca a» = spec que debe corregirlo (el leader coordina).

## 1. Mecanismo de fase (capacidad de escritura nativa)

Verificado en 12 (req R9 + design §1), 14 (req R17 + design «la misma que usa
`migracion-notificaciones`»), 13 (req R3 + design §1 «Reutilizar literalmente»),
19 (req R1/R3/R4 + design «Fase»), 23 (req R3/R6/R8 + design «Se reutiliza») y 16:
mismo nombre («capacidad de escritura nativa»), mismo error (503 `solo_lectura`,
`AppError::SoloLectura`), mismo orden (extractor y guardas antes que la capacidad).
**Un hallazgo.**

| Hallazgo | Specs afectadas | Propuesta de corrección | Le toca a |
|---|---|---|---|
| 20 no dice qué hace la fase con la ingesta GPS. R2 ingiere reportes a `posiciones_gps` (tabla nativa, sin contraparte legacy) y R3 purga por retención, pero ningún requisito menciona la capacidad ni la convivencia. `mapa-en-vivo/design.md` no contiene «capacidad», «fase» ni «convivencia». | 20 (con 12 como referencia del mecanismo) | Declararlo explícito. Recomiendo: la ingesta y la purga corren siempre (datos nuevos sin conflicto con el importador), y decirlo en R2/R3. | 20 |

## 2. `bitacora_eventos` (columnas, tipos de evento, quién escribe)

Verificado: 13 R6 + design §5 (tabla nativa de solo anexado, un evento por entidad,
notas como evento `nota_agregada`); 24 Términos + R4 (mismos campos); 23 R3/R6
(`mensaje_enviado`, `aviso_operador_whatsapp`); 19 (evento en crear/actualizar/revocar,
sin token en el evento); 14 R16 (actor, hora, acción, entidad, antes/después, regla
vacía en acción directa) + R18 (sin `tracker_app` escribiendo ajeno). Coherente,
**salvo un detalle de nombres**.

| Hallazgo | Specs afectadas | Propuesta de corrección | Le toca a |
|---|---|---|---|
| Nombres distintos para las mismas columnas. 13 R6: «usuario de sesión, fecha y hora del servidor, acción, entidad, **identificador**»; 24 Términos/R4: `actor_id`, `actor_nombre`, `instante`, `accion`, `entidad`, **`entidad_id`**. Si 24 lee `entidad_id` y 13 escribe «identificador», el contrato queda ambiguo. | 13, 24 | Unificar a `instante`, `actor_id`, `actor_nombre`, `accion`, `entidad`, `entidad_id` (los de 24, más explícitos). | 13 (dueña de la tabla) |

## 3. Piezas compartidas (`progress/pantallas-componentes.md`)

| Hallazgo | Specs afectadas | Propuesta de corrección | Le toca a |
|---|---|---|---|
| Nombre distinto para la misma pieza. 7 crea `CronogramaViajes.tsx` (`pantalla-inicio/design.md`, «Archivos afectados»); 8 reusa `CronogramaOperadores` (`pantalla-despacho/requirements.md` R3 y `design.md` «Se reutilizan… `CronogramaOperadores`»). Además 8 le pide título «Turno de operadores» y enlace «Ver viajes» (`requirements.md` R3: «`CronogramaOperadores` («Turno de operadores», reusado de `pantalla-inicio`, con enlace «Ver viajes» hacia `/viajes»)») que 7 no define (7 R10: encabezado con enlace «Abrir despacho»). | 7, 8 | 7 define las variantes con props (`titulo`, `enlace`); 8 usa el nombre de 7. | 7 (dueña), 8 ajusta |
| Prop que 9 exige y 7 no define. 9 R7: «el folio como texto en vez de enlace (la prop la define 7)»; 7 solo define el folio como enlace («<folio> · Ver viaje»). | 7, 9 | 7 agrega la prop (p. ej. `enlaceFolio`) a `TarjetaViajeDestacado`. | 7 |
| Tres definiciones de «tramo activo». 7 (`design.md`): «el primer tramo no `completado` ni `cancelado`; si todos lo están, el último»; 8 (Términos): «primer tramo visible `en_curso`, o primero `pendiente`, o último tramo visible»; 10 (Términos): igual que 8. Divergen, p. ej. tramos `[pendiente, en_curso]`: 7 elige el 1.º, 8/10 el 2.º (distinta Cita y ruta mostrada). El dueño es 7 (`viajes.ts`). | 7, 8, 10 | Una sola definición en `viajes.ts`. Recomiendo la de 8/10 (en curso primero, concepto de «tramo en curso» que ya usa 9). 8 y 10 quitan su definición y reusan. | 7 (define), 8 y 10 (reusan) |
| 10 R10 necesita estados que 7 no contrata. 10 R10 mapea «Sin GPS» (`WifiOff`) y «En patio» (`Warehouse`) a nivel viaje según `gps_timestamp`/`salida_patio_real`; 7 (`design.md`) solo contrata viaje por `estado`+`con_retraso` y tramo por pendiente/en curso/completado/cancelado. 10 (`design.md`) dice consumir `estados.ts` «sin duplicar lógica»: imposible con el contrato actual. | 7, 10 | 7 extiende `estados.ts` con los estados GPS (umbral de la 20, punto 6b). | 7 |
| `Toast`/`Casilla` los necesita una feature anterior a su dueña. Reparto: `Interruptor`, `Casilla`, `Toast` los crea 19 (id 19, P3). Pero 13 (id 13, P2, anterior) anuncia éxito «con toast negro» (`migracion-escritura-monitoreo/design.md`: «Anunciar… éxito con toast negro, `CircleCheck` y `role=status`») y su design §«Componentes» dice que «la primera feature usuaria incorpora… toast». Si 13 implementa antes, crea lo asignado a 19. | 13, 19 + reparto | Decisión del leader: adelantar `Toast` (+texto largo de `Campo`) a la 13 y que 19 los reuse, o la 13 anuncia con `Aviso` en línea. Anotarlo en `pantallas-componentes.md`. | Leader; 13/19 ejecutan |
| 10 no reserva sitio para «Compartir». 19 R14: «las pantallas 9 y 10 solo colocan el botón y pasan el viaje»; 9 reserva slots (`requirements.md` R14); 10 lo excluye en «Fuera de alcance» («Botón … «Compartir seguimiento»… (id 19)») sin slot. | 10, 19 | 10 reserva el slot como 9 (herramientas o lateral). | 10 |
| Menor: 19 R14 nombra consumidoras a 9 y 10, pero 20 R10 también consume el diálogo («Compartir seguimiento» en `FichaUnidad`, reusando 19). | 19, 20 | Generalizar R14 a «cualquier pantalla huésped». | 19 |

## 4. Rutas y URLs (web y API)

| Hallazgo | Specs afectadas | Propuesta de corrección | Le toca a |
|---|---|---|---|
| `$folio` contra `$viajeId`. 9 decide `web/src/routes/_monitoreo/viajes.$viajeId.tsx` («El nombre con `$viajeId` reemplaza al `$folio`», design) porque el folio no es único. Pero 23 usa `/viajes/$folio` (req R10, R11) y `web/src/routes/_monitoreo/viajes.$folio.tsx` (design ×3); 20 lista `viajes.$folio.tsx` en «Archivos afectados» (design). | 23, 20 (contra 9) | 23 y 20 usan `$viajeId`. | 23, 20 |
| `/despacho` no declara los parámetros que 12 y 7 le mandan. 12 R15 (aprobada): «navegar a `/despacho` con `cliente_id`, `desde`, `hasta`»; 7 R5: `/despacho?desde=<hoy>&hasta=<hoy>&…` (+filtros). 8 solo declara `validateSearch` con `filtro`, `q`, `viaje` (`pantalla-despacho/design.md`: «(`filtro`, `q`, `viaje` en `/despacho`)»). | 8 (contra 12 aprobada y 7) | 8 declara y honra `cliente_id`, `desde`, `hasta` (mapeados a la API) sin quitar los suyos. | 8 |
| Singular/plural en la misma spec. 19 R1: `POST /api/v2/viajes/{id}/enlaces`; R2–R4: `GET`/`PATCH`/`DELETE …/{id}/enlace`. | 19 | Unificar a `/enlaces` (`GET` devuelve el activo o 404). | 19 |
| Sin hallazgo en el resto: `/viajes` (lista, 8) + `/viajes/$viajeId` (detalle, 9) anidan bien; `/s/$token` coincide en 19 y 20 R12; `?viaje=<id>` en `/mis-viajes` respeta «sin ruta de detalle aparte» (9/10); las rutas API nuevas no colisionan (`/notificaciones/planificaciones` vs `/notificaciones/mensajes`, `/seguimiento` vs `/seguimiento-vivo`, `/bitacora` solo en 24). | — | — | — |

## 5. Reglas de negocio (`docs/product.md` §6 + decisiones 2026-12-15)

**Sin contradicciones.** Verificado punto por punto: regla de oro y 403 de cliente
(13 R2, 19 R6, 23 R3/R5); monitoreo no crea viajes (8 R2, 13 R2 «Ninguna acción…
permite crear»); desvío sugerido descartado (9 R14/design, 20 fuera de alcance);
operador apagado por defecto en lo público (19 R5/R7, 20 R12 «respetando la
ocultación»); notas y mensajes inmutables (13 R8, 23 R4); estados de incidencia
abierta → en seguimiento → resuelta (13 R19, decisión del humano); lector solo
lee salvo mensajes (23 lo permite, 19 le da 403); bitácora global solo monitoreo
(24 R1, 403 a clientes); alta/baja/roles de admin por operador (14, respuestas
1/5/6). Nada que corregir.

## 6. Preguntas al humano repetidas o contradictorias

| Hallazgo | Specs afectadas | Propuesta de corrección | Le toca a |
|---|---|---|---|
| 23 pregunta 1 reabre la alternativa contraria al mecanismo decidido. 12/13/14/19 lo dan por sentado (12 aprobada, 13 R3, 14 R17, 19 design «Fase»); 23 R3/R6/R8 ya implementan 503 según la recomendación, pero su pregunta 1 ofrece «o prefieres habilitar mensajes ya durante la convivencia». Si el humano elige eso, 13/14/19 divergen. | 23 (con 12, 13, 14, 19) | Dejar la pregunta como confirmación (la recomendación ya es la capacidad común) y quitar la alternativa, o marcar que elegirla reabre 12/13/14/19. | 23 |
| Umbral de «Sin GPS» sin dueño claro. 20 pregunta 2 propone 30 min; 10 R10 define «Sin GPS» sin umbral (10 es P2, anterior a 20). Si 10 fija uno propio y 20 otro, contradicción futura. | 10, 20 | 10 referencia el umbral de la 20 (o `estados.ts` lo parametriza, punto 3d). | 10 |
| Consistentes, sin acción: destino `/despacho` (12 pregunta 4 respondida, 7 pregunta 6); omitir ETA hasta la 20 (8 pregunta 3, 9 pregunta 3, 19); ocultar monitorista/operador al cliente (9 pregunta 1, 19 preguntas 3/6); incidencias visibles en solo lectura (10 pregunta 2, 13 pregunta 2); campana (12 preguntas 2–3, 23 pregunta 3, pendiente del mismo humano). | — | — | — |

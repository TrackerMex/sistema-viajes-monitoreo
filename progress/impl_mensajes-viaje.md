# Mensajes del viaje

17 de diciembre de 2026 · `feat/mensajes-viaje` · código en `bd592a8`

Monitoreo y el cliente conversan dentro de cada viaje, monitoreo avisa al operador por WhatsApp y cada parte ve en su campana lo que no ha leído. Los 13 requisitos tienen prueba y commit en `specs/mensajes-viaje/traceability.md`. Falta la revisión independiente.

## Qué hizo cada parte

| Parte | Requisitos | Entrega | Commits |
|---|---|---|---|
| 1. API | R1–R9 | `0018_mensajes_viaje.sql` (tablas, RLS, eventos y la función del motor de reglas), las seis rutas y el contrato | `ca7b19a`, `b86a341`, `94a9143` |
| 2. Conversación y aviso | R10, R11, R13 | `ConversacionViaje` en el detalle y en Mis viajes, `DialogoAvisoOperador` en el detalle | `39ff567`, `ad34dfa`, `6213ec3`, `6cd7650` |
| 3. Campana | R12, R13 | `CampanaMensajes` para el cliente y una sección «Mensajes» en la de monitoreo | `39ff567`, `6cd7650` |
| Bitácora | R9 | Los eventos nuevos salen con nombre y sin datos privados | `c20d101` |
| Cierre | R3, R5, R6, R9, R11 | Teléfonos con prefijos viejos, el viaje antes que el cuerpo, tablas temporales y pruebas que faltaban | `d1005d5`, `f5abb8b`, `bd592a8` |
| Regresión de la unión | R4, R5 de la 15 | El 403 de los campos de monitoreo | `d909921` |

El detalle está en `progress/mensajes-viaje/`. `informe-1.md` describe una regla de teléfonos anterior; la vigente es la de `d1005d5` y la enmienda de R6.

## Qué salió al unir la 15 y la 19

- **Un alta con un campo de monitoreo daba 400 en vez de 403.** `POST /api/v2/viajes` con `{"vacio_real": 12.5}` respondía `datos_invalidos`. Al unir la 19 a la 15 (`25e59ab`), `EnvioDeAlta` dejó de buscar los campos reservados antes de leer el JSON. Lo detectó `r4_r5_un_campo_de_monitoreo_es_403_aunque_el_cuerpo_no_se_pueda_leer`, que ya existía. Corregido en `d909921`; la 15 hizo el mismo cambio en `78b7c2a`.
- **`r9_una_tabla_temporal_no_engana_a_la_funcion` fallaba** porque la 0015 corregida ya no deja crear tablas temporales. Ahora comprueba las dos barreras: el permiso retirado y, devolviéndolo, el `search_path` con `pg_temp` al final.
- **Una aserción cambió de sentido.** `detalleViaje.test.tsx` afirmaba que «Conversación» no salía en el detalle. La 23 la agrega, así que la prueba exige el panel y el botón del aviso. Las demás palabras prohibidas siguen.
- **`convivencia_escritura.rs` espera otro texto en las marcas nuevas**, porque R8 pide el de la 12.

## Decisiones

**Orden de las respuestas**

- Sesión, rol, fase, viaje, cabeceras y cuerpo. Un viaje ajeno da 404 aunque el cuerpo esté mal. Cuesta una lectura corta más por envío, y la transacción que escribe vuelve a comprobar el viaje con bloqueo.
- En un aviso, un mensaje inválido da 400 antes que el 404 de un tramo ajeno.
- Perder el rol o el cliente a media petición da 403.

**Datos**

- Los eventos usan las entidades `mensaje` y `aviso_operador`, no `viaje`. Un mensaje no vence la versión de un formulario abierto. Salen en la Bitácora general y no en la del detalle.
- Ningún evento lleva el texto, el teléfono ni la URL.
- El evento de una regla lo escribe la función SQL, porque `tracker_servicio` no puede escribir en las tablas.
- La campana trae hasta 50 conversaciones y `no_leidos` las cuenta todas.

**Teléfonos**

- `+52 1`, `521`, `044`, `045` y `01` pasan a `52` y 10 dígitos, si quedan exactamente 10.
- Sin `+`, solo valen los de México y los de 11 dígitos que empiezan con 1. Los demás extranjeros dan 400.
- Si el teléfono del operador existe pero no sirve, da 400. No se pasa al de la unidad.

**Web**

- Al cambiar de viaje o de sesión se descartan el borrador, el error y el envío pendiente.
- La clave de idempotencia va ligada a su texto. Si el texto cambia, la clave también.
- Si se cancela un aviso a medio envío, el diálogo dice que pudo haberse registrado y ofrece repetirlo igual o empezar otro.

## Cambios fuera de mensajes

Conviene revisarlos con más cuidado:

- La 0018 cambia dos políticas de `recibos_escritura` (0007) para admitir a `cliente_lector`, que también envía mensajes.
- `db/recibos.rs` convierte el `42501` de PostgreSQL en 403. Alcanza a viajes, incidencias, papelera, solicitudes, catálogos, altas de Administración y enlaces.
- `routes/notificaciones.rs` comparte tres funciones con la campana de mensajes.
- En la campana de la 12, una marca que falla cancela la consulta en curso, y sin sesión no se consulta nada.

## Comandos y resultados

Con `DATABASE_URL` en `tracker_dev_23` (5434), `CARGO_BUILD_JOBS=6` y `E2E_PUERTO=4181`:

| Comando | Sobre | Resultado |
|---|---|---|
| `./init.sh` | `edca908` | sale en 0: build, pruebas, lint, formato, tipos y auditoría |
| · `cargo test` | | 898 pasan, 0 fallan, 6 ignoradas |
| · Vitest | | 1104 pasan en 100 archivos |
| `pnpm --dir web test:e2e` | `f5abb8b` | sale en 0: 451 pasan, 53 omitidas, ninguna inestable |

- Después de Playwright solo cambiaron dos archivos de pruebas (`mensajes_avisos.rs` y `detalleViaje.test.tsx`), la trazabilidad y las tareas.
- Las omitidas de Playwright son pruebas que solo corren en algunos anchos: 38 de `planificar`, 10 de `mensajes-viaje` y 5 de `enlace-publico`.
- `init.sh` avisa de que el grafo de código está atrasado. No lo regeneré.
- Playwright reescribió 25 capturas, 21 de otras features. Las restauré todas. En las cuatro de mensajes las diferencias caían en las fechas y, en `mensajes-390.png`, también en la zona del formulario; no busqué la causa.

## Las pruebas fallan al romper el código

| Dónde | Puntos rotos | Detectados |
|---|---|---|
| API y 0018, antes de la unión | 21 | 20 |
| API, tras la unión (R1, R3, R4, R5) | 5 | 5 |
| Web (R10–R13) | 13 | 13 |

- La que sobrevive quita la reserva de la clave. No cambia el resultado, porque el bloqueo del viaje ya ordena los envíos repetidos.
- Dos se detectan solo desde `bd592a8`. Quitar la guarda de monitoreo en los avisos no lo notaba nadie, porque la base seguía respondiendo 403. Quitar el botón del detalle solo lo notaba Playwright, que `init.sh` no corre.
- Todo se revirtió.

**No todo fue rojo primero.** R2, R3, R7, R8 y R9 fallaron contra el código provisional antes de implementarse. En R1, R4, R5 y R6, y en la primera versión de R10 a R13, no consta ese rojo previo, y solo lo respaldan estas mutaciones. Las correcciones de la revisión cruzada de la web sí empezaron en rojo.

## Abierto

- **WhatsApp no se probó de verdad.** Nadie comprobó que un número normalizado abra el chat correcto. Conviene probar uno con `+52 1` y otro con `045` antes del corte.
- **Las pruebas llegaban a WhatsApp.** Hasta `f5abb8b`, Vitest y Playwright pedían `wa.me/521234567890`, un número inventado, con el texto de prueba. Ya se intercepta.
- **La 15 siguió avanzando.** A la 23 le faltan `cdbf526` (un conflicto da 404 solo si se perdió el cliente de la petición) y `efac357`. Simulé la unión con `git merge-tree` y no hay conflictos de texto; no la compilé ni la probé.
- **Una respuesta simulada quedó vieja.** `detalleViaje.test.tsx` contesta la conversación con `total` y `pagina`, la forma anterior de R2. No cambia lo que comprueba.
- **El aviso de una regla no tiene quién lo llame** hasta la 18. Solo está probado desde la función.
- **`api/target/avisos` y `api/target/campana`** ocupan 3.9 GB cada una. Están fuera de git y se pueden borrar.

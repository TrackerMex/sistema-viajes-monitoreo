# Revisión cruzada del reparto de mensajes-viaje (23)

Revisado contra la spec ya enmendada (`specs/mensajes-viaje/requirements.md`, `design.md`, `tasks.md`), `reparto.md`, `encargo-comun.md`, `encargo-1.md` a `encargo-3.md` y `dudas.md` con las decisiones del leader. Cada cita de otra rama se comprobó con `git show <rama>:<ruta>` o en el árbol de `main` de este worktree. No se cambió el reparto.

## Hallazgos

### H1 · R9 omite la decisión D4 del leader (clave y nombre llegan del llamador)

- **Dónde:** `encargo-1.md:40` (viñeta de R9).
- **Spec:** R9 (`requirements.md:65`) solo exige insertar con `origen = 'regla'` y `regla_proponente`; la decisión del leader en `dudas.md:106` fija que `publicar_aviso_regla` recibe del llamador la **clave** de la regla y su **nombre visible**, sin consultar la tabla `reglas` (que crea la 18, después), que `regla_proponente` guarda la clave y `autor_nombre` el nombre. El encargo no lo dice: quien implemente puede hacer JOIN a `reglas` (no existe hasta la 18) y bloquearse, o guardar el nombre en `regla_proponente`.
- **Reemplazo:** en la viñeta de R9, antes de «Llamando `publicar_aviso_regla`…», agregar: «Recibe del llamador la clave de la regla y su nombre visible (decisión D4 del leader): `regla_proponente` guarda la clave y `autor_nombre` el nombre visible, sin consultar la tabla `reglas` —la crea la 18, después—. La prueba usa una clave y un nombre de ejemplo.»

### H2 · R7 no pide probar `solo_lectura` ni de dónde sale

- **Dónde:** `encargo-1.md:38`.
- **Spec:** R7 (`requirements.md:63`) devuelve `{ "conversaciones": [...], "no_leidos", "solo_lectura" }`, y la decisión D2 aprobada (`dudas.md:20-26,105`) fija que lo deriva el servidor en la misma transacción, como la 12 (`estado_copia::para_usuario`, verificado en `main:api/src/db/estado_copia.rs:5` y en la rama 12, `listar_planificaciones.rs:28-42`). La viñeta de R7 del encargo no menciona el campo: puede salir siempre `false` y ninguna prueba lo nota, rompiendo R12 en la web (las marcas se habilitarían en convivencia).
- **Reemplazo:** agregar a la viñeta de R7: «`solo_lectura` lo deriva el servidor de la fase en la misma transacción (patrón de la 12, decisión D2): con la capacidad apagada vale `true` y con la fase ilegible también; la prueba lo afirma en ambos casos».

### H3 · R3 no pide el 404 del viaje ajeno en el POST

- **Dónde:** `encargo-1.md:34`.
- **Spec:** R3 (`requirements.md:43-45`) exige, en ese orden: capacidad de escritura (503) → viaje visible y, para roles cliente, de sus clientes (404) → validar `cuerpo` (400). La viñeta de R3 del encargo cubre origen, evento, cuerpo, convivencia e idempotencia, pero no el 404 del POST: un `cliente_editor` podría insertar en un viaje ajeno si la RLS de `viaje_mensajes` quedara mal puesta y ninguna prueba lo vería (la viñeta de R2 sí cubre el 404 en lectura).
- **Reemplazo:** agregar a la viñeta de R3: «Un cliente que envía a un viaje ajeno, en papelera o inexistente recibe `404 no_encontrado` idéntico, sin fila ni evento; y con la capacidad apagada recibe `503` aunque el cuerpo sea inválido».

### H4 · Los campos de cada conversación de R7 no están fijados en ningún lado

- **Dónde:** `encargo-1.md:38` y `encargo-3.md:5` («copia la forma de R7»).
- **Spec:** R7 (`requirements.md:63`) enumera la respuesta envolvente y el criterio («viajes visibles… que tienen mensajes de la otra parte posteriores a su `ultimo_mensaje_id`»), pero no los campos de cada elemento de `conversaciones`. Ni el encargo 1 los define ni `dudas.md` lo registra: la parte 1 inventará una forma y la parte 3 pintará contra un tipo local que «copia R7» sin contenido, y el desacuerdo se descubre al integrar.
- **Reemplazo:** agregar a la viñeta de R7 del encargo 1: «Cada conversación trae al menos `viaje_id`, `folio`, `cliente` (nombre), `ultimo_mensaje` (`id`, `autor_nombre`, `origen`, `cuerpo`, `created_at`) y `no_leidos` de ese viaje; la parte 1 fija la lista exacta en `contrato-listo.md` y la parte 3 pinta solo eso». Y en `dudas.md` agregar la duda con esa recomendación.

### H5 · `CampanaNotificaciones.tsx` está en la parte 3 sin condición, contra su propio respaldo

- **Dónde:** `reparto.md:9` la lista sin condición; `encargo-3.md:15` condiciona solo la prop `campana` de `MarcoApp`, y `encargo-3.md:26` dice que sin la 12 fusionada se entrega solo la campana de cliente y «no copies la feature 12 entera».
- **Spec/hecho:** en `main` no existe `web/src/lib/ui/CampanaNotificaciones.tsx` (comprobado); existe en la rama 12. Si la base no trae la 12, la parte 3 no puede «extender» ese archivo sin crearlo —y crearlo con la sección de planificaciones sería copiar media feature 12—, ni limitarse a la campana de cliente con el archivo listado como propio.
- **Reemplazo:** en `reparto.md:9`, dejar `CampanaNotificaciones.tsx` y su prueba como condicionales («solo si la base trae la 12 fusionada»), y en `encargo-3.md:15` precisar que sin la 12 tampoco se agrega la prop `campana` a `MarcoApp` para monitoreo: se entrega solo la campana de cliente por la vía del grupo cliente y la sección «Mensajes» de monitoreo queda anotada, como ya dice la línea 26.

### H6 · El Avatar citado es el de shadcn, no el componente del proyecto

- **Dónde:** `encargo-2.md:15` cita `main:web/src/lib/ui/shadcn/avatar.tsx`.
- **Spec/hecho:** el diseño (§Web) y `docs/DISENO.md` mandan usar componentes de `web/src/lib/ui/` y nunca shadcn directo desde una pantalla; el componente correcto es `web/src/lib/ui/Avatar.tsx` (verificado en `main`: envuelve al de shadcn, exige `nombre`, `tamano` 32/36 y `decorativo` cuando el nombre ya está escrito al lado, que es el caso de la lista de mensajes). Citar la ruta de shadcn invita a importarla mal y a rehacer las iniciales a mano.
- **Reemplazo:** «`Avatar` (`main:web/src/lib/ui/Avatar.tsx`, con `decorativo` cuando el nombre ya va escrito al lado)», y borrar la ruta de shadcn.

### H7 · Una prueba de R6 seguiría en verde si el respaldo se aplica al teléfono inválido

- **Dónde:** `encargo-1.md:37`.
- **Spec:** R6 y la enmienda C23-6 (`requirements.md:58`): el respaldo en `unidades.telefonos` aplica «si no hay operador asignado o no tiene teléfono». Un operador **con** teléfono presente pero inválido (sin dígitos suficientes, con letras) no debe caer al respaldo: debe dar `400`. Los casos enumerados en el encargo cubren «sin operador (respaldo)» y «sin número válido (400)», pero no «operador con teléfono inválido y unidad con teléfono válido»: una implementación que ante cualquier número inservible usa el respaldo pasaría todas las pruebas listadas y violaría la cadena fijada.
- **Reemplazo:** agregar a los casos de teléfono de R6: «operador con teléfono presente pero inválido y unidad con teléfono válido → `400` (el respaldo es solo por ausencia, no por invalidez)».

### H8 · «Cambia cero filas» en R4/R8 no distingue permiso denegado de RLS muda

- **Dónde:** `encargo-1.md:35` (R4) y `encargo-1.md:39` (R8).
- **Spec:** R4 exige impedir edición «sin permisos `UPDATE`/`DELETE` en PostgreSQL» y R8 exige RLS que solo toca el registro propio. Decir «cambia cero filas» (R4) o «cambia cero filas» por SQL directo (R8) se cumple también si el `GRANT` no existe en absoluto —con error distinto— o si la política deja pasar la sentencia pero no toca filas por el `WHERE`: la prueba no fija el mecanismo que la spec exige.
- **Reemplazo:** en R4: «…como `tracker_app` **falla por permiso denegado (`42501`)** al intentar `UPDATE`/`DELETE`»; en R8: «…con otro `usuario_id` la sentencia **falla por RLS (`42501`)** o afecta cero filas **de ese usuario**, y la fila propia sí se puede marcar en la misma prueba».

### H9 · La prueba de R9 tal como está escrita no se puede ejecutar contra `tracker_servicio`

- **Dónde:** `encargo-1.md:40`.
- **Spec/hecho:** R9 y la enmienda C23-4 fijan escritor y política «solo para `tracker_servicio`». Pero las pruebas del repo corren los casos dentro de transacciones de usuario (`SET LOCAL ROLE tracker_app`), y el encargo dice recibir «una transacción activa del llamador»: ejecutada así, la inserción del evento-regla fallaría siempre y la prueba no puede distinguir «la política deniega a `tracker_app`» de «la prueba llamó mal». Falta decir por qué vía se ejecuta el caso del motor en la prueba: la conexión del pool como rol de servicio, sin `SET LOCAL ROLE`, como hace el detector de la 12.
- **Reemplazo:** agregar a la viñeta de R9: «La inserción del mensaje y del evento se ejecuta con la conexión del pool sin `SET LOCAL ROLE` (rol de servicio, como el detector de la 12) dentro de la transacción del llamador; la misma llamada como `tracker_app` se afirma denegada».

### H10 · R12 no afirma el sondeo de mensajes en monitoreo

- **Dónde:** `encargo-3.md:30`.
- **Spec:** R12 (`requirements.md:74`) pide en monitoreo «conservando el sondeo de mensajes hasta existir evento SSE autorizado» además de la sección «Mensajes». La prueba descrita afirma el sondeo en el cliente (`con timers falsos…`) pero para monitoreo solo que «muestra los suyos»: una sección estática sin sondeo pasaría en verde.
- **Reemplazo:** agregar en la viñeta de R12: «en monitoreo, la sección «Mensajes» también sondea cada 30 s en primer plano y nunca abre un canal SSE».

## Lo que está bien

- **Cobertura de R-ids (punto 1), salvo H1–H4 y H10:** R1–R9 en la parte 1, R10–R11 y la conversación de R13 en la 2, R12 y la campana de R13 en la 3; ninguna frase de R2, R4, R5, R6, R10 u R11 quedó fuera ni cambiada de sentido.
- **Archivos sin solape (punto 2), salvo H5:** registro, migración, contrato y `auth_rls.rs` solo en la parte 1; rutas de detalle/Mis viajes solo en la 2 (con la condición de no agregar exports, correcta para el code-splitting); marco y panel solo en la 3.
- **Citas verificadas (punto 3), salvo H6:** `EscrituraDeNotificaciones` y `SoloLecturaNotificaciones`/`MetodoNoPermitido` existen en `main` (`api/src/routes/escritura.rs:12-15`, `api/src/error.rs:34,40`); `EnvioDeAlta` está en la rama 14 (`api/src/routes/envio.rs:24`, con el formato de versión en su función `version`); `registrar` está en `main:api/src/db/eventos.rs:51` (la cita `:55-92` del encargo corre unas líneas, sin efecto); `estado_copia::para_usuario` existe en `main` y en la 12; `INTERVALO_SONDEO_MS` y la prop `campana` están en la rama 12 en las líneas citadas; `percent-encoding = "=2.3.2"` es dependencia directa en `main:api/Cargo.toml:78`; los números de migración por rama de D8 coinciden con `git ls-tree`.
- **Seguridad (punto 5):** sin hallazgos nuevos. El reparto prohíbe el teléfono y la URL `wa.me` en eventos, recibos, errores y pantalla en las tres partes, acota la campana de cliente a sondeo sin SSE, exige claves de query por sesión y mantiene el `403` de planificaciones para clientes; ninguna instrucción expone datos de un cliente, un teléfono o un permiso fuera de lo que la spec ya define.

## Aplicado

- **H1 (aplicado):** `encargo-1.md` (R9) ahora pide la clave y el nombre visible del llamador, sin consultar `reglas`, con clave en `regla_proponente` y nombre en `autor_nombre` (decisión D4 del leader, `dudas.md:106`).
- **H2 (aplicado):** `encargo-1.md` (R7) afirma `solo_lectura` derivado en el servidor en la misma transacción, `true` con capacidad apagada o fase ilegible.
- **H3 (aplicado):** `encargo-1.md` (R3) afirma el `404` del POST a viaje ajeno/papelera/inexistente sin fila ni evento, y el `503` con capacidad apagada aunque el cuerpo sea inválido.
- **H4 (aplicado, decidido por el leader):** campos de cada conversación fijados en `encargo-1.md` (R7) y en `encargo-3.md:5`; duda D10 agregada en `dudas.md` con su línea en «Decisiones del leader».
- **H5 (aplicado):** `CampanaNotificaciones.tsx` y su prueba quedaron condicionales en `reparto.md` (solo con la 12 fusionada) y `encargo-3.md:15` precisa que sin la 12 tampoco se pasa la prop para monitoreo.
- **H6 (aplicado):** `encargo-2.md:15` cita `Avatar` de `web/src/lib/ui/Avatar.tsx` con `decorativo`, sin la ruta de shadcn.
- **H7 (aplicado):** `encargo-1.md` (R6) agrega el caso operador con teléfono inválido y unidad válida → `400` (el respaldo es solo por ausencia).
- **H8 (aplicado):** R4 afirma `42501` por permiso denegado y R8 afirma `42501` de RLS o cero filas del otro usuario, con la fila propia marcable en la misma prueba (`encargo-1.md`).
- **H9 (aplicado):** `encargo-1.md` (R9) fija la ejecución con la conexión del pool sin `SET LOCAL ROLE` dentro de la transacción del llamador y la denegación como `tracker_app`.
- **H10 (aplicado):** `encargo-3.md` (R12) afirma el sondeo de 30 s en primer plano también en la sección «Mensajes» de monitoreo, sin canal SSE.

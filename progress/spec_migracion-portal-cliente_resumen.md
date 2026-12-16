---
feature: "migracion-portal-cliente"
role: spec_author
status: draft
---

# Resumen de spec — `migracion-portal-cliente`

- **Requisitos escritos:** 67 (`R1`–`R67`) en `specs/migracion-portal-cliente/requirements.md` (`status: draft`, casilla de aprobación sin marcar). Grupos: reglas comunes de escritura (R1–R10), programar un viaje (R11–R22), agregar tramo (R23–R24), corregir el día de captura (R25–R27), empalmes y rutas frecuentes (R28–R30), catálogos y lecturas (R31–R43), paridad, aislamiento y contrato (R44–R49), pantalla Planificar (R50–R64), Unidades y Contactos (R65–R67).
- **Archivos:** `specs/migracion-portal-cliente/{requirements,design,tasks,traceability}.md`. No se tocó `feature_list.json` (el encargo lo prohíbe): el leader cambia el estado.
- **Validaciones:**
  - `bash scripts/format specs/migracion-portal-cliente` y `--check` → OK.
  - `bash scripts/validate-feature-gates migracion-portal-cliente spec_ready` → falla solo por la aprobación (`status: draft` y casilla sin marcar). En una copia con la aprobación simulada pasa, y la trazabilidad tiene una fila por requisito.
- **Los 21 endpoints PHP de la feature** quedan con ruta nueva (16) o con retiro propuesto (5: `read` de `clientes` y de `logistica`, `write` de `logistica`, `duplicar` y `actualizar`; pregunta 11). Tabla en `design.md` «Rutas».

## Dependencias con otras features (dueños de `progress/orden-api.md`)

- **`migracion-auth-roles`** (4): sesión, guardas y RLS; cambian las listas de permisos y políticas de sus pruebas.
- **`migracion-lectura-viajes`** (5): forma de `GET /viajes/{id}` y `GET /unidades`, OpenAPI, cliente de la web, mapeo de paridad y firma de ruta.
- **`migracion-convivencia-lectura`** (11): capacidad de escritura nativa apagada, extractor `EscrituraNativa`, `db::fase::confirmar_escritura`, `AppError::SoloLectura`, `GET /api/v2/fase` con `useFase()` y los roles `tracker_servicio` y de la API.
- **`migracion-escritura-monitoreo`** (13): `UsuarioEditor`, `bitacora_eventos` y `db/eventos.rs`, recibos de `Idempotency-Key`, `version` del viaje e `If-Match`, `domain/horarios.rs` con los casos compartidos, `db/programacion.rs`, resolvedor de despacho y día de captura, solicitudes de edición, grabación de escrituras; en la web `Toast`, `Casilla`, `Campo` multilínea, TanStack Form y Zod.
- **Web:** `sistema-de-diseno` (6), `Dialogo`/`Vacio`/`Esqueleto` de 7, `Tabla` de 8, `pantalla-mis-viajes` (10), a la que esta feature agrega sus botones.
- **De esta feature:** funciones `tracker_prog_*` del editor (la 16 las reutiliza con su entrada de `admin`) y `GET /unidades` con `version` y `operador_id`, más las versiones de operadores y contactos.
- **`migracion-corte`** (17): enciende la capacidad y resuelve uno por uno los retiros (su pregunta 5).

## Huecos de API

- `GET /api/v2/unidades` no trae `operador_id` ni versión → R36 (esta feature).
- `GET /api/v2/viajes/{id}` no trae versión → la 13; día de captura → R43 (esta feature, con el resolvedor de la 13).
- La web no puede saber si la escritura nativa está encendida → `GET /api/v2/fase` de la 11 con `useFase()` (R42 lo usa).
- Catálogo de operadores, rutas frecuentes, directorio de contactos y números de emergencia → esta feature (R29, R31, R38, R41).
- Pantalla de monitoreo con contactos y números de emergencia → queda para la feature que haga ese diálogo; aquí solo sus lecturas.

## Preguntas para el humano (decididas el 2026-12-16 con la recomendación; ver «Decisiones (2026-12-16)»)

1. **¿Quién escribe unidades, operadores y contactos?** Recomiendo: solo `cliente_editor` de sus clientes; `admin`, `monitorista` y `cliente_lector` solo leen.
2. **Folio:** recomiendo que lo escriba el cliente y que no se repita entre los viajes del mismo cliente fuera de la papelera.
3. **Obligatorios al programar:** recomiendo folio, unidad, operador y, por tramo, origen, destino y los cuatro horarios; ruta, lugar de carga e instrucciones opcionales.
4. **Regreso a origen programado:** recomiendo que el cliente lo capture (opcional, después de la descarga) y que cuente para la ocupación.
5. **Operador con la unidad o con el viaje:** recomiendo con la unidad (como el PHP y las specs 13 y 16), con aviso en pantalla y revisión de empalmes de los viajes activos de la unidad.
6. **Qué cambia el cliente después de enviar:** recomiendo corregir folio y tramos pendientes o en curso solo el día de captura (hora de Ciudad de México); después, solicitud de edición (13); agregar tramos a viajes planificados o en curso; nunca unidad, estado ni quitar tramos.
7. **Duplicar:** recomiendo abrir Planificar ya lleno desde Mis viajes, con folio vacío y horarios movidos según la nueva fecha; se retira `duplicar` del PHP.
8. **Textos y botones de Planificar:** recomiendo sin borradores; «Enviar a monitoreo»; toast «Viaje <folio> enviado a monitoreo · aparece en Mis viajes y en Despacho». (El texto con la escritura apagada ya no se pregunta: es el neutro de R59.)
9. **Pantallas por rol cliente:** recomiendo editor con Mis viajes, Planificar viaje, Unidades (con operadores) y Contactos; lector con Mis viajes, Unidades y Contactos en solo lectura, sin Planificar. Números de emergencia: solo monitoreo, también en la API (403 a los roles cliente), sin pantalla aquí.
10. **Baja de un operador asignado a una unidad:** recomiendo impedirla (409) hasta que la unidad tenga otro operador.
11. **Retiros sin equivalente propio:** recomiendo retirar `planificador.php` `read` de `clientes` y de `logistica`, `write` de `logistica`, y `viajes.php` `duplicar` y `actualizar` (filas 47, 50, 52, 69 y 71; una resolución por fila en el acta de la 17, su pregunta 5).
12. **Fechas pasadas (nueva):** recomiendo, como el PHP, rechazar fechas anteriores a hoy en tramos nuevos y horarios que se reprograman, sin revisar los que no cambian (cita 13 R29 y P9, 16 P2–P4).

## Decisiones técnicas tomadas en `design.md` (para la aprobación delegada)

Funciones `SECURITY DEFINER` pequeñas para escribir la programación (sin `UPDATE` directo de `tracker_app`) y permisos de columna con políticas para los catálogos; horarios en RFC 3339 con zona; `fecha_inicio` y la fecha de cada despacho derivadas de las salidas de patio; versión del viaje de la 13 y la misma convención para unidades, operadores y contactos; 409 `conflicto` como en 13; bloqueos de `db/programacion.rs` en el orden de la 13; casos de validación compartidos entre Rust y Zod; `GET /api/v2/empalmes` como ruta propia; buscador de rutas en vez de `select`; fechas con `Intl` sin dependencias nuevas.

## Revisión (cruzada API)

Revisión 1, sobre `progress/revision-cruzada-api.md` y los dueños de `progress/orden-api.md` y `progress/pantallas-componentes.md`. Solo correcciones técnicas; los requisitos siguen siendo 67 con los mismos ids.

- **Dueños en vez de «la primera que se implemente»:** capacidad, guarda, `SoloLectura` y fase son de la 11; `UsuarioEditor`, eventos, recibos, versión del viaje, `domain/horarios.rs`, `db/programacion.rs`, resolvedor de despacho y grabación de escrituras son de la 13; `Toast`, `Casilla`, `Campo` multilínea, TanStack Form y Zod son de la 13 en la web; `Dialogo`, `Vacio`, `Esqueleto` de 7 y `Tabla` de 8. Lista de dependencias nueva en `requirements.md`; `tasks.md` para si falta alguna.
- **Fase (corregido en la revisión 2: la ruta es `GET /api/v2/fase`):** se quitó la ruta propia; R42 pasó a ser el uso en la web de la fase de la 11, tratado como apagado mientras falla, e invalidado ante 503 o cambio de fase. R59 usa el texto neutro de solo lectura; la indicación del PHP es solo la de la 11 en `MarcoApp`. R2 relee la capacidad con el bloqueo compartido de la 11.
- **Recibos y versiones (R8, R9):** `Idempotency-Key` en todas las escrituras; `If-Match` también al agregar tramo; repetición reautorizada y resuelta antes de la versión, recibo con referencia en vez de copia del cuerpo. La versión del viaje es la de la 13 (ya no el mayor `updated_at`); unidades, operadores y contactos usan su misma convención y la unidad cambia al reasignar o renombrar su operador.
- **Eventos (R7):** columnas de la 13 y acciones del catálogo de rutas (`ruta_agregada`, `ruta_cambiada`, `ruta_oculta`).
- **Programación:** bloqueos con el orden común de la 13 y reinicio si cambia el conjunto (R10); R16 solo para horarios nuevos o que cambian; viajes heredados incompletos estimados por días completos y marcados `estimada` (R28, R56); R37 impide dejar sin operador una unidad con viajes activos (`operador_requerido`).
- **Despacho vinculado y corrección (R26, R27, R43, R62):** resolvedor de escritura de la 13 en los dos sentidos, nunca por folio; matriz por tramo con `estado_no_permite`, `sin_despacho` (nuevo) y `fuera_de_ventana`; folio directo solo si todos los tramos califican; prueba de cambio de día con el formulario abierto.
- **Catálogo de rutas (R21):** usar una ruta oculta ya no la reactiva (diferencia nueva en R46); `veces_usada` no se suma aquí y se cita 13 P4 y 16 P5.
- **Seguridad y pruebas:** R48 prueba por SQL que cada rol falla fuera de su camino (monitoreo y admin contra `tracker_prog_*`); casos de 20 y 21 tramos; concurrencia contra Excel, reapertura y restauración.
- **Atribución corregida:** las filas 48 y 51 (usuarios del Planificador) no las retira `migracion-administracion`; las decide la 17 en su pregunta 5. Los cinco retiros del portal enlazan su resolución en el acta de la 17, y no hay número de migración fijo («migración de esta feature»).
- **Preguntas de negocio sin decidir, con citas cruzadas:** P1 (cita 16 P3 y P5), P2 folio (13 R28 y P9, 16 P2), P3 obligatorios (13 P9, 16 R11, R12 y P3), P4 regreso (13 §7 y P9), P5 operador y vecinos incompletos (13 P9, 16 P2–P3, 17 P11), P6 separada en corregir y agregar (13 P8–P9; la solicitud de la 13 no cubre el regreso), P9 emergencias solo monitoreo (R41 ahora con 403 a los roles cliente), P11 retiros (17 P5) y P12 nueva sobre fechas pasadas.
- **Validaciones:** ver arriba (format, `--check` y `validate-feature-gates`).

## Decisiones (2026-12-16)

Revisión 2. El humano aceptó todas las recomendaciones de `progress/preguntas-negocio.md` (reglas en `docs/product.md` §6). Sin cambiar `status`, la casilla ni los ids (siguen R1–R67).

- **Preguntas → decisiones:** la sección «Preguntas para el humano» pasa a «Decisiones (2026-12-16)», con las 12 numeradas como antes («15 PN» en otras specs sigue sirviendo), y los marcadores «(pregunta N)» de requisitos, diseño y tareas pasan a «(decisión N)». Fuentes: N9, N30 (1); N16 (2, 3, 5); N17 (4); N23 (5); N18 (6); N19 (7); N20 y «Técnicas» (8, 9); N10 (9); N21 (10); N49 (11); revisión cruzada (12).
- **Lo que cambia en los requisitos:** R15 deja explícito que, sin hora de regreso, la ocupación termina en la descarga; R16 aplica la fecha mínima solo a las altas (viaje o tramo agregado) y a los horarios reprogramados; R21 deja `veces_usada` a un solo hecho de la 13; la decisión 11 retira cada endpoint por separado tras probar su sustitución, con la resolución en el acta de la 17; la decisión 8 conserva el aviso neutro (sin decir dónde capturar, como R22 de la 11).
- **Fase (corrección de la revisión 1):** vuelve a ser `GET /api/v2/fase`, la única ruta de la 11 (`escritura_nativa`, `solo_lectura`, `ultimo_refresco`, `atrasado`). R42 usa `useFase()` y solo deja escribir con `escritura_nativa: true`. R2 y el diseño §1 aplican lo que la 11 pide a quien escribe: extractor `EscrituraNativa` después de la guarda de rol y antes del cuerpo, y `db::fase::confirmar_escritura` dentro de la transacción.
- **`tracker_servicio`:** permisos y `EXECUTE` de `tracker_prog_*` solo para `tracker_app`. R48 prueba además que el rol de la API sin sesión (`tracker_servicio`) recibe `42501`, y las lecturas nuevas se prueban con el rol de la API (R25 de la 11). Sin tareas de fondo, no se concede nada a `tracker_servicio`.
- **Validaciones:** `bash scripts/format` y `--check` sobre la spec y este resumen → OK. `validate-feature-gates … spec_ready` falla solo por `status: draft`; ids y trazabilidad coinciden.

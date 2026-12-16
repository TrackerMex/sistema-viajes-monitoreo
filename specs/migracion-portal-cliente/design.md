---
feature: "migracion-portal-cliente"
status: draft # draft | approved
tags: [harness, spec]
---

# Diseño — [[migracion-portal-cliente]]

> Decisiones técnicas para cumplir [[requirements]]. Las de negocio están en
> «Preguntas para el humano» de [[requirements]]; aquí solo se decide lo técnico,
> con su alternativa descartada al final.

## Rutas

Prefijo `/api/v2`. `B` es `legacy/bitacora/src/`, `P` es `legacy/planificador/src/api/`.

| Ruta nueva | Reemplaza | Requisitos |
| --- | --- | --- |
| `POST /viajes` | P `viajes.php?action=crear` (`handle_crear`, L753) | R11–R22 |
| `POST /viajes/{id}/tramos` | P `viajes.php?action=agregar_tramo` (L1366) | R23, R24 |
| `PATCH /viajes/{id}` | P `viajes.php?action=actualizar_despacho` | R25–R27 |
| `GET /empalmes` | P `viajes.php?action=verificar_conflictos` | R28 |
| `GET /rutas-frecuentes` | P `viajes.php?action=buscar_rutas` | R29 |
| `POST /rutas-frecuentes/ocultar` | P `viajes.php?action=ocultar_ruta_historial` | R30 |
| `GET /operadores` | P `viajes.php?action=listar_operadores` | R31 |
| `POST /operadores` | P `viajes.php?action=crear_operador` (L4034) | R32 |
| `PATCH /operadores/{id}` | P `viajes.php?action=actualizar_operador` | R33 |
| `DELETE /operadores/{id}` | P `viajes.php?action=eliminar_operador` | R34 |
| `POST /unidades` | el alta de unidad que P hacía dentro de `crear` (`upsert_unidad`) | R35 |
| `GET /unidades` (ampliada) | la de `migracion-lectura-viajes` | R36 |
| `PATCH /unidades/{id}` | P `viajes.php?action=actualizar_unidad` | R37 |
| `GET /contactos` | B `contactos/obtener_directorio_monitoreo.php` y P `planificador.php?action=read&tipo=directorio_monitoreo` | R38 |
| `POST /contactos`, `PATCH /contactos/{id}` | P `planificador.php?action=write#tipo=directorio_monitoreo` | R39 |
| `DELETE /contactos/{id}` | P `planificador.php?action=delete_contact` | R40 |
| `GET /numeros-emergencia` | B `contactos/obtener_numeros_emergencia.php` | R41 |
| `GET /fase` | nueva | R42 |
| `GET /viajes/{id}` (ampliada) | la de `migracion-lectura-viajes` | R43 |

Retiro propuesto, sin ruta propia (pregunta 11): P `planificador.php` `read` de
`clientes` y de `logistica`, `write` de `logistica`, y `viajes.php` `duplicar` y
`actualizar`. Así los 21 endpoints de esta feature en el inventario quedan con
ruta nueva o con retiro.

## Decisiones técnicas

### 1. Fase, guarda y orden de evaluación (R1–R5, R42)

- **Capacidad de escritura nativa:** la misma de `migracion-notificaciones` §1 y
  `migracion-administracion` (`docs/stack.md` §6.2). Si esta feature se implementa
  antes que las otras tres que la usan, la introduce: la migración que la guarda
  apagada, su lectura y `AppError::SoloLectura` (503 `solo_lectura`). Si no, la
  reutiliza. Se lee de la base al principio de cada petición de escritura, con una
  consulta corta antes de abrir la transacción de escritura (R2), y se vuelve a
  leer con `FOR SHARE` dentro de ella para que nada se confirme si cambió en
  medio. No se guarda en memoria: cambia una sola vez, en el corte, y así la API y
  el importador nunca ven valores distintos.
- **`GET /fase` (R42):** sin guarda de grupo, para cualquier rol efectivo; si
  otra feature ya expuso la capacidad a todos los roles con otra ruta, se usa esa
  y R42 se cumple con ella.
- **Guarda nueva `UsuarioEditor`** en `routes/`, junto a las tres de
  `migracion-auth-roles` (R12 de esa spec), con el mismo cuerpo 403 `sin_permiso`.
- **Orden en cada ruta de escritura:** `Usuario` (401/403/503 de sesión) →
  `UsuarioEditor` (403) → capacidad (503 `solo_lectura`) → cabeceras
  `Idempotency-Key` o `If-Match` (400) → cuerpo: primero se busca cualquier campo
  reservado (R4, 403) en la raíz y en cada tramo, después se deserializa al DTO
  con `deny_unknown_fields` y se aplican formatos y límites (R5, 400) → caso de
  uso en la transacción de usuario. Las claves repetidas en el JSON se rechazan
  con un deserializador propio (serde_json se queda con la última sin avisar).

### 2. Contrato de escritura (R5, R8, R9, R11, R25, R35, R39)

- **Horarios:** RFC 3339 con zona explícita (`2026-12-17T08:40:00-06:00`); sin
  zona es 400. Se guardan como `timestamptz` y salen con el desplazamiento de
  `America/Mexico_City`, como en `migracion-lectura-viajes` (R4 de esa spec).
- **Nombres de campo en los errores:** como en el contrato, con los tramos
  contados desde 1, igual que su número (`tramos[2].cita_carga` es la cita de
  carga del tramo 2).
- **Textos:** se recortan los espacios a los lados; un opcional vacío se guarda
  como `NULL`. Ningún texto admite caracteres de control salvo el salto de línea
  en `instrucciones`, `acciones` y `observaciones`.
- **Límites** (los de la columna más corta en que termina cada dato):

  | Campo | Regla |
  | --- | --- |
  | cuerpo | 64 KiB como máximo |
  | ids | enteros positivos de 64 bits |
  | `folio` | 1–100 caracteres |
  | `tramos` | 1–20 por viaje (también al agregar) |
  | `ruta` | 0–100 (`tramos_catalogo.ruta` es `varchar(100)`) |
  | `origen`, `destino` | 1–255 |
  | `lugar_carga` | 0–255 |
  | `instrucciones`, `observaciones` | 0–2 000 |
  | `economico`, `placas` | 1–100 y 0–100 |
  | `telefonos` y `equipos` de una unidad, `telefonos` de un operador | 0–255 |
  | `nombre` de operador o contacto, `cargo`, `area` | 1–150, 0–150 y 0–150 |
  | `prioridad` | 0–190 |
  | `acciones` | 0–500 |
  | `telefonos` de un contacto | 0–10, cada uno de 7 a 20 caracteres entre dígitos, espacios, `+`, `-`, `(` y `)`, con al menos 7 dígitos |
  | `correos` de un contacto | 0–10, cada uno de hasta 254 caracteres, con una sola `@`, sin espacios y con un punto en el dominio |
  | `q`, `limite` | 0–100 caracteres; 1–10 |

- **Respuestas:** `{ "viaje": … }` con la forma de `GET /viajes/{id}` más
  `version` y `dia_captura` (R43); `{ "operador": … }`, `{ "unidad": … }` y
  `{ "contacto": … }` con los campos de su lista (R31, R36, R38). Las bajas y
  `ocultar` responden 204 sin cuerpo.
- **Errores nuevos** (todos con `{ "error": { "code", "message" } }`):

  | Código | Estado | Cuándo |
  | --- | --- | --- |
  | `empalme` | 409 | R17, R18, R37 |
  | `folio_repetido` | 409 | R19, R20 |
  | `estado_no_permite` | 409 | R24 |
  | `fuera_de_ventana` | 409 | R26 |
  | `operador_repetido` | 409 | R32, R33 |
  | `operador_asignado` | 409 | R34 |
  | `unidad_repetida` | 409 | R35, R37 |
  | `conflicto` | 409 | R8, R9 (el mismo de `migracion-escritura-monitoreo` R7) |
  | `solo_lectura` | 503 | R2 |

- **Idempotencia (R8):** la tabla de recibos de `migracion-escritura-monitoreo`
  §5 (la crea la primera de las dos que se implemente): por usuario y clave, la
  huella SHA-256 de método, ruta y cuerpo normalizado, el estado y el cuerpo de la
  respuesta. Se guarda solo al confirmar, en la misma transacción, con RLS por
  actor. Un reintento con la misma clave se resuelve antes de validar el
  contenido contra la base, pero después de R1 y R2 (los permisos se vuelven a
  comprobar).
- **Versión (R9, R36, R43):** texto opaco derivado de `updated_at` (que el
  trigger `tocar_updated_at()` ya mueve en cada `UPDATE` de estas tablas). Para un
  viaje, el mayor `updated_at` entre el viaje, sus tramos y sus despachos: si
  monitoreo registra un real mientras el cliente corrige, el cliente recibe 409 y
  vuelve a cargar. Si `migracion-escritura-monitoreo` se implementa antes con otra
  forma de versión, se usa la suya en los mismos recursos.

### 3. Reglas de dominio puras (R12–R17, R22, R27, R28)

- `api/src/domain/horarios.rs` (previsto en [[../../docs/architecture|architecture]]):
  `validar_programacion(tramos, hoy)` devuelve el primer error como
  `{ campo, regla }`, en este orden: obligatorios (R12), orden dentro del tramo
  (R13), tramos encadenados (R14), regreso (R15) y fechas pasadas (R16), tramo por
  tramo; `ocupacion(tramos)`, `se_empalman(a, b)` (`a.inicio < b.fin && b.inicio < a.fin`)
  y `fechas_del_viaje(tramos)` (R22). Sin `sqlx`, `axum` ni `tokio`.
- Es el mismo módulo que usan R29 de `migracion-escritura-monitoreo` y R12 de
  `migracion-importar-informes`: la primera feature que lo implementa lo crea y
  las demás lo reutilizan.
- **Casos compartidos con la web:** `api/tests/fixtures/programacion/casos.json`
  (entrada de tramos con horarios y «hoy», y el error esperado o ninguno). Los
  leen las pruebas de `domain/horarios.rs` y las de Vitest del esquema Zod de la
  web (R55), así las dos validaciones no se separan.

### 4. Empalmes y concurrencia (R10, R17, R18, R28, R37)

- **Consulta:** viajes activos con su ocupación calculada en SQL (mínimo de
  `salida_patio` y máximo de `descarga_programada` y, si se requiere,
  `regreso_origen_programado`, de sus tramos fuera de la papelera que no están
  `cancelado`; sin ellos, el día completo de `fecha_inicio` a `fecha_fin` en
  `America/Mexico_City`, como `rango_ocupacion_desde_tramos`, L411), de la unidad
  o de unidades con el mismo `operador_id`, sin el viaje excluido. Unidades y
  operadores son de un solo cliente, así que RLS por cliente no esconde ningún
  viaje que importe.
- **Bloqueos:** al abrir la transacción, antes de comprobar,
  `pg_advisory_xact_lock(hashtextextended('unidad:<id>', 0))` y luego el del
  operador (`'operador:<id>'`), y para el folio
  `'folio:<cliente_id>:<folio normalizado>'`, siempre en ese orden. Las mismas
  llaves las usan `migracion-escritura-monitoreo` (§5, «bloquear primero los
  recursos de programación») y `migracion-importar-informes`; viven en
  `db/programacion.rs` para que nadie las escriba distinto. Así dos altas
  simultáneas no pasan las dos (R10).
- **Operador de la unidad (R18, R37):** cambiarlo revisa los viajes activos de la
  unidad contra los del operador nuevo con la misma consulta. El texto
  `unidades.operador` se copia del catálogo para que `GET /unidades` y Mis viajes
  muestren el nombre vigente.

### 5. Escritura en la base (R4, R7, R47, R48)

- **Programación (viajes, tramos, despachos y catálogo de rutas):** `tracker_app`
  no recibe `INSERT` ni `UPDATE` directos en estas tablas, como pide
  `migracion-escritura-monitoreo` §5. Se escriben con funciones `SECURITY DEFINER`
  pequeñas, una por operación de fila: `tracker_prog_insertar_viaje`,
  `tracker_prog_insertar_tramo`, `tracker_prog_actualizar_tramo`,
  `tracker_prog_actualizar_folio`, `tracker_prog_insertar_despacho`,
  `tracker_prog_actualizar_despacho`, `tracker_prog_registrar_ruta` y
  `tracker_prog_ocultar_ruta`. Su dueño es un rol `NOLOGIN` sin `BYPASSRLS` ni
  propiedad de tablas, con los privilegios de columna justos; `search_path` fijo
  (`pg_catalog, public`), nombres calificados y `EXECUTE` solo para `tracker_app`.
  Cada una comprueba `tracker_rol_actual() = 'cliente_editor'`, que el cliente esté
  en `tracker_clientes_del_usuario()`, que el viaje o tramo no esté en la papelera
  y su estado, y solo recibe columnas programadas y de ruta: la regla de oro queda
  en la base aunque la API fallara (R48). `migracion-importar-informes` agregará
  el camino de `admin`. El orden y los empalmes los valida Rust (§3) antes de
  llamarlas, dentro de la misma transacción y con los bloqueos de §4.
- **Catálogos del cliente (unidades, operadores y directorio de monitoreo):** no
  tienen columnas de monitoreo, así que reciben `INSERT` y `UPDATE` por columna
  para `tracker_app` y políticas nuevas de inserción y actualización con
  `USING`/`WITH CHECK (tracker_rol_actual() = 'cliente_editor' AND cliente_id = ANY (tracker_clientes_del_usuario()))`.
  Monitoreo y `cliente_lector` no tienen política de escritura: la base les niega
  el cambio. Sin `DELETE`: las bajas son `activo = false`.
- **Eventos (R7):** `db/eventos.rs` sobre `bitacora_eventos` de
  `migracion-escritura-monitoreo` (§5; la crea la primera de las dos). Esta
  feature amplía la política de inserción para que un `cliente_editor` inserte
  eventos con él como actor, de sus clientes y con las acciones del portal
  (`viaje_creado`, `tramo_creado`, `tramo_corregido`, `folio_corregido`,
  `despacho_creado`, `despacho_corregido`, `unidad_creada`, `unidad_reactivada`,
  `unidad_cambiada`, `operador_creado`, `operador_cambiado`, `operador_baja`,
  `contacto_creado`, `contacto_cambiado`, `contacto_baja`, `ruta_oculta`). El
  cliente no lee eventos.
- **Migración:** una sola, con el siguiente número libre al integrar (`0005` ya
  lo toma `migracion-lectura-viajes`). Las pruebas de permisos y políticas de
  `migracion-auth-roles` (R14–R17 de esa spec) se actualizan con cada permiso
  nuevo y su motivo.

### 6. Despachos, catálogo y fechas (R20–R22, R25, R29, R30)

- **Despacho de un tramo:** `fecha_programada` es la fecha de su salida de patio
  en `America/Mexico_City`, no la `fecha_inicio` del viaje (el PHP), porque R12 de
  `migracion-lectura-viajes` y el despacho del día buscan el tramo por esa fecha.
  En un viaje de un día da lo mismo que el PHP. `legacy_key` queda nula (solo la
  usaba el upsert del PHP) y `created_by` es el usuario. Al corregir, se ponen
  `planificador_editado_at`, `planificador_editado_por_usuario_id` y
  `planificador_campos_editados` (la lista de campos, como el PHP); si cambia la
  fecha de la salida de patio, cambia `fecha_programada` con la revisión de R20.
- **Catálogo:** la etiqueta es «<origen> → <destino>» recortada a 100 caracteres,
  como el PHP; si otra firma del cliente ya la tiene (es `UNIQUE` por cliente), se
  le agrega « · <lugar de carga>» y después « (2)», « (3)»…, siempre dentro de
  100 caracteres. El PHP pisaba la otra ruta con su `ON DUPLICATE KEY`.
- **Rutas frecuentes (R29):** la misma consulta de
  `handle_buscar_rutas_historial` (catálogo más tramos agregados por firma) con
  sus prioridades, sin tramos en la papelera. `q` se busca como texto (sin
  comodines), como R7 de `migracion-lectura-viajes`.

### 7. Lecturas (R28, R31, R36, R38, R41, R43)

- Las rutas de lectura de esta feature siguen R1 de `migracion-lectura-viajes`
  (sesión, los cuatro roles, `Cache-Control: no-store` y 405) y validan sus
  parámetros a mano en `routes/parametros.rs`, con los mismos 400.
- `GET /contactos`: teléfonos y correos se parten por salto de línea, `,`, `;`,
  `|` y `/`, sin vacíos, como `obtener_directorio_monitoreo.php`. Las escrituras
  nuevas los guardan unidos con salto de línea. `area` sale también como
  `departamento` solo en el mapeo de paridad, no en la respuesta.
- **Opciones del formulario de contacto (R67)**, las del Planificador: «Área» en
  `Monitoreo`, `Seguridad`, `Emergencias` o `Mantenimiento`; «Prioridad» con una
  o varias de `Critica` (se muestra «Crítica»), `Relevante` y `Ordinaria`, unidas
  con «, » como el PHP; «Acciones» con una o varias de `Realizar Llamada Telefónica`,
  `Enviar Correo` y `Generar Informe`, unidas igual. La API acepta cualquier texto
  dentro de los límites de §2, porque los contactos importados traen otros valores
  («Alta», «Normal»), y la pantalla muestra el valor guardado aunque no sea una
  de las opciones.
- `GET /numeros-emergencia`: lectura de `numeros_emergencia_estado` con el orden
  del PHP; la puede pedir cualquier rol.
- `dia_captura` (R43) usa el mismo despacho de R12 de `migracion-lectura-viajes`.

### 8. Paridad (R44–R46)

- **Lecturas:** como `migracion-lectura-viajes` (R22 de esa spec). El mapeo
  traduce parámetros que cambiaron de forma: en `verificar_conflictos`,
  `fecha_inicio` y `fecha_fin` sin hora pasan a `inicio` (00:00) y `fin` (23:59:59)
  en `America/Mexico_City`, y `inicio_ocupacion`/`fin_ocupacion` a `inicio`/`fin`.
- **Escrituras:** casos nuevos en `casos.json` con un tipo de escritura que
  restaura la base antes de cada caso y guarda, además de la respuesta, las filas
  que cambiaron en las siete tablas de R45, con ids y horas normalizados. Es la
  extensión de `scripts/grabar-fixtures.mjs` que propone
  `migracion-escritura-monitoreo` (§2); la hace la primera de las dos. El PHP de
  las fotografías tiene el reloj de su sistema, no el de la fecha ancla, y `crear`
  rechaza fechas pasadas: los casos de escritura usan fechas de 2030, y la prueba
  de Rust fija el reloj de la API en la fecha ancla.

### 9. Huecos de API

| Hueco | Lo cubre |
| --- | --- |
| `GET /unidades` no trae `operador_id` ni versión | esta feature (R36) |
| `GET /viajes/{id}` no trae versión ni día de captura | esta feature (R43) |
| La web no puede saber si la escritura está encendida | esta feature (R42), salvo que otra lo exponga antes |
| Catálogo de operadores, rutas frecuentes, directorio y números de emergencia | esta feature (R29, R31, R38, R41) |
| Pantalla de monitoreo con contactos y números de emergencia | la feature que haga ese diálogo (en el PHP, el modal de contactos de emergencia de Bitácora) |
| Solicitudes de edición fuera del día de captura | `migracion-escritura-monitoreo` (R25–R27) |

### 10. Web (R50–R67)

- **Rutas:** `web/src/routes/_cliente/planificar.tsx` (búsqueda validada con Zod:
  `duplicar`, `viaje` y `modo`), `_cliente/unidades.tsx` y `_cliente/contactos.tsx`,
  delgadas; la composición de Planificar vive en
  `web/src/routes/_cliente/-planificar/` (TanStack Router no hace rutas de las
  carpetas con `-`). `/planificar` comprueba el rol en `beforeLoad` y muestra el
  estado sin permiso de R50.
- **Formularios:** TanStack Form + Zod (`sistema-de-diseno`, «Fuera de alcance»:
  llegan con el primer formulario). Si esta feature es la primera, agrega
  `@tanstack/react-form` y `zod` con `pnpm add` y versión exacta, y los anota en
  `docs/stack.md` §5. El esquema de programación vive en
  `web/src/lib/dominio/programacion.ts` y se prueba con los casos compartidos (§3).
- **Horas:** la pantalla captura fecha y hora por separado (`Campo` fecha y hora) y
  arma el RFC 3339 con el desplazamiento de `America/Mexico_City` de esa fecha,
  calculado con `Intl.DateTimeFormat` (`timeZoneName: "longOffset"`), en
  `web/src/lib/dominio/fechas.ts`. Sin dependencias nuevas de fechas.
- **Componentes:** solo los de `web/src/lib/ui/` (nunca shadcn directo): `Campo`,
  `Boton`, `EnlaceBoton`, `Tarjeta` (hoja para el formulario, acento para el
  resumen), `Aviso`, `EncabezadoPagina`, `ChipEstado`, y los que traen otras
  features: `Tabla`, `Vacio` y `Esqueleto` (`pantalla-despacho`, `pantalla-inicio`),
  `Dialogo` y `Toast` (`motor-reglas` y `enlace-publico-seguimiento`) y `Casilla`.
  El que todavía no exista lo agrega esta feature en `lib/ui` sobre su base de
  shadcn, con los tokens y en la muestra, como pide `sistema-de-diseno`; también
  `CampoTextoLargo` (`textarea`), que `docs/DISENO.md` deja «para el primer
  formulario que lo pida».
- **Compuestos de Planificar** (en `-planificar/`): `FormularioViaje`,
  `DatosGenerales`, `TarjetaTramo`, `BuscadorRutaFrecuente` (búsqueda con lista de
  resultados, no `select`, porque busca en el servidor y cada resultado tiene
  «Ocultar ruta»), `ResumenViaje` y `ListaValidaciones` (ícono `CircleCheck` o
  `CircleAlert` con su texto, `aria-live="polite"`).
- **Destinos del riel:** «Unidades» con `Truck` y «Contactos» con `Contact` de
  Lucide (visual-direction §4 no les fija ícono); «Planificar viaje» con
  `CalendarPlus`.
- **Datos:** queries de TanStack Query sobre el cliente de openapi-fetch
  (`web/src/lib/api/`); tras una escritura confirmada se invalidan las de viajes,
  unidades, operadores, contactos o rutas que cambió.
- **Salir sin enviar (R60):** `useBlocker` de TanStack Router con el diálogo.
- **Pruebas:** Vitest + Testing Library por pantalla, con el cliente tipado
  simulado; Playwright a 1440 y 390 px para R64 (el arnés llega con
  `pantalla-inicio`).

## Seguridad

- Las 21 entradas del inventario dejan de tener sus fallas: el `write` del
  Planificador ya no deja escribir al lector ni toma el cliente de la fila (R1,
  R3; falla Alta de `docs/security.md`); ninguna lectura sale sin filtro de cliente
  (R47); los errores no traen texto de la base (R6); un id ajeno da 404 igual que
  uno inexistente (R3). El `write` de `usuarios` (escalada Grave) no es de esta
  feature: lo retira `migracion-administracion`.
- La regla de oro está en tres capas: la API (R4), las funciones de §5 y RLS
  (R47, R48).
- No se repite ningún valor recibido en un error (R5). Correos y teléfonos de
  contactos son datos personales: no van a las trazas.
- Ninguna variable de entorno nueva.

## Supuestos

- Todos los viajes de una unidad son del mismo cliente que la unidad (el PHP lo
  asegura al crear). La consulta de empalmes lo comprueba y, si no, ignora el viaje
  ajeno.
- Producción no usa `permite_viajes_simultaneos` para operar en paralelo de forma
  habitual; si lo hiciera, R17 se lo impide desde el corte (producto §6).
- Mexico City no tiene horario de verano desde 2022; aun así, el desplazamiento se
  calcula por fecha (§10).

## Variables de entorno nuevas

Ninguna.

## Cambios a documentos y pruebas aprobados

- `docs/api-v2.md`, `docs/api-legacy.md`, `docs/security.md`, `docs/conventions.md`,
  `docs/stack.md` §5, `docs/verification.md` y `db/migrations/README.md`, según
  «Entregables» de [[requirements]].
- Pruebas de `migracion-auth-roles` (listas de permisos y políticas) y de
  `migracion-lectura-viajes` (forma de `GET /unidades` y `GET /viajes/{id}`), con su
  motivo en `progress/impl_migracion-portal-cliente.md`.
- Pruebas de `pantalla-mis-viajes`: el encabezado y el viaje seleccionado ganan
  los botones de R50, R61 y R62 solo para `cliente_editor`.

## Para las features siguientes

- `migracion-escritura-monitoreo` y `migracion-importar-informes` usan
  `domain/horarios.rs`, las llaves de bloqueo de `db/programacion.rs` y las
  funciones `tracker_prog_*` (16 agrega el camino de `admin`).
- `migracion-corte` confirma los retiros de la pregunta 11 y enciende la capacidad.
- La pantalla de monitoreo de contactos usa `GET /contactos` y
  `GET /numeros-emergencia`.

## Archivos afectados

- **Domain:** `api/src/domain/horarios.rs` (o lo amplía), `api/src/domain/roles.rs`
  (campos reservados por rol).
- **Casos:** `api/src/casos/viajes/{programar,agregar_tramo,corregir_programacion}.rs`,
  `api/src/casos/catalogos/{operadores,unidades,contactos,rutas}.rs`.
- **DB:** `api/src/db/{programacion,operadores,unidades,contactos,rutas,eventos,recibos,fase}.rs`
  y `.sqlx/` si cambia; `db/migrations/<n>_portal_cliente.sql` y su sección en
  `db/migrations/README.md`.
- **Rutas:** `api/src/routes/{viajes,unidades,operadores,contactos,rutas_frecuentes,empalmes,numeros_emergencia,fase,parametros}.rs`,
  la guarda `UsuarioEditor`, `api/src/error.rs` (códigos nuevos) y el OpenAPI.
- **Pruebas API:** `api/tests/portal_cliente_*.rs` (escrituras, aislamiento, RLS,
  paridad), `api/tests/fixtures/programacion/casos.json`, casos y fotografías
  nuevas en `api/tests/fixtures/paridad/`, y `scripts/grabar-fixtures.mjs` si falta
  el tipo de escritura.
- **Web:** `web/src/routes/_cliente/{planificar,unidades,contactos}.tsx`,
  `web/src/routes/_cliente/-planificar/`, `web/src/routes/_cliente.tsx` (destinos),
  `web/src/routes/_cliente/mis-viajes.tsx` (botones), `web/src/lib/dominio/{programacion,fechas}.ts`,
  `web/src/lib/ui/` (los componentes que falten y la muestra),
  `web/src/lib/api/{openapi.json,tipos.ts}` y `web/package.json` y
  `pnpm-lock.yaml` si se agregan TanStack Form y Zod.
- **Docs:** los de «Cambios a documentos».

## Alternativas descartadas

- **Dar a `tracker_app` `UPDATE` de columnas programadas con una política solo
  para `cliente_editor`:** los permisos de columna son del rol de la base, no del
  rol de la app; monitoreo podría escribir lo programado con su política de
  reales, y choca con `migracion-escritura-monitoreo` §5. Un trigger que revise
  columnas por rol sería otra lógica más difícil de probar que funciones pequeñas.
- **Una función grande que reciba el viaje entero en JSON:** movería las reglas
  de orden y empalme a PL/pgSQL, lejos de `domain` y de sus pruebas rápidas.
- **Duplicar en el servidor (como `duplicar` del PHP):** copia con «-COPIA» y no
  valida horarios ni empalme por hora; abrir Planificar ya lleno reutiliza el alta
  con todas sus reglas (pregunta 7).
- **Aceptar `fecha_inicio` del cuerpo:** podía no coincidir con la primera salida
  de patio; derivarla (R22) evita viajes con fecha y horarios distintos.
- **Fecha del despacho igual a la del viaje (PHP):** en viajes de varios días el
  tramo 2 no encontraba su despacho en `migracion-lectura-viajes` R12.
- **Horas locales sin zona en el contrato:** obligarían a la API a adivinar la
  zona; RFC 3339 con desplazamiento es explícito y lo arma la web.
- **`428`/`412` para versiones (como `migracion-administracion`):** el cliente web
  comparte el manejo de errores con `migracion-escritura-monitoreo`, que usa 409
  `conflicto`; se elige lo mismo para no tener dos formas.
- **Versión como huella de todos los campos:** igual de correcta, pero `updated_at`
  ya existe con trigger en todas estas tablas y no hay que mantener la lista de
  campos.
- **`GET /viajes/empalmes`:** compartiría segmento con `GET /viajes/{id}`; una ruta
  propia evita depender de la prioridad del enrutador.
- **`select` nativo para «Ruta frecuente» (como la captura):** no busca en el
  servidor ni deja ocultar una ruta.
- **`date-fns-tz` o Temporal para las horas:** una dependencia más o una API sin
  soporte en todos los navegadores; `Intl` basta.
- **Guardar borradores en `localStorage` (prototipo):** dato del cliente en el
  navegador sin aviso y sin decisión de negocio (pregunta 8).

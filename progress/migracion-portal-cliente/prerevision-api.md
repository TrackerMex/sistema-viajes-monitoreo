# Prerrevisión de la API de catálogos del portal (15, commit `5f9ab39`)

Método: lectura del commit con `git show 5f9ab39:<ruta>` (el árbol de trabajo
lo está escribiendo otra persona para la programación de viajes) y ejecución
en una copia temporal (`git archive 5f9ab39` + los dos SQL del legado que el
archivo no trae), con `CARGO_TARGET_DIR` propio y `CARGO_BUILD_JOBS=3` contra
`tracker_dev_15`. La copia se borró al terminar. Suites corridas en la copia:
`portal_cliente_catalogos` (18/18), `portal_cliente_aislamiento` (4/4),
`portal_cliente_lecturas` (7/7) y una batería temporal de reproducción
(5 controles en verde + 1 intercalación determinista en rojo, abajo).

## Hallazgo reproducido

### H1 · Dos operadores activos con el mismo nombre normalizado si el alta llega en simultáneo (R32, R10) — media-alta

- **Dónde:** `api/src/casos/catalogos/operadores.rs:70-80` (`crear`: chequea
  `nombre_en_uso` y luego inserta, sin tomar ningún bloqueo por nombre),
  `api/src/db/operadores.rs:80-94` (la comparación normalizada vive solo en
  esa lectura) y `db/migrations/0003_esquema_produccion.sql:144`
  (`uk_cliente_nombre` es índice único sobre `(cliente_id, nombre)` con el
  texto tal cual; las variantes con mayúsculas, acentos o espacios son claves
  distintas para el índice). El caso de unidades sí serializa este mismo
  hueco: `bloquear_texto(..., "economico", ...)` en
  `api/src/casos/catalogos/unidades.rs:124,213`.
- **Spec:** R32 (requirements.md:127) manda 409 si otro operador activo del
  cliente «tiene el mismo nombre, comparado sin distinguir mayúsculas ni
  acentos y sin espacios a los lados», y R10 (requirements.md:80) manda
  serializar con los bloqueos de `db/programacion.rs` las peticiones
  simultáneas sobre el mismo recurso, «aunque las dos hayan pasado la
  comprobación por separado».
- **Pasos (reproducido):** en la copia temporal, dos transacciones de editor
  intercaladas en el orden exacto del caso `crear` —`nombre_en_uso` de la
  primera, `nombre_en_uso` de la segunda (ambas `false`), INSERT de la
  primera, INSERT de la segunda con la variante
  `  REPETIDO INTERCALADO ` frente a `Repetido Intercalado`, commit de
  ambas— dejan **2 operadores activos** con el mismo nombre normalizado
  (`btrim(...) COLLATE ci_ai`): la aserción de unicidad cayó con
  `duplicados activos normalizados: 2`. Con el texto idéntico no hay hueco
  (el índice único bloquea y el segundo recibe 409, como muestran las pruebas
  existentes); el hueco es justo la normalización que R32 exige.
- **Gravedad:** media-alta. Es la primera API con la que un cliente escribe, y
  el duplicado queda persistido sin violar ninguna restricción: dos
  operadores activos indistinguibles por nombre para el mismo cliente (las
  unidades guardan su `id`, pero cualquier comparación por nombre —y la
  propia unicidad que R32 promete— queda rota). La prueba existente
  `r32_un_nombre_repetido_es_409…` es secuencial y no ve este caso.
- **Arreglo mínimo que cierra el hueco:** tomar `bloquear_texto` por
  (`nombre` del cliente) antes del chequeo en `crear` y antes de renombrar en
  `cambiar`, como ya hace unidades con el económico, o un índice único
  expresivo sobre la forma normalizada parcial por activos.

## Sospechas (no reproducidas)

- **S1 · Renombrar dos operadores al mismo nombre en simultáneo.** `cambiar`
  (`operadores.rs:146-152`) repite el patrón sin `bloquear_texto`: chequea
  `nombre_en_uso` y actualiza. Con variantes de texto el mecanismo es el
  mismo de H1. No se reprodujo por HTTP (ver «No comprobado»): la
  intercalación determinista se hizo solo para `crear`.
- **S2 · Oráculo por tiempo en el 404 ajeno.** Los mensajes son idénticos
  (probado por la suite: ajeno e inexistente responden lo mismo en
  unidades/operadores/contactos, altas con `cliente_id` ajeno y empalmes),
  pero no medí tiempos de respuesta: un 404 que consulta dos tablas puede
  tardar distinto que uno a un id inexistente. Sin medición no lo afirmo.
- **S3 · `UPDATE unidades SET activo=false` por SQL directo.** El `GRANT`
  de la 0017 incluye `activo` en el UPDATE de unidades (lo necesita la
  reactivación de `guardar`); por la API no es alcanzable (`activo` no es
  campo conocido de ninguna ruta y la RLS exige editor del cliente). Quien
  tenga acceso SQL como `tracker_app` ya está dentro del rol de servicio de
  la app; no lo cuento como hallazgo.

## Comprobado sin falla

- **Aislamiento entre clientes (R3/R47):** la suite de aislamiento pasa
  entera (4/4) con el filtro desactivado de verdad (`FiltroDeCliente::Todos`
  y SQL sin filtro como `tracker_app`): sin leer, contar ni escribir lo del
  cliente 1, con controles positivos de lo propio en la misma prueba; y el
  operador de otro cliente en una unidad propia no pasa la política
  `propio` de la 0017 (operador del mismo cliente) ni el filtro del caso.
- **Quién escribe y con qué fase (R1/R2):** `cliente_lector`, `monitorista`
  y `admin` reciben `403 sin_permiso` en las nueve operaciones de catálogo y
  ocultar, y con la capacidad apagada todo es `503 solo_lectura` sin eventos
  (suite verde). Los extractores corren en orden (`UsuarioEditor` →
  `EscrituraNativa` → `EnvioDeAlta`/`Envio`) y la fase se reconfirma dentro
  de la transacción (`confirmar_escritura`) antes del recibo.
- **Campos que el cliente nunca escribe (R4):** un cuerpo con
  `salida_patio_real` recibe `403 sin_permiso` antes que cualquier 400
  (reproducido), un campo desconocido recibe `400` nombrando el campo sin
  repetir el valor recibido (reproducido), y el `GRANT` por columnas de la
  0017 no incluye ninguna columna `*_real`/`gps_*` ni borrado físico en los
  tres catálogos. Los DTO inmutables no tienen rutas de edición.
- **Eventos e idempotencia (R7/R8):** los eventos de alta/cambio/baja de los
  tres catálogos y de ruta solo dicen `campos_cambiados` para teléfonos y
  correos (la suite afirma que el teléfono no aparece en el evento); el
  recibo guarda solo estado e id; repetir un envío confirmado devuelve lo
  mismo una sola vez (suite); un rechazo no deja eventos; y dos cambios
  simultáneos con la **misma** `If-Match` vieja se resuelven con un `200` y
  un `409` (reproducido en la batería temporal). La copia del nombre al
  renombrar un operador actualiza las unidades con su propio evento y su
  versión cambia (la consulta de unidades incluye `o.nombre` en la versión).
- **Empalmes y lecturas (R28–R31/R36/R38/R41):** unidad u operador ajeno es
  `404` (con el mismo cuerpo que inexistente); con `cliente` ajeno las listas
  van vacías sin error; un operador dado de baja no sale como asignado; los
  números de emergencia son `403` para ambos roles cliente. Suite: 7/7.
- **Reactivación (R35):** una unidad dada de baja cuyo operador guardado
  también está dado de baja se reactiva con `operador_id`/`operador` nulos
  y conserva el resto (suite verde; el campo `operador_id` de la fila ya
  viene filtrado por activo en la consulta).

## No comprobado

- **La carrera por HTTP de H1/S1:** intenté reproducirla con dos peticiones
  simultáneas por la API (primero `tokio::join!`, después dos tareas con
  APIs ya construidas, 10 rondas con variantes de nombre normalizado) y
  siempre respondió un `201` y un `409`: el arnés en-proceso no solapa las
  dos peticiones lo suficiente. El hueco queda demostrado por la
  intercalación transaccional exacta de los pasos del caso, no por HTTP.
- **El oráculo por tiempo (S2)** y **la empatía de empalmes por operador con
  datos heredados inconsistentes entre clientes** (un operador referenciado
  desde unidades de dos clientes): sin fixture para el segundo caso y sin
  medición repetible para el primero.
- **La programación de viajes:** fuera del commit revisado (la escribe otra
  persona en el árbol); los hallazgos de empalme aquí cubren solo la lectura
  R28 y la comprobación al reasignar/quitar operador en unidades (R37),
  ambas cubiertas por las suites corridas.

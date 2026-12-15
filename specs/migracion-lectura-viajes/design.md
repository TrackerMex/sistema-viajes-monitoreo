---
feature: "migracion-lectura-viajes"
status: draft # draft | approved
tags: [harness, spec]
---

# Diseño — [[migracion-lectura-viajes]]

> Decisiones técnicas para cumplir [[requirements]]. Respeta
> [[../../docs/architecture|architecture]] (`routes` → `casos` → `domain`, y
> `casos` → `db`) y [[../../docs/conventions|conventions]]. Parte de lo que dejó
> [[../migracion-auth-roles/design|migracion-auth-roles]]: extractor `Usuario`,
> guardas, `db::sesion::transaccion_de_usuario` y RLS en 26 tablas.

## Rutas

| Ruta nueva | Reemplaza (PHP) | Requisitos |
|---|---|---|
| `GET /api/v2/viajes` | `GET bitacora:src/despachos/obtener_viajes.php` y `GET planificador:src/api/viajes.php?action=listar` | R5–R12 |
| `GET /api/v2/viajes/{id}` | `GET planificador:src/api/viajes.php?action=obtener` | R13 |
| `GET /api/v2/unidades?cliente=` | `GET planificador:src/api/viajes.php?action=unidades` | R14 |
| `GET /api/v2/kpis/hoy` | nada: la fila de KPIs del prototipo (`docs/referencia/capturas/01-inicio.webp`). Sus conteos son el `resumen` de `obtener_viajes.php` | R15 |
| `GET /api/v2/despachos` | `GET bitacora:src/despachos/obtener_despachos.php` | R16 |
| `GET /api/v2/seguimiento` | `GET bitacora:src/seguimiento/obtener_seguimiento.php` | R17 |
| `GET /api/v2/origen-destino` | `GET bitacora:src/origen_destino/obtener_origen_destino.php` | R18 |
| `GET /api/v2/openapi.json` | nada | R26 |

Los dos listados del PHP se unen en uno, con la semántica de Bitácora
(`obtener_viajes.php`), que es la del centro de monitoreo y la más completa
(filtros, orden, resumen). El `listar` del Planificador solo cambia en lo que
lista R23. `GET /api/v2/viajes/{id}/tramos` (de `docs/PROMPTS.md`) no se crea:
el detalle ya trae los tramos.

## Decisiones técnicas

### Nombres y envoltura

- Sin la envoltura del PHP (`success`, `message`, `count`, `ok`): la respuesta es el recurso (`{ "viajes": … }`) y el error es el de `AppError`.
- Los campos se llaman como la columna de PostgreSQL. Se renombran solo los alias que inventó el PHP: `viaje_id` → `id`, `cliente` → `cliente_nombre`, `unidad` → `economico`, `telefono` → `telefonos`, `id_equipos` → `equipos`, `salida_prog` → `salida_patio_programada`… La tabla completa va en `docs/api-v2.md`.
- Las fechas siguen R4. La prueba de paridad normaliza: quita el desfase de la ruta nueva y compara con el `AAAA-MM-DD HH:MM:SS` del PHP; `0`/`1` contra booleanos; y en los campos donde el PHP de Bitácora convierte NULL en `""` (por ejemplo `instrucciones`, `lector_emails`), `""` contra `null`. Cada normalización se declara en `docs/api-v2.md` por campo, no en general.

### Parámetros de URL (R2)

- Se leen con `axum::extract::RawQuery` y `url::form_urlencoded` (ya es dependencia), no con `Query<T>`: así se detectan repetidos y desconocidos, y el error es siempre `AppError`. La validación vive en `api/src/routes/parametros.rs` (funciones por formato) y cada ruta declara sus parámetros. No se agrega el crate `validator`.
- Los tipos ya validados (filtros, orden, paginación, estados) son de `domain` (`domain/viajes.rs`, `domain/paginacion.rs`): puros, sin `sqlx` ni `axum`.
- `{id}` inválido en el detalle es 404, no 400 (R13): una URL que no nombra un viaje no existe.

### Errores

`AppError` gana dos variantes, y sigue siendo `Copy` con textos `&'static str`:

| Variante | Estado | `code` | Mensaje |
|---|---|---|---|
| `NoEncontrado` | 404 | `no_encontrado` | «No encontramos ese viaje.» |
| `Invalido { parametro, regla }` | 400 | `datos_invalidos` | «Revisa «limite»: debe ser un número del 1 al 500.» |

El mensaje de `Invalido` se arma con el nombre y la regla, nunca con el valor
recibido. Los errores de la base siguen por `AppError::de_la_base` (R3).

### Transacción de lectura y zona horaria

- Cada ruta abre la transacción de usuario de `migracion-auth-roles` (R15 de esa spec) con dos cambios en `db/sesion.rs`:
  - una variante de solo lectura, `BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY`, para que las fases del listado (página, total, tramos, resumen) vean la misma foto de la base;
  - `SET LOCAL TimeZone = 'America/Mexico_City'`, para que `to_char(t, 'YYYY-MM-DD"T"HH24:MI:SSTZH:TZM')` dé R4 en PostgreSQL. Así no entra un crate de fechas: PostgreSQL ya trae la base de zonas horarias.
- «Ahora» viaja como parámetro (`$n::timestamptz`) desde el reloj de la API, y hoy es `($ahora AT TIME ZONE 'America/Mexico_City')::date`. Ninguna consulta usa `now()`.
- El reloj es el trait `Reloj` del verificador (`clerk::verificador`). `AppState` gana `reloj: Arc<dyn Reloj>`: `RelojDelSistema` en `main.rs` y uno fijo en las pruebas (`tests/comun/clerk.rs::estado`). Si conviene moverlo a un módulo propio, `clerk::verificador` lo reexporta.

### Consultas (SQLx en tiempo de ejecución)

Como el resto de la API, `sqlx::query_as` con parámetros, sin macros
`query!` (no hay `api/.sqlx`). Un archivo por recurso en `api/src/db/`. Cada
función recibe `&mut TransaccionDeUsuario` y un `FiltroDeCliente`
(`Todos` | `Clientes(Vec<i64>)`): el caso de uso pasa los clientes del usuario
para un rol cliente (R19) y la prueba de R20 pasa `Todos` dentro de la
transacción de un cliente.

**Listado (R5–R12)**, en fases dentro de la misma transacción, como el PHP:

1. Una CTE `viajes_visibles` con la visibilidad de R6 y las columnas calculadas (orden de salida, con retraso, número de incidencias en tramos visibles), los filtros de R7 y el orden de R8. De ahí salen los ids de la página (`LIMIT`/`OFFSET`) y el `total` (`count(*) OVER ()` o una consulta aparte: lo decide el `EXPLAIN`).
2. Los datos de esos viajes, con cliente, unidad y los agregados de sus tramos visibles.
3. Sus tramos visibles (si `con_tramos`), con `despacho_id` y el catálogo de tramos.
4. Las incidencias de esos tramos.
5. Con `incluir_resumen`, el resumen y las facetas sobre la CTE sin paginar (las facetas, sin el filtro `unidad`).

La visibilidad y la regla del retraso se escriben **una sola vez**, como
fragmentos SQL en `db/viajes.rs`, y los usan el listado, el detalle y los KPI.
`domain/viajes.rs` documenta la regla y define los enums. No se crea una
función SQL para la regla: obligaría a darle `EXECUTE` a `tracker_app` y a
cambiar la prueba R14 de `migracion-auth-roles`.

- **`q` (R7):** cada columna se compara con `col COLLATE ci_ai LIKE '%' || $q || '%' ESCAPE '\'`, con `%`, `_` y `\` escapados en Rust. PostgreSQL 18 admite `LIKE` con colaciones no deterministas (`ILIKE` no). Esto da «sin mayúsculas ni acentos» como `utf8mb4_unicode_ci` del PHP, también en columnas que no son `ci_ai`.
- **Firma de la ruta (R12):** `lower(btrim(x) COLLATE "und-x-icu")` para que las minúsculas sean Unicode como `mb_strtolower` (con la colación `C`, `lower` solo cambia ASCII). La prueba usa «QUERÉTARO» contra una firma `querétaro`.
- **`despacho_id` (R12):** el `LEFT JOIN` del PHP, con la fecha `COALESCE((vt.salida_patio AT TIME ZONE 'America/Mexico_City')::date, v.fecha_inicio)`.
- **Detalle (R13):** las mismas fases con un solo id y `incluir_cancelados`; los tramos, todos los que están fuera de la papelera.
- **KPIs (R15):** el caso de uso llama al del resumen con `desde = hasta = hoy` y suma dos conteos (tramos en curso e incidencias por severidad) sobre la misma CTE.
- **Despachos (R16):** `lectores` con `array_agg(u.email ORDER BY u.email)` de `despacho_lectores` y `usuarios`. Para un rol cliente la consulta filtra además `u.id = <usuario>`, y RLS de `usuarios` ya solo deja ver la fila propia (doble barrera, pregunta 2).
- **Seguimiento (R17):** `LEFT JOIN despachos d ON d.id = s.despacho_id` y cliente `COALESCE(s.cliente_id, d.cliente_id)`, como el PHP. Las incidencias, en una consulta aparte por los ids de la página.
- **Origen-destino (R18):** para un rol cliente, el `EXISTS` del PHP (`despachos` con `unidades` por folio, económico y fecha) con los clientes del usuario.

### RLS e índices: migración `0005_lectura_viajes.sql` (R21, R24)

- Políticas: `DROP POLICY lectura_tracker_app` y `CREATE POLICY` de nuevo en `seguimiento_despacho` y `despacho_origen_destino`, con el `OR EXISTS (…)` de R21. La subconsulta a `despachos` (y a `unidades`) pasa por su propia RLS, así que la regla del cliente sigue en un solo lugar, como las tablas hijas de `0004`. En producción `despacho_origen_destino.cliente_id` siempre es NULL (`progress/explore_dump-bitacora-dev.md`): sin este cambio, un cliente no vería ningún registro.
- Índices: los 4 de las claves foráneas de `0003` con su nombre de producción, y `DROP INDEX idx_viaje_tramos_viaje_numero`. La prueba nueva de R24 consulta `pg_constraint` (`contype = 'f'`) contra `pg_index` y lista las claves sin índice. Si aparece alguna más, entra en la misma migración.
- Índices para R25: solo los que el `EXPLAIN (ANALYZE, BUFFERS)` sobre `tracker_volumen` pida, cada uno con su consulta y su plan en `db/migrations/README.md`. Candidatos que hay que medir, no decididos: un índice parcial de `viaje_tramos (viaje_id) WHERE eliminado_at IS NULL` y uno de `viaje_incidencias (tramo_id, fecha)`.
- `api/tests/esquema_paridad.rs` compara los índices con MariaDB: los 4 nuevos van a la lista de los que solo existen en producción (o a `INDICES_EXTRA`), y el redundante a la de quitados, con su motivo.

### Paridad (R22, R23)

- Archivo `api/tests/lectura_paridad.rs`. Lee `casos.json` y las fotografías con las ayudas que ya usa `legacy_fotografias.rs`, carga el escenario con `BaseMaria::en_fecha_ancla(maria::CON_ESCENARIO)` y lo importa una vez por prueba con `importar completo`.
- Usuarios: el vínculo con Clerk se crea en la base de prueba; las decisiones de rol con la misma función que `tracker-api accesos asignar`; los tokens con el firmador local de `tests/comun/clerk.rs` (sin Clerk real).
- El mapeo de parámetros y campos vive en el código de la prueba como una tabla por endpoint, y `docs/api-v2.md` lo copia. Las dos se revisan juntas.
- Empates: para cada endpoint, la prueba conoce las llaves de orden del PHP. Dentro de cada grupo con las mismas llaves, ordena la fotografía con el desempate por `id` de la ruta nueva antes de comparar. En el escenario hay empates en `listar` del Planificador (mismo `fecha_inicio` y `created_at`) y en origen-destino.
- Diferencias intencionales: la prueba aplica a la fotografía la corrección de R23 (quitar filas de la papelera, cambiar el cuerpo del 403…) y compara con eso. Así cada diferencia queda escrita como una transformación, no como un caso ignorado.
- Los KPI (R15) se comparan contra `obtener_viajes/GET/admin.json` y `lector-un-cliente.json` (fecha 2026-12-11 con resumen): `viajes` contra su `resumen`, y los dos conteos calculados por la prueba desde su `data`.

### Medición (R25)

- `api/examples/medir_lectura.rs`, como el `medir_importador` de `migracion-importador`: `cargo run --release --example medir_lectura -- --dia 2026-12-11 [--peticiones 200]`.
- Se niega a correr si `DATABASE_URL` no apunta a la base `tracker_volumen`. Prepara en esa base, sin repetir si ya existe, el vínculo y la decisión `admin` del admin del seed.
- Levanta el router en `127.0.0.1:0` dentro del mismo proceso, con un verificador que lee un JWKS local con llaves generadas al empezar (nunca se guardan). Firma un token con segundo factor por petición y mide con un cliente HTTP real sobre TCP (`hyper-util`), con el mismo método que `scripts/linea-base-php medir`: calentamiento, 200 secuenciales, p50 y p95 por rango más cercano. Imprime el bloque para `docs/stack.md` §6.3.
- Reusa las ayudas de `tests/comun/clerk.rs` con `#[path]`, y `rsa` como dependencia de desarrollo (ya lo es).

### OpenAPI y tipos (R26–R28)

- `utoipa` 6.0.0 en `api/Cargo.toml`, fijada como las demás, sin features que sirvan documentación (Swagger UI y similares). Cada DTO de respuesta deriva `ToSchema` en `routes/`, que es donde [[../../docs/architecture|architecture]] pone los DTO con serde y utoipa. Los casos devuelven sus structs y la ruta los convierte con `From`. Cada handler lleva `#[utoipa::path]` con sus parámetros y respuestas de error.
- `api/src/routes/openapi.rs` arma el documento (`ApiDoc`). `tracker-api openapi` (en `main.rs`, antes de leer el entorno) y `GET /api/v2/openapi.json` sirven la misma cadena: `serde_json::to_string_pretty` más un salto de línea.
- `web/src/lib/api/openapi.json` y `tipos.ts` se generan y se versionan. Van a `ignorePatterns` de `.oxfmtrc.json`: si el formateador los cambiara, las pruebas de R27, que comparan byte a byte, fallarían siempre.
- `web/package.json`: `openapi-fetch` 0.17.0 (dependencia) y `openapi-typescript` 7.13.0 (de desarrollo), con pnpm. Script `generar:api`: `cargo run --quiet --manifest-path ../api/Cargo.toml -- openapi > src/lib/api/openapi.json && openapi-typescript src/lib/api/openapi.json -o src/lib/api/tipos.ts`.
- La prueba de Vitest usa la API de openapi-typescript (`openapiTS` + `astToString`) sobre `openapi.json` y compara con `tipos.ts`. La de Rust (`api/tests/openapi.rs`) compara `ApiDoc` con `openapi.json`.
- `web/src/lib/api/cliente.ts`: `createClient<paths>()` con un middleware (`onRequest` pone el Bearer de `obtenerToken`; `onResponse` con 401 llama una vez a `alPerderLaSesion` y convierte el cuerpo de error en `ErrorDeApi`). `web/src/lib/auth/api.ts` conserva su interfaz pública sobre este cliente, y `sesion.ts` (`consultaDeSesion`) usa la ruta tipada de `auth/yo`.
- `GET /api/v2/openapi.json` pide sesión: no hace falta mostrar la forma de la API a quien no ha entrado. La web no lo pide: usa el archivo versionado.

### Seguridad: entradas, controles y riesgos (para `docs/security.md`)

- Entradas nuevas: los parámetros de URL de las 7 rutas de datos (R2) y el `{id}` del detalle. Todos con formato y límite; nada se concatena en SQL; `q` y `lector` van como parámetros, con `LIKE` escapado.
- Controles: sesión y rol efectivo (R1), filtro explícito de cliente y RLS (R19–R21), 404 sin oráculo (R13), errores sin texto de la base (R3), `no-store`, `limite` ≤ 500 y `pagina` ≤ 10 000 para acotar el trabajo por petición.
- Riesgos: ninguno nuevo que aceptar. Queda anotado (no es riesgo aceptado) que `q` sin rango de fechas recorre todos los viajes visibles del usuario; R25 no lo mide. Si en producción resulta lento, se agrega un índice de trigramas en otra feature.

### Supuestos

- (supuesto) El folio no es único: el Planificador solo impide repetirlo por cliente y unidad (`legacy/planificador/src/api/viajes.php:2565`), y no hay restricción en la base. De ahí la pregunta 1.
- (supuesto) Producción no tiene instantes del horario de verano anteriores al 2022-10-30. Si los hay, R4 los mostraría una hora después que el PHP: el importador los convirtió con `-06:00` fijo, y `America/Mexico_City` usaba `-05:00` en verano. Se revisa con los datos reales en `migracion-convivencia-lectura`.
- (supuesto) Las definiciones del `resumen` (R11) son las de `obtener_viajes.php`; la prueba de paridad lo confirma contra las fotografías.

### Variables de entorno nuevas

Ninguna. `medir_lectura` usa `DATABASE_URL`, que ya existe.

### Cambios a documentos y pruebas aprobados

- `docs/conventions.md`: errores `no_encontrado` y `datos_invalidos`; validación a mano en `routes/` en vez de `validator`.
- `docs/security.md`: filas de las rutas nuevas; la fila «Demás rutas…» sin `validator`.
- `docs/stack.md`: §5 (dependencias) y §6.3 (nota de R25). La tabla de §6.3 dice `GET /api/v2/viajes/{folio}`: pasa a `{id}` si se aprueba la pregunta 1.
- `docs/architecture.md`: la ruta web `_monitoreo/viajes.$folio.tsx` queda como está; la decide `pantalla-detalle-viaje`.
- `docs/verification.md`: preparación de usuarios y empates en la paridad.
- Pruebas: `api/tests/esquema_paridad.rs` (listas de índices) y, si comparan el texto de las políticas, las de `auth_rls.rs`. Cada cambio con su motivo en `progress/impl_migracion-lectura-viajes.md`.

### Para las features siguientes

- Las pantallas (6–10) usan `web/src/lib/api/cliente.ts` con los tipos generados; nada de `fetch` a mano.
- `pantalla-inicio`: los KPI salen de `GET /api/v2/kpis/hoy`; «en riesgo» y la comparación con la semana pasada quedan para ella o para el motor de reglas.
- `pantalla-detalle-viaje` y `pantalla-mis-viajes` deciden su URL (pregunta 1).
- Las features que escriben agregan sus políticas `WITH CHECK` y vuelven a usar la visibilidad y la regla de retraso de `db/viajes.rs`.
- `migracion-corte` retira los 7 endpoints PHP de la tabla «Rutas».

## Archivos afectados

- **domain:** `api/src/domain/viajes.rs` (estados, orden, filtros validados, regla del retraso documentada), `api/src/domain/paginacion.rs`, `api/src/domain/mod.rs`.
- **application (casos):** `api/src/casos/viajes/{listar_viajes,obtener_viaje}.rs`, `api/src/casos/unidades/listar_unidades.rs`, `api/src/casos/kpis/kpis_de_hoy.rs`, `api/src/casos/despachos/listar_despachos.rs`, `api/src/casos/seguimiento/listar_seguimiento.rs`, `api/src/casos/origen_destino/listar_origen_destino.rs` y sus `mod.rs`.
- **db:** `api/src/db/{viajes,unidades,despachos,seguimiento,origen_destino}.rs`, `api/src/db/sesion.rs` (transacción de lectura y zona horaria), `api/src/db/mod.rs`.
- **routes:** `api/src/routes/{viajes,unidades,kpis,despachos,seguimiento,origen_destino,parametros,openapi}.rs`, `api/src/routes/mod.rs` (rutas y `AppState.reloj`), `api/src/routes/auth.rs` y `salud.rs` (anotaciones de utoipa).
- **resto de la API:** `api/src/error.rs`, `api/src/main.rs` (`tracker-api openapi`, reloj), `api/Cargo.toml` y `Cargo.lock` (`utoipa`), `api/examples/medir_lectura.rs`.
- **migraciones:** `db/migrations/0005_lectura_viajes.sql`, `db/migrations/README.md`.
- **pruebas:** `api/tests/{lectura_comun,viajes_listado,viajes_detalle,unidades_lectura,kpis_hoy,despachos_lectura,lectura_aislamiento,lectura_paridad,esquema_indices,openapi}.rs`, `api/tests/comun/clerk.rs` (reloj en `estado`), `api/tests/esquema_paridad.rs`.
- **web:** `web/package.json`, `web/pnpm-lock.yaml`, `web/src/lib/api/{openapi.json,tipos.ts,cliente.ts,cliente.test.ts,tipos.test.ts}`, `web/src/lib/auth/{api.ts,sesion.ts}`, `.oxfmtrc.json` (los dos generados).
- **docs:** `docs/api-v2.md` (nuevo), `docs/security.md`, `docs/conventions.md`, `docs/stack.md`, `docs/verification.md`; `AGENTS.md` §9.4 lo edita el leader.

## Alternativas descartadas

- **Paginación por cursor (keyset):** los órdenes de R8 usan columnas calculadas (orden de salida, retraso, incidencias), que cambian con el reloj; un cursor estable sobre ellas es frágil. La web necesita «página N de M» para sus tablas, y el PHP pagina por desplazamiento, así que la paridad (`admin-pagina-2`) se traduce directo. `pagina` ≤ 10 000 acota el costo del `OFFSET`.
- **Detalle por folio:** el folio no es único (supuesto). Ver pregunta 1.
- **Conservar la envoltura del PHP** (`success`, `message`, `count`): duplica lo que dicen el estado HTTP y `AppError`, y son dos envolturas distintas (Bitácora y Planificador).
- **Copiar la corrección de −6 h de `created_at`:** es un parche de presentación que solo arregla las filas recientes. Esconde el dato malo en vez de mostrarlo.
- **Aceptar `ahora` en la URL:** permitiría que un cliente cambie los cálculos de retraso. El reloj inyectado da lo mismo en las pruebas.
- **El crate `validator`:** los parámetros de URL hay que leerlos a mano de todas formas para detectar repetidos y desconocidos; `validator` no aporta y suma dependencias.
- **`chrono`, `time` o `jiff` para las fechas:** PostgreSQL ya convierte con su base de zonas horarias, y así no entra un crate con su propia copia.
- **Una función SQL para la regla del retraso:** pide `EXECUTE` para `tracker_app` y cambia la prueba R14 de `migracion-auth-roles`; un fragmento SQL en `db/viajes.rs` la deja en un solo lugar sin eso.
- **Llenar `cliente_id` de seguimiento y origen-destino en el importador:** cambiaría los datos frente a MariaDB y rompería las sumas de verificación del importador. La política RLS de R21 reproduce la regla del PHP sin tocar los datos.
- **Despachos, seguimiento y origen-destino sin paginar, como el PHP:** con el volumen sintético son 219 461 despachos y 73 151 seguimientos en una sola respuesta.
- **Servir el OpenAPI sin sesión:** no lo necesita nadie fuera de la app; los tipos de la web salen del archivo versionado.

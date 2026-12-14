---
feature: "migracion-inventario-legacy"
status: approved     # draft | approved
tags: [harness, spec]
---

# Diseño — [[migracion-inventario-legacy]]

> Ver [[requirements]] para los requisitos que este diseño implementa y
> [[../../docs/architecture|architecture]] para las reglas de capas del proyecto.

## Decisiones técnicas

### Piezas

| Pieza | Qué es | Requisitos |
|---|---|---|
| `docs/api-legacy.md` | El inventario: archivos, índice, detalle por endpoint, integraciones | R1–R14 |
| `api/tests/legacy_inventario.rs` | Prueba estática del inventario contra el código de `legacy/` | R1–R14 |
| `api/tests/fixtures/paridad/escenario.sql` | Datos inventados que se suman al seed para que todo lo que se lee tenga datos | R15, R22, R24 |
| `api/tests/fixtures/paridad/casos.json` | Qué casos se graban de cada endpoint de lectura | R17 |
| `api/tests/fixtures/paridad/<app>/…/<caso>.json` | Las fotografías | R18–R22 |
| `api/tests/fixtures/paridad/no-endpoints.json` | Lo que responde HTTP a cada archivo que no es endpoint | R25 |
| `compose.fixtures.yml` | MariaDB con el reloj fijo y las dos apps PHP apuntando a él | R15 |
| `scripts/grabar-fixtures` y `scripts/grabar-fixtures.mjs` | El script que graba y verifica | R15, R16, R19, R20, R23, R25 |
| `api/tests/legacy_fotografias.rs` | Prueba estática de casos y fotografías, y del escenario importable | R17–R19, R21, R22, R24 |
| `api/tests/legacy_grabacion.rs` | Pruebas del script: guardas (en CI) y grabación de punta a punta (`#[ignore]`) | R15, R16, R20, R23, R25 |

No hay código de la aplicación: todo vive en `docs/`, `scripts/`, `compose.fixtures.yml` y `api/tests/`. Las capas de [[../../docs/architecture|architecture]] no cambian.

### Formato del inventario (R1–R14)

`docs/api-legacy.md` lleva estas secciones, en este orden. Las tablas se escriben en Markdown normal; oxfmt las alinea, y la prueba ignora el relleno de espacios y acepta `\|` dentro de una celda.

1. **Frontmatter**:

   ```yaml
   tags: [legacy, inventario]
   bitacora: e642ebd
   planificador: 9589aa6
   ```

   Los commits son informativos. La prueba compara huellas por archivo (R2), no commits.
2. **«Cómo leer este inventario»**: la leyenda de los vocabularios de esta sección y la nota sobre el rol `editor`.
3. **«Archivos»**: una fila por archivo PHP (R1–R3).

   | Archivo | sha256 | Clase | Endpoints o motivo |
   |---|---|---|---|
   | `bitacora/src/api/viajes.php` | 64 hex | `endpoint` | 9 |
   | `bitacora/src/informe/informe_auth.php` | … | `biblioteca` | incluida por `bitacora/src/despachos/obtener_viajes.php`, … |
   | `bitacora/config/security.php` | … | `sin-uso` | ningún archivo la incluye |
   | `bitacora/src/usuarios/crear_usuario_cliente.php` | … | `consola` | `PHP_SAPI !== 'cli'` → 404 |
   | `bitacora/src/migracion/migrar_historico.php` | … | `consola` | `bitacora/src/migracion/.htaccess` (`Require all denied`) |

   - El archivo se escribe relativo a `legacy/`.
   - Las bibliotecas que no son de legacy (`vendor/`) quedan fuera.
4. **«Literales que no son selectores»** (R4): `Archivo:línea | Literal | Motivo`. Va vacía si no hace falta.
5. **«Índice»**: una fila por endpoint (R5, R8, R10–R13).

   | ID | Métodos | Tipo | Sesión | Roles | Filtro por cliente | Marcas | Feature | Fotografías |
   |---|---|---|---|---|---|---|---|---|

6. **«Endpoints»**: una sección `### <ID>` por endpoint, en el mismo orden que el índice, con estos campos en lista (R6):
   - `**Entrada:**`
   - `**Lee:**`
   - `**Escribe:**`
   - `**Respuesta:**`
   - `**Ejemplo:**`
   - `**Efectos laterales:**`
   - `**Lo llama:**`
   - `**Notas:**` (opcional, salvo donde un requisito la pide)
7. **«Integraciones»** (R9): `Servicio | Host o variable | Desde (archivo:línea) | Para qué | Qué datos salen | Endpoints`.
8. **«Llamadas del frontend sin endpoint»**: llamadas de un `index.html` a un selector que el PHP no tiene. Por ejemplo, `action=eliminar_unidad` en `planificador/src/index.html`, que el enrutador de `api/viajes.php` responde con 404. Sirve para decidir retiros en `migracion-corte`. No tiene prueba.
9. **«Resumen de seguridad»**: los ID con `sin-sesion`, `escala-privilegios`, `diagnostico`, `regla-de-oro` y `cors-abierto`. Es lo que se copia en `docs/security.md`.

#### ID de un endpoint

```
ID        = MÉTODO " " APP ":" RUTA [ "?" CONSULTA ] [ "#" CUERPO ]
MÉTODO    = GET | POST | PUT | DELETE
APP       = bitacora | planificador
RUTA      = ruta del archivo desde la raíz de su repo (src/api/viajes.php, health.php)
CONSULTA  = selector de la URL: "action=<v>", "tipo=<v>" o los dos, en ese orden, unidos con "&"
CUERPO    = selector del cuerpo JSON: "accion=<v>", "action=<v>" o "tipo=<v>"
```

Ejemplos:

- `POST bitacora:src/api/viajes.php?action=agregar_incidencia`
- `PUT planificador:src/api/viajes.php?action=actualizar_tramo`
- `GET planificador:src/api/planificador.php?action=read&tipo=logistica`
- `POST planificador:src/api/planificador.php?action=write#tipo=usuarios`
- `POST bitacora:src/notificaciones/planificaciones.php#accion=marcar_leida`
- `GET bitacora:src/admin/clientes.php` y `POST bitacora:src/admin/clientes.php`

**Método del ID:**

- el que exige el código;
- si el código acepta cualquiera, el que usa el frontend;
- si ningún frontend lo llama, `GET`.

La columna **Métodos** dice lo que el código acepta de verdad, por ejemplo:

- `POST`;
- `cualquiera`;
- `PUT, o POST con ?_method=PUT` (en `planificador:src/api/viajes.php`).

#### Vocabularios cerrados (R5)

| Columna | Valores |
|---|---|
| Tipo | `lectura` (no cambia la base) · `lectura-con-escritura` (cambia la base aunque sirva para consultar, p. ej. el `GET` de notificaciones detecta y guarda) · `escritura` |
| Sesión | `requerida` (sin token, rechazo) · `opcional` (sin token responde, con otro alcance) · `ninguna` · `credenciales` (es un login: recibe correo y clave) |
| Roles | lista de `admin`, `editor` y `lector`, separados por comas: los roles legacy que pasan las comprobaciones de autorización del código, sin contar el filtro por cliente. Con Sesión `ninguna`, los tres. Con Sesión `credenciales`, los roles a los que el login les da token |
| Filtro por cliente | `usuario_clientes` (solo los clientes del usuario en `usuario_clientes`) · `por-usuario` (solo lo que creó el usuario) · `parcial` (filtra en unos casos y en otros no; Notas dice cuándo no) · `ninguno` (datos de clientes sin filtro) · `no-aplica` (datos sin cliente, como catálogos globales, o solo `admin`) |
| Marcas | `—`, o una o más de `⚠️ duplicada(<ID>)`, `⚠️ sin-filtro-cliente`, `⚠️ regla-de-oro`, `⚠️ sin-sesion`, `⚠️ cors-abierto`, `⚠️ diagnostico`, `⚠️ escala-privilegios`, separadas por espacios |
| Feature | un `name` de `feature_list.json`, o `retiro-propuesto` |
| Fotografías | lectura: el número de casos grabados (≥ 1), o `— servicio-externo` o `— pagina-html`. Escritura: `—` |

#### Notación de los campos de detalle (R6, R7, R12, R13)

- **Entrada:** un parámetro por línea con nombre, dónde va, tipo y si es obligatorio u opcional (con su valor por defecto). Por ejemplo: `` `tramo_id` (cuerpo JSON, entero, obligatorio) ``. Dónde va puede ser URL, cuerpo JSON, formulario, archivo o encabezado. Sin parámetros: `ninguna`.
- **Lee:** tablas separadas por comas, con columnas opcionales entre paréntesis: `viajes, viaje_tramos(salida_patio, estado)`. Sin lecturas: `ninguna`.
- **Escribe:** separado por comas:
  - `tabla.columna`: el `UPDATE` de esa columna. Un borrado lógico se escribe `viajes.eliminado_at`;
  - `+tabla(col1, col2, …)`: `INSERT`, `REPLACE` o upsert con esas columnas. Un upsert también lista con `tabla.columna` lo que su `ON DUPLICATE KEY UPDATE` cambia;
  - `-tabla`: `DELETE`;
  - cualquiera de las tres con `[rol, rol]` al final, si el código solo deja escribir esa columna o tabla a esos roles. Por ejemplo, `viaje_tramos.salida_patio_real[admin]` en `PUT planificador:src/api/viajes.php?action=actualizar_tramo`, que responde 403 si un no `admin` manda un real;
  - `ninguna`, si no escribe.

  R12 y R13 usan esta notación para saber quién puede escribir cada columna.
- **Respuesta:**
  - los estados posibles, cada uno con su condición. Por ejemplo, `200` listo, `401` sin token, `403` rol `lector`, `404` tramo no encontrado;
  - la envoltura: `{ok, …}`, `{success, message, …}`, filas como arreglos posicionales o HTML;
  - el orden de cada lista: el `ORDER BY`, o `sin orden`. Las features siguientes necesitan saber si el orden cuenta al comparar.
- **Ejemplo:**
  - lectura: la ruta de una de sus fotografías;
  - escritura: un bloque JSON armado desde el código, seguido de `(armado desde <archivo>:<línea>)`, con la línea del `json_ok`, `resp_ok` o `echo json_encode` que lo produce.
- **Efectos laterales:** `ninguno`, o una lista de:
  - `DDL: <sentencia> <tabla>` (p. ej. el `ALTER TABLE despachos` de `ensure_planificador_edit_columns`, o el `CREATE TABLE IF NOT EXISTS` de `import_ensure_tables`);
  - `servicio externo: <servicio>` (con su fila en «Integraciones»);
  - `Sentry`;
  - `correo`;
  - `archivo: <ruta>`.
- **Lo llama:** citas `<archivo>:<línea>` de los `index.html` de legacy que hacen la petición, o `ninguno`.
- **Citas** (R6): siempre `<archivo relativo a legacy/>:<línea>`, por ejemplo `bitacora/src/api/viajes.php:854`. La prueba comprueba que el archivo existe y tiene esa línea.

#### Las marcas en la práctica (R10–R13)

- **`duplicada`**:
  - Automática por nombre (R10). Con el código de hoy son las 6 del hallazgo 1 de `docs/PLAN.md`: `actualizar_tramo`, `completar_tramo`, `guardar_gps`, `agregar_incidencia`, `eliminar_incidencia` y `listar_solicitudes_edicion`.
  - `read` y `write` se repiten entre `planificador.php` y `test.php`, pero son del mismo repo: no cuentan.
  - A mano, con justificación en Notas, para una misma operación con distinto nombre, en el mismo repo o entre repos. Por ejemplo, cambiar el estado de un viaje en `cambiar_estado_viaje.php` y en `actualizar` del Planificador, si el implementer confirma que hacen lo mismo.
  - Aquí solo se marca. Las diferencias se deciden en `migracion-escritura-monitoreo` (`docs/PROMPTS.md`). Por ejemplo, la Bitácora deja a `editor` escribir los reales en `actualizar_tramo` y el Planificador no.
- **`regla-de-oro`** (R12):
  - La condición la evalúa la prueba desde Escribe y Roles. Nadie la pone a ojo.
  - Notas dice si la brecha solo es alcanzable con un token del Planificador (endpoints de la Bitácora que admiten `editor`; pregunta 1).
- **`sin-sesion`** (R13): sale de la columna Sesión. `health.php` y `sheets.php` la llevan aunque sean inofensivos; su Notas lo dice.
- **`cors-abierto`** (R13): la prueba lee el texto del archivo y de las bibliotecas que incluye directamente.
  - Una inclusión directa es `require`, `require_once`, `include` o `include_once` con `__DIR__ . '<ruta>'`, que se resuelve relativa al archivo.
  - El Planificador refleja el `Origin` si está en `ALLOWED_ORIGINS` (`RequestValidator::validateCORS`). Eso no es `*`: va en Notas.
- **`escala-privilegios`** (R13): con el código de hoy, al menos `POST planificador:src/api/planificador.php?action=write#tipo=usuarios` (pregunta 4 a).

### Cómo detecta la prueba lo que hay en legacy (R1–R4, R7, R9)

- **Archivos:** recorrido de `legacy/bitacora` y `legacy/planificador`, saltando `vendor/` y `.git/`, de todo lo que termina en `.php`. El sha256 se calcula sobre los bytes del archivo.
- **Selectores (R4):** expresiones regulares sobre el texto de cada archivo `endpoint`:
  - `\$(action|accion|tipo)\s*(===|!==|==|!=)\s*(['"])([a-z_]+)\3`;
  - los literales dentro de `in_array(\$(action|accion|tipo), [ … ]`, también si el arreglo ocupa varias líneas, como en `bitacora/src/api/viajes.php:819`;
  - los `case '<literal>':` de un archivo que tiene `switch (\$(action|accion|tipo))`.

  El literal se busca en los selectores (`CONSULTA` o `CUERPO`) de los ID de ese archivo.
- **Escrituras (R7):**
  - Se busca `\b(INSERT(\s+IGNORE)?\s+INTO|REPLACE\s+INTO|UPDATE|DELETE\s+FROM|ALTER\s+TABLE|CREATE\s+TABLE(\s+IF\s+NOT\s+EXISTS)?)\s+`?(\w+)` en los archivos `endpoint` y `biblioteca`.
  - Se descarta el `UPDATE` de `ON DUPLICATE KEY UPDATE`.
  - Solo cuentan los nombres que son tablas del esquema legacy. Una tabla nueva entraría con un cambio de archivo, que R2 ya detecta.
- **Esquema legacy (R6, R7):** una `BaseMaria` de `api/tests/comun/maria.rs` con `01_schema.sql` y `planificador.sql`, leída de `information_schema.COLUMNS`. Es el mismo origen que usan las pruebas del importador. Con eso, `legacy_inventario.rs` necesita `legacy-db` arriba, igual que el resto de `cargo test`.
- **Integraciones (R9):**
  - hosts de `https?://([a-z0-9.-]+)` en archivos `endpoint` y `biblioteca`, sin `localhost` ni `127.0.0.1`;
  - nombres de variable de `getenv("…")` y `getEnvVar('…')` con `URL`, `DSN`, `SHEET`, `SPREADSHEET`, `SCRIPT`, `WEBHOOK` o `MAKE`;
  - hosts `*.make.com` y `script.google.com` en `bitacora/src/index.html`, `planificador/src/index.html` y `planificador/index.html`.

  Con el código de hoy salen, al menos: Make (desde el frontend de la Bitácora), Google Apps Script (`GOOGLE_APPS_SCRIPT_URL`, `src/api/actualizar_fecha_sheets.php`), Google Sheets (`docs.google.com`, `src/importaciones/importar_viajes.php`, acción `sheet_descargar`) y Sentry (`SENTRY_DSN`).
- **Lector del inventario:** `api/tests/comun/inventario.rs`.
  - Parte el Markdown por encabezados `##` y `###`.
  - Lee las tablas por filas que empiezan con `|`.
  - Lee los campos de detalle por su etiqueta en negritas.
  - No necesita un crate de Markdown.

### Secretos y datos personales (R14, R22)

- El inventario cita líneas; no copia valores.
  - La URL del webhook de Make se escribe solo con su host (`hook.us2.make.com`).
  - La clave de API de Google que gitleaks encontró en la documentación de `legacy/bitacora` (pendiente en `STATUS.md`) no se copia.
- R14 busca en `docs/api-legacy.md`, `casos.json` y cada fotografía:
  - `\$2[aby]\$\d\d\$` y `\$argon2`;
  - JWT: `eyJ[\w-]+\.[\w-]+\.[\w-]+`;
  - el `JWT_SECRET` de `compose.linea-base.yml` y `compose.fixtures.yml`;
  - `hook\.[a-z0-9]+\.make\.com/\w`;
  - `AIza[\w-]{35}`.

  El mensaje de error da el archivo y la línea, no el valor.
- `escenario.sql` sí lleva hashes bcrypt: son de las contraseñas de desarrollo de sus usuarios, como el seed. R14 no lo revisa. R22 solo exige que sus correos sean de `.local` o `example.com`.
- Las fotografías salen solo del escenario (seed más datos inventados). El script no tiene forma de apuntar a otra base (R16): no hay opción ni variable que lo cambie.

### Escenario y fecha ancla (R15, R22, R24)

- **`escenario.sql`**:
  - Solo `INSERT` (y algún `UPDATE` de filas del seed), con valores literales inventados para el escenario.
  - Las fechas son relativas a `CURDATE()` y `NOW()`, como en el seed, así que salen fijas porque la carga usa la fecha ancla.
  - En la cabecera documenta los usuarios y sus contraseñas de desarrollo, como `02_seed.sql`.
- **Usuarios del escenario** (además de los 3 del seed):

  | Usuario | Rol | Clientes | Caso de `casos.json` |
  |---|---|---|---|
  | `admin@bitacora.local` (seed) | `admin` | todos | `admin` |
  | `lector.bajio@bitacora.local` | `lector` | 2 | `lector-un-cliente` |
  | `editor.bajio@bitacora.local` | `editor` | 2 | `editor-un-cliente`, un cliente del Planificador que captura |
  | `sin.clientes@bitacora.local` | `lector` | ninguno | `lector-sin-clientes` |
  | `inactivo@bitacora.local` | `lector`, `activo = 0` | 1 | `usuario-inactivo` (login) |

  El `lector` del seed tiene los clientes 1 y 2, así que no prueba el filtro; el `editor` del seed es «Editor Monitoreo». Los dos siguen en el escenario para casos adicionales.
- **Datos que suma, como mínimo**, para que R22 se cumpla. El implementer agrega lo que falte al ver fotografías con listas vacías.
  - viajes y tramos del cliente 2 en el día ancla y en días vecinos, para que los filtros por cliente y por fecha se noten;
  - un viaje y un tramo en la papelera (`eliminado_at`, `eliminado_motivo`);
  - solicitudes de edición de tramo en `pendiente`, `aplicada` y `rechazada`;
  - una reapertura (`viaje_reaperturas`);
  - incidencias de seguimiento (`seguimiento_incidencias`);
  - informes guardados de los dos clientes, uno creado por `lector.bajio`;
  - una plantilla de importación con un lote y sus errores;
  - `despacho_origen_destino`, contactos del directorio y operadores (uno inactivo);
  - `tramos_catalogo` de tipo `historial` y `manual`;
  - viajes creados por `editor.bajio` el día ancla, para que el `GET` de notificaciones detecte una planificación registrada.
- **Fecha ancla y reloj de MariaDB (R15):**
  - Al cargar, la sesión `root` hace `SET time_zone = '-06:00'` y `SET timestamp = 1797012000` (2026-12-11 12:00:00 -06:00), y luego carga los cuatro archivos.
  - Mientras graba, el MariaDB de fotografías arranca con `--init-connect="SET timestamp = 1797012000"`. MariaDB ejecuta `init_connect` en cada conexión de una cuenta sin `SUPER`, como la cuenta `bitacora` que usa el PHP. Así `NOW()`, `CURDATE()` y `CURRENT_TIMESTAMP` del PHP devuelven la fecha ancla, sin tocar el PHP ni sus imágenes.
  - `SET timestamp` congela el reloj de toda la sesión: cada consulta de una petición ve el mismo instante. Ningún PHP usa `SYSDATE()`.
  - El reloj de PHP (`time()`, `date()`) sigue siendo el real. En las lecturas solo lo usan el JWT y su `expires_at`, que R19 normaliza.
  - La prueba de R15 conecta con la cuenta `bitacora` y comprueba `NOW()`.
- **Importable (R24):**
  - `api/tests/comun/maria.rs` suma la constante `ESCENARIO` y una forma de cargar con la fecha ancla.
  - `legacy_fotografias.rs` corre `tracker_api::importador::correr` en modo completo desde esa base, como las pruebas del importador, y exige código 0.

### Servicios para grabar: `compose.fixtures.yml` (R15)

- Proyecto propio (`name: tracker-fixtures`), independiente de `compose.dev.yml`, para no tocar `legacy-db`. Ver «Alternativas descartadas».
- **`legacy-db-fixtures`**:
  - `mariadb:11.8.6`, la misma imagen de producción;
  - `TZ=America/Mexico_City`, `MARIADB_ROOT_PASSWORD=root`, cuenta `bitacora`;
  - datos en `tmpfs`, para que restaurar sea rápido y no quede nada al apagar;
  - `command: ["--init-connect=SET timestamp = 1797012000"]`;
  - sin puerto publicado: el script entra con `docker compose exec`.
- **`bitacora-fixtures`**:
  - la imagen `tracker-linea-base-bitacora:php-8.2.35` (`build: legacy/bitacora`, la misma de la línea base);
  - en `127.0.0.1:8083`;
  - variables: `DB_HOST=legacy-db-fixtures`, `DB_NAME=bitacora_fixtures`, `DB_USER`/`DB_PASS` de desarrollo, el `JWT_SECRET` de desarrollo de la línea base, `ENVIRONMENT=production`, `DEBUG=false`, `FORCE_HTTPS=false` y `SENTRY_DSN=""`;
  - sin `php.ini`, como corre hoy en Dokploy.
- **`planificador-fixtures`**:
  - la imagen `tracker-linea-base-planificador:php-8.2.35`, en `127.0.0.1:8084`;
  - las mismas variables;
  - con el `php.ini-production` que trae la imagen oficial, copiado al arrancar con `command` (`cp "$PHP_INI_DIR/php.ini-production" "$PHP_INI_DIR/php.ini" && exec apache2-foreground`), sin tocar su Dockerfile (pregunta 5).
- **`ENVIRONMENT=production`**: las dos apps se comportan como en producción.
  - Los errores no muestran detalles (`display_errors`).
  - El Planificador valida CORS y `Referer` (`RequestValidator`). El script no manda `Origin` ni `Referer`.
- **El mismo `JWT_SECRET` en las dos apps**: un token del login del Planificador sirve en la Bitácora. Así se obtiene el de `editor-un-cliente`, porque la Bitácora le niega el login a `editor` (`bitacora/src/usuarios/login.php:248`).
- **Sin variables de entorno nuevas** para la API, el importador ni el script: nada que agregar a `docs/conventions.md` ni a `.env.example`.

### El script (R15, R16, R19, R20, R23, R25)

- **`scripts/grabar-fixtures`** (bash, sin extensión, como los demás de `scripts/`; `feature_list.json` lo llamaba `grabar_fixtures.sh`). Valida las opciones y entrega todo a `scripts/grabar-fixtures.mjs`:

  ```
  scripts/grabar-fixtures [--solo <ID>] [--casos <archivo>] [--salida <carpeta>] [--verificar]
  scripts/grabar-fixtures normalizar        lee {respuesta, normalizar} por stdin; escribe la respuesta normalizada
  ```

  - `--solo` y `--casos` existen para las pruebas y para regrabar un endpoint.
  - `--salida` vale por defecto `api/tests/fixtures/paridad/`.
  - Ninguna opción elige servidor, puerto, base ni credenciales (R16). Una opción desconocida muestra el uso y sale con 1 antes de cualquier `docker`.
- **`scripts/grabar-fixtures.mjs`**:
  - Node ≥ 22 y solo módulos integrados: `fetch`, `node:fs`, `node:crypto` y `node:child_process`. Node ya está por `pnpm`.
  - Llama a `docker compose -f compose.fixtures.yml …` con `child_process` para levantar, restaurar, sacar `CHECKSUM TABLE` y apagar.
- **Flujo de una grabación:**
  1. `up -d --wait` de los tres servicios. Las imágenes se construyen si faltan, con los Dockerfile de `legacy/` sin cambios.
  2. Restaura la base: `DROP`/`CREATE DATABASE bitacora_fixtures`, `GRANT` a `bitacora`, `SET time_zone`, `SET timestamp`, y `SOURCE` de los cuatro archivos.
  3. Inicia sesión una vez por usuario: `bitacora/src/usuarios/login.php` para `admin`, `lector.bajio` y `sin.clientes`; `planificador/src/api/planificador.php?action=login` para `editor.bajio`. Los logins no escriben en la base.
  4. Por cada endpoint de `casos.json`, en orden:
     - `lectura`: `CHECKSUM TABLE` de todas las tablas, todos sus casos, `CHECKSUM TABLE` otra vez. Si algo cambió, falla con código 1 (R20).
     - `lectura-con-escritura`: por cada caso, restaura la base, graba y anota en `efectos` las tablas cuyo checksum cambió.
  5. Pide sin sesión cada archivo `biblioteca`, `sin-uso` y `consola` y escribe `no-endpoints.json` (R25). Las bibliotecas solo definen funciones y abren la conexión; los archivos `consola` no llegan a ejecutarse: los bloquea el `.htaccess` o responden 404.
  6. Formatea lo que escribió con `bash scripts/format` (oxfmt), para que `FORMAT_CMD` de `./init.sh` siga en verde.
  7. Apaga los servicios (`down`). El `tmpfs` se va con ellos.
- **`--verificar` (R23):**
  - Hace lo mismo con `--salida` en una carpeta temporal y compara contra lo versionado.
  - Compara valores JSON interpretados: el orden de las claves no cuenta; el orden de las listas sí, salvo las de `orden_libre`, que se comparan como multiconjuntos.
  - Así, el formateador y el orden de claves no dan falsos positivos.
- **Normalización (R19)**, en una función pura del `.mjs`. El subcomando `normalizar` la expone para probarla sin Docker.
  - **JWT**: todo texto `eyJ…\.…\.…` → `"<token>"`.
  - **Hora de PHP**:
    - las claves `expires_at`, `exp`, `iat` y `nbf` de las respuestas de login y sesión → `"<hora-php>"`;
    - otra clave calculada con `time()` o `date()` se declara en `casos.json`.
  - **BOM**: un BOM al inicio del cuerpo se quita antes de interpretar el JSON, y queda anotado como regla `bom`.
  - **Lo declarado en `casos.json`**: cada regla con su ruta JSON (`$.data[*].campo`) y su motivo.
  - No se normalizan ids ni fechas de la base: el escenario se restaura igual y el reloj de MariaDB está fijo.
- **Tiempo estimado:** unas 30 lecturas por unos 5 casos, más restaurar la base en las pocas lecturas con escritura. Cabe en unos minutos; por eso no hace falta restaurar antes de cada caso.

### Formatos de `casos.json` y de las fotografías (R17–R19)

`casos.json`:

```json
{
  "usuarios": {
    "admin": { "correo": "admin@bitacora.local", "login": "bitacora" },
    "lector-un-cliente": { "correo": "lector.bajio@bitacora.local", "login": "bitacora" },
    "editor-un-cliente": { "correo": "editor.bajio@bitacora.local", "login": "planificador" },
    "lector-sin-clientes": { "correo": "sin.clientes@bitacora.local", "login": "bitacora" }
  },
  "endpoints": [
    {
      "id": "GET bitacora:src/despachos/obtener_viajes.php",
      "tipo": "lectura",
      "casos": [
        { "caso": "admin", "usuario": "admin", "consulta": { "fecha_desde": "2026-12-11", "fecha_hasta": "2026-12-11", "limit": "50", "offset": "0" } },
        { "caso": "admin-pagina-2", "usuario": "admin", "consulta": { "limit": "2", "offset": "2" } },
        { "caso": "sin-sesion", "usuario": null, "consulta": {} }
      ]
    }
  ]
}
```

- Cada caso puede llevar `cuerpo`, `normalizar` (`[{ "ruta", "motivo" }]`) y `orden_libre` (`["$.data"]`).
- Las contraseñas de desarrollo no van aquí. Las tiene el script, como `scripts/linea-base-php` tiene la del admin del seed, y están documentadas en la cabecera de `escenario.sql`.
- La prueba exige que el `tipo` de cada endpoint coincida con la columna Tipo del índice. Así el script no tiene que leer el Markdown.
- Los casos de un login (Sesión `credenciales`) llevan el correo y la clave en `cuerpo` por referencia (`"credenciales": "admin"`), no en claro.

Una fotografía, en `api/tests/fixtures/paridad/<app>/<ruta sin .php>/<MÉTODO>[_<clave>-<valor>…]/<caso>.json`:

- `<clave>-<valor>` repite los selectores del ID; uno del cuerpo lleva el prefijo `cuerpo-`. Por ejemplo, `planificador/src/api/planificador/POST_action-write_cuerpo-tipo-usuarios/`.

```json
{
  "endpoint": "GET bitacora:src/despachos/obtener_viajes.php",
  "caso": "admin",
  "solicitud": { "metodo": "GET", "ruta": "/src/despachos/obtener_viajes.php", "consulta": {}, "cuerpo": null, "usuario": "admin" },
  "respuesta": { "estado": 200, "tipo_contenido": "application/json; charset=utf-8", "cors": "*", "cuerpo": {}, "cuerpo_texto": null },
  "normalizado": [{ "ruta": "$.token", "regla": "token" }],
  "orden_libre": [],
  "efectos": [],
  "huellas": {
    "escenario": { "01_schema.sql": "…", "02_seed.sql": "…", "planificador.sql": "…", "escenario.sql": "…" },
    "php": { "bitacora/src/despachos/obtener_viajes.php": "…", "bitacora/src/informe/informe_auth.php": "…" }
  }
}
```

- `cuerpo` es el JSON interpretado. Si la respuesta no es JSON, `cuerpo` es `null` y `cuerpo_texto` trae el texto.
- `cors` es el valor de `Access-Control-Allow-Origin`, o `null`.
- No se guardan otros encabezados ni la fecha de grabación: la fotografía sale idéntica al regrabar.

### Pruebas

- **Archivos.** Siguen `api/tests/<recurso>_<aspecto>.rs` de `docs/conventions.md`, y cada nombre de prueba empieza con su R-id:

  | Archivo | Requisitos | Corre en |
  |---|---|---|
  | `api/tests/legacy_inventario.rs` | R1–R14 | `cargo test` (necesita `legacy-db` de `compose.dev.yml`, como el resto) |
  | `api/tests/legacy_fotografias.rs` | R17–R19, R21, R22, R24 | `cargo test` |
  | `api/tests/legacy_grabacion.rs` | R16 y `normalizar` de R19 en CI. R15, R20, R23 y R25 con `#[ignore = "graba contra compose.fixtures.yml"]` | CI y manual |

- **Ayudas:**
  - `api/tests/comun/inventario.rs`: lector del Markdown;
  - `api/tests/comun/legacy.rs`: archivos, huellas, selectores, inclusiones y escrituras SQL;
  - `api/tests/comun/maria.rs`: `ESCENARIO` y la carga con la fecha ancla.
- **Guardas del script (R16):**
  - Como `api/tests/calidad.rs`, con un `docker` falso en el `PATH` que anota sus argumentos.
  - Una opción desconocida debe salir con 1 sin ninguna llamada.
  - Con `LEGACY_DATABASE_URL`, `LEGACY_ADMIN_DATABASE_URL` y `DB_HOST` definidas, las llamadas solo nombran `compose.fixtures.yml` y sus servicios.
- **Normalización (R19) en CI:** la prueba manda a `scripts/grabar-fixtures normalizar` un cuerpo con BOM, un JWT y `expires_at`, y revisa lo que sale. Además, `legacy_fotografias.rs` revisa que las fotografías de login y sesión llevan `"<token>"` y anotan cada reemplazo.
- **Lecturas que escriben (R20):** la prueba `#[ignore]` graba con `--casos` un `casos.json` de prueba que declara `lectura` el `GET` de notificaciones. Espera código 1 con las tablas de notificaciones nombradas.
- **Grabación de punta a punta:**
  - La corren el implementer al entregar y el reviewer al revisar: `cargo test --manifest-path api/Cargo.toml --test legacy_grabacion -- --ignored`. El resultado queda en `progress/impl_…` y `progress/review_…`.
  - El reviewer la corre otro día que el implementer, para que R23 pruebe también que nada depende del día de grabación.
  - No corre en el CI. Ver «Alternativas descartadas».
- **TDD en una feature de documentación:** el «rojo» de R1–R14 es la prueba contra un inventario vacío o incompleto. Se escribe la prueba de cada requisito antes de llenar la parte del inventario que la pone en verde.

### Cómo recorrer legacy (guía para el implementer)

- **En paralelo por grupos**, como pide `docs/PROMPTS.md`. Un subagente por grupo escribe su parte en `progress/inventario_<grupo>.md` y el implementer la integra en `docs/api-legacy.md`. Grupos:
  - Bitácora: `usuarios` + `auth` + raíz; `despachos`; `seguimiento` + `origen_destino`; `api/`; `admin`; `importaciones`; `informe` + `contactos`; `notificaciones`;
  - Planificador: `api/viajes.php` (dos mitades); `api/planificador.php` + `test.php` + `sheets.php`.
- **Feature de cada endpoint: propuesta inicial.** El implementer la ajusta endpoint por endpoint.

  | Grupo | Feature |
  |---|---|
  | `bitacora:health.php` | `migracion-preparacion` (ya existe `GET /api/v2/salud`) |
  | `bitacora:index.php` | `migracion-convivencia-lectura` (el binario sirve la web) |
  | login y sesión de las dos apps | `migracion-auth-roles` |
  | `despachos/obtener_viajes.php`, `obtener_despachos.php`, `seguimiento/obtener_seguimiento.php`, `origen_destino/obtener_origen_destino.php`; `listar`, `obtener` y `unidades` del Planificador | `migracion-lectura-viajes` |
  | `notificaciones/planificaciones.php` | `migracion-notificaciones` |
  | `seguimiento/guardar_seguimiento.php`, `actualizar_fecha_programada.php`, `despachos/cambiar_estado_viaje.php`, `reabrir_viaje.php`, `obtener_papelera.php`, `bitacora:src/api/viajes.php`; tramos reales, GPS, incidencias, solicitudes y papelera del Planificador | `migracion-escritura-monitoreo` |
  | `admin/*.php` | `migracion-administracion` |
  | crear, actualizar, duplicar y agregar tramo; conflictos; rutas; operadores; unidades; `planificador.php` `logistica`, `directorio_monitoreo`, `clientes` y `delete_contact`; `contactos/*.php` | `migracion-portal-cliente` |
  | `importaciones/importar_viajes.php`, `informe/*.php` | `migracion-importar-informes` |
  | `api/actualizar_fecha_sheets.php` | `migracion-corte` (decisión sobre Google Sheets) |
  | `planificador:src/api/test.php`, `sheets.php`; `planificador.php?action=write#tipo=usuarios` | `retiro-propuesto` |

- **Ya visto al preparar la spec**, a confirmar en el inventario:
  - El enrutador de `planificador:src/api/viajes.php` acepta `POST` con `?_method=PUT|DELETE`.
  - `planificador.php` usa `action=write` si falta, y `tipo=logistica` en `read` si falta.
  - `importar_viajes.php` toma `action` de la URL o del cuerpo.
  - `bitacora:src/api/viajes.php` solo acepta `POST` e ignora el `_method` que manda su frontend.
  - `bitacora` `login.php` y `session.php` responden 403 a `editor`: sus Roles son `admin, lector`.
  - `planificador.php` (`read`): `allowed_cliente_ids` queda vacío para un no `admin` sin clientes, y entonces no filtra. Su filtro es `parcial`, con `sin-filtro-cliente`.
  - `obtener_informes.php` y `obtener_informe_detalle.php`: Sesión `opcional`; sin token, no filtran.
  - DDL al vuelo:
    - `ensure_planificador_edit_columns` (`ALTER TABLE despachos`, en `planificador.php` con `tipo=logistica`, en `read` y en `write`, y en varias acciones de `api/viajes.php`);
    - `import_ensure_tables` (`CREATE TABLE IF NOT EXISTS`, en cada acción de importación).

    Con `planificador.sql` en el escenario, el `ALTER` no se ejecuta; igual se anota como efecto lateral.
  - `GET bitacora:src/notificaciones/planificaciones.php` detecta planificaciones y las guarda: es `lectura-con-escritura`.
  - `POST …importar_viajes.php?action=preview` guarda el lote y sus errores: no es `lectura`.
  - `planificador:src/api/viajes.php` empieza con un BOM (pregunta 5).
  - `bitacora/config/security.php` no lo incluye nadie: `sin-uso`.

### Para las features siguientes

- **`migracion-lectura-viajes`** y las demás que portan lecturas:
  1. Cargan el escenario con la fecha ancla en una `BaseMaria` e importan con `importar completo` (R24).
  2. Llaman a la ruta de Rust con el mismo usuario.
  3. Aplican a la respuesta de Rust el mapeo de `docs/api-v2.md` y las mismas normalizaciones.
  4. Comparan con la fotografía, respetando `orden_libre`.

  Lo que dependa de «ahora» en Rust se prueba con el reloj fijo en la fecha ancla: el trait de reloj de `docs/architecture.md`.
- **`migracion-auth-roles`**:
  - las fotografías de login y sesión;
  - los casos por rol;
  - la nota sobre `editor`;
  - los endpoints con `escala-privilegios`, que no se portan tal cual.
- **`migracion-escritura-monitoreo`**:
  - la lista de `duplicada` y de `regla-de-oro` (cada una pide su prueba de 403 en Rust);
  - las fotografías de escrituras, con el mismo script y escenario (casos con `"tipo": "escritura"`, y el antes y después de las tablas en `efectos`), si el humano lo decide así (pregunta 3).
- **`migracion-corte`**:
  - el índice es la lista de verificación de «cada endpoint tiene equivalente o retiro aprobado»;
  - «Integraciones» es la base de la decisión sobre Google Sheets y Make.
- **`migracion-limpieza`**: al quitar `legacy/`, las pruebas que leen sus archivos (R1–R4, R7, R9, las huellas PHP de R18) ya no pueden correr. Se retiran o se congelan con el inventario como documento histórico; las fotografías se quedan como regresión (`docs/stack.md` §6.6).

### Dependencias

- **`sha2` (=0.11.3) y `regex-automata` (=0.4.19)**, como `[dev-dependencies]` de `api/`:
  - ya están en `Cargo.lock` (por `sqlx-postgres` y `tracing-subscriber`), así que no agregan crates;
  - `regex-automata` se usa con su API `meta::Regex`.
- `serde_json` ya es dependencia.
- El script usa Node sin paquetes. No cambia `pnpm-lock.yaml`.
- Las imágenes PHP son las de la línea base. MariaDB es `mariadb:11.8.6`, ya fijada en `compose.dev.yml`.

## Archivos afectados

Ninguno toca `domain`, `application` ni `infrastructure` de la API: son documentación, herramientas de desarrollo y pruebas.

- **Nuevos:**
  - `docs/api-legacy.md`: el inventario;
  - `api/tests/legacy_inventario.rs`, `api/tests/legacy_fotografias.rs` y `api/tests/legacy_grabacion.rs`;
  - `api/tests/comun/inventario.rs` y `api/tests/comun/legacy.rs`;
  - `api/tests/fixtures/paridad/`: `escenario.sql`, `casos.json`, `no-endpoints.json` y las fotografías;
  - `compose.fixtures.yml`;
  - `scripts/grabar-fixtures` y `scripts/grabar-fixtures.mjs`.
- **Cambian:**
  - `api/tests/comun/maria.rs` (`ESCENARIO`, carga con la fecha ancla) y `api/tests/comun/mod.rs`;
  - `api/Cargo.toml` (dev-dependencies) y `api/Cargo.lock` (solo la lista de dependencias directas).
- **Documentación:** `docs/security.md`, `docs/verification.md`, `AGENTS.md` (§2 y §9.4), `docs/stack.md` §5 y `docs/PLAN.md` §4.
- **`.gitleaks.toml`**, solo si gitleaks marca el `JWT_SECRET` de desarrollo de `compose.fixtures.yml`, que es el mismo de `compose.linea-base.yml`. Se permite con la ruta y el patrón exactos.

## Alternativas descartadas

- **Inventario en JSON o YAML con el Markdown generado:**
  - serían dos archivos y un generador;
  - la tabla de Markdown se lee igual de bien en una prueba;
  - y es lo que leen las personas y Obsidian.
- **Detectar endpoints solo con expresiones regulares, sin huellas:** no ve un cambio dentro de una acción que ya existía (un parámetro, una columna o un permiso). Con el sha256 por archivo, cualquier cambio obliga a revisar.
- **Comparar el commit del submódulo en vez de huellas por archivo:** cualquier commit, aunque solo toque documentación, obligaría a revisar todo el inventario. La huella señala el archivo.
- **Grabar contra `legacy-db` de `compose.dev.yml`:**
  - `init_connect` es global del servidor y congelaría el reloj de las pruebas del importador que corren a la vez;
  - las lecturas que escriben ensuciarían la base `bitacora` que esperan `entorno_dev` y `esquema_paridad`.
- **Normalizar todo lo que depende de la hora en vez de fijar el reloj de MariaDB:**
  - se perdería la paridad justo en «hoy»: el resumen de `admin/resumen.php`, el día del listado y la detección de notificaciones;
  - habría que adivinar qué campos dependen de la hora.
- **libfaketime:** hay que instalarlo en las imágenes (cambiar los Dockerfile de `legacy/`) o inyectarlo con `LD_PRELOAD`, y no cubre MariaDB.
- **Grabador en Rust:** la API no tiene cliente HTTP, y agregarlo (reqwest o el cliente de hyper) trae varios crates para una herramienta de desarrollo.
- **Grabador en PHP:** no es el stack.
- **Grabador en bash con curl y jq:** la máquina de desarrollo no tiene `curl` (`progress/impl_migracion-importador.md`), y `jq` no es una herramienta obligatoria. Node ya lo exige `pnpm`.
- **Grabar en el CI:**
  - cada PR construiría las dos imágenes PHP (con `composer install` por red) y grabaría unos 150 casos;
  - las fotografías van versionadas, y las pruebas estáticas (formato, huellas, consistencia y secretos) sí corren siempre;
  - regrabar es manual, como la línea base.
- **El crate `regex`:** agrega un crate; `regex-automata` ya está.
- **Una sola fotografía por endpoint (`admin`):** no probaría roles, sesión ni filtros por cliente, que son lo que el inventario afirma.
- **Restaurar la base antes de cada caso:** costaría unos 2 s por cada uno de unos 150 casos. Comparar checksums da la misma garantía y solo restaura en las lecturas que escriben.
- **Fotografías con datos de producción:** sacarían datos personales; el escenario inventado cubre lo mismo.

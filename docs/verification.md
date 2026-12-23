# Verification — Cómo demostrar que una feature funciona

> El implementer entrega una feature verificada. El reviewer comprueba por su
> cuenta la misma versión antes de aprobarla.

---

## Qué ejecutar en cada momento

| Momento | Responsable | Verificación |
|---|---|---|
| Arranque de sesión | Leader | `./init.sh --harness-only` comprueba el entorno, las specs, la trazabilidad y el conteo de features. |
| Rojo, verde y refactor | Implementer | Ejecuta los tests del requisito y de los módulos afectados. |
| Entrega de la feature integrada | Implementer | Ejecuta una vez `./init.sh` sin argumentos. En el reporte registra el resultado del build y la suite de esa ejecución. |
| Revisión | Reviewer | Ejecuta personalmente `./init.sh` sin argumentos y registra su propio resultado antes de aprobar. |
| Cierre administrativo | Leader | Tras actualizar `feature_list.json` y `STATUS.md`, ejecuta `./init.sh --harness-only`. |

Configura en `init.config.sh` el build y la suite completa del proyecto. El
init completo mide instalación, build y tests por separado. Si faltan
dependencias para empezar el ciclo TDD, instálalas con el comando del proyecto.

Por ejemplo, con Jest puedes ejecutar `pnpm exec jest --runTestsByPath <archivo>`
desde el paquete de Nest o el de Expo. Si cambia el contrato de un endpoint,
incluye tanto las pruebas del servidor como las del cliente que lo consume.
Si hay cambios de código, tests o configuración después de la revisión,
verifica y revisa de nuevo la versión que se va a entregar.

---

## Disciplina TDD

Esta es la regla central de verificación de este harness, no una sugerencia:

1. **El implementer escribe el test ANTES que el código.** Por cada requisito
   `R<n>` de `specs/<feature>/requirements.md`: primero un test que falla
   (rojo), después la implementación mínima que lo pasa (verde), después
   refactor manteniendo los tests en verde. Esto es exactamente el checklist
   de `specs/<feature>/tasks.md`.
2. **Cada test nombra su requisito.** Convención: `describe('R1: ...', ...)`
   o el equivalente idiomático del framework de test de `Rust (Axum + SQLx) + React (Vite + TanStack) + PostgreSQL`
   (documentado en `docs/conventions.md`).
3. **El reviewer verifica en el diff/historia** que los tests existen y
   nombran los R-ids correctos — no le basta con que "algo" tenga cobertura.
   Si una feature no tiene tests que nombren sus requisitos, el reviewer
   **rechaza**, sin excepción.
4. **`specs/<feature>/traceability.md` se actualiza en cada commit**, nunca
   al final: cada fila pasa de "pendiente" a `test::nombre` + `hash commit`
   tan pronto ese requisito queda verde.

---

## Verificaciones propias de este proyecto

Además de los tests de cada requisito, toda feature que toque la API cumple
las que le apliquen:

| Verificación | Cuándo | Cómo |
|---|---|---|
| **Paridad con PHP** | toda feature `migracion-*` que porte un endpoint | la respuesta de Rust sobre el escenario importado es igual a la fotografía del PHP, con el mapeo de campos de `docs/api-v2.md` (ver «Paridad con PHP», abajo) |
| **Aislamiento por cliente** | toda ruta que un rol cliente puede llamar | un `cliente_*` con el cliente A no ve, no cuenta y no escribe nada del cliente B (404), con filtro en la consulta **y** con RLS (la prueba desactiva el filtro y comprueba que RLS lo detiene) |
| **Regla de oro** | toda ruta que escribe tramos | un rol cliente que manda una columna real, GPS, `operador_monitoreo` o una incidencia recibe 403 y la base no cambia |
| **Bitácora de eventos** | toda escritura | el evento existe con usuario, acción, antes y después |
| **Paridad (regresión)** | desde `migracion-limpieza` en adelante | las fotografías JSON congeladas contra PostgreSQL, sembrado directo con `escenario_postgres.sql`; conteos por tabla y por rol |
| **Pantallas** | toda feature con interfaz | capturas con Playwright a 1440 y 390 px comparadas con `docs/referencia/`; estados de `docs/visual-direction.md` §6; contraste AA y teclado |
| **Despliegue** | cada despliegue | la imagen de producción se verifica con `scripts/ensayo-imagen` (incluye `scripts/prueba-imagen`) y la salud de `GET /api/v2/salud` tras desplegar |

### Features en paralelo

`sqlx::test` nombra cada base temporal con un hash de la ruta de la prueba, no con `DATABASE_URL`. Dos worktrees que corren `cargo test` contra el mismo servidor usan los mismos nombres y se borran las bases entre sí. Por eso cada worktree tiene su propio PostgreSQL, no solo su propia base.

Lo mismo pasa con dos corridas dentro de un worktree (un revisor, o alguien que rompe código en una copia): darle otra base a cada quien no basta. Para correr la misma suite a la vez hace falta otro contenedor; en uno compartido, cada quien corre archivos de prueba distintos. El choque no siempre se nota al conectar: si la otra corrida recrea la base a media prueba y todavía no siembra usuarios, la API responde 403 o 500 donde se esperaba otra cosa (visto en `mapa-en-vivo`, 2026-12-17). No se arregla con reintentos ni subiendo tiempos.

```bash
docker run -d --init --name tracker-pruebas-<id> \
  -e POSTGRES_USER=tracker -e POSTGRES_PASSWORD=tracker -e POSTGRES_DB=tracker \
  -p 127.0.0.1:<puerto>:5432 -v "<worktree>/db/migrations:/migraciones:ro" \
  tracker-db-dev:18-3.7 postgres -c fsync=off -c synchronous_commit=off
docker exec tracker-pruebas-<id> aplicar-migraciones
DATABASE_URL=postgres://tracker:tracker@localhost:<puerto>/tracker ./init.sh
```

- El puerto es 5434 o mayor; 5433 es el de `compose.dev.yml`. Con `fsync=off` las pruebas escriben más rápido: solo sirve para bases desechables.
- `--init` hace falta porque, sin él, PostgreSQL es el proceso 1 del contenedor: si un `docker exec` queda huérfano y muere por una señal, lo toma como una caída propia y reinicia el servidor con todas las pruebas en curso. En el registro sale como `untracked child process … terminated by signal 13: Broken pipe`.
- No cortes la salida de `docker exec … psql` con `| head`, que provoca justo eso. Guárdala en un archivo y lee de ahí, o conéctate desde fuera al puerto.
- Al unir a `main` una migración nueva, `tracker-db-1` queda como `unhealthy` y `entorno_dev` falla en todos los worktrees hasta aplicarla: `docker exec tracker-db-1 aplicar-migraciones`.
- Crear o borrar contenedores cambia la red del equipo y puede cortar una corrida de Playwright (`ERR_NETWORK_CHANGED`). Hazlo cuando no haya ninguna.
- Al cerrar la feature, borra su contenedor: `docker rm -f -v tracker-pruebas-<id>`.

### Paridad con PHP

Las respuestas del PHP a sus lecturas están grabadas como fotografías en
`api/tests/fixtures/paridad/`, una por caso de `casos.json`
(`migracion-inventario-legacy`; el inventario de endpoints es
[[api-legacy]]). Una feature que porta una lectura:

1. Carga el escenario con la fecha ancla en una `BaseMaria`
   (`BaseMaria::en_fecha_ancla(maria::CON_ESCENARIO)`, de
   `api/tests/comun/maria.rs`) y lo importa con `importar completo`, como hace
   `api/tests/legacy_fotografias.rs::r24_el_escenario_con_la_fecha_ancla_se_importa_completo`.
2. Llama a su ruta de Rust con el mismo usuario y los mismos parámetros que el
   caso.
3. Aplica a la respuesta de Rust el mapeo de `docs/api-v2.md` y las mismas
   normalizaciones: `<token>`, `<hora-php>` y lo que el caso declara.
4. Compara con la fotografía. Cuentan los valores JSON y no el orden de las
   claves. El orden de las listas cuenta, salvo en las de `orden_libre`, que se
   comparan como multiconjuntos.

- Lo que en Rust dependa de «ahora» se prueba con el reloj fijo en la fecha
  ancla: 2026-12-11 12:00 en `-06:00` (`maria::FECHA_ANCLA`).
- Las fotografías copian el PHP con sus fallas. Lo que el inventario marca
  (`sin-filtro-cliente`, `regla-de-oro`, `sin-sesion`, `escala-privilegios`) no
  se porta tal cual: la prueba de ese caso espera la respuesta corregida, y la
  feature lo anota en su spec.
- Las escrituras de monitoreo usan los casos de `casos.json` y la misma
  base sintética restaurada para cada caso. Se guardan en
  `api/tests/fixtures/escrituras/` con el estado anterior y posterior.
  Para repetir la comparación usa `bash scripts/grabar-fixtures --escrituras --verificar`.
  Las pruebas de `api/tests/monitoreo_escrituras_php.rs` contrastan los efectos
  con la API nueva. Las diferencias intencionales se explican en [API v2](api-v2.md).

**Ensayo local de monitoreo (13).** Con la instancia sintética de
[Monitoreo local](../README.md) en 5175, ejecuta en orden desde la raíz

```bash
for caso in monitoreo incidencias solicitudes papelera; do
  pnpm --dir web exec node "local/verificar-$caso.mjs" || break
done
```

Estos recorridos escriben en la copia temporal. Incluyen la recarga de nota y
GPS, el ciclo de una incidencia, la solicitud del editor aplicada por
administración y la restauración de un tramo. Usa una copia recién iniciada
para que una solicitud anterior sin resolver no se confunda con la del ensayo.

**Lectura de viajes (5).** `api/tests/comun/lectura.rs::escenario` importa las
fotografías en una base por prueba y vincula los usuarios al JWKS simulado.
El 1 es admin y el 2 monitorista, ambos con segundo factor. El 3 lee Norte y
Bajío, el 4 solo Bajío y el 5 lo edita. El 6 carece de clientes. El 8 se
añade para comprobar el aislamiento desde Norte. El comparador de
`api/tests/lectura_paridad.rs` coteja 52 casos y verifica las claves de las
incidencias de cliente antes de normalizar. Solo reordena grupos contiguos
empatados según el PHP. El criterio por recurso y las diferencias intencionales
están en [API v2](api-v2.md#verificación-de-la-paridad).

**Regrabar.** Necesita Docker y no corre en el CI:

```bash
bash scripts/grabar-fixtures                  # regraba todo contra compose.fixtures.yml
bash scripts/grabar-fixtures --solo '<ID>'    # solo un endpoint del inventario
bash scripts/grabar-fixtures --verificar      # regraba aparte y compara: 0 si todo es igual
cd api && cargo test --test legacy_grabacion -- --ignored   # R15, R20, R23 y R25
```

Ejecuta la grabación de PHP por separado de la suite normal y de Playwright.
R16 sustituye Docker por un doble y comprueba que el PHP queda inaccesible.
Si ya hay una grabación escuchando en 8083 y 8084, el doble puede recibir
una respuesta del PHP real de la prueba. Además, al crear o retirar la red
de Docker, Chromium puede interrumpir la descarga de módulos locales con
`ERR_NETWORK_CHANGED`. Espera al cierre de los contenedores de
`compose.fixtures.yml` antes de repetir esos casos.

Si cambia un PHP de `legacy/` o el escenario,
`cargo test --test legacy_fotografias` nombra las fotografías con huellas viejas
(R18). Entonces se regraba, se revisa el diff y, si la respuesta cambió, se
corrige el inventario.

## Ensayo de convivencia (retirado)

El ensayo de convivencia y su verificación externa se retiraron en
`migracion-limpieza`: ya no hay sincronización que ensayar. La paridad se
comprueba sembrando `api/tests/fixtures/paridad/escenario_postgres.sql`
directo en PostgreSQL (ver «Paridad con PHP», arriba). La imagen de producción
se ensaya con `scripts/ensayo-imagen` (ver [despliegue](despliegue.md),
«Construir y ensayar la imagen»).

### Lectura con usuarios locales

Con 5174 y 8181 libres, ejecuta `bash scripts/prueba-tracker-local` para verificar el emisor, los dos perfiles en Chromium a 1440 y 390 px, el rechazo de un segundo arranque, la retirada y la reactivación. Crea y retira solo proyectos Docker efímeros. Si ya está abierta la aplicación, ejecuta `pnpm --dir web exec node local/verificar.mjs` para recorrer ambas sesiones sin reiniciar. El [control previo al lanzamiento](../progress/produccion-pendiente.md) requiere su propia evidencia.

## Verificación por feature

### Feature 1 — migracion-preparacion

```bash
docker compose -f compose.dev.yml up -d --wait db
cd api && cargo run &                                  # API en :8080
curl -s localhost:8080/api/v2/salud                    # {"estado":"ok", …}
./init.sh                                              # build, tests, lint, formato en verde
```

---

## Notas para el implementer

- No declares done solo porque el build pasa. Prueba los casos edge (errores,
  permisos, condiciones límite).
- Los scripts de verificación manual (curl, CLI, etc.) no sustituyen a los
  tests automáticos exigidos por la disciplina TDD.
- Si alguna verificación falla, documenta por qué en `progress/impl_<feature>.md`
  antes de reportar al leader.

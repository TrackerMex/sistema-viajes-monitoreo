# Informe de medición: índices de la Bitácora general (0013, R14)

Medición ejecutada el 2026-12-16 en la base desechable `tracker_medicion_24`
del contenedor `tracker-db-1`, creada solo para esta medición y borrada al
terminar (verificado: `tracker`, `tracker_dev_14` y `tracker_dev_24` siguen
existiendo; ninguna otra base se tocó).

## Entorno y procedimiento

- PostgreSQL **18.7** (`PostgreSQL 18.7 (Debian 18.7-1.pgdg13+5) on
  x86_64-pc-linux-gnu, compiled by gcc (Debian 14.2.0-19) 64-bit`), el del
  contenedor `tracker-db-1` (puerto publicado 5433).
- En el equipo no hay `psql` ni `sqlx` en el host, así que todo corrió dentro
  del contenedor, que sí trae ambos. Las migraciones aplicadas son las de este
  worktree (copiadas a `/tmp/migraciones-24` dentro del contenedor, porque el
  volumen `/migraciones` del contenedor es el del repo principal y no trae la
  0013): `sqlx migrate run --source /tmp/migraciones-24 --database-url
  postgres://tracker:tracker@127.0.0.1:5432/tracker_medicion_24`. Se aplicaron
  la 0001–0011 y la 0013.
- Datos, solo sintéticos: 251 clientes (`Cliente 1`…`Cliente 251`), 97 usuarios
  (`sintetico<n>@medicion.local`) y el usuario 1 con decisión de rol `admin`
  vigente (para que `tracker_es_monitoreo()` sea verdadero en la sesión
  medida). `bitacora_eventos` no tiene llaves foráneas (migración 0007): los
  clientes y usuarios se agregaron porque la app los une (`clientes` en
  `pagina_global` y en la faceta de clientes) y porque RLS necesita el usuario.
  Eventos: 100 000 con la generación del README — actor `n % 97 + 1` (97
  actores), cliente `n % 251 + 1` (251 clientes), acción `'accion_' || (n % 23)`
  (23 acciones), folio `México-<n>` salvo uno de cada cuatro (`n % 4 = 0`):
  25 000 sin folio y 75 000 con folio; `despues` con un JSON de 300 caracteres.
  Conteos verificados tras la carga: 100 000 eventos, 251 clientes en eventos,
  97 actores, 23 acciones, 25 000 sin folio. Se terminó con `ANALYZE` de
  `bitacora_eventos`, `clientes` y `usuarios`, **sin `VACUUM`**, como pide el
  encargo. Consecuencia: el mapa de visibilidad queda sin marcar y los
  `Index Only Scan` reportan `Heap Fetches` por fila devuelta; hay una corrida
  suplementaria tras `VACUUM ANALYZE` (§5) para separar ese artefacto de los
  problemas reales.
- Cada consulta se ejecutó dos veces seguidas con
  `EXPLAIN (ANALYZE, BUFFERS)`: la primera es calentamiento y la medida es la
  segunda. Todos los bloques son `shared hit` (sin lecturas de disco) salvo que
  se indique lo contrario. Los tiempos citados son el `Execution Time` de esa
  segunda ejecución.
- Consultas de la app (§3): el texto es el que genera
  `api/src/db/eventos.rs` con los valores ya ligados como literales, corrido en
  la transacción que usa `transaccion_de_lectura` (`api/src/db/sesion.rs`):
  `BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY`, `SET LOCAL ROLE
  tracker_app`, `tracker.usuario_id = '1'` y `TimeZone = America/Mexico_City`
  (usuario 1 = admin efectivo, verificado: `tracker_es_monitoreo() = true` y
  `count(*)` sobre `bitacora_eventos` = 100 000 bajo ese rol).
- Los cinco índices de la 0013, recreados para la corrida suplementaria, miden
  en esta base: instante 3104 kB, cliente 3984 kB, actor 3984 kB, acción
  4872 kB, folio 3648 kB.

## 1. Las cinco consultas del README, con y sin los índices de la 0013

La tabla va también en `db/migrations/README.md` (sección 0013). «Sin índice»
es tras `DROP INDEX` de los cinco de la 0013, con la tabla y las estadísticas
intactas; quedan los índices preexistentes de la 0007 (`viaje`, `operacion` y
la clave primaria).

| Consulta | Con índice: elegido / Sort / descartadas / bloques / tiempo | Sin índice: elegido / Sort / descartadas / bloques / tiempo |
| --- | --- | --- |
| Fecha `instante >= DATE '2026-12-10' AND instante < DATE '2026-12-11'` | `idx_bitacora_eventos_instante` / no / 0 / 5 / 0.032 ms | `Bitmap Index Scan` en `idx_bitacora_eventos_viaje` (skip scan por `instante`) + `Bitmap Heap Scan` / **sí**, top-N heapsort / 0 / 98 / 0.310 ms |
| `cliente_id = 17` | `idx_bitacora_eventos_cliente` / no / 0 / 54 / 0.029 ms | Secuencial / **sí**, top-N / 99 601 / 5 883 / 12.834 ms |
| `actor_id = 31` | `idx_bitacora_eventos_actor` / no / 0 / 54 / 0.027 ms | Secuencial / **sí**, top-N / 98 969 / 5 883 / 9.717 ms |
| `accion = 'accion_7'` | `idx_bitacora_eventos_accion` / no / 0 / 53 / 0.028 ms | Secuencial / **sí**, top-N / 95 652 / 5 883 / 11.810 ms |
| `folio LIKE '%mexico-12%'` (`ci_ai`, con folio) | `idx_bitacora_eventos_folio` / no / 893 / 82 / 1.562 ms | Secuencial / **sí**, top-N / 99 168 / 5 883 / 122.856 ms |

Lectura: con índice, ninguna de las cinco ordena; la de fecha ni siquiera
necesita el índice nuevo para evitar el recorrido completo (el de viaje saltó
por la segunda columna), pero sí para evitar el `Sort`. La de folio es la única
que revisa candidatos en serio con índice (893 descartadas y 943 `Heap
Fetches` hasta reunir los 50, porque tras la carga sin `VACUUM` cada fila del
índice pide su página de heap).

## 2. Qué ejecuta la app de verdad (`eventos.rs`, con índice, bajo RLS)

`pagina_global` completa (primera página y página 1000 de 50, sin filtros; la
1000 es `LIMIT 50 OFFSET 49950`) y un folio sin coincidencias
(`'%sin-coincidencias-xyz%'`), más las tres consultas de `facetas`. La consulta
lleva el conteo dentro (`(SELECT count(*) FROM visibles)`), así que el tiempo
incluye página y conteo.

| Consulta de la app | Tiempo | Bloques raíz (shared hit) | Plan, en corto |
| --- | --- | --- | --- |
| `pagina_global` pág. 1, sin filtros | 19.463 ms | 6 162 | Página: `Index Only Scan` en `idx_bitacora_eventos_instante` (9 bloques, sin `Sort`). Conteo: recorrido secuencial (5 891 bloques, 18.600 ms del total). Detalle: 50 búsquedas por clave primaria y por cliente. |
| `pagina_global` pág. 1000, sin filtros | 59.603 ms | 12 040 (+ temp read 319 / written 320) | Página: **secuencial + `Sort` external merge** (2552 kB a disco, 34.644–37.125 ms) — no usa `idx_bitacora_eventos_instante`. Conteo: secuencial (5 891). |
| `pagina_global` pág. 1, folio sin coincidencias | **245.976 ms** | 11 782 | Conteo y página: dos recorridos secuenciales de 100 000 filas (5 891 bloques cada uno, 100 000 descartadas en cada uno). `idx_bitacora_eventos_folio` **no** se usa. |
| Faceta clientes | 0.977 ms | 1 018 | `Index Only Scan` en `idx_bitacora_eventos_cliente` ×251 (semi join); `Sort` quicksort en memoria sobre 251 nombres. |
| Faceta usuarios (`DISTINCT ON (actor_id)`) | 80.648 ms | 5 887 (+ temp read 612 / written 613) | Secuencial + **`Sort` external merge** (4896 kB) para el `DISTINCT ON`; `idx_bitacora_eventos_actor` **no** se usa. |
| Faceta tipos (`DISTINCT accion`) | 25.467 ms | 5 887 | Secuencial + `HashAggregate`; `idx_bitacora_eventos_accion` **no** se usa. |

### Consultas que pasan de 100 ms

Solo una de la app: **`pagina_global` con folio sin coincidencias, 245.976 ms**
(122–123 ms por cada recorrido, conteo y página). La de folio con coincidencias
prontas no se midió como consulta de app completa; su forma de claves (§1, sin
RLS ni conteo) tomó 1.562 ms. Ninguna otra consulta de la app llega a 100 ms en
esta corrida; la faceta de usuarios (80.648 ms) y la página 1000 (59.603 ms)
quedarían por debajo, pero ambas crecen con el volumen y con planes peores de lo
esperado (abajo se separan). En la línea base «sin índice» del README, la de
folio tomó 122.856 ms: la app con índice y sin coincidencias tarda más que esa
línea base porque recorre la tabla dos veces (conteo + página).

## 3. Índice que no se usó en ninguna consulta

**Ninguno.** Cada índice de la 0013 fue elegido al menos una vez en las
consultas medidas con índice:

- `idx_bitacora_eventos_instante`: fecha (§1) y página 1 de la app.
- `idx_bitacora_eventos_cliente`: cliente (§1) y faceta de clientes.
- `idx_bitacora_eventos_actor`: actor (§1). No lo usó la faceta de usuarios,
  contra lo que afirmaba el README («también da el orden del `DISTINCT ON`»);
  el texto ya quedó corregido.
- `idx_bitacora_eventos_accion`: acción (§1). No lo usó la faceta de tipos en
  la corrida principal (sí tras `VACUUM`, §5).
- `idx_bitacora_eventos_folio`: folio con coincidencias (§1). No lo usó la app
  con folio sin coincidencias en la corrida principal (sí tras `VACUUM`, §5,
  recorriendo las 75 000 entradas).

## 4. Propuestas (sin aplicar: la migración no se toca)

### 4.1 Falta cobertura para la faceta de usuarios: `INCLUDE (actor_nombre)` en el índice de actor

Medido en esta misma base (con los índices recreados y tras `VACUUM ANALYZE`),
un índice de prueba `(actor_id, instante DESC, id DESC) INCLUDE (actor_nombre)`
hizo que el planificador eligiera `Index Only Scan` + `Unique` **sin forzar**,
en 37.286 ms frente a 80.648 ms (corrida principal) / 75.918 ms (tras `VACUUM`)
del secuencial + ordenación externa. Forzando sin secuencial sobre el índice
actual (sin el `INCLUDE`) el mismo plan tardó 50.047 ms con 100 004 bloques
(lee el heap por fila porque `actor_nombre` no está en el índice); con el
`INCLUDE`, 23.550 ms y `Heap Fetches: 0`. Propuesta para una migración futura,
si la faceta molesta al crecer: recrear `idx_bitacora_eventos_actor` con
`INCLUDE (actor_nombre)`. El índice seguiría sirviendo la consulta por actor
(§1, 0.027 ms) a cambio de ser algo mayor. No se aplicó: cambiar la 0013 es
decisión de otra feature.

### 4.2 El folio sin coincidencias no se arregla con un trigram tal cual

Es la única consulta de la app sobre 100 ms, y el problema es de fondo: un
patrón `'%…%'` sin coincidencias obliga a evaluar el patrón sobre las 75 000
filas con folio, encuentre el plan que encuentre (tras `VACUUM` el planificador
sí usa `idx_bitacora_eventos_folio` para conteo y página: 220.515 ms, §5).
Se probó un índice trigram en esta base desechable, con tres formas, y **el
planificador no lo usó bajo `tracker_app`** en ninguna:

- `gin ((folio COLLATE ci_ai) gin_trgm_ops)`: como dueño de la tabla el
  conteo simple sí lo usó (`Bitmap Index Scan`, 0.126 ms), pero bajo
  `tracker_app` eligió el B-tree de folio descartando 75 000 (119.998 ms en el
  conteo simple); incluso forzando sin los demás planes, el `Bitmap` elegido
  fue el B-tree por `folio IS NOT NULL` y el `LIKE` quedó como filtro
  (135.971 ms).
- Las variantes `lower(folio)` y `lower(folio) COLLATE "C"` tampoco se usaron
  bajo RLS, ni forzando (23.025 ms y 21.081 ms por el mismo recorrido filtrado,
  sin el trigram).

Sospecha medida, no demostrada del todo: las cualidades de seguridad de RLS
actúan como barrera y ese `LIKE` no se puede empujar como condición de índice.
Por eso **no se propone añadir el trigram**: no hay plan que lo demuestre bajo
RLS. Si el folio sin coincidencias importa al volumen real, las vías a evaluar
en su feature son otras: una columna de búsqueda normalizada (minúsculas y sin
acentos, con collation determinista) con su índice y re-medición bajo RLS antes
de adoptar, o aceptar el costo (a 100 000 eventos son ~246 ms; el ejecutor
evalúa el patrón `ci_ai` a ~0.0016 ms por fila con folio). Para no proponer a
ciegas: cualquier índice nuevo para esto debe traer primero un `EXPLAIN`
bajo `tracker_app` que lo use; el trigram simple, medido, no lo pasa.

### 4.3 Lo que no falta

Ningún índice de la 0013 sobra (§3) y no se midió ninguna consulta de página,
cliente, actor o acción que necesitara un índice distinto: las cinco formas del
README y la página 1 usan el suyo sin `Sort`. La página 1000 y la faceta de
tipos mejoran solas tras el `VACUUM` que en producción hace el autovacuum
(§5), así que no se propone índice para ellas.

## 5. Corrida suplementaria tras `VACUUM ANALYZE` (fuera del encargo, para separar artefactos)

Mismos datos, índices de la 0013 recreados y `VACUUM ANALYZE bitacora_eventos`.
Los números principales (§§1–2) son los de la corrida con solo `ANALYZE`; esta
sirve para saber qué planes eran artefacto del mapa de visibilidad sin marcar:

| Consulta de la app | Principal (solo `ANALYZE`) | Tras `VACUUM ANALYZE` |
| --- | --- | --- |
| `pagina_global` pág. 1 | 19.463 ms (conteo secuencial 5 891 bloques) | 21.355 ms (conteo por `Index Only Scan` en la clave primaria, 100 000 entradas) |
| `pagina_global` pág. 1000 | 59.603 ms (secuencial + `Sort` externo) | 27.270 ms (`Index Only Scan` en `idx_bitacora_eventos_instante` sobre 50 000 entradas, sin `Sort`) |
| `pagina_global` folio sin coincidencias | 245.976 ms (2× secuencial) | 220.515 ms (2× `Index Only Scan` en `idx_bitacora_eventos_folio`, 75 000 descartadas en cada una) — sigue > 100 ms |
| Faceta clientes | 0.977 ms | 1.105 ms (mismo plan; ruido) |
| Faceta usuarios | 80.648 ms (secuencial + `Sort` externo) | 75.918 ms (**mismo plan**: el `VACUUM` no lo cambia; ver §4.1) |
| Faceta tipos | 25.467 ms (secuencial + hash) | 13.801 ms (`Index Only Scan` en `idx_bitacora_eventos_accion`) |

## 6. Planes completos medidos

Cada bloque es la salida literal de la segunda ejecución (la medida), con el
encabezado de la transacción de sesión recortado en las de la app.

### 6.1 Cinco consultas del README, con índice

#### Q1 fecha

```
                                                                              QUERY PLAN                                                                              
----------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=0.29..82.22 rows=50 width=16) (actual time=0.014..0.023 rows=50.00 loops=1)
   Buffers: shared hit=5
   ->  Index Only Scan using idx_bitacora_eventos_instante on bitacora_eventos  (cost=0.29..2255.06 rows=1376 width=16) (actual time=0.013..0.020 rows=50.00 loops=1)
         Index Cond: ((instante >= '2026-12-10'::date) AND (instante < '2026-12-11'::date))
         Heap Fetches: 50
         Index Searches: 1
         Buffers: shared hit=5
 Planning Time: 0.055 ms
 Execution Time: 0.032 ms
(9 rows)
```

#### Q2 cliente

```
                                                                             QUERY PLAN                                                                             
--------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=0.42..197.26 rows=50 width=16) (actual time=0.005..0.023 rows=50.00 loops=1)
   Buffers: shared hit=54
   ->  Index Only Scan using idx_bitacora_eventos_cliente on bitacora_eventos  (cost=0.42..1563.36 rows=397 width=16) (actual time=0.005..0.020 rows=50.00 loops=1)
         Index Cond: (cliente_id = 17)
         Heap Fetches: 50
         Index Searches: 1
         Buffers: shared hit=54
 Planning Time: 0.034 ms
 Execution Time: 0.029 ms
(9 rows)
```

#### Q3 actor

```
                                                                            QUERY PLAN                                                                             
-------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=0.42..187.21 rows=50 width=16) (actual time=0.004..0.022 rows=50.00 loops=1)
   Buffers: shared hit=54
   ->  Index Only Scan using idx_bitacora_eventos_actor on bitacora_eventos  (cost=0.42..3822.26 rows=1023 width=16) (actual time=0.004..0.019 rows=50.00 loops=1)
         Index Cond: (actor_id = 31)
         Heap Fetches: 50
         Index Searches: 1
         Buffers: shared hit=54
 Planning Time: 0.032 ms
 Execution Time: 0.027 ms
(9 rows)
```

#### Q4 accion

```
                                                                             QUERY PLAN                                                                              
---------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=0.42..148.16 rows=50 width=16) (actual time=0.008..0.023 rows=50.00 loops=1)
   Buffers: shared hit=53
   ->  Index Only Scan using idx_bitacora_eventos_accion on bitacora_eventos  (cost=0.42..13238.32 rows=4480 width=16) (actual time=0.008..0.020 rows=50.00 loops=1)
         Index Cond: (accion = 'accion_7'::text)
         Heap Fetches: 50
         Index Searches: 1
         Buffers: shared hit=53
 Planning Time: 0.031 ms
 Execution Time: 0.028 ms
(9 rows)
```

#### Q5 folio

```
                                                                            QUERY PLAN                                                                             
-------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=0.42..1407.98 rows=50 width=16) (actual time=0.165..1.552 rows=50.00 loops=1)
   Buffers: shared hit=82
   ->  Index Only Scan using idx_bitacora_eventos_folio on bitacora_eventos  (cost=0.42..15905.86 rows=565 width=16) (actual time=0.165..1.549 rows=50.00 loops=1)
         Filter: ((folio)::text ~~ '%mexico-12%'::text)
         Rows Removed by Filter: 893
         Heap Fetches: 943
         Index Searches: 1
         Buffers: shared hit=82
 Planning Time: 0.246 ms
 Execution Time: 1.562 ms
(10 rows)
```

### 6.2 Cinco consultas del README, sin los índices de la 0013

#### Q1 fecha

```
                                                                        QUERY PLAN                                                                         
-----------------------------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=6291.74..6291.87 rows=50 width=16) (actual time=0.298..0.302 rows=50.00 loops=1)
   Buffers: shared hit=98
   ->  Sort  (cost=6291.74..6295.18 rows=1376 width=16) (actual time=0.297..0.299 rows=50.00 loops=1)
         Sort Key: instante DESC, id DESC
         Sort Method: top-N heapsort  Memory: 26kB
         Buffers: shared hit=98
         ->  Bitmap Heap Scan on bitacora_eventos  (cost=2988.76..6246.03 rows=1376 width=16) (actual time=0.083..0.196 rows=1440.00 loops=1)
               Recheck Cond: ((instante >= '2026-12-10'::date) AND (instante < '2026-12-11'::date))
               Heap Blocks: exact=85
               Buffers: shared hit=98
               ->  Bitmap Index Scan on idx_bitacora_eventos_viaje  (cost=0.00..2988.42 rows=1376 width=0) (actual time=0.071..0.071 rows=1440.00 loops=1)
                     Index Cond: ((instante >= '2026-12-10'::date) AND (instante < '2026-12-11'::date))
                     Index Searches: 2
                     Buffers: shared hit=13
 Planning Time: 0.037 ms
 Execution Time: 0.310 ms
(16 rows)
```

#### Q2 cliente

```
                                                            QUERY PLAN                                                            
----------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=7146.19..7146.31 rows=50 width=16) (actual time=12.818..12.823 rows=50.00 loops=1)
   Buffers: shared hit=5883
   ->  Sort  (cost=7146.19..7147.18 rows=397 width=16) (actual time=12.818..12.820 rows=50.00 loops=1)
         Sort Key: instante DESC, id DESC
         Sort Method: top-N heapsort  Memory: 26kB
         Buffers: shared hit=5883
         ->  Seq Scan on bitacora_eventos  (cost=0.00..7133.00 rows=397 width=16) (actual time=0.019..12.769 rows=399.00 loops=1)
               Filter: (cliente_id = 17)
               Rows Removed by Filter: 99601
               Buffers: shared hit=5883
 Planning Time: 0.057 ms
 Execution Time: 12.834 ms
(12 rows)
```

#### Q3 actor

```
                                                            QUERY PLAN                                                             
-----------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=7166.98..7167.11 rows=50 width=16) (actual time=9.700..9.704 rows=50.00 loops=1)
   Buffers: shared hit=5883
   ->  Sort  (cost=7166.98..7169.54 rows=1023 width=16) (actual time=9.697..9.699 rows=50.00 loops=1)
         Sort Key: instante DESC, id DESC
         Sort Method: top-N heapsort  Memory: 26kB
         Buffers: shared hit=5883
         ->  Seq Scan on bitacora_eventos  (cost=0.00..7133.00 rows=1023 width=16) (actual time=0.019..9.599 rows=1031.00 loops=1)
               Filter: (actor_id = 31)
               Rows Removed by Filter: 98969
               Buffers: shared hit=5883
 Planning Time: 0.070 ms
 Execution Time: 9.717 ms
(12 rows)
```

#### Q4 accion

```
                                                             QUERY PLAN                                                             
------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=7281.82..7281.95 rows=50 width=16) (actual time=11.788..11.792 rows=50.00 loops=1)
   Buffers: shared hit=5883
   ->  Sort  (cost=7281.82..7293.02 rows=4480 width=16) (actual time=11.787..11.789 rows=50.00 loops=1)
         Sort Key: instante DESC, id DESC
         Sort Method: top-N heapsort  Memory: 26kB
         Buffers: shared hit=5883
         ->  Seq Scan on bitacora_eventos  (cost=0.00..7133.00 rows=4480 width=16) (actual time=0.006..11.463 rows=4348.00 loops=1)
               Filter: (accion = 'accion_7'::text)
               Rows Removed by Filter: 95652
               Buffers: shared hit=5883
 Planning Time: 0.053 ms
 Execution Time: 11.810 ms
(12 rows)
```

#### Q5 folio

```
                                                            QUERY PLAN                                                             
-----------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=7151.77..7151.89 rows=50 width=16) (actual time=122.835..122.841 rows=50.00 loops=1)
   Buffers: shared hit=5883
   ->  Sort  (cost=7151.77..7153.18 rows=565 width=16) (actual time=122.833..122.836 rows=50.00 loops=1)
         Sort Key: instante DESC, id DESC
         Sort Method: top-N heapsort  Memory: 26kB
         Buffers: shared hit=5883
         ->  Seq Scan on bitacora_eventos  (cost=0.00..7133.00 rows=565 width=16) (actual time=0.115..122.759 rows=832.00 loops=1)
               Filter: ((folio IS NOT NULL) AND ((folio)::text ~~ '%mexico-12%'::text))
               Rows Removed by Filter: 99168
               Buffers: shared hit=5883
 Planning Time: 0.225 ms
 Execution Time: 122.856 ms
(12 rows)
```

### 6.3 Consultas de la app bajo RLS, con índice (corrida principal)

#### APP pagina_global pagina 1 sin filtros

```
                                                                                           QUERY PLAN                                                                                           
------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Aggregate  (cost=7431.42..7431.43 rows=1 width=40) (actual time=19.408..19.413 rows=1.00 loops=1)
   Buffers: shared hit=6162
   InitPlan 3
     ->  Aggregate  (cost=7008.52..7008.53 rows=1 width=8) (actual time=18.600..18.601 rows=1.00 loops=1)
           Buffers: shared hit=5891
           InitPlan 1
             ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.031..0.032 rows=1.00 loops=1)
                   Buffers: shared hit=4
           InitPlan 2
             ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.020..0.020 rows=1.00 loops=1)
                   Buffers: shared hit=4
           ->  Result  (cost=0.00..6883.00 rows=50000 width=0) (actual time=0.056..14.971 rows=100000.00 loops=1)
                 One-Time Filter: (InitPlan 1).col1
                 Buffers: shared hit=5891
                 ->  Seq Scan on bitacora_eventos bitacora_eventos_1  (cost=0.00..6883.00 rows=50000 width=0) (actual time=0.024..9.438 rows=100000.00 loops=1)
                       Filter: (InitPlan 2).col1
                       Buffers: shared hit=5887
   InitPlan 4
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.022..0.022 rows=1.00 loops=1)
           Buffers: shared hit=4
   InitPlan 5
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.021..0.021 rows=1.00 loops=1)
           Buffers: shared hit=4
   InitPlan 6
     ->  Result  (cost=0.00..0.26 rows=1 width=32) (never executed)
   ->  Nested Loop Left Join  (cost=1.25..421.85 rows=25 width=517) (actual time=0.139..0.251 rows=50.00 loops=1)
         Buffers: shared hit=271
         ->  Nested Loop  (cost=1.10..417.46 rows=25 width=506) (actual time=0.116..0.190 rows=50.00 loops=1)
               Buffers: shared hit=167
               ->  Limit  (cost=0.81..17.46 rows=50 width=16) (actual time=0.091..0.112 rows=50.00 loops=1)
                     Buffers: shared hit=13
                     InitPlan 7
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.059..0.059 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     InitPlan 8
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.024..0.024 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     ->  Result  (cost=0.29..16650.42 rows=50000 width=16) (actual time=0.090..0.108 rows=50.00 loops=1)
                           One-Time Filter: (InitPlan 7).col1
                           Buffers: shared hit=13
                           ->  Index Only Scan using idx_bitacora_eventos_instante on bitacora_eventos  (cost=0.29..16650.42 rows=50000 width=16) (actual time=0.030..0.045 rows=50.00 loops=1)
                                 Filter: (InitPlan 8).col1
                                 Heap Fetches: 50
                                 Index Searches: 1
                                 Buffers: shared hit=9
               ->  Index Scan using bitacora_eventos_pkey on bitacora_eventos e  (cost=0.29..7.99 rows=1 width=498) (actual time=0.001..0.001 rows=1.00 loops=50)
                     Index Cond: (id = bitacora_eventos.id)
                     Filter: (InitPlan 4).col1
                     Index Searches: 50
                     Buffers: shared hit=154
         ->  Index Scan using clientes_pkey on clientes c  (cost=0.14..0.18 rows=1 width=19) (actual time=0.001..0.001 rows=1.00 loops=50)
               Index Cond: (id = e.cliente_id)
               Filter: ((InitPlan 5).col1 OR (id = ANY ((InitPlan 6).col1)))
               Index Searches: 50
               Buffers: shared hit=104
 Planning:
   Buffers: shared hit=24
 Planning Time: 0.702 ms
 Execution Time: 19.463 ms
(59 rows)
```

#### APP pagina_global pagina 1000 sin filtros

```
                                                                            QUERY PLAN                                                                            
------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Aggregate  (cost=18324.88..18324.90 rows=1 width=40) (actual time=58.709..58.718 rows=1.00 loops=1)
   Buffers: shared hit=12040, temp read=319 written=320
   InitPlan 3
     ->  Aggregate  (cost=7008.52..7008.53 rows=1 width=8) (actual time=19.399..19.400 rows=1.00 loops=1)
           Buffers: shared hit=5891
           InitPlan 1
             ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.051..0.052 rows=1.00 loops=1)
                   Buffers: shared hit=4
           InitPlan 2
             ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.023..0.023 rows=1.00 loops=1)
                   Buffers: shared hit=4
           ->  Result  (cost=0.00..6883.00 rows=50000 width=0) (actual time=0.083..15.634 rows=100000.00 loops=1)
                 One-Time Filter: (InitPlan 1).col1
                 Buffers: shared hit=5891
                 ->  Seq Scan on bitacora_eventos bitacora_eventos_1  (cost=0.00..6883.00 rows=50000 width=0) (actual time=0.030..9.879 rows=100000.00 loops=1)
                       Filter: (InitPlan 2).col1
                       Buffers: shared hit=5887
   InitPlan 4
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.084..0.085 rows=1.00 loops=1)
           Buffers: shared hit=4
   InitPlan 5
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.030..0.030 rows=1.00 loops=1)
           Buffers: shared hit=4
   InitPlan 6
     ->  Result  (cost=0.00..0.26 rows=1 width=32) (never executed)
   ->  Nested Loop Left Join  (cost=10911.24..11315.32 rows=25 width=517) (actual time=38.562..38.680 rows=50.00 loops=1)
         Buffers: shared hit=6149, temp read=319 written=320
         ->  Nested Loop  (cost=10911.10..11310.93 rows=25 width=506) (actual time=38.526..38.602 rows=50.00 loops=1)
               Buffers: shared hit=6045, temp read=319 written=320
               ->  Limit  (cost=10910.81..10910.93 rows=50 width=16) (actual time=38.422..38.432 rows=50.00 loops=1)
                     Buffers: shared hit=5891, temp read=319 written=320
                     InitPlan 7
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.074..0.075 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     InitPlan 8
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.026..0.026 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     ->  Sort  (cost=10785.41..10910.41 rows=50000 width=16) (actual time=34.644..37.125 rows=50000.00 loops=1)
                           Sort Key: bitacora_eventos.instante DESC, bitacora_eventos.id DESC
                           Sort Method: external merge  Disk: 2552kB
                           Buffers: shared hit=5891, temp read=319 written=320
                           ->  Result  (cost=0.00..6883.00 rows=50000 width=16) (actual time=0.107..20.159 rows=100000.00 loops=1)
                                 One-Time Filter: (InitPlan 7).col1
                                 Buffers: shared hit=5891
                                 ->  Seq Scan on bitacora_eventos  (cost=0.00..6883.00 rows=50000 width=16) (actual time=0.032..10.418 rows=100000.00 loops=1)
                                       Filter: (InitPlan 8).col1
                                       Buffers: shared hit=5887
               ->  Index Scan using bitacora_eventos_pkey on bitacora_eventos e  (cost=0.29..7.99 rows=1 width=498) (actual time=0.003..0.003 rows=1.00 loops=50)
                     Index Cond: (id = bitacora_eventos.id)
                     Filter: (InitPlan 4).col1
                     Index Searches: 50
                     Buffers: shared hit=154
         ->  Index Scan using clientes_pkey on clientes c  (cost=0.14..0.18 rows=1 width=19) (actual time=0.001..0.001 rows=1.00 loops=50)
               Index Cond: (id = e.cliente_id)
               Filter: ((InitPlan 5).col1 OR (id = ANY ((InitPlan 6).col1)))
               Index Searches: 50
               Buffers: shared hit=104
 Planning:
   Buffers: shared hit=24
 Planning Time: 0.391 ms
 Execution Time: 59.603 ms
(61 rows)
```

#### APP pagina_global folio sin coincidencias pagina 1

```
                                                                        QUERY PLAN                                                                         
-----------------------------------------------------------------------------------------------------------------------------------------------------------
 Aggregate  (cost=14293.20..14293.22 rows=1 width=40) (actual time=245.891..245.897 rows=1.00 loops=1)
   Buffers: shared hit=11782
   InitPlan 3
     ->  Aggregate  (cost=7133.53..7133.54 rows=1 width=8) (actual time=123.249..123.251 rows=1.00 loops=1)
           Buffers: shared hit=5891
           InitPlan 1
             ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.110..0.110 rows=1.00 loops=1)
                   Buffers: shared hit=4
           InitPlan 2
             ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.031..0.031 rows=1.00 loops=1)
                   Buffers: shared hit=4
           ->  Result  (cost=0.00..7133.00 rows=3 width=0) (actual time=123.244..123.245 rows=0.00 loops=1)
                 One-Time Filter: (InitPlan 1).col1
                 Buffers: shared hit=5891
                 ->  Seq Scan on bitacora_eventos bitacora_eventos_1  (cost=0.00..7133.00 rows=3 width=0) (actual time=123.132..123.132 rows=0.00 loops=1)
                       Filter: ((InitPlan 2).col1 AND (folio IS NOT NULL) AND ((folio)::text ~~ '%sin-coincidencias-xyz%'::text))
                       Rows Removed by Filter: 100000
                       Buffers: shared hit=5887
   InitPlan 4
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (never executed)
   InitPlan 5
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (never executed)
   InitPlan 6
     ->  Result  (cost=0.00..0.26 rows=1 width=32) (never executed)
   ->  Nested Loop Left Join  (cost=7133.98..7158.86 rows=2 width=517) (actual time=122.634..122.637 rows=0.00 loops=1)
         Buffers: shared hit=5891
         ->  Nested Loop  (cost=7133.84..7158.51 rows=2 width=506) (actual time=122.634..122.636 rows=0.00 loops=1)
               Buffers: shared hit=5891
               ->  Limit  (cost=7133.54..7133.55 rows=3 width=16) (actual time=122.633..122.635 rows=0.00 loops=1)
                     Buffers: shared hit=5891
                     InitPlan 7
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.117..0.117 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     InitPlan 8
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.042..0.043 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     ->  Sort  (cost=7133.02..7133.03 rows=3 width=16) (actual time=122.632..122.633 rows=0.00 loops=1)
                           Sort Key: bitacora_eventos.instante DESC, bitacora_eventos.id DESC
                           Sort Method: quicksort  Memory: 25kB
                           Buffers: shared hit=5891
                           ->  Result  (cost=0.00..7133.00 rows=3 width=16) (actual time=122.627..122.628 rows=0.00 loops=1)
                                 One-Time Filter: (InitPlan 7).col1
                                 Buffers: shared hit=5891
                                 ->  Seq Scan on bitacora_eventos  (cost=0.00..7133.00 rows=3 width=16) (actual time=122.508..122.508 rows=0.00 loops=1)
                                       Filter: ((InitPlan 8).col1 AND (folio IS NOT NULL) AND ((folio)::text ~~ '%sin-coincidencias-xyz%'::text))
                                       Rows Removed by Filter: 100000
                                       Buffers: shared hit=5887
               ->  Index Scan using bitacora_eventos_pkey on bitacora_eventos e  (cost=0.29..8.31 rows=1 width=498) (never executed)
                     Index Cond: (id = bitacora_eventos.id)
                     Filter: (InitPlan 4).col1
                     Index Searches: 0
         ->  Index Scan using clientes_pkey on clientes c  (cost=0.14..0.18 rows=1 width=19) (never executed)
               Index Cond: (id = e.cliente_id)
               Filter: ((InitPlan 5).col1 OR (id = ANY ((InitPlan 6).col1)))
               Index Searches: 0
 Planning:
   Buffers: shared hit=24
 Planning Time: 0.649 ms
 Execution Time: 245.976 ms
(59 rows)
```

#### APP facetas clientes

```
                                                                                   QUERY PLAN                                                                                    
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=333.48..333.81 rows=130 width=19) (actual time=0.936..0.958 rows=251.00 loops=1)
   Buffers: shared hit=1018
   InitPlan 1
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.038..0.038 rows=1.00 loops=1)
           Buffers: shared hit=4
   InitPlan 2
     ->  Result  (cost=0.00..0.26 rows=1 width=32) (never executed)
   InitPlan 3
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.023..0.023 rows=1.00 loops=1)
           Buffers: shared hit=4
   ->  Sort  (cost=332.70..333.03 rows=130 width=19) (actual time=0.936..0.944 rows=251.00 loops=1)
         Sort Key: c.nombre COLLATE ci_ai, c.id
         Sort Method: quicksort  Memory: 42kB
         Buffers: shared hit=1018
         ->  Nested Loop Semi Join  (cost=0.42..328.14 rows=130 width=19) (actual time=0.073..0.807 rows=251.00 loops=1)
               Buffers: shared hit=1018
               ->  Seq Scan on clientes c  (cost=0.00..11.65 rows=130 width=19) (actual time=0.044..0.060 rows=251.00 loops=1)
                     Filter: ((InitPlan 1).col1 OR (id = ANY ((InitPlan 2).col1)))
                     Buffers: shared hit=10
               ->  Index Only Scan using idx_bitacora_eventos_cliente on bitacora_eventos e  (cost=0.42..200.34 rows=199 width=8) (actual time=0.003..0.003 rows=1.00 loops=251)
                     Index Cond: (cliente_id = c.id)
                     Filter: (InitPlan 3).col1
                     Heap Fetches: 251
                     Index Searches: 251
                     Buffers: shared hit=1008
 Planning:
   Buffers: shared hit=12
 Planning Time: 0.134 ms
 Execution Time: 0.977 ms
(29 rows)
```

#### APP facetas usuarios

```
                                                                       QUERY PLAN                                                                        
---------------------------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=11039.84..11040.08 rows=97 width=50) (actual time=79.606..79.617 rows=97.00 loops=1)
   Buffers: shared hit=5887, temp read=612 written=613
   ->  Sort  (cost=11039.84..11040.08 rows=97 width=50) (actual time=79.605..79.610 rows=97.00 loops=1)
         Sort Key: ultimos.actor_nombre COLLATE ci_ai, ultimos.actor_id
         Sort Method: quicksort  Memory: 31kB
         Buffers: shared hit=5887, temp read=612 written=613
         ->  Subquery Scan on ultimos  (cost=10785.67..11036.64 rows=97 width=50) (actual time=68.194..79.550 rows=97.00 loops=1)
               Buffers: shared hit=5887, temp read=612 written=613
               ->  Unique  (cost=10785.67..11035.67 rows=97 width=34) (actual time=68.191..79.537 rows=97.00 loops=1)
                     Buffers: shared hit=5887, temp read=612 written=613
                     InitPlan 1
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.070..0.070 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     ->  Sort  (cost=10785.41..10910.41 rows=50000 width=34) (actual time=68.189..75.121 rows=100000.00 loops=1)
                           Sort Key: bitacora_eventos.actor_id, bitacora_eventos.instante DESC, bitacora_eventos.id DESC
                           Sort Method: external merge  Disk: 4896kB
                           Buffers: shared hit=5887, temp read=612 written=613
                           ->  Seq Scan on bitacora_eventos  (cost=0.00..6883.00 rows=50000 width=34) (actual time=0.080..16.247 rows=100000.00 loops=1)
                                 Filter: ((InitPlan 1).col1 AND (actor_id IS NOT NULL))
                                 Buffers: shared hit=5887
 Planning Time: 0.099 ms
 Execution Time: 80.648 ms
(22 rows)
```

#### APP facetas tipos

```
                                                                QUERY PLAN                                                                 
-------------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=7009.01..7009.07 rows=23 width=9) (actual time=25.444..25.448 rows=23.00 loops=1)
   Buffers: shared hit=5887
   InitPlan 1
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.073..0.074 rows=1.00 loops=1)
           Buffers: shared hit=4
   ->  Sort  (cost=7008.75..7008.81 rows=23 width=9) (actual time=25.443..25.444 rows=23.00 loops=1)
         Sort Key: bitacora_eventos.accion
         Sort Method: quicksort  Memory: 25kB
         Buffers: shared hit=5887
         ->  HashAggregate  (cost=7008.00..7008.23 rows=23 width=9) (actual time=25.423..25.425 rows=23.00 loops=1)
               Group Key: bitacora_eventos.accion
               Batches: 1  Memory Usage: 32kB
               Buffers: shared hit=5887
               ->  Seq Scan on bitacora_eventos  (cost=0.00..6883.00 rows=50000 width=9) (actual time=0.081..9.863 rows=100000.00 loops=1)
                     Filter: (InitPlan 1).col1
                     Buffers: shared hit=5887
 Planning Time: 0.074 ms
 Execution Time: 25.467 ms
(18 rows)
```

### 6.4 Consultas de la app bajo RLS, tras `VACUUM ANALYZE` (suplementaria)

#### APP pagina_global pagina 1 sin filtros

```
                                                                                            QUERY PLAN                                                                                             
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Aggregate  (cost=3139.24..3139.25 rows=1 width=40) (actual time=21.268..21.277 rows=1.00 loops=1)
   Buffers: shared hit=554
   InitPlan 3
     ->  Aggregate  (cost=2729.81..2729.82 rows=1 width=8) (actual time=20.182..20.185 rows=1.00 loops=1)
           Buffers: shared hit=284
           InitPlan 1
             ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.073..0.073 rows=1.00 loops=1)
                   Buffers: shared hit=4
           InitPlan 2
             ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.050..0.050 rows=1.00 loops=1)
                   Buffers: shared hit=4
           ->  Result  (cost=0.29..2604.29 rows=50000 width=0) (actual time=0.137..15.842 rows=100000.00 loops=1)
                 One-Time Filter: (InitPlan 1).col1
                 Buffers: shared hit=284
                 ->  Index Only Scan using bitacora_eventos_pkey on bitacora_eventos bitacora_eventos_1  (cost=0.29..2604.29 rows=50000 width=0) (actual time=0.061..8.581 rows=100000.00 loops=1)
                       Filter: (InitPlan 2).col1
                       Heap Fetches: 0
                       Index Searches: 1
                       Buffers: shared hit=280
   InitPlan 4
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.033..0.033 rows=1.00 loops=1)
           Buffers: shared hit=4
   InitPlan 5
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.027..0.027 rows=1.00 loops=1)
           Buffers: shared hit=4
   InitPlan 6
     ->  Result  (cost=0.00..0.26 rows=1 width=32) (never executed)
   ->  Nested Loop Left Join  (cost=1.38..408.38 rows=25 width=517) (actual time=0.253..0.392 rows=50.00 loops=1)
         Buffers: shared hit=270
         ->  Nested Loop  (cost=1.23..403.99 rows=25 width=506) (actual time=0.222..0.312 rows=50.00 loops=1)
               Buffers: shared hit=166
               ->  Limit  (cost=0.94..3.99 rows=50 width=16) (actual time=0.182..0.199 rows=50.00 loops=1)
                     Buffers: shared hit=12
                     InitPlan 7
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.129..0.130 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     InitPlan 8
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.039..0.039 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     ->  Result  (cost=0.42..3052.42 rows=50000 width=16) (actual time=0.181..0.192 rows=50.00 loops=1)
                           One-Time Filter: (InitPlan 7).col1
                           Buffers: shared hit=12
                           ->  Index Only Scan using idx_bitacora_eventos_instante on bitacora_eventos  (cost=0.42..3052.42 rows=50000 width=16) (actual time=0.049..0.056 rows=50.00 loops=1)
                                 Filter: (InitPlan 8).col1
                                 Heap Fetches: 0
                                 Index Searches: 1
                                 Buffers: shared hit=8
               ->  Index Scan using bitacora_eventos_pkey on bitacora_eventos e  (cost=0.29..7.99 rows=1 width=498) (actual time=0.002..0.002 rows=1.00 loops=50)
                     Index Cond: (id = bitacora_eventos.id)
                     Filter: (InitPlan 4).col1
                     Index Searches: 50
                     Buffers: shared hit=154
         ->  Index Scan using clientes_pkey on clientes c  (cost=0.14..0.18 rows=1 width=19) (actual time=0.001..0.001 rows=1.00 loops=50)
               Index Cond: (id = e.cliente_id)
               Filter: ((InitPlan 5).col1 OR (id = ANY ((InitPlan 6).col1)))
               Index Searches: 50
               Buffers: shared hit=104
 Planning:
   Buffers: shared hit=24
 Planning Time: 0.819 ms
 Execution Time: 21.355 ms
(61 rows)
```

#### APP pagina_global pagina 1000 sin filtros

```
                                                                                            QUERY PLAN                                                                                             
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Aggregate  (cost=6188.18..6188.20 rows=1 width=40) (actual time=27.212..27.218 rows=1.00 loops=1)
   Buffers: shared hit=745
   InitPlan 3
     ->  Aggregate  (cost=2729.81..2729.82 rows=1 width=8) (actual time=18.291..18.293 rows=1.00 loops=1)
           Buffers: shared hit=284
           InitPlan 1
             ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.027..0.028 rows=1.00 loops=1)
                   Buffers: shared hit=4
           InitPlan 2
             ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.021..0.021 rows=1.00 loops=1)
                   Buffers: shared hit=4
           ->  Result  (cost=0.29..2604.29 rows=50000 width=0) (actual time=0.060..14.302 rows=100000.00 loops=1)
                 One-Time Filter: (InitPlan 1).col1
                 Buffers: shared hit=284
                 ->  Index Only Scan using bitacora_eventos_pkey on bitacora_eventos bitacora_eventos_1  (cost=0.29..2604.29 rows=50000 width=0) (actual time=0.031..7.534 rows=100000.00 loops=1)
                       Filter: (InitPlan 2).col1
                       Heap Fetches: 0
                       Index Searches: 1
                       Buffers: shared hit=280
   InitPlan 4
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.081..0.081 rows=1.00 loops=1)
           Buffers: shared hit=4
   InitPlan 5
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.025..0.026 rows=1.00 loops=1)
           Buffers: shared hit=4
   InitPlan 6
     ->  Result  (cost=0.00..0.26 rows=1 width=32) (never executed)
   ->  Nested Loop Left Join  (cost=3050.32..3457.33 rows=25 width=517) (actual time=8.283..8.399 rows=50.00 loops=1)
         Buffers: shared hit=461
         ->  Nested Loop  (cost=3050.18..3452.94 rows=25 width=506) (actual time=8.252..8.328 rows=50.00 loops=1)
               Buffers: shared hit=357
               ->  Limit  (cost=3049.89..3052.94 rows=50 width=16) (actual time=8.152..8.165 rows=50.00 loops=1)
                     Buffers: shared hit=203
                     InitPlan 7
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.079..0.079 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     InitPlan 8
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.025..0.025 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     ->  Result  (cost=0.42..3052.42 rows=50000 width=16) (actual time=0.114..6.801 rows=50000.00 loops=1)
                           One-Time Filter: (InitPlan 7).col1
                           Buffers: shared hit=203
                           ->  Index Only Scan using idx_bitacora_eventos_instante on bitacora_eventos  (cost=0.42..3052.42 rows=50000 width=16) (actual time=0.034..3.686 rows=50000.00 loops=1)
                                 Filter: (InitPlan 8).col1
                                 Heap Fetches: 0
                                 Index Searches: 1
                                 Buffers: shared hit=199
               ->  Index Scan using bitacora_eventos_pkey on bitacora_eventos e  (cost=0.29..7.99 rows=1 width=498) (actual time=0.003..0.003 rows=1.00 loops=50)
                     Index Cond: (id = bitacora_eventos.id)
                     Filter: (InitPlan 4).col1
                     Index Searches: 50
                     Buffers: shared hit=154
         ->  Index Scan using clientes_pkey on clientes c  (cost=0.14..0.18 rows=1 width=19) (actual time=0.001..0.001 rows=1.00 loops=50)
               Index Cond: (id = e.cliente_id)
               Filter: ((InitPlan 5).col1 OR (id = ANY ((InitPlan 6).col1)))
               Index Searches: 50
               Buffers: shared hit=104
 Planning:
   Buffers: shared hit=24
 Planning Time: 0.395 ms
 Execution Time: 27.270 ms
(61 rows)
```

#### APP pagina_global folio sin coincidencias pagina 1

```
                                                                                            QUERY PLAN                                                                                             
---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Aggregate  (cost=6318.17..6318.19 rows=1 width=40) (actual time=220.465..220.470 rows=1.00 loops=1)
   Buffers: shared hit=926
   InitPlan 3
     ->  Aggregate  (cost=3138.27..3138.28 rows=1 width=8) (actual time=108.872..108.873 rows=1.00 loops=1)
           Buffers: shared hit=463
           InitPlan 1
             ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.108..0.109 rows=1.00 loops=1)
                   Buffers: shared hit=4
           InitPlan 2
             ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.025..0.026 rows=1.00 loops=1)
                   Buffers: shared hit=4
           ->  Result  (cost=0.42..3137.74 rows=3 width=0) (actual time=108.867..108.868 rows=0.00 loops=1)
                 One-Time Filter: (InitPlan 1).col1
                 Buffers: shared hit=463
                 ->  Index Only Scan using idx_bitacora_eventos_folio on bitacora_eventos bitacora_eventos_1  (cost=0.42..3137.74 rows=3 width=0) (actual time=108.757..108.757 rows=0.00 loops=1)
                       Filter: ((InitPlan 2).col1 AND ((folio)::text ~~ '%sin-coincidencias-xyz%'::text))
                       Rows Removed by Filter: 75000
                       Heap Fetches: 0
                       Index Searches: 1
                       Buffers: shared hit=459
   InitPlan 4
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (never executed)
   InitPlan 5
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (never executed)
   InitPlan 6
     ->  Result  (cost=0.00..0.26 rows=1 width=32) (never executed)
   ->  Nested Loop Left Join  (cost=1.23..3179.09 rows=2 width=517) (actual time=111.585..111.588 rows=0.00 loops=1)
         Join Filter: (c.id = e.cliente_id)
         Buffers: shared hit=463
         ->  Nested Loop  (cost=1.23..3163.22 rows=2 width=506) (actual time=111.585..111.586 rows=0.00 loops=1)
               Buffers: shared hit=463
               ->  Limit  (cost=0.94..3138.26 rows=3 width=16) (actual time=111.584..111.586 rows=0.00 loops=1)
                     Buffers: shared hit=463
                     InitPlan 7
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.057..0.057 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     InitPlan 8
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.023..0.024 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     ->  Result  (cost=0.42..3137.74 rows=3 width=16) (actual time=111.583..111.583 rows=0.00 loops=1)
                           One-Time Filter: (InitPlan 7).col1
                           Buffers: shared hit=463
                           ->  Index Only Scan using idx_bitacora_eventos_folio on bitacora_eventos  (cost=0.42..3137.74 rows=3 width=16) (actual time=111.524..111.525 rows=0.00 loops=1)
                                 Filter: ((InitPlan 8).col1 AND ((folio)::text ~~ '%sin-coincidencias-xyz%'::text))
                                 Rows Removed by Filter: 75000
                                 Heap Fetches: 0
                                 Index Searches: 1
                                 Buffers: shared hit=459
               ->  Index Scan using bitacora_eventos_pkey on bitacora_eventos e  (cost=0.29..8.31 rows=1 width=498) (never executed)
                     Index Cond: (id = bitacora_eventos.id)
                     Filter: (InitPlan 4).col1
                     Index Searches: 0
         ->  Materialize  (cost=0.00..12.30 rows=130 width=19) (never executed)
               ->  Seq Scan on clientes c  (cost=0.00..11.65 rows=130 width=19) (never executed)
                     Filter: ((InitPlan 5).col1 OR (id = ANY ((InitPlan 6).col1)))
 Planning:
   Buffers: shared hit=24
 Planning Time: 0.398 ms
 Execution Time: 220.515 ms
(59 rows)
```

#### APP facetas clientes

```
                                                                                   QUERY PLAN                                                                                   
--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=91.17..91.49 rows=130 width=19) (actual time=1.066..1.087 rows=251.00 loops=1)
   Buffers: shared hit=768
   InitPlan 1
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.037..0.037 rows=1.00 loops=1)
           Buffers: shared hit=4
   InitPlan 2
     ->  Result  (cost=0.00..0.26 rows=1 width=32) (never executed)
   InitPlan 3
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.021..0.021 rows=1.00 loops=1)
           Buffers: shared hit=4
   ->  Sort  (cost=90.39..90.71 rows=130 width=19) (actual time=1.066..1.073 rows=251.00 loops=1)
         Sort Key: c.nombre COLLATE ci_ai, c.id
         Sort Method: quicksort  Memory: 42kB
         Buffers: shared hit=768
         ->  Nested Loop Semi Join  (cost=0.42..85.82 rows=130 width=19) (actual time=0.073..0.941 rows=251.00 loops=1)
               Buffers: shared hit=768
               ->  Seq Scan on clientes c  (cost=0.00..11.65 rows=130 width=19) (actual time=0.044..0.060 rows=251.00 loops=1)
                     Filter: ((InitPlan 1).col1 OR (id = ANY ((InitPlan 2).col1)))
                     Buffers: shared hit=10
               ->  Index Only Scan using idx_bitacora_eventos_cliente on bitacora_eventos e  (cost=0.42..13.75 rows=199 width=8) (actual time=0.003..0.003 rows=1.00 loops=251)
                     Index Cond: (cliente_id = c.id)
                     Filter: (InitPlan 3).col1
                     Heap Fetches: 0
                     Index Searches: 251
                     Buffers: shared hit=758
 Planning:
   Buffers: shared hit=12
 Planning Time: 0.138 ms
 Execution Time: 1.105 ms
(29 rows)
```

#### APP facetas usuarios

```
                                                                       QUERY PLAN                                                                        
---------------------------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=11039.84..11040.08 rows=97 width=50) (actual time=75.050..75.060 rows=97.00 loops=1)
   Buffers: shared hit=5887, temp read=612 written=613
   ->  Sort  (cost=11039.84..11040.08 rows=97 width=50) (actual time=75.048..75.053 rows=97.00 loops=1)
         Sort Key: ultimos.actor_nombre COLLATE ci_ai, ultimos.actor_id
         Sort Method: quicksort  Memory: 31kB
         Buffers: shared hit=5887, temp read=612 written=613
         ->  Subquery Scan on ultimos  (cost=10785.67..11036.64 rows=97 width=50) (actual time=64.381..74.996 rows=97.00 loops=1)
               Buffers: shared hit=5887, temp read=612 written=613
               ->  Unique  (cost=10785.67..11035.67 rows=97 width=34) (actual time=64.378..74.984 rows=97.00 loops=1)
                     Buffers: shared hit=5887, temp read=612 written=613
                     InitPlan 1
                       ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.073..0.073 rows=1.00 loops=1)
                             Buffers: shared hit=4
                     ->  Sort  (cost=10785.41..10910.41 rows=50000 width=34) (actual time=64.377..70.709 rows=100000.00 loops=1)
                           Sort Key: bitacora_eventos.actor_id, bitacora_eventos.instante DESC, bitacora_eventos.id DESC
                           Sort Method: external merge  Disk: 4896kB
                           Buffers: shared hit=5887, temp read=612 written=613
                           ->  Seq Scan on bitacora_eventos  (cost=0.00..6883.00 rows=50000 width=34) (actual time=0.081..18.847 rows=100000.00 loops=1)
                                 Filter: ((InitPlan 1).col1 AND (actor_id IS NOT NULL))
                                 Buffers: shared hit=5887
 Planning Time: 0.104 ms
 Execution Time: 75.918 ms
(22 rows)
```

#### APP facetas tipos

```
                                                                                  QUERY PLAN                                                                                  
------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
 Limit  (cost=0.68..4061.68 rows=23 width=9) (actual time=0.077..13.791 rows=23.00 loops=1)
   Buffers: shared hit=610
   InitPlan 1
     ->  Result  (cost=0.00..0.26 rows=1 width=1) (actual time=0.066..0.066 rows=1.00 loops=1)
           Buffers: shared hit=4
   ->  Unique  (cost=0.42..4061.42 rows=23 width=9) (actual time=0.076..13.788 rows=23.00 loops=1)
         Buffers: shared hit=610
         ->  Index Only Scan using idx_bitacora_eventos_accion on bitacora_eventos  (cost=0.42..3936.42 rows=50000 width=9) (actual time=0.076..8.930 rows=100000.00 loops=1)
               Filter: (InitPlan 1).col1
               Heap Fetches: 0
               Index Searches: 1
               Buffers: shared hit=610
 Planning Time: 0.070 ms
 Execution Time: 13.801 ms
(14 rows)
```

## 7. Lo que no se pudo medir o queda fuera

- No se midió la app completa vía HTTP (ni `lista` con `incluir_facetas`):
  el encargo pide las consultas de `eventos.rs` con la sesión de `sesion.rs`,
  que es lo medido. El tiempo de red, JSON y serialización no están en estos
  números.
- No se midió una búsqueda de folio **con** coincidencias a través de
  `pagina_global` completa (solo su forma de claves en §1, sin RLS ni conteo,
  1.562 ms): el encargo pide folio sin coincidencias en la app.
- La corrida tras `VACUUM` (§5) no forma parte de la tabla del README, que
  es con `ANALYZE` tras la carga como pide el encargo.
- Nada quedó medido sobre volúmenes mayores de 100 000 ni con concurrencia:
  un solo ejecutor, todo en caché tras el calentamiento.

# Revisión cruzada del receptor GPS y la purga (20) — solo lectura

Fecha: 2026-12-17. Worktree `mapa-20`. No se editó código ni se hizo commit. Este informe es el único archivo escrito. Alcance: R2 y R3 de `specs/mapa-en-vivo/requirements.md`, contra `api/src/domain/gps.rs`, `api/src/gps/{mod,ingesta,retencion}.rs`, `api/src/routes/gps.rs`, `api/src/config.rs`, la `0021_mapa_en_vivo.sql` y `api/tests/mapa_gps.rs`, después de leer `informe-7.md`.

**No ejecuté nada**: todo sale de leer el código y las pruebas (el worktree está en uso por otros agentes y no había base propia migrada de esta feature en esta sesión). Lo digo en cada hallazgo que depende de una deducción.

## Hallazgos

### 1. Media — El límite por IP se comparte detrás del proxy: un tercero puede dejar al proveedor legítimo sin servicio

- **Dónde:** `api/src/routes/gps.rs:81-90`: el origen sale de `ConnectInfo<SocketAddr>`, la IP de la conexión TCP.
- **Cómo se reproduce:** en producción la API va tras Traefik/Dokploy, así que la conexión viene del proxy y **todos** los clientes comparten la misma IP (la del proxy): 600 intentos/minuto para el mundo entero. Un tercero que mande 600 peticiones sin secreto en un minuto deja al proveedor GPS legítimo con 429 y sus reportes se pierden (el proveedor no reintenta con la misma garantía).
- **Qué dice la spec:** R2 exige rechazar reportes de proveedor no autenticado, y el límite existe para eso; el límite no puede convertirse en el bloqueo del proveedor. La 19 ya resolvió este mismo problema para el enlace público con `API_PROXIES_DE_CONFIANZA` y la `X-Forwarded-For` más a la derecha que no sea de un proxy de confianza; aquí no se usa.
- **No lo ejecuté**: lo deduzco del despliegue documentado (binario tras Traefik) y del uso de `ConnectInfo`.

### 2. Media-baja — El secreto compartido no tiene longitud mínima

- **Dónde:** `api/src/config.rs:75` (`secreto: valor(&leer, "GPS_INGESTA_SECRETO")`): se recorta y se rechaza vacío, pero cualquier valor no vacío vale; `docs/conventions.md:205` lo llama «Secreto» sin mínimo.
- **Cómo se reproduce:** arrancar con `GPS_INGESTA_SECRETO=a`. El único freno al ataque por fuerza bruta es el límite por IP (600/min), que además comparte el bucket detrás del proxy (hallazgo 1). Con un secreto corto, la autenticación del proveedor se puede adivinar.
- **Qué dice la spec:** R2 exige rechazar reportes de proveedor no autenticado; un secreto de un carácter no autentica de verdad. Recomendación: exigir un mínimo (p. ej. 32 caracteres) al arrancar, junto a las demás validaciones de configuración.

### 3. Media-baja — La memoria del limitador crece sin tope

- **Dónde:** `api/src/gps/mod.rs:80` (`intentos: Mutex<HashMap<String, VecDeque<Instant>>>`) y `:117-133` (`intentarlo`): cada origen nuevo queda en el mapa **para siempre**; solo se recorta la cola del origen consultado.
- **Cómo se reproduce:** llamar al receptor desde muchas IP de origen distintas (directo o con IPv6): el mapa conserva una entrada por IP sin caducidad. Detrás del proxy es una sola entrada, pero expuesto directo (o si algún día se usa la cabecera real) crece con cada IP.
- **Qué dice la spec:** no lo fija R2, pero el encargo pide justo esto: «si la memoria crece sin tope». No hay tope ni barrido de orígenes inactivos.

### 4. Baja — La llave advisory de la purga puede quedar tomada en una conexión del pool

- **Dónde:** `api/src/gps/retencion.rs:21-36`: se toma `pg_advisory_lock` de sesión, se purga y se suelta con `pg_advisory_unlock` solo en el camino normal. Si la tarea se cancela (el `abort` del apagado en `main.rs`) o entra en pánico a mitad de `purgar_lotes`, la `PoolConnection` se devuelve al pool **con la llave tomada** y nadie la suelta.
- **Cómo se reproduce:** con una purga en curso larga (millones de filas vencidas), abortar la tarea; otra llamada a `pasada` en el mismo proceso tomaría otra conexión y `pg_try_advisory_lock` devolvería falso para siempre. Peor: si el pool le entrega la misma conexión, el `pg_try_advisory_lock` es reentrante y el `unlock` final solo baja un contador, dejando la llave tomada igualmente.
- **Qué dice la spec:** R3 pide que la purga no bloquee lecturas y el encargo pregunta por «conexión que se devuelve al pool con la llave tomada». En el apagado del servidor el proceso muere y la sesión cierra la llave, pero en una cancelación dentro de un proceso vivo (o en pruebas que aborten la tarea) queda tomada. La prueba `r3_retencion_…` cubre la llave tomada por otra sesión, no este camino.

### 5. Baja — El comentario de la guarda de NaN es falso y el SQL no valida velocidad ni rumbo

- **Dónde:** `db/migrations/0021_mapa_en_vivo.sql:194-198`: «NaN es mayor que cualquier número, así que abs() > 90 también lo detiene». En IEEE 754 `abs(NaN) > 90` es **falso**: NaN pasa la guarda. `p_velocidad` y `p_rumbo` no se validan.
- **Cómo se reproduce:** con SQL directo como `tracker_servicio`, `SELECT tracker_registrar_posicion('REV-3', now(), 'NaN', -101.6, -5, 999)` no se detiene en esa guarda (la geometría puede fallar después). Por la API no se llega: el dominio de Rust rechaza no finitos, rangos y JSON no admite `NaN`. Es la barrera de la base la que queda más débil de lo que su comentario dice, y solo la ejecuta `tracker_servicio`.

### 6. Baja — Claves JSON repetidas aceptadas (la última gana)

- **Dónde:** `api/src/routes/gps.rs:118` usa `serde_json::from_slice` directo, sin el lector que rechaza claves repetidas (lo tienen otras rutas de escritura del proyecto, p. ej. `routes/envio.rs` en la 14/16).
- **Cómo se reproduce:** `{"lat": 21, "lat": 95, …}`: se valida el último valor y responde 400 por rango; no hay forma de colar un valor que la validación no vea. No es un bypass, es una inconsistencia de entrada y una prueba que no cubre el caso.

## Comprobado sin falla

- **Secreto (R2):** comparación en tiempo constante sin salida temprana sobre el máximo de las dos longitudes y la longitud mezclada en la diferencia (`gps/mod.rs:149-159`). `valor()` recorta y descarta vacío o espacios, así que **no hay bypass por secreto vacío** (`config.rs:385-389`). Una cabecera repetida toma la primera (sin bypass). «Apagado», «sin secreto», «ausente» e «incorrecto» responden el mismo 401 `gps_no_autorizado`, con el mismo tipo de error (`routes/gps.rs:105-112`); ni el secreto ni el identificador van a trazas (`tracing::warn!` solo con el código), y el `Debug` de `ConfigGps` lo tapa con `[secreto]` (`config.rs:51-57`).
- **Límite (R2):** corre antes del secreto y del cuerpo, cuenta también los intentos sin secreto y responde 429 `limite_excedido` con `Retry-After` (`routes/gps.rs:79-90`; prueba `r2_ingesta_pasado_el_limite_es_429`). La ventana deslizante de un minuto por origen está probada en unidad (`gps/mod.rs:174-184`).
- **Cuerpo (R2):** solo `application/json` (415), 64 KiB (413), `deny_unknown_fields`, latitud, longitud, velocidad y rumbo finitos en rango, y `ts` RFC 3339 con calendario real (`Fecha::desde_texto`), segundos 0–59 y desfase acotado (`domain/estados.rs:54-79`), dentro de la ventana de 5 min al futuro y 30 días al pasado (`domain/gps.rs:66-101`). La unidad ambigua y la desconocida dan el mismo 400 con el mismo cuerpo (`ingesta::registrar`), y el registro es idempotente por `(unidad_id, ts)` (`0021:217-222`).
- **Permisos (R2):** `tracker_registrar_posicion` y `tracker_purgar_posiciones` son `SECURITY DEFINER` con `search_path = pg_catalog, public, pg_temp` y `EXECUTE` solo para `tracker_servicio`, con `PUBLIC` revocado (`0021:177-241,290-305`). `cliente_id` de la posición sale de la unidad, nunca del reporte, y la respuesta no dice de quién es.
- **Purga (R3):** borra por lotes con `FOR UPDATE SKIP LOCKED` y `DELETE … USING`, cada lote en su transacción como `tracker_servicio`; el plazo de 90 días se calcula con `LEAST(p_ahora, now())`, así que un reloj adelantado de la API no borra de más (`0021:226-241`). Corre en convivencia (no usa la capacidad de escritura) y la prueba verifica el borde exacto de 90 días, el lote a lote y que con otra pasada en curso no borra (`mapa_gps.rs:294-360`).

## Pruebas que pasarían aunque el código estuviera mal

- `r2_ingesta_sin_secreto_o_apagado_es_401` afirma el `code`, no el cuerpo idéntico: como el error es una sola variante, el mensaje es el mismo por construcción, pero la prueba no lo fija.
- `r2_ingesta_fuera_de_rango_es_400_nunca_500` no cubre longitud fuera de rango, identificador vacío, números enormes (`1e400`), JSON profundo ni claves repetidas; `r2_ingesta_cuerpo_grande…` cubre el 413 y el 415, no el 400 de JSON inválido.
- `r2_ingesta_pasado_el_limite_es_429` prueba un solo origen y el valor de `Retry-After` no se afirma: si el límite fuese global en vez de por origen, la prueba seguiría en verde (la de unidad sí distingue orígenes).
- `r3_retencion_purga_por_lotes_y_no_dos_a_la_vez` no cubre un error a mitad de lote, la cancelación con la llave tomada (hallazgo 4) ni el apagado.
- No hay prueba de que la IP del límite salga bien detrás de un proxy (hallazgo 1) ni del tope de memoria (hallazgo 3).

## Supuesto

- Que el despliegue va tras Traefik/Dokploy, como dice `docs/stack.md` y `compose.produccion.yml`. Si el receptor se expusiera directo, el hallazgo 1 cambia (cada IP su bucket) pero el 3 empeora.

# Informe 8 — correcciones del receptor GPS y la purga (20, tracker-sq2)

Origen: `cruce-gps.md` y `encargo-8-sq2.md`. Sin commit. Base `tracker_dev_20_sq2` en `127.0.0.1:5437`, `CARGO_TARGET_DIR=api/target/sq2`, `CARGO_BUILD_JOBS=3`, `--test-threads=2`. El receptor ya estaba en `git log` (`8edb85b`) antes de editar.

## Archivos

- `api/src/gps/mod.rs`: el limitador propio se cambia por el de la 19 (`LimitePublico` de `api/src/limite.rs`, con la cadena de proxies de `API_PROXIES_DE_CONFIANZA` y el mapa acotado con desalojo), en dos ventanas: reportes autenticados (600/min) y fallos (60/min).
- `api/src/routes/gps.rs`: la IP sale de `ConnectInfo` más todas las `X-Forwarded-For` solo si la conexión es de un proxy de confianza; los fallos y los autenticados gastan cuotas distintas; el cuerpo se lee con el lector estricto (rechaza claves repetidas y NUL).
- `api/src/config.rs`: con `GPS_PROVEEDOR=http`, un secreto de menos de 32 caracteres da error de configuración sin mostrar el valor.
- `api/src/gps/retencion.rs`: la llave advisory pasa a `pg_try_advisory_xact_lock` dentro de la transacción de cada lote; una cancelación o un error ya no devuelven al pool una conexión con la llave tomada.
- `api/tests/mapa_gps.rs`: pruebas nuevas y el `Retry-After` afirmado.
- `docs/conventions.md`, `.env.example`, `docs/security.md`: mínimo del secreto, proxies para el receptor y ventanas separadas.

La `0021` no cambió: el hallazgo 5 no procedía (PostgreSQL ordena `NaN` arriba) y solo agregué la prueba que lo fija.

## R-id → prueba

| R-id | Prueba |
|---|---|
| R2 (origen tras el proxy, dos orígenes) | `mapa_gps.rs::r2_origen_detras_del_proxy_y_dos_origenes` |
| R2 (los fallos no gastan la cuota del proveedor) | `mapa_gps.rs::r2_los_fallos_no_gastan_la_cuota_del_proveedor` |
| R2 (secreto corto no arranca) | `mapa_gps.rs::r2_un_secreto_corto_impide_arrancar_y_no_se_muestra` |
| R2 (JSON estricto: repetidas, NUL, profundo, 1e400, inválido, identificador vacío, longitud) | `mapa_gps.rs::r2_cuerpo_json_estricto` |
| R2 (`Retry-After` del límite) | `mapa_gps.rs::r2_ingesta_pasado_el_limite_es_429` |
| R2 (la guarda SQL de `NaN`) | `mapa_gps.rs::r2_la_guarda_sql_detiene_nan_porque_postgres_lo_ordena_arriba` |
| R3 (cancelar no deja la llave tomada) | `mapa_gps.rs::r3_una_pasada_cancelada_no_deja_la_llave_tomada` |
| R2 (unidad: origen y clase) | `gps::pruebas::r2_el_limite_cuenta_por_origen_y_por_clase` |

## Comandos y resultados reales

- `createdb tracker_dev_20_sq2` y migraciones de este worktree aplicadas en `tracker-pruebas-19` (hasta `21/migrate mapa en vivo`).
- `cargo test --test mapa_gps -- --test-threads=2` → **14 passed, 0 failed**.
- `cargo test --lib gps::` → **5 passed** (dominio y limitador).
- `cargo test --lib` completa → 100 passed, 4 failed en `domain::mapa::pruebas` por un cambio **sin commit de otro agente** en `api/src/domain/mapa.rs`; no los toqué.
- `bash scripts/format --check` de los archivos tocados → «OK formato al día».

## Seis mutaciones (la prueba que las nota)

| Mutación | Resultado |
|---|---|
| M1: `ip_del_cliente` ignora `X-Forwarded-For` | Detectada: `r2_origen_detras_del_proxy_y_dos_origenes` falla |
| M2: los fallos cuentan en la ventana del proveedor | Detectada: `r2_los_fallos_no_gastan_la_cuota_del_proveedor` falla |
| M3: sin mínimo de longitud del secreto | Detectada: `r2_un_secreto_corto_impide_arrancar_y_no_se_muestra` falla |
| M4: vuelve la llave de sesión sin soltarse al cancelar | Detectada: `r3_una_pasada_cancelada_no_deja_la_llave_tomada` falla |
| M5: el lector estricto deja pasar el NUL | Detectada: `r2_cuerpo_json_estricto` falla (500 en vez de 400) |
| M6: los reportes autenticados no gastan cuota | Detectada: `r2_los_fallos_no_gastan_la_cuota_del_proveedor` falla |

Todas revertidas. Una variante de M5 que cambiaba el lector estricto por `serde_json::from_slice` **no** cambió el resultado: el derive de serde ya rechaza un campo conocido repetido; el lector estricto sigue haciendo falta para el NUL (y para objetos anidados).

## Notas y dudas

- **Lector JSON.** El de `routes/envio.rs` es privado de su módulo y `routes/envio.rs` no es mío: dejé una copia local en `routes/gps.rs` con la misma regla. Si se quiere compartir, el dueño de `envio.rs` debe exponerlo y la copia se retira.
- **Dos pasadas de purga.** Con la llave por transacción de lote, dos pasadas podrían alternar lotes; cada lote es seguro (`SKIP LOCKED`) y el borrado total no se duplica. La prueba de «dos a la vez» (llave tomada por otra sesión) sigue en verde.
- **`NaN`.** La guarda de la 0021 sí lo detiene (PostgreSQL lo ordena arriba); la prueba nueva lo fija llamando la función como `tracker_servicio`.
- Lo probado es solo de este worktree con datos sintéticos; no hay nada que espere datos del dueño del proyecto en estas correcciones.

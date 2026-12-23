# impl: trazas-intermitentes

Fecha: 2026-12-23

## Causa

Hipótesis confirmada. `r2_todo_token_que_no_cumple…` perdía el evento «token de Clerk rechazado» (`api/src/clerk/verificador.rs`) por el estado global de `tracing`, no por un error de la API. Secuencia en `tracing-core` 0.1.37:

1. `capturar_trazas` crea su suscriptor. `Dispatch::new` llama a `register_dispatch`, que deja `has_just_one = true` porque es el único vivo, y recalcula el interés de los eventos **ya registrados**. El del rechazo todavía no lo está.
2. `r3_cien_kid_desconocidos…`, en otro hilo y sin captura, emite primero ese evento. `DefaultCallsite::register` pide `rebuilder()` y recibe `Rebuilder::JustOne`, que no recorre los suscriptores vivos: usa `get_default` **del hilo que registra**.
3. Ese hilo no tiene suscriptor ni hay uno global, así que `get_default` entrega `NONE` y el evento queda en `Interest::never` para todo el proceso.
4. El hilo que captura emite el evento, lee `never` y no lo entrega.

La siguiente llamada a `capturar_trazas` recalcula todos los intereses. Por eso la falla sale en el primer caso, «sin cabecera», y desaparece al reintentar.

## Archivos

- `api/tests/comun/clerk.rs` — `capturar_trazas` instala una sola vez (`Once`) un suscriptor global de nivel DEBUG que escribe en `std::io::sink`. Desde entonces hay al menos dos suscriptores vivos durante cada captura, se consultan todos, y un hilo sin suscriptor propio usa el global. Cubre a los seis archivos que capturan trazas.
- `api/tests/captura_trazas.rs` — regresión determinista. Está sola en su binario: junto a otras capturas del mismo proceso, el rojo dependería del orden.

Sin cambios en `api/src`, ni reintentos, esperas, menos hilos o aserciones más débiles. Ninguna prueba instala otro suscriptor global (los únicos `init()` están en `api/src/main.rs`); si alguna lo hiciera, `expect` lo diría.

## Evidencia

Regresión: sin la corrección falla con `la captura perdió el evento: ""` (0 en vez de 1); con ella pasa.

`auth_token` repetido con el binario de antes y el de después, a la vez y con 4 hilos de prueba:

| Selección | Antes | Después |
|---|---|---|
| `r2_todo` + `r3_cien` (el par que compite) | 29 fallas de 129 (22 %) | 0 de 132 |
| Todo menos `r4_la_salud` | 2 de 63 | 0 de 63 |
| `r2_`, `r4_sin`, `r3_si` | 0 de 147 | 0 de 146 |
| Las 17 pruebas, en serie | no se repitió en serie | 0 de 17 |

Todas las fallas de «antes» en la tabla son `no nombra sin_cabecera`, la del CI. La segunda y la tercera fila no bastan para comparar; la que prueba la mejora es la primera.

Otras cinco suites, tres corridas cada una, todas en verde: `administracion_usuarios` (18 pruebas), `convivencia_escritura` (2), `enlaces_acceso` (22), `mensajes_avisos` (13), `notificaciones_planificaciones` (22).

`cargo clippy --locked --all-targets -- -D warnings`, `cargo fmt --check` y `bash scripts/format --check` de los dos archivos: sin errores.

Una primera medición se descartó: varias copias de `auth_token` contra el mismo PostgreSQL chocaban en `r4_la_salud…`, porque `sqlx::test` da el mismo nombre de base a cada copia. Por eso las repeticiones en paralelo la omiten.

## No verificado

- `./init.sh` completo y el CI: le tocan al reviewer.
- Queda una ventana teórica, leída en el código y no observada: un registro que ya estaba en curso en otro hilo justo cuando se instala el suscriptor global por primera vez podría escribir `never` después. Solo puede pasar en la primera captura de cada proceso.

Commit de la corrección: `4e685cb`.

# review: trazas-intermitentes

Fecha: 2026-12-23
Veredicto: APROBADO
Commit revisado: `a1720c3` (corrección en `4e685cb`), contra `origin/main`.

Arreglo pedido por el humano, sin entrada en `feature_list.json`: no lleva spec, R-ids ni trazabilidad (C4 a C6 no aplican).

## Causa, comprobada en `tracing-core` 0.1.37

Es la que describe el implementer (`src/callsite.rs` y `src/dispatcher.rs`):

- `Dispatchers::register_dispatch` deja `has_just_one = true` con un solo suscriptor vivo. Entonces `rebuilder()` devuelve `JustOne`, y su `for_each` solo consulta `get_default`, el del hilo que registra.
- En un hilo sin suscriptor, `get_default` entrega `NONE`, cuyo `register_callsite` responde `Interest::never`. Ese valor vale para todo el proceso hasta el siguiente recálculo.
- El registro del CI (run 51264504833, intento 1) coincide: la captura estaba viva, porque contenía una línea DEBUG de `hyper_util`, y solo faltaba el evento del rechazo, en el caso «sin cabecera».

Con la corrección, el suscriptor global no se libera nunca (`set_global_default` lo deja fijo), así que durante cada captura hay al menos dos vivos y `has_just_one` queda en `false`. El registro pasa a consultar a todos bajo el candado de lectura, que excluye al recálculo de una captura nueva.

## Pruebas propias

| Comprobación | Sin la corrección | Con la corrección |
|---|---|---|
| `captura_trazas` | falla: `la captura perdió el evento: ""` (0 en vez de 1) | pasa |
| `r2_todo` + `r3_cien`, 200 corridas, 4 procesos a la vez | 92 fallas, todas `no nombra sin_cabecera` | 0 fallas |
| `auth_token` completo (17 pruebas), en serie | no se repitió | 25 de 25 en verde |

Para «sin la corrección» se restauró por un momento `api/tests/comun/clerk.rs` de `origin/main` y se volvió a dejar como estaba; el árbol quedó limpio.

## Riesgo residual

Es real, pero no bloquea.

Antes del primer suscriptor el nivel máximo del proceso es `OFF` y las macros no registran nada. La ventana se abre cuando `Dispatch::new` del suscriptor global sube el nivel a DEBUG y se cierra cuando `set_global_default` lo publica. Para perder un evento, otro hilo tiene que calcular `never` en ese tramo y además quedar detenido hasta después del recálculo de la captura que sigue. Solo cabe en la primera captura de cada proceso.

Se midió con una prueba temporal, no versionada: hilos que emiten sin pausa 64 eventos distintos mientras el proceso hace su primera captura.

| Variante | Procesos | Con pérdida |
|---|---|---|
| Sin suscriptor global | 6000 | 6000 |
| Corrección entregada (4, 15 y 64 hilos) | 7500 | 0 |
| Global con nivel `OFF` (4, 15 y 64 hilos) | 7500 | 0 |

Hay una corrección del mismo tamaño que cierra la ventana: que el suscriptor global use `LevelFilter::OFF` en vez de `Level::DEBUG`. Según el código, el nivel máximo no subiría hasta que ya hay dos suscriptores registrados. La medición no distingue las dos variantes. No se comprobó con la suite.

## Trazas sin tokens ni datos personales

No se debilitan. Las aserciones no cambiaron y cada captura sigue viendo solo su hilo: la regresión comprueba que el evento de otro hilo no entra. El global escribe en `std::io::sink`. Una aserción negativa podía pasar por un evento perdido; eso ahora es menos probable.

Sin choque con otro suscriptor global: en `api/` los únicos `init()` son los dos de `api/src/main.rs`, que las pruebas no ejecutan dentro de su proceso. Si una prueba futura instalara otro antes, el `expect` lo diría.

## Checklist

- [x] C2: sin features en curso; `progress/current.md` es la plantilla.
- [x] C3: nada en `api/src`; solo una utilidad de pruebas y una prueba.
- [ ] C4, C5, C6: N/A, sin spec. La regresión existe y falla sin la corrección.
- [x] C7: no reemplaza nada.
- [x] C8: auditoría limpia en `./init.sh`; sin secretos ni datos personales en el diff ni en los mensajes de commit, por lectura y búsqueda de patrones. Sin entradas externas nuevas.
- [ ] C9: N/A, no cambia dependencias.
- [x] C10: `scripts/format --check` al día en los dos archivos.
- [ ] C11: N/A, sin interfaz ni textos de producto.
- [x] Sin reintentos, esperas, `--test-threads=1` ni aserciones debilitadas.

## Hallazgos

Bloqueantes: ninguno. Importantes: ninguno.

Menor:

- `api/tests/comun/clerk.rs:361`: con nivel DEBUG queda la ventana descrita arriba; con `LevelFilter::OFF` se cerraría. Opcional.

## Output de ./init.sh

Completo, código de salida 0, con base propia (`tracker-revision-trazas`, ya eliminada).

```
cargo test: 91 bloques de resultados, 1015 ok, 0 fallas, 1 ignorada
  (r7_nonce_en_el_indice_generado_por_vite: requiere el build de Vite en web/dist)
vitest: Test Files 127 passed (127), Tests 1301 passed (1301)
✅ Tests pasados (446 s)
✅ Lint sin errores
✅ Código con formato
✅ Typecheck sin errores
✅ Sin vulnerabilidades sobre el umbral (o solo riesgos aceptados y vigentes)
✅ Todo verde. Listo para trabajar.
```

Avisos ajenos a este cambio: falta `shfmt`, perfil de stack y grafo desactualizados.

## No verificado

- El CI de GitHub sobre esta rama y Playwright.
- `gitleaks`: no está instalado en este equipo.
- Repeticiones de las otras cinco suites que capturan trazas: corrieron una vez, dentro de `./init.sh`.

# Informe — correcciones de la revisión de la 19, parte API

Fuente: `progress/review_enlace-publico-seguimiento.md` (hallazgos 1, 2, 6,
11b y 15) y las enmiendas del 2026-12-16 en `requirements.md` (R4, R7, R8,
R9). Sin commits, como piden las reglas comunes. No se tocó
`web/src/lib/ui/` ni `web/e2e/` (los cambios que se ven ahí en el árbol son
de los otros dos encargos de esta misma revisión, en paralelo).

Base: `tracker_union` (5437) ya tenía aplicada la `0016` anterior, así que
se creó **`tracker_union_rev`** en el mismo servidor, con las migraciones
del árbol (0001–0016, con la `0016` ya corregida), y todo se corrió contra
ella. La `0016` se editó en su sitio, como manda el encargo.

## Contrato primero (R7)

Hecho antes que el resto, para que la web pueda avanzar:

- `0016_enlaces.sql`: `tracker_enlace_publico` devuelve además
  `mostrar_mapa boolean` (el permiso del enlace) y cada tramo trae su
  `estado` real en el JSON interno.
- `api/src/casos/seguimiento_publico/ver_publico.rs`: `VistaPublica` suma
  `mostrar_mapa: bool` y `tramo_en_curso: Option<i64>`, calculado con la
  regla de Mis viajes (`web/src/lib/dominio/viajes.ts::tramoEnCurso`:
  primero `en_curso`, si no el primer `pendiente`, si no el último; `None`
  sin tramos). Se calcula aunque `mostrar_horarios` esté apagado, porque
  el estado viaja interno en el JSON y no se serializa por tramo.
- `api/src/routes/seguimiento_publico.rs`: `VistaDelEnlace` suma siempre
  `mostrar_mapa: bool` y `tramo_en_curso: Option<i64>`. Nada más se agregó:
  la lista cerrada de claves sigue exacta (actualizada en las pruebas con
  los dos campos nuevos; `estado` no sale en el cable).
- `pnpm --dir web generar:api` regenerado y
  `progress/enlace-publico-seguimiento/contrato-2-listo.md` creado (una línea).

Pruebas: `ver_publico.rs::r7_tramo_en_curso_sigue_la_regla_de_mis_viajes_aun_sin_horarios`
(unitaria del caso) y las listas cerradas de
`api/tests/enlaces_publico.rs::r7_vista_filtrada_por_permisos_y_lista_cerrada`
y `::r7_el_regreso_real_sale_solo_con_horarios` en verde con las claves
nuevas; `api/tests/enlaces_acceso.rs::r7_r8_la_funcion_solo_devuelve_lo_visible_y_permitido`
actualizada en su aserción de la función cruda (adonde `estado` sí llega).

## Hallazgo 1 (R8, R9): token no UTF-8

`ver` recibe ahora `Result<Path<String>, PathRejection>`: el límite se
registra primero (como siempre) y el rechazo se trata como formato
inválido, con el mismo 404 único. Pruebas:

- `api/tests/enlaces_publico.rs::r8_los_cuatro_casos_dan_el_mismo_404`:
  `%FF` entra en la lista de tokens y da el cuerpo exacto del 404.
- `api/tests/enlaces_limite.rs::r9_token_no_utf8_cuenta_para_el_limite_y_da_el_404_unico`:
  120 peticiones a `/api/v2/s/%FF` dan el 404 único y la 121ª, 429.

## Hallazgo 2 (R9): cabeceras en el servidor completo

- `api/src/routes/cabeceras.rs`: `Referrer-Policy` salió de la capa
  `overriding` y quedó como `if_not_present` con el valor global de
  siempre (`strict-origin-when-cross-origin`): la ruta pública fija
  `no-referrer` adentro y ya nadie lo pisa. Las demás rutas conservan su
  cabecera exacta (probado en el servidor completo con `/api/v2/salud`).
- `api/src/routes/web.rs`: el HTML de `/s/*` (índice de la SPA) lleva
  `Referrer-Policy: no-referrer` y `X-Robots-Tag: noindex, nofollow`
  desde la primera respuesta, antes de que React monte nada.
- Pruebas sobre el **servidor completo** (router + capa global + web con
  un build mínimo), con valores exactos:
  `api/tests/enlaces_publico.rs::r9_servidor_completo_fija_referrer_y_robots_en_api_y_html`
  (200 y 404 de la API, el HTML de `/s/<token>`, el 429 tras 120 peticiones
  y que `/api/v2/salud` conserva `strict-origin-when-cross-origin`) y
  `::r9_servidor_completo_con_la_base_caida_responde_503_con_las_cabeceras`
  (503 con pool cerrado y las mismas cabeceras). La prueba anterior de
  cabeceras del router a secas ahora exige el valor exacto
  `no-referrer` en vez de «que exista».

## Hallazgo 6 (R9): `Retry-After` hacia arriba

`api/src/limite.rs`: la denegación por ventana llena usa `segundos_hasta`
(como las otras dos), no `as_secs().max(1)`. Prueba:
`api/src/limite.rs::r9_retry_after_redondea_hacia_arriba_y_al_vencer_entra`
(a los 0,5 s anuncia 60; a los 59,5 s anuncia 1; a los 60 s la petición
entra).

## Hallazgo 11b: `pg_temp` al final del `search_path`

Prueba: `api/tests/enlaces_publico.rs::r8_la_funcion_publica_deja_pg_temp_al_final_del_search_path`
— lee `proconfig` de `tracker_enlace_publico` y exige
`search_path = pg_catalog, public, pg_temp` con `pg_temp` de último. Si
alguien quita `pg_temp` del final (o mueve el orden), la prueba falla. El
código actual ya lo traía bien; no hizo falta tocar la función en esto.

## Hallazgo 15: aviso por proxies mal escritos

`api/src/limite.rs`: `desde_entorno` cuenta las entradas no vacías que
`Red::leer` no entiende y, si hay alguna, suelta un `tracing::warn!` solo
con el conteo (nunca los valores). No detiene el servidor. Prueba:
`api/src/limite.rs::r9_entradas_invalidas_de_proxies_se_cuentan_sin_valores`.

## Documentación (punto 7)

- `docs/despliegue.md` («El enlace público detrás de Traefik», punto 2):
  ahora dice que el servidor responde `no-referrer` en `/s/*` y
  `/api/v2/s/*` desde la primera respuesta (también 404/429/503), así que
  el token ya no viaja en el `Referer` de los recursos; y que eso **no**
  basta con el registro de accesos, que sigue guardando la ruta pedida —
  la exclusión de ambas rutas y la comprobación con un enlace de prueba
  siguen siendo necesarias.
- `docs/security.md` (fila de `GET /api/v2/s/{token}`): la afirmación de
  `no-referrer` ahora es cierta en el servidor completo, y se anota que
  el HTML de `/s/*` lleva las mismas cabeceras desde la primera respuesta.

## Resultados reales

Con `DATABASE_URL=postgres://tracker:tracker@localhost:5437/tracker_union_rev`
y `CARGO_BUILD_JOBS=4`:

- `cargo test --test enlaces_acceso --test enlaces_fase --test enlaces_limite --test enlaces_publico --test enlaces_validacion --test auth_rls --test lectura_openapi --test convivencia_web`:
  **81 pasadas, 0 fallidas** (11+16+3+8+7+22+7+7 por binario; 1 ignorada en
  `convivencia_web`, la de `#[ignore]` que ya traía).
- `cargo test --lib`: **85 pasadas** (incluye el límite y el caso público).
- `cargo clippy --all-targets -- -D warnings`: limpio.
  `cargo fmt --check`: 0. `bash scripts/format` sobre lo tocado: aplicado.
- `pnpm --dir web generar:api` (hecho primero, arriba): sin error, contrato
  regenerado con los dos campos nuevos.

No se corrió la suite completa de Rust ni Playwright, como mandan las
reglas comunes. Archivos tocados: `db/migrations/0016_enlaces.sql`,
`api/src/db/seguimiento_publico.rs`,
`api/src/casos/seguimiento_publico/ver_publico.rs`,
`api/src/routes/seguimiento_publico.rs`, `api/src/routes/cabeceras.rs`,
`api/src/routes/web.rs`, `api/src/limite.rs`,
`api/tests/enlaces_publico.rs`, `api/tests/enlaces_limite.rs`,
`api/tests/enlaces_acceso.rs`, `web/src/lib/api/{openapi.json,tipos.ts}`
(regenerados), `docs/despliegue.md`, `docs/security.md`,
`progress/enlace-publico-seguimiento/contrato-2-listo.md` y este informe.

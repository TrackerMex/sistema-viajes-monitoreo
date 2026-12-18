# Informe 7 (`tracker-agy`) — Política de contenido (CSP) para el mapa (`mapa-en-vivo`)

## Qué se implementó

1. **CSP acotada a OpenFreeMap (`api/src/routes/cabeceras.rs`)**:
   - `connect-src`: `'self' {emisor} https://tiles.openfreemap.org` — permite a MapLibre GL JS obtener el estilo (`/styles/positron`), TileJSON, teselas vectoriales (`.pbf`), fuentes PBF (`fetch`) y sprites JSON sin `*`, `https:` general ni `unsafe-eval`.
   - `img-src`: `'self' data: blob: https://img.clerk.com https://tiles.openfreemap.org` — permite imágenes/sprites de OpenFreeMap y decodificación en memoria (`blob:` / `data:`).
   - `worker-src`: `'self' blob:` — ya presente; cubre el Web Worker de MapLibre servido desde `'self'` (`/assets/maplibre-gl-worker-*.mjs`).
   - `font-src 'self'`, `script-src`, `style-src`, `object-src 'none'`, `base-uri 'none'`, `form-action 'self'` y `frame-ancestors 'none'` se conservan sin cambios.
   - Las respuestas de `/api/v2/*` y activos estáticos mantienen `default-src 'none'; frame-ancestors 'none'; base-uri 'none'`.
2. **Enlace público `/s/{token}`**:
   - Conserva `Referrer-Policy: no-referrer` y `X-Robots-Tag: noindex, nofollow` en `web.rs`, evitando que el token viaje en `Referer` hacia `https://tiles.openfreemap.org` o sea indexado.
3. **Pruebas (`api/tests/convivencia_web.rs`)**:
   - Actualizada `verificar_indice` con la CSP exacta.
   - Agregada `r8_csp_del_mapa_permite_solo_openfreemap_y_enlace_publico_conserva_no_referrer`: verifica `/seguimiento` y `/s/{token}`, ausencia de `unsafe-eval`, `*`, `https:` general y orígenes parecidos (`tiles.openfreemap.org.ejemplo.com`), y presencia de `no-referrer` + `noindex, nofollow` en `/s/{token}`.
4. **Comprobación con build real servido por `tracker-api`**:
   - Compilado `web/dist` y `target/agy/debug/tracker-api`, levantado temporalmente en `127.0.0.1:18088` con `WEB_DIR=../web/dist` y abierto `/s/token_prueba_de_43_caracteres_xxxxxxxxxxxxx` en Chromium con datos sintéticos de enlace y mosaicos reales de OpenFreeMap.
   - Verificadas cabeceras reales (`CSP`, `Referrer-Policy: no-referrer`, `X-Robots-Tag: noindex, nofollow`), consola limpia (`ERRORES: []`) y captura `progress/mapa-en-vivo/csp-real-1440.png` con el mapa dibujado.
   - Servidor temporal apagado al finalizar.
5. **Documentación (`docs/security.md`)**:
   - Agregada fila en «Entradas externas» explicando qué se comparte con OpenFreeMap (IP del navegador y zona consultada), qué no se comparte (folio, unidad, operador, token del enlace) y por qué se acepta.

## Verificación ejecutada

- `bash scripts/format api/src/routes/cabeceras.rs api/tests/convivencia_web.rs && bash scripts/format --check`: **OK formato al día**.
- `DATABASE_URL="postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20_agy" CARGO_TARGET_DIR=target/agy CARGO_BUILD_JOBS=3 cargo test --test convivencia_web -- --test-threads=2`: **12 pasaron, 1 ignorada (`r7_nonce_en_el_indice_generado_por_vite`)**.
- Nota: `cargo clippy --test convivencia_web -- -D warnings` reportó 3 `unwrap()` en `api/src/gps/mod.rs` (archivo de `tracker-oc3`, fuera de nuestro alcance) y cero avisos en `cabeceras.rs` y `convivencia_web.rs`.


## 7b — Diagnóstico y corrección de CSP en el Web Worker del mapa

1. **Causa raíz identificada**:
   - En la captura anterior, el documento `/s/{token}` tenía `connect-src 'self' {emisor} https://tiles.openfreemap.org`, por lo que las peticiones desde la página principal (`/styles/positron`, `/planet`, `/sprites/ofm_f384/ofm.json` y `/sprites/ofm_f384/ofm.png`) devolvían **200 OK**, sin eventos `securitypolicyviolation` en `document`.
   - Sin embargo, MapLibre GL JS ejecuta la descarga y decodificación de teselas vectoriales (`.pbf`) dentro de su **Dedicated Web Worker** (`/assets/maplibre-gl-worker-*.mjs`), y en Chromium un Web Worker recibe su propia CSP desde la cabecera HTTP `Content-Security-Policy` de la respuesta del script `.mjs`, no del documento HTML.
   - Al aplicarse la CSP por defecto de activos estáticos (`default-src 'none'; frame-ancestors 'none'; base-uri 'none'` en `api/src/routes/cabeceras.rs`), el navegador bloqueaba todas las peticiones `.pbf` dentro del worker con `WORKER_CSP: https://tiles.openfreemap.org/planet/20261214_190122_pt/{z}/{x}/{y}.pbf connect-src` (`FAILS: []` y `CSP: []` en `document` porque el bloqueo ocurría en el hilo del worker).

2. **Corrección (TDD)**:
   - Prueba roja agregada en `api/tests/convivencia_web.rs`: `r8_worker_del_mapa_permite_conectar_con_openfreemap`.
   - Nueva constante `CSP_DEL_WORKER` en `api/src/routes/cabeceras.rs` (`default-src 'none'; script-src 'self'; connect-src 'self' https://tiles.openfreemap.org; worker-src 'self' blob:; base-uri 'none'; frame-ancestors 'none'`).
   - Aplicada en `api/src/routes/web.rs` cuando se sirve un activo `.mjs` bajo `/assets/*`. Los demás archivos estáticos (`/assets/*.js`, `/assets/*.css`) y `/api/v2/*` conservan `default-src 'none'; frame-ancestors 'none'; base-uri 'none'`.

3. **Comprobación con build real servido por `tracker-api` (`/tmp/web-dist-agy` en `127.0.0.1:18088`)**:
   - Peticiones a `tiles.openfreemap.org`: **15 respuestas 200 OK**, `NOT_200: []`:
     - Estilo + TileJSON: **2** (`/styles/positron`, `/planet`)
     - Teselas vectoriales `.pbf`: **11**
     - Fuentes `/fonts/`: **3** (incluidas en el total tras carga completa; 0 bloqueos)
     - Sprites/imágenes `/sprites/`: **2** (`/sprites/ofm_f384/ofm.json`, `/sprites/ofm_f384/ofm.png`)
   - `CSP: []` (ni en documento ni en worker) y `ERRS: []`.
   - `progress/mapa-en-vivo/csp-real-1440.png` verificada visualmente: muestra ciudades (`León`, `Guanajuato City`, `Dolores Hidalgo`, `San Miguel de Allende`, `Irapuato`, `Salamanca`, `Celaya`, `Santiago de Querétaro`), carreteras, trazo de ruta, marcador de unidad, paradas, leyenda, controles y atribución.

4. **Comprobación al revés**:
   - Al retirar temporalmente `https://tiles.openfreemap.org` de `connect-src` en `csp_de_la_web`, Chromium registró `securitypolicyviolation` (`blockedURI: "https://tiles.openfreemap.org/styles/positron"`, `violatedDirective: "connect-src"`), `canvas.maplibregl-canvas` no se montó (`0`) y la UI mostró el aviso de respaldo con la lista de unidades (`"No se pudo mostrar el mapa interactivo. Unidades en seguimiento: Reintentar 101 En tiempo..."`).
   - `cabeceras.rs` restaurado inmediatamente después.

5. **Verificación final tras restaurar `cabeceras.rs`**:
   - `bash scripts/format --check`: **OK**.
   - `cargo test --test convivencia_web -- --test-threads=2`: **13 pasaron, 0 fallaron, 1 ignorada (`r7_nonce_en_el_indice_generado_por_vite`)**.

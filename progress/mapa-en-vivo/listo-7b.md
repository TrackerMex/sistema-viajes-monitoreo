Listo 7b (`tracker-agy`):
- Identificada y corregida la causa raíz de la falta de teselas en `tracker-api`: los workers `.mjs` recibían `default-src 'none'` en `cabeceras.rs`/`web.rs` y bloqueaban los `.pbf` en `connect-src`.
- Agregada `CSP_DEL_WORKER` en `api/src/routes/cabeceras.rs`, aplicada a `.mjs` en `api/src/routes/web.rs`, y prueba `r8_worker_del_mapa_permite_conectar_con_openfreemap` en `api/tests/convivencia_web.rs`.
- Verificado en Chromium contra `tracker-api` real: 15 peticiones a `tiles.openfreemap.org` en 200 OK (estilo, TileJSON, `.pbf`, fuentes y sprites), `CSP: []`, `ERRS: []`, captura `progress/mapa-en-vivo/csp-real-1440.png` con calles y ciudades visibles, y comprobación al revés confirmando el respaldo sin caja vacía.
- `convivencia_web`: 13 pasaron, 0 fallaron, 1 ignorada.

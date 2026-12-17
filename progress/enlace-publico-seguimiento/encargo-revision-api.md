# Encargo: correcciones de la revisión de la 19, parte API

Reglas: `encargo-comun.md` de esta carpeta. Fuente: `progress/review_enlace-publico-seguimiento.md` y las enmiendas del 2026-12-16 en `specs/enlace-publico-seguimiento/requirements.md` (R4, R7, R8, R9).
PostgreSQL: `localhost:5437` (`DATABASE_URL=postgres://tracker:tracker@localhost:5437/tracker_union`). La `0016` todavía no está en `main`, así que se edita en su sitio; si la base ya la tenía aplicada, usa una base nueva en ese mismo servidor y dilo en el informe.

**Primero el contrato, para que la web avance:** agrega a `VistaDelEnlace` `mostrar_mapa: bool` y `tramo_en_curso: Option<i64>`, corre `pnpm --dir web generar:api` y crea `contrato-2-listo.md` con una línea.

1. **Contrato (R7).** `tramo_en_curso` sale del estado real de cada tramo con la regla de Mis viajes (en curso; si no, el primero pendiente; si no, el último), también sin `mostrar_horarios`. `mostrar_mapa` es el permiso del enlace. Cambia `tracker_enlace_publico` en la `0016` si hace falta. Nada más se agrega a la respuesta: la prueba de lista cerrada debe seguir exacta.
2. **Hallazgo 1 (R8, R9).** Un token que no es UTF-8 (`/api/v2/s/%FF`) da el 404 único y cuenta para el límite. El límite se registra antes de mirar el token.
3. **Hallazgo 2 (R9).** `Referrer-Policy: no-referrer` y `X-Robots-Tag: noindex` en el HTML de `/s/*` y en `/api/v2/s/*`, probados con su **valor exacto sobre el servidor completo** (con la capa global de `cabeceras.rs` y el servidor de la web), también en los 404, 429 y 503. Las demás rutas conservan su cabecera de siempre, con prueba.
4. **Hallazgo 6 (R9).** `Retry-After` hacia arriba en `limite.rs:282`, con prueba: pasado el tiempo anunciado, la siguiente petición entra.
5. **Hallazgo 11b.** Prueba que falle si `tracker_enlace_publico` pierde `pg_temp` al final de su `search_path`.
6. **Hallazgo 15.** Un valor mal escrito en `API_PROXIES_DE_CONFIANZA` deja un aviso claro al arrancar, sin imprimir el valor completo. Solo aviso: no detiene el servidor.
7. `docs/despliegue.md` y `docs/security.md`: que digan lo que de verdad pasa con el `Referer` y los registros del proxy.

No toques `web/src/lib/ui/` ni `web/e2e/`. Corre las pruebas de `enlaces_*`, `auth_rls`, `lectura_openapi`, `--lib`, y las que ejerzan `cabeceras.rs` y `web.rs`; `cargo clippy --all-targets -- -D warnings`; formato. Informe: `informe-revision-api.md` en esta carpeta, con cada hallazgo y su prueba (`archivo::nombre`).

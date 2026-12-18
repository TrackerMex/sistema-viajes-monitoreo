# Arranque de la 20 (2026-12-16)

La 19 ya está en `main` y esta rama sale de ahí. Esto manda sobre los encargos cuando no coincidan.

- **Worktree:** `.claude/worktrees/mapa-20`, rama `feat/mapa-en-vivo`.
- **PostgreSQL propio:** `postgres://tracker:tracker@127.0.0.1:5437/tracker_dev_20`.
- **Playwright:** parte 3 con `E2E_PUERTO=4188` y parte 4 con `E2E_PUERTO=4189`.
- **Quién:** partes 1 y 2, un subagente de Claude. Partes 3 y 4, agentes de herdr.
- **Compilación de Rust:** solo la hace quien lleva las partes 1 y 2, con `CARGO_BUILD_JOBS=4`.
- **`Cita` y ETA:** la vista pública y Mis viajes ya calculan el tramo en curso en el servidor (`tramo_en_curso`). La ETA es de ese tramo.

## Detalles de la revisión de la 19 que se resuelven aquí

Están en `progress/review_enlace-publico-seguimiento.md`, «Hallazgos nuevos».

| Detalle | Parte |
|---|---|
| C. Pruebas que fallen si `mostrar_mapa` sale siempre en `true` (en la función SQL y en Rust) y lista cerrada de claves por nivel, no mezclada | 2, antes de agregar `mapa` a la respuesta pública |
| A. Al cancelar «Desactivar enlace», el foco vuelve a ese botón y no a «Vista previa» | 4 |
| B. Tras «Guardar cambios», el foco no se pierde en `body` | 4 |
| D. Prueba de que la tabla pública abre en el tramo en curso | 4 |
| E. El encabezado enfocado usa el contorno de 2 px en acento | 4 |
| F. Las páginas de 404, 429 y 503 del enlace tienen encabezado de nivel 1 | 4 |

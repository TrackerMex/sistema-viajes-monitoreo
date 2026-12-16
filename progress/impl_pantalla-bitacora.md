# Bitácora general

16 de diciembre de 2026 · `feat/pantalla-bitacora` · versión `02e6104`

## Qué hace

- **Pantalla.** Monitoreo ve todos los eventos en una sola tabla: cuándo, quién, qué cambió y en qué viaje. Se filtra por fecha, persona, cliente, tipo y folio. Los filtros viven en la URL y se pueden compartir. Un cliente no la ve en el menú ni la puede abrir.
- **API.** `GET /api/v2/bitacora` devuelve la página de eventos, el total y las opciones de cada filtro. Solo lectura, con segundo factor y RLS.
- **Base.** La migración `0013` solo agrega índices. La medición está en `informe-medicion.md`.

## También cambió

- Cada parámetro de texto de la API declara su propio máximo. `tipo` admite 80 caracteres y los demás siguen en 100.
- El buscador del encabezado y el menú de la cuenta incluyen su texto visible en el nombre accesible. Se quitó la excepción de axe de la prueba de la Bitácora.
- Playwright acepta un puerto por worktree con `E2E_PUERTO`.

## Comprobaciones

- API: `bitacora_global` 13 y `lectura_openapi` 5.
- Web: 601 pruebas de Vitest. Playwright completo: 224 a 1440, 1024, 768 y 390 px.

## Verificación integral

Pendiente de anotar.

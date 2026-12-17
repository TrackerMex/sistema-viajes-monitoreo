# Bitácora general

16 de diciembre de 2026 · `feat/pantalla-bitacora` · versión `14d9f5f`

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

`./init.sh` completo sobre `9a16718`, con la base `tracker_dev_24`: código de salida 0. 499 pruebas de Rust y 601 de la web, todas pasan.

## Correcciones tras la primera revisión

La primera revisión pidió cuatro cambios y anotó otros cinco. Se resolvieron todos:

- **Fecha con índice (B1).** Los límites se convierten a `timestamptz`, porque la comparación con `date` no entra en el índice cuando hay RLS. Una prueba revisa el plan real con `tracker_app`.
- **Cambios legibles (B2).** Los objetos se abren por campo, las listas de ids se leen como cantidad y los estados usan su etiqueta. No salen ids internos ni JSON.
- **Filtros estables (B3, N3).** Un error inicial ya no desmonta la barra y una pausa al escribir no borra el espacio del folio.
- **Textos largos (B4, N5).** Una prueba de navegador mide que se partan a 390 y 1440 px.
- **Historial y límite (N2, N4).** «Atrás» regresa a la página o el filtro anterior. Al llegar a 10 000 páginas, la pantalla pide acotar los filtros.

Detalle en [`informe-correccion-api.md`](pantalla-bitacora/informe-correccion-api.md), [`informe-correccion-web.md`](pantalla-bitacora/informe-correccion-web.md) e [`informe-correccion-web-2.md`](pantalla-bitacora/informe-correccion-web-2.md).

## Verificación de la versión unida

`./init.sh` completo sobre `6850c25`, que ya incluye Administración (14), con un PostgreSQL propio: código de salida 0. Los conteos están en la revisión. La primera corrida falló en `entorno_dev` porque la base compartida de desarrollo no tenía aplicada la `0012`; se aplicó y se repitió.

## Última vuelta de correcciones

La segunda revisión dejó B2: el estado del GPS se veía como texto JSON. Se corrigió en `9b8ba4e`, junto con M1 a M6 y N5. R4 y R8 llevan una enmienda del leader: un evento sobre una cuenta muestra el nombre de esa cuenta (`entidad_nombre`), nunca el correo. La misma entrega hace exacta la búsqueda de «Cliente» en la prueba de navegador, que chocaba con la campana de la 12 (B6 de esa revisión). Detalle y comprobaciones: `progress/pantalla-bitacora/informe-correccion-final.md`.

La tercera revisión dejó B5: una nota que empieza con «[» salía como «Formato no reconocido». Se corrigió en `1f814e5`, junto con M7, M11, M12 y los requisitos que faltaban en los títulos de las pruebas. Detalle: `progress/pantalla-bitacora/informe-b5.md`.

## Pendiente, no bloquea

M8, M9 y M10 de la tercera revisión: con una navegación lenta en curso se puede perder un filtro o desfasar el campo Folio, y «Página siguiente» antes de 300 ms borra lo escrito.

## Cierre de la revisión

La cuarta revisión encontró que los estados de una incidencia salían como código interno. Las tres etiquetas viven ahora en `web/src/lib/dominio/estados.ts` y las comparten la bitácora y las vistas de incidencias (`14d9f5f`).

La quinta revisión aprobó la versión `b299555`: `./init.sh` con código 0, 591 pruebas de Rust y 697 de la web. Playwright completo pasó en la cuarta con 264 casos, y en la quinta se repitieron los 84 de las pantallas afectadas.

Queda para después: M8, M9, M10 y M13 de la [revisión](review_pantalla-bitacora.md). M13: la prueba de los estados usa una lista escrita a mano; quien agregue un estado en una migración debe agregarlo también ahí.

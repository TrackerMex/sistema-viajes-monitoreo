# Encargo: enlace público en la API (19, parte 2)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`.

Es la primera ruta de la app sin sesión. Trátala como lo más expuesto que tenemos:

- Los cuatro casos de R8 dan la misma respuesta, byte por byte, y tardan lo mismo a efectos prácticos. El formato se valida antes de tocar la base.
- El límite de R9 cuenta también los 404 y no crece sin tope en memoria: acota cuántas direcciones guarda y qué hace al llenarse. Prueba dos direcciones IPv6 de la misma red /64.
- `X-Forwarded-For` solo cuenta si la conexión viene de `API_PROXIES_DE_CONFIANZA`. Prueba una cabecera falsa, varias, y una mal formada.
- La respuesta se arma con una lista cerrada de campos. Una prueba recorre el JSON y falla si aparece cualquier clave que no esté en R7, con cada combinación de permisos.
- `Cache-Control: no-store`, `X-Robots-Tag: noindex` y `Referrer-Policy` en todas las respuestas, también en el 404 y el 429. El token no aparece en las trazas: revisa qué registra la capa de trazas con la URL.

Informe: `informe-2.md`, con la tabla R-id → prueba.

# Encargo: vista pública (19, parte 4)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Captura: `docs/referencia/capturas/15-enlace-publico.webp`.

- La ruta `/s/<token>` no carga Clerk, no consulta `/api/v2/fase` y no manda cabecera `Authorization`, aunque quien la abra tenga sesión. Una prueba de navegador comprueba que no sale ninguna petición fuera de `GET /api/v2/s/<token>`.
- El paquete de esa ruta no incluye Clerk ni pantallas internas. El límite del paquete principal (500 000 bytes, `web/src/salida-del-build.test.ts`) no se toca.
- El título de la pestaña no lleva datos del viaje. `noindex` y `referrer` como pide la spec.
- Sin mapa todavía: usa el `Vacio` de R10. Sin datos de mentira.
- Cuida la carga, el 404, el 429 con su espera y la caída de red: cada uno dice qué pasó y qué hacer.
- `TablaProgramadoVsReal` la usan otras pantallas: amplía su tipo sin cambiar lo que ellas muestran y corre sus pruebas.

Informe: `informe-4.md`, con capturas a 1440 y 390 px y la tabla R-id → prueba.

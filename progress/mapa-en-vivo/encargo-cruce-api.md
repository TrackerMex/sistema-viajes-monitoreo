# Encargo: revisión cruzada de las lecturas del mapa (20, tracker-agy), solo lectura

Commits `eea54a6` (R4 y R5) y `df1ae06` (R12). El autor sigue midiendo y cerrando la feature en este worktree: no edites nada ni corras pruebas aquí. Si ejecutas algo, hazlo en una copia **en el disco, no en `/tmp`** (se llenó hoy): `/home/pakotako/.cache/tracker-copias/agy-20`, con `git archive HEAD | tar -x`, y la base `tracker_dev_20_agy`.

1. **Contrato contra la web.** Campo por campo, lo que devuelven `GET /seguimiento-vivo`, `GET /viajes/{id}/mapa` y el `mapa` de `GET /s/{token}` contra lo que leen `web/src/lib/api/mapa.ts`, `MapaTracker`, `FichaUnidad`, `TablaUnidades`, `SeccionMapaDelViaje` y `VistaPublica`: nulos, unidades (m o km, s o min, km/h), zonas horarias, orden de la traza, viaje sin posición, sin coordenadas o con todos los tramos cancelados.
2. **Quién ve qué.** Cada rol por HTTP y por SQL como `tracker_app`: otro cliente, unidad reasignada, viaje en la papelera, enlace vencido, revocado o sin mapa. El enlace público no debe soltar económico, velocidad, historial ni identificadores que la spec no permita.
3. **Coherencia.** El mismo viaje en Seguimiento, en el detalle y en el enlace da el mismo estado, ETA y kilómetros, también en el límite exacto de 30 minutos y con `ts` en el futuro cercano.
4. **Rendimiento.** Consultas por petición (que no crezcan con el número de unidades), índices usados como `tracker_app` y tamaño de la respuesta con 300 unidades.
5. **Pruebas que pasarían con el código mal.** Cinco roturas en tu copia.

Entrega `cruce-api.md`: por hallazgo, gravedad, archivo y línea, reproducción y qué dice la spec. Separa lo ejecutado de lo supuesto. Luego `listo-cruce-api.md`.

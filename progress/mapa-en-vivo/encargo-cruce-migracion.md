# Encargo: revisión cruzada de la migración del mapa (20) — solo lectura

Worktree `mapa-20`. No edites código ni hagas commit: otros agentes trabajan aquí. Busca defectos reales, no estilo. Si necesitas ejecutar SQL, crea tu propia base `tracker_dev_20_rev` en `127.0.0.1:5437` y aplica las migraciones de este worktree.

Compara R1–R6 de `specs/mapa-en-vivo/requirements.md`, `design.md` y `contrato-previo.md` con `db/migrations/0021_mapa_en_vivo.sql`, `api/src/domain/eta.rs` y lo de ubicaciones (`casos/mapa/ubicaciones.rs`, `db/ubicaciones.rs`, `routes/ubicaciones.rs`, `tests/mapa_ubicaciones.rs`).

1. **Aislamiento:** posiciones, lugares y trayectos que un cliente pueda leer, contar o deducir de otro; también como `tracker_app` con RLS y con el rol perdido a media petición.
2. **Funciones:** `SECURITY DEFINER`, `search_path` con `pg_temp` al final, `EXECUTE` mínimo.
3. **Datos:** posiciones repetidas, fuera de orden, del futuro, con coordenadas 0,0 o fuera de México; unidad ambigua; económico con espacios o mayúsculas.
4. **Volumen:** `EXPLAIN` como `tracker_app` de la última posición de 200 unidades y del trayecto de un viaje, con un millón de posiciones sintéticas.
5. **ETA:** bordes, unidades y redondeos contra R4, con números calculados a mano.
6. **Pruebas que pasarían aunque el código estuviera mal.**

Entrega `progress/mapa-en-vivo/cruce-migracion.md`: por hallazgo, gravedad, archivo y línea, cómo se reproduce y qué dice la spec. Separa lo que ejecutaste de lo que supones.

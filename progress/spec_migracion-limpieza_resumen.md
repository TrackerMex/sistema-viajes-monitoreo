# Resumen de spec — `migracion-limpieza`

- **Requisitos escritos:** 8 (`R1`–`R8`) en `specs/migracion-limpieza/requirements.md` (`status: draft`, casilla de aprobación humana sin marcar).

## Dependencias con otras features

- **Prerrequisito obligatorio:** `migracion-corte` (id 17) en estado `done` y periodo de estabilidad transcurrido, con todos los endpoints de `docs/api-legacy.md` migrados o con retiro aprobado.
- **Artefactos que retira (de features 1, 2, 3, 4, 11, 22):** `legacy/` (submódulos), `api/src/importador/`, `sqlx/mysql`, `LEGACY_DATABASE_URL`, `tracker-api importar` y `clerk sincronizar`, sincronización de `migracion-convivencia-lectura`, `compose.linea-base.yml`, `compose.fixtures.yml`, `legacy-db` en `compose.dev.yml`, `db/dev/produccion/`, scripts de fixtures/volumen/línea base y pruebas exclusivas de MariaDB/importador.
- **Artefactos que conserva:** respaldo verificado de MariaDB, etiqueta git previa al retiro de `legacy/`, y los tests de paridad contra `api/tests/fixtures/paridad/` desacoplados de MariaDB y corriendo sobre PostgreSQL.

## Huecos de API detectados

No aplica (feature de retiro, respaldo, métricas finales y cierre a `mode: normal`).

## Preguntas para el humano (con recomendación)

1. **Periodo de estabilidad antes de apagar PHP (`R1`):** después de `migracion-corte`, ¿cuántos días de operación estable exigimos antes de ejecutar `migracion-limpieza`? **Recomendación:** 14 días.
2. **Retención y ubicación del archivo de respaldo de MariaDB (`R2`):** ¿dónde se archiva el volcado verificado de MariaDB y por cuánto tiempo? **Recomendación:** 1 año en almacenamiento de respaldos fuera del servidor de producción (cifrado y con acceso restringido).
3. **Aviso a los clientes al apagar PHP (`R3`):** ¿se avisa a los clientes antes de dar de baja las URLs viejas de Bitácora/Planificador? **Recomendación:** avisar con 7 días de anticipación y dejar redirección temporal hacia la app nueva durante 30 días.

## Decisiones (2026-12-16)

- **N55, N56, N57 (`R1`–`R3`):** periodo de estabilidad fijado en **14 días**, archivo de respaldo final de MariaDB por **1 año** cifrado y con acceso restringido fuera de producción, y aviso a clientes con **7 días** de anticipación más redirección temporal de **30 días**. Se eliminaron las marcas `(pregunta N)`.

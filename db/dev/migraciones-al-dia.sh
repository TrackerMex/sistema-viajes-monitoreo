#!/bin/sh
# Healthcheck de la base de desarrollo: sana solo si PostgreSQL acepta
# conexiones por TCP y tiene aplicadas con éxito tantas migraciones como
# archivos .sql hay en /migraciones.
set -eu

pg_isready -q -h 127.0.0.1 -p 5432 -U "$POSTGRES_USER" -d "$POSTGRES_DB"

esperadas=$(find /migraciones -maxdepth 1 -name '*.sql' | wc -l)
aplicadas=$(psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -tAc \
  "SELECT count(*) FROM _sqlx_migrations WHERE success")

[ "$aplicadas" -eq "$esperadas" ]

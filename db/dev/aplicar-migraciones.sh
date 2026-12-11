#!/bin/sh
# Aplica las migraciones pendientes de /migraciones (db/migrations montado)
# con sqlx-cli. compose.dev.yml lo ejecuta cada vez que arranca el contenedor
# (post_start): espera a que PostgreSQL acepte conexiones por TCP, lo que
# deja fuera al servidor temporal con el que la imagen inicializa la base.
set -eu

url="postgres://${POSTGRES_USER}:${POSTGRES_PASSWORD}@127.0.0.1:5432/${POSTGRES_DB}"

espera=0
until pg_isready -q -h 127.0.0.1 -p 5432 -U "$POSTGRES_USER" -d "$POSTGRES_DB"; do
  espera=$((espera + 1))
  if [ "$espera" -ge 180 ]; then
    echo "aplicar-migraciones: PostgreSQL no aceptó conexiones en 180 s" >&2
    exit 1
  fi
  sleep 1
done

exec sqlx migrate run --source /migraciones --database-url "$url"

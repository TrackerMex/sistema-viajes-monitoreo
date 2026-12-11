# PostgreSQL 18 + PostGIS 3.7 para desarrollo y CI, con sqlx-cli para aplicar
# db/migrations con `sqlx migrate run`: el mismo camino que en producción, no
# docker-entrypoint-initdb.d (specs/migracion-preparacion/design.md).

# sqlx-cli se compila con la misma versión de SQLx que usa api/ y sobre la
# misma versión de Debian que la imagen final (trixie), por la glibc.
FROM rust:1.100.1-slim-trixie AS sqlx-cli
RUN cargo install sqlx-cli \
    --version 0.9.1 \
    --locked \
    --no-default-features \
    --features rustls,postgres

FROM postgis/postgis:18-3.7

# La imagen crea PostGIS, topology y tiger en la base al iniciarla. Aquí la
# extensión la crea 0001_base.sql, igual que en una base de producción vacía.
RUN rm -f /docker-entrypoint-initdb.d/10_postgis.sh

COPY --from=sqlx-cli /usr/local/cargo/bin/sqlx /usr/local/bin/sqlx
COPY --chmod=0755 aplicar-migraciones.sh /usr/local/bin/aplicar-migraciones
COPY --chmod=0755 migraciones-al-dia.sh /usr/local/bin/migraciones-al-dia

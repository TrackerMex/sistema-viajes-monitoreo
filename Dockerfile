# Imagen de producción de tracker (migracion-convivencia-lectura, R1 y R2).
# Tres etapas: compila la web y la API y deja solo el binario, la web servida
# y lo que trae distroless. Sin shell ni herramientas en la etapa final.

FROM node:26.14.0-trixie-slim AS web
# La imagen de Node 26 ya no incluye Corepack. Solo se obtiene el gestor
# fijado antes de copiar los manifiestos. Las dependencias las instala pnpm.
RUN npx --yes --package pnpm@12.26.0 -c 'ln -s "$(command -v pnpm)" /usr/local/bin/pnpm' && pnpm --version
WORKDIR /src
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
COPY web/package.json ./web/
RUN --mount=type=cache,id=pnpm-store,target=/root/.local/share/pnpm/store \
    pnpm install --frozen-lockfile
COPY web ./web
ARG VITE_CLERK_PUBLISHABLE_KEY
RUN pnpm --dir web build

FROM rust:1.100.1-slim-trixie AS api
ENV SQLX_OFFLINE=true
WORKDIR /src
COPY api ./api
COPY db/migrations ./db/migrations
# Evitar reutilizar el binario de otro checkout si las fechas del código
# preceden a las del caché compartido. Conservar las dependencias compiladas.
RUN --mount=type=cache,id=cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=api-target,target=/src/api/target,sharing=locked \
    cd /src/api && cargo clean --release --locked -p tracker-api && \
    cargo build --release --locked && mkdir -p /out && cp target/release/tracker-api /out/tracker-api

FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd
COPY --from=api /out/tracker-api /app/tracker-api
COPY --from=web /src/web/dist /app/web
ARG TRACKER_VERSION
ENV API_ADDR=0.0.0.0:8080 WEB_DIR=/app/web TRACKER_VERSION=$TRACKER_VERSION
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["/app/tracker-api"]

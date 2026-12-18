# Encargo 2 — ETA, rutas de mapa y contrato OpenAPI (`mapa-en-vivo`, R4–R7)

Lee primero `progress/mapa-en-vivo/encargo-comun.md`, `progress/mapa-en-vivo/contrato-previo.md`, `specs/mapa-en-vivo/requirements.md` (R4–R7) y `specs/mapa-en-vivo/design.md`. Depende de los tipos/tablas de la Parte 1 (`0021_mapa_en_vivo.sql`, `ubicaciones`, `posiciones_gps`).

## R-ids

- **R4:** cálculo en servidor de `km_restantes` (`ST_Distance` × `FACTOR_SINUOSIDAD = 1.25`), `avance_pct` (`0..100`), `velocidad`, `detenido` (`velocidad <= 2` con GPS reciente <= 30 min) y `eta` en `America/Mexico_City` (velocidad reciente si `> 10 km/h`; si `<= 10 km/h`, promedio de `60 km/h`; `null` si falta posición o geocodificación).
- **R5:** `GET /api/v2/seguimiento-vivo` y `GET /api/v2/viajes/{id}/mapa` (`Cache-Control: no-store`, aislamiento por `Usuario.clientes` + RLS, `404 no_encontrado` en viaje ajeno o en papelera, aviso «Falta georreferenciar esta ruta personalizada.» si faltan coordenadas).
- **R6:** `GET /api/v2/ubicaciones` y `PATCH /api/v2/ubicaciones/{id}` (solo monitoreo; `403 sin_permiso` para roles cliente; `400 datos_invalidos` en coordenadas fuera de rango).
- **R7 (contrato y ampliación pública R12):** añadir el campo opcional `mapa` a `GET /api/v2/s/{token}` (`seguimiento_publico.rs`) **solo** cuando `mostrar_mapa` sea `true` y `estado == "en_curso"`, y regenerar `openapi.json` y `web/src/lib/api/tipos.ts`.

## Archivos permitidos

- `api/src/domain/eta.rs` (nuevo) y `api/src/domain/mod.rs`
- `api/src/casos/mapa/seguimiento_vivo.rs`, `viaje_mapa.rs`, `ubicaciones.rs`, `mod.rs` (nuevos)
- `api/src/casos/seguimiento_publico/ver_publico.rs` (ampliación `mapa`)
- `api/src/routes/mapa.rs`, `api/src/routes/ubicaciones.rs` (nuevos)
- `api/src/routes/seguimiento_publico.rs`, `api/src/routes/mod.rs`, `api/src/routes/openapi.rs`
- `api/tests/mapa_en_vivo.rs` (nuevo)
- `web/src/lib/api/openapi.json` y `web/src/lib/api/tipos.ts` (regenerados con `pnpm generar:api`)

## Archivos prohibidos

- `db/migrations/**`, `api/src/gps/**`, `api/src/routes/gps.rs` (son de la Parte 1)
- Cualquier archivo de `web/src/lib/ui/**` o `web/src/routes/**` (son de las Partes 3 y 4)

## Orden de trabajo (TDD)

1. **Prueba roja R4:** pruebas unitarias en `api/src/domain/eta.rs` verificando `FACTOR_SINUOSIDAD = 1.25`, umbral único de velocidad (`> 10 km/h` usa reciente; `<= 10 km/h` usa `60 km/h`), `detenido` (`<= 2 km/h` con GPS `<= 30 min`), `avance_pct` acotado a `[0, 100]` y `null` cuando falta posición o destino.
2. **Implementación R4:** `api/src/domain/eta.rs`.
3. **Prueba roja R5/R6/R12 público:** en `api/tests/mapa_en_vivo.rs`, prueba:
   - `401 sin_sesion`, `403 doble_factor_requerido` en monitoreo, `403 sin_permiso` para cliente en `/api/v2/ubicaciones`;
   - aislamiento por cliente en `/seguimiento-vivo` y `404 no_encontrado` en `/viajes/{id}/mapa` de otro cliente o papelera;
   - `Cache-Control: no-store`;
   - ruta sin geocodificar devuelve «Falta georreferenciar esta ruta personalizada.» y `eta: null`;
   - `GET /api/v2/s/{token}` devuelve `mapa: null` si `mostrar_mapa = false` o si `estado != "en_curso"`, y nunca expone teléfono ni `cliente_id`.
4. **Implementación R5/R6/R7:** casos, rutas, `openapi.rs`, `pnpm generar:api` y `cargo sqlx prepare` si aplica.

## Trampas conocidas

- **Forma exacta de JSON:** respeta los nombres y tipos de `progress/mapa-en-vivo/contrato-previo.md` para no romper el trabajo paralelo de las Partes 3 y 4.
- **Extractores y RLS:** todo rechazo de extractor sale como `{ "error": { "code", "message" } }`; perder el rol a media petición da `403`, no `500`. Un cliente nunca ve ni deduce la posición de otro cliente.
- **Contrato único:** solo esta parte ejecuta `pnpm generar:api`; al terminar, crea `progress/mapa-en-vivo/contrato-listo.md` avisando a las Partes 3 y 4.

## Comprobación y entrega

- `cargo test --manifest-path api/Cargo.toml --test mapa_en_vivo`
- `cargo test --manifest-path api/Cargo.toml` (pruebas unitarias de `domain::eta`)
- `cargo clippy --manifest-path api/Cargo.toml --all-targets -- -D warnings`
- `bash scripts/format && bash scripts/format --check`
- Escribe tu informe en `progress/mapa-en-vivo/informe-2.md` (y `progress/mapa-en-vivo/contrato-listo.md` al publicar `tipos.ts`).

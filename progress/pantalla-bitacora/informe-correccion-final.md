# Informe — Corrección final de `pantalla-bitacora` (24)

## Cambios aplicados

### 1. B2 (`R8`) — `gps_estado` como texto JSON y todas las formas de eventos
- `web/src/lib/dominio/gpsManual.ts`: se añadió `esJsonGpsReconocido` reutilizando `CLAVES_GPS` y `ALIAS_GPS`.
- `web/src/lib/dominio/bitacora.ts`:
  - `gps_estado` en formato JSON (como lo guarda `api/src/casos/monitoreo.rs:190`) se interpreta con `gpsDe` y emite una línea por cada concepto que cambió usando `CLAVES_GPS` y las etiquetas `Pendiente` / `Validado` / `No aplica`.
  - El texto libre heredado sigue leyéndose (`Estado GPS: <antes> → <después>`).
  - Cualquier texto JSON no reconocido o malformado nunca se muestra crudo (`Estado GPS: Formato no reconocido` / `Formato no reconocido`).
  - `estado` solo aparece si cambió (si `antes` es un objeto sin `estado`, como en `guardar_gps`, no emite `Estado: — → En curso`).
  - Se revisaron los escritores de eventos en `api/src/casos/`, `api/src/cli/` y `db/migrations/` y se cubrieron sus formas en `bitacora.test.ts` (ninguna línea contiene `{`, ``web/src/lib/ui/BitacoraGeneral.tsx` y `web/src/routes/_monitoreo/bitacora.tsx`:
  - **M1:** cuando cambia la URL por otra vía («Atrás», enlace «Bitácora», «Limpiar filtros») antes de 300 ms o durante una navegación lenta, se cancela `temporizadorFolio.current`, se limpia `folioPendienteRef.current = null` y se sincroniza `folioLocal` con la URL. `limpiar()` también limpia `folioPendienteRef.current`.
  - **M5:** al reintentar tras un error inicial (`cargando && !datos && !error && !rangoInvalido`), se muestra `<Esqueleto etiqueta="Cargando eventos de la bitácora" />`.
  - **M6:** la columna Usuario usa `min-w-48` y `break-words` en lugar de `wrap-anywhere`, evitando partir «Administrador» a media palabra a 1440 px.
  - **M3** en `web/src/lib/dominio/bitacora.ts`: `rol` usa `textoRol` (`administracion.ts`), `origen` usa `ETIQUETAS_ORIGEN` (`Pendiente`, `Decisión`, `Heredado`, `Nativo`), se agregó `Salida de patio real` (y `Cita de carga real`, `Salida de carga real`, `Descarga real`), y se omiten líneas `— → —`.
  - **M4 y N5:** se añadieron pruebas en `web/src/lib/dominio/bitacora.test.ts`, `web/src/routes/_monitoreo/-bitacora.test.tsx` y `web/e2e/bitacora.spec.ts` (incluyendo `{ exact: true }` en `getByLabel("Cliente")` y demás filtros).

### 3. M2 (`R4`, `R8`) — `entidad_nombre` en API, contrato, web y documentación
- `api/src/db/eventos.rs` y `api/src/routes/bitacora.rs`: `LEFT JOIN usuarios u ON e.entidad = 'usuario' AND u.id = e.entidad_id` en el CTE `detalle` (sobre las ≤50 filas ya paginadas, sin tocar el plan por fecha de `visibles`), exponiendo `entidad_nombre: Option<String>` con `#[serde(skip_serializing_if = "Option::is_none")]` (nunca correo; se omite si la cuenta no existe o la entidad no es `usuario`).
- `web/src/lib/ui/BitacoraGeneral.tsx`: muestra `· {evento.entidad_nombre}` junto a la acción cuando llega.
- Contrato regenerado con `pnpm --dir web generar:api`, actualizado `docs/api-v2.md` y `specs/pantalla-bitacora/traceability.md` (con `pendiente` en el commit).

---

## Pruebas ejecutadas y resultados

| Comprobación | Resultado |
|---|---|
| `DATABASE_URL=postgres://tracker:tracker@localhost:5434/tracker CARGO_BUILD_JOBS=4 cargo test --test bitacora_global` | **16 passed, 0 failed** (incluye `r4_r14_filtro_de_fecha_en_index_cond_bajo_rls` y `r4_r8_nombre_de_cuenta_afectada_en_eventos_de_usuario`) |
| `cargo test --test lectura_openapi` | **6 passed, 0 failed** (incluye `r27_el_contrato_de_la_web_esta_al_dia`) |
| `cargo clippy --all-targets -- -D warnings` | **0 warnings, 0 errors** |
| `bash scripts/format --check` | **OK formato al día** (`oxfmt` 510 archivos, `rustfmt` 200 archivos, `shfmt` 2 archivos) |
| `pnpm --dir web typecheck` | **0 errors** |
| `pnpm --dir web lint` (`oxlint --deny-warnings`) | **0 warnings, 0 errors** (246 archivos) |
| `pnpm --dir web exec vitest run` | **79 test files passed, 689 tests passed** (incluye `bitacora.test.ts` 16/16, `-bitacora.test.tsx` 24/24 y `BitacoraViaje.test.tsx` 16/16) |
| `E2E_PUERTO=4174 pnpm --dir web test:e2e e2e/bitacora.spec.ts` | **24 passed (47.5s)** (incluye `M1 y M6: cancelar Folio al navegar antes de 300 ms y no partir «Administrador» a 1440 px` en los 4 proyectos) |

### Nombres exactos de las pruebas nuevas / actualizadas
- `api/tests/bitacora_global.rs::r4_r8_nombre_de_cuenta_afectada_en_eventos_de_usuario`
- `web/src/lib/dominio/bitacora.test.ts::B2/R8: gps_estado como texto JSON (forma exacta de monitoreo.rs:190) muestra conceptos y oculta estado sin cambio`
- `web/src/lib/dominio/bitacora.test.ts::B2/R8: gps_estado conserva texto libre heredado y oculta JSON no reconocido`
- `web/src/lib/dominio/bitacora.test.ts::B2/M3: todas las formas de api/src/casos, cli y migrations son legibles sin llaves, corchetes ni guiones bajos`
- `web/src/lib/dominio/bitacora.test.ts::M4/R8: una lista de objetos tampoco muestra JSON crudo`
- `web/src/routes/_monitoreo/-bitacora.test.tsx::M1: cambiar URL por otra vía antes de 300 ms cancela el temporizador de Folio y limpia el campo`
- `web/src/routes/_monitoreo/-bitacora.test.tsx::M1: limpiar filtros durante una navegación lenta limpia folioPendienteRef`
- `web/src/routes/_monitoreo/-bitacora.test.tsx::M2: muestra entidad_nombre junto al evento solo cuando llega`
- `web/src/routes/_monitoreo/-bitacora.test.tsx::M4 y N5: limpiar cancela temporizador, escribir usa replace=true, y el salto de línea aplica en folio, cambios y usuario`
- `web/src/routes/_monitoreo/-bitacora.test.tsx::M5: al reintentar tras un error inicial muestra el esqueleto de carga`
- `web/src/lib/ui/BitacoraViaje.test.tsx::R29: muestra evento de seguimiento con regla, motivo y fecha formateada` (actualizada a `/salida de patio real/i`)
- `web/e2e/bitacora.spec.ts::M1 y M6: cancelar Folio al navegar antes de 300 ms y no partir «Administrador» a 1440 px`

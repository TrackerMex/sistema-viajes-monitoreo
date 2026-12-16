# Informe: cierre de la pantalla Bitácora (24)

Worktree: `.claude/worktrees/bitacora-24`. Base: `DATABASE_URL=postgres://tracker:tracker@localhost:5433/tracker_dev_24`. Sin commit.

## Archivos modificados

- `web/src/lib/auth/pantallas-existentes.test.tsx`: se incluye «Bitácora» en la lista esperada de los dos roles de monitoreo (`admin` y `monitorista`) y se comprueba que ambos roles de cliente (`cliente_lector` y `cliente_editor`) siguen viendo únicamente `["Mis viajes", "Mis solicitudes"]`.
- `api/src/routes/parametros.rs`: `Formato::Texto { maximo, regla }` permite declarar el máximo y su regla por parámetro; se expone `parametros::TEXTO` para conservar el tope de 100 sin cambiar el comportamiento de los demás parámetros.
- `api/src/routes/viajes.rs`: `q` y `monitorista` usan `parametros::TEXTO` (sin cambios funcionales).
- `api/src/routes/bitacora.rs`: `folio` usa `parametros::TEXTO` y `tipo` declara `Formato::Texto { maximo: 80, regla: "debe tener de 1 a 80 caracteres sin contar los espacios de los lados" }`; se retira la comprobación posterior redundante.
- `api/tests/bitacora_global.rs`: se agrega la prueba roja→verde para `tipo` > 80 caracteres (tanto 101 como 81 antes de `limite=0`) y las pruebas de `desde` solo y `hasta` solo.
- `web/src/lib/ui/BuscadorViajes.tsx`: se retira `aria-label` del botón para que su nombre accesible provenga de su texto visible («Buscar viaje, unidad…», con el `<kbd>` en `aria-hidden="true"`), cumpliendo `label-content-name-mismatch` (WCAG 2.5.3) sin cambiar lo visual.
- `web/src/lib/ui/MenuCuenta.tsx`: se reemplaza `aria-label="Menú de la cuenta"` por `<span className="sr-only">Menú de la cuenta</span>` dentro del `DropdownMenuTrigger` junto al `<Avatar decorativo />`, conservando el nombre accesible «Menú de la cuenta» y la apariencia visual sin activar `label-content-name-mismatch`.
- `web/src/lib/ui/MarcoApp.test.tsx`: la aserción de iniciales en `R41: el disparador es un botón de 44 × 44 con el avatar decorativo` consulta `[data-slot="avatar"]?.textContent` (`"AP"`).
- `web/e2e/bitacora.spec.ts`: se elimina `.disableRules(["label-content-name-mismatch"])` en la corrida de axe de página completa.

## Requisitos y pruebas nuevas

| Requisito | Prueba |
|---|---|
| `sistema-de-diseno` R33 (menú con Bitácora solo en monitoreo) | `web/src/lib/auth/pantallas-existentes.test.tsx::R33: el layout de admin con MarcoApp, su destino «Inicio» y la página con EncabezadoPagina`, `...::R33: el layout de monitorista con MarcoApp...`, `...::R33: el layout de cliente_lector con MarcoApp...`, `...::R33: el layout de cliente_editor con MarcoApp...` |
| `pantalla-bitacora` R2 (tope de 80 para `tipo` en `parametros::leer`) | `api/tests/bitacora_global.rs::r2_tipo_rechaza_mas_de_80_caracteres_antes_que_otros_parametros` |
| `pantalla-bitacora` R4 (`desde` solo y `hasta` solo en límite CDMX) | `api/tests/bitacora_global.rs::r4_desde_solo`, `api/tests/bitacora_global.rs::r4_hasta_solo` |
| `pantalla-bitacora` R15 / WCAG 2.5.3 (`label-content-name-mismatch` activo) | `web/e2e/bitacora.spec.ts::sin violaciones de axe completo ni desbordamiento horizontal de página` |

## Comandos ejecutados y resultados reales

- `pnpm --dir web test`: **71 archivos, 601 pruebas aprobadas** (0 fallas).
- `pnpm --dir web typecheck`: **0 errores** (`tsc --noEmit`).
- `pnpm --dir web lint`: **0 advertencias y 0 errores** (`oxlint --deny-warnings`, 224 archivos).
- `E2E_PUERTO=4174 pnpm --dir web test:e2e`: **224 pruebas aprobadas** en 8.1m (0 fallas).
- `DATABASE_URL=postgres://tracker:tracker@localhost:5433/tracker_dev_24 cargo test --manifest-path api/Cargo.toml --test bitacora_global --test lectura_openapi`: **`bitacora_global` 13/13 aprobadas; `lectura_openapi` 5/5 aprobadas**.
- `cargo clippy --manifest-path api/Cargo.toml --all-targets -- -D warnings`: **limpio** (sin advertencias ni errores).
- `cargo test --manifest-path api/Cargo.toml --lib`: **59/59 aprobadas**.
- `bash scripts/format --check web/src/lib/auth/pantallas-existentes.test.tsx web/src/lib/ui/BuscadorViajes.tsx web/src/lib/ui/MenuCuenta.tsx web/src/lib/ui/MarcoApp.test.tsx web/e2e/bitacora.spec.ts api/src/routes/parametros.rs api/src/routes/viajes.rs api/src/routes/bitacora.rs api/tests/bitacora_global.rs`: **OK formato al día** (`oxfmt`: 5 archivos, `rustfmt`: 4 archivos).

## Dudas y lo que falta

Ninguna. Todos los puntos de `encargo-cierre.md` quedaron implementados, formateados y verificados.

# Informe de la unión total: la 15 (portal) con la 19 (enlace), ya con la 14, la 24 y la 12

Worktree `todo-union` (rama `integracion/todo`), unión de `integracion/portal` (15) con `integracion/enlace` (19). Sin commit, sin push y sin cancelar la unión: el commit lo hace el leader. Ningún archivo quedó en conflicto (`git diff --name-only --diff-filter=U` vacío) y no hay marcas `<<<<<<<`/`>>>>>>>` en el árbol. Leídos `informe-union-15.md`, `informe-nombres.md` (R7 con `entidad_nombre` en catálogos, de la 15) e `informe-union-19.md`.

## Cómo se resolvió cada archivo en conflicto

- `api/src/routes/mod.rs`: quedan los dos módulos nuevos, `empalmes` (15) y `enlaces` (19), en orden alfabético de la lista.
- `api/src/routes/openapi.rs`: la lista de imports es la unión exacta de ambos lados (`contactos`, `empalmes`, `enlaces`, `numeros_emergencia`, `operadores`, `programacion`, `rutas_frecuentes` y `seguimiento_publico` conviven sin repetir ninguno); las rutas registradas ya venían auto-unidas con portal y enlace a la vez.
- `api/tests/auth_rls.rs`: dos bloques. En las políticas `INSERT` quedan `unidades`, `operadores` y `directorio_monitoreo` (15) más `enlaces` (19), y la expectativa de `bitacora_eventos` sube de 5 a **6** porque a la quinta política (`evento_portal`, 0015) se suma la sexta (`evento_enlace`, 0016) — ver «Prueba cambiada». En las de `UPDATE` quedan `unidades`, `operadores`, `directorio_monitoreo` y `enlaces`, junto a la `notificacion_lecturas` ya presente.
- `api/tests/convivencia_rol_api.rs`: se conserva el ensayo del enlace público de la 19 (la función `tracker_enlace_publico` corre como el dueño) además del ensayo de administración que ya traía la rama de la 15; el lado 15 del bloque venía vacío.
- `db/migrations/README.md`: secciones en orden numérico, `0015_portal_cliente.sql` (15) seguida de `0016_enlaces.sql` (19), en el sitio que ocupaba el conflicto (tras la 0014 ya unida).
- `progress/current.md`: queda la versión de la 15, como manda el encargo.
- `web/src/lib/api/openapi.json` y `web/src/lib/api/tipos.ts`: no se unieron a mano; se tomó un lado y se regeneraron con `generar:api` tras compilar (el resultado trae las rutas y esquemas de las dos features).
- `web/src/lib/dominio/bitacora.ts`: el mapa de etiquetas de campo conserva las dos listas — las del portal de la 15 (ruta, origen, destino, lugar de carga, económico, placas, etc.) y las del enlace de la 19 (`mostrar_mapa`, `mostrar_horarios`, `mostrar_operador`, `vence_el`) —; las etiquetas de acción ya venían auto-unidas con ambos lados (`viaje_creado`…, `enlace_creado`…) y `token`/`token_hash`/`url` siguen ocultos.
- `web/src/lib/dominio/bitacora.test.ts`: quedan las dos pruebas nuevas de cada lado (las formas reales de los eventos del portal y la de los eventos del enlace sin token ni URL). La concatenación dejó sin cerrar el primer `it(...)` (su cierre quedaba del lado común del conflicto); se repuso el `});` que faltaba para que el archivo compile.

## Lo que git unió solo (revisado, sin cambios)

- **`api/src/routes/mod.rs` y `respuestas.rs`**: el portal conserva su grupo `portal()` con `solo(...)` y su `Allow` explícito por ruta y el límite de cuerpo de 1 MiB en `POST`/`PATCH` de viajes (`LimiteDelCuerpo::VIAJE_COMPLETO`); el enlace con sesión conserva sus rutas en `enlaces::rutas()` (405 de su módulo, 64 KiB) y la ruta pública `seguimiento_publico::rutas()` sigue sin sesión, con su límite por IP (`LimitePublico`, 120/min con `Retry-After`) y su `method_not_allowed_fallback`, fuera del grupo de lectura. Las lecturas nuevas de la 15 (`/empalmes`, `/numeros-emergencia`, `/rutas-frecuentes`) quedaron en el grupo de lectura con `solo_get` (405 con `Allow: GET`) y `no-store`, como el resto.
- **`api/src/routes/openapi.rs`**: `paths(...)` trae a la vez las operaciones del portal (`empalmes::listar`, programación, catálogos) y las del enlace (`enlaces::{crear,ver,actualizar,revocar}`, `seguimiento_publico::ver`), y la descripción ya dice que toda ruta salvo `/salud` y `/s/{token}` pide sesión.
- **Listas de roles e `entidad_nombre`** (informe-nombres): el `COALESCE` de `db/eventos.rs` que rellena `entidad_nombre` para `unidad`/`operador`/`contacto`/`ruta` venía de la 15 y quedó intacto; la pantalla general ya lo muestra junto a la acción.
- **Mis viajes**: la pantalla conserva la condición R14 de la 19 (el editor solo ve «Compartir seguimiento» en viajes de sus clientes) y debajo las acciones de la 15 (Duplicar viaje, Agregar tramo y, si algún tramo es corregible hoy, Corregir programación), como se comprueba abajo.

## Pruebas nuevas y cambiadas

- `api/tests/portal_union_enlaces.rs::union_un_viaje_del_portal_se_comparte_y_abre_por_el_enlace` (nueva): el editor crea un viaje por la ruta real del portal (`POST /viajes` de la 15), crea su enlace por la ruta de la 19 (`POST /viajes/{id}/enlaces` con clave idempotente) y abre la vista pública sin sesión (`GET /api/v2/s/{token}`), que responde 200 con el folio del viaje creado, un tramo, operador y horarios por los permisos dados, y sin el token ni `token_hash` en el cuerpo.
- `web/e2e/union-mis-viajes.spec.ts::union-15+19: en Mis viajes conviven las acciones del portal y «Compartir seguimiento»` (nueva): en la misma página, con `cliente_editor` en viaje de su cliente, comprueba que están «Compartir seguimiento», «Duplicar viaje» y «Agregar tramo» (y «Corregir programación» tras ellas si el tramo es corregible), que el orden en el documento es Compartir → Duplicar → Agregar (→ Corregir), que no hay desborde horizontal en ningún ancho (1440/1024/768/390), que `<Esc>` cierra el diálogo del enlace y devuelve el foco al botón, y que «Agregar tramo» lleva a Planificar y al volver Mis viajes sigue mostrando ambas cosas. (Las acciones del portal son enlaces a la pantalla de Planificar, no diálogos; el único diálogo en la página es el del enlace, y su foco al cerrar es lo que se comprueba.)
- `api/tests/auth_rls.rs`: la expectativa de políticas `INSERT` de `bitacora_eventos` para `tracker_app` pasa de 5 a 6, porque en la unión se suman la política del portal (0015) y la del enlace (0016). Sin este cambio la prueba queda roja con `left: 6, right: 5` (así se encontró, corriéndola).

Ninguna otra prueba se modificó: las de la 15 y las de la 19 venían auto-unidas y pasan tal cual.

## Resultados reales (en este orden)

1. `pnpm --dir web install --frozen-lockfile --offline`: termina sin tocar el lockfile. (También se inicializaron los submódulos `legacy/` desde la caché local, sin los cuales no compilan las pruebas que incluyen el seed SQL; no forman parte del diff.)
2. `CARGO_BUILD_JOBS=3 cargo clippy --all-targets -- -D warnings`: sin avisos. `cargo fmt --check`: exit 0.
3. `CARGO_BUILD_JOBS=3 pnpm --dir web generar:api`: contrato regenerado con las rutas de las dos features (sin diff pendiente tras `git add`). `pnpm --dir web build`: OK y regeneró `routeTree.gen.ts` sin cambios pendientes; el chunk principal `index` pesa 491,74 kB, bajo el límite de 500 000 bytes.
4. `pnpm --dir web typecheck`: sin errores. `pnpm --dir web lint`: sin avisos. `pnpm --dir web test`: **94 archivos, 965 pruebas, todas pasan** (incluida `salida-del-build` y las dos pruebas de bitácora del portal y del enlace).
5. API contra `tracker_todo` (`DATABASE_URL=postgres://tracker:tracker@localhost:5435/tracker_todo`), **una a la vez** y sin tocar otra base:
   - `cargo test --test portal_union_enlaces`: **1/1** (la nueva de la unión).
   - `cargo test --test auth_rls`: **16/16** (tras ajustar la expectativa a 6 políticas, arriba).
   - `cargo test --test convivencia_rol_api`: **2/2**.
   - `cargo test --test lectura_openapi`: **7/7**.
   No se corrió la suite completa de Rust, como pide el encargo.
6. `E2E_PUERTO=4184 pnpm --dir web test:e2e e2e/mis-viajes.spec.ts e2e/union-mis-viajes.spec.ts`: **20 pasan, 0 fallidas** en los cuatro anchos (1440/1024/768/390).
7. `bash scripts/format --check`: «OK formato al día» (tras formatear `db/migrations/README.md`, que la resolución había dejado con el espaciado pegado entre secciones). `git diff --check` y `git diff --cached --check` limpios; cero archivos en estado `U` y cero marcas de conflicto.

## Lo que quedó sin comprobar

- La suite completa de Rust (`cargo test` entero) y el resto de specs de Playwright no se corrieron: el encargo limita la API a las cuatro suites señaladas (base compartida con un revisor) y Playwright a `mis-viajes` y la prueba nueva. Las demás las corre el revisor.
- Las migraciones 0012–0016 no se aplicaron contra una base nueva en esta sesión: la base `tracker_todo` ya venía creada y migrada; su convivencia se comprueba corriendo las suites de arriba (RLS, convivencia y la cruzada portal→enlace pasan sobre ella).
- El límite por IP y las cabeceras de la ruta pública en vivo (concurrencia real) no se ejercitaron contra un servidor levantado; quedan cubiertos por las pruebas de la 19 ya existentes y por la inspección del registro de rutas de arriba.

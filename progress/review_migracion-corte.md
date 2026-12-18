# Revisión independiente — migracion-corte (17)

Revisor: tracker-oc3 (solo lectura y corridas; sin editar código de la app).
Versión revisada: `19ecca3` (rama `feat/migracion-corte`), tras el cierre de
tracker-oc4 (árbol limpio confirmado con `git status` y agente idle antes de
lanzar la corrida pesada). Base: `tracker_dev_17` en el PostgreSQL de 5433.

**Veredicto: CAMBIOS** — un solo hallazgo bloqueante, de formato (abajo). Todo
lo demás de esta corrida quedó en verde; el Playwright completo y la auditoría
no se alcanzaron porque el init se detuvo en el gate de formato.

---

## Segunda corrida — cierre (sobre `9c4ad65`)

Fecha: 2026-12-18
Versión revisada: `9c4ad65` (`19ecca3` + arreglo de formato `9c4ad65`, rama
`feat/migracion-corte`, worktree `corte-17`), tras el cierre de tracker-oc4
(árbol limpio y agente idle confirmados antes de lanzar cada corrida).
Base: `tracker_dev_17` en el PostgreSQL de 5433 (plantilla migrada con el
migrador del árbol antes de la primera corrida) · Playwright: `E2E_PUERTO=4177`.

**VEREDICTO FINAL: APROBADO**

### Evidencia de la segunda corrida

- **`./init.sh` completo sobre `9c4ad65`** (`DATABASE_URL=…5433/tracker_dev_17
  CARGO_BUILD_JOBS=4 E2E_PUERTO=4177`, desacoplado con log en disco):
  **VERDE** (exit `0`): build, `cargo test` completo (849 s, 0 failed, con
  `convivencia_escritura` 2/2, `importaciones_paridad` 3/3 y
  `lectura_openapi` 8/8 entre ellas), Vitest completo (**1301 passed**,
  127 archivos), lint, **formato** (el arreglo de `9c4ad65` dejó
  `domain/corte.rs` en verde), typecheck y auditoría de dependencias
  (0 vulnerabilidades sobre el umbral).
- **Playwright completo** (`E2E_PUERTO=4177 pnpm --dir web test:e2e`, 13.4 min):
  **591 passed, 0 failed, 77 skipped** (exit `0`). Las capturas regeneradas se
  restauraron con `git restore 'progress/**/*.png'`.
- El único hallazgo bloqueante de la primera corrida (rustfmt en
  `domain/corte.rs`) quedó corregido en `9c4ad65` y verificado por el gate de
  formato de esta corrida. No quedan hallazgos abiertos de esta revisión; lo
  que sigue siendo solo de producción (ventana, staging real, cese en
  proveedores y firmas) está en la checklist de `docs/corte-decisiones.md`, como
  asienta la sección anterior.

## Evidencia de esta corrida

`./init.sh` completo (`DATABASE_URL=…5433/tracker_dev_17 CARGO_BUILD_JOBS=4
E2E_PUERTO=4177`, sin recrear contenedores), precedido de aplicar las
migraciones del árbol a la plantilla `tracker_dev_17` (estaba vacía: `entorno_dev`
no encontraba `_sqlx_migrations`; se aplicaron con el migrador del propio
árbol, sin tocar Docker):

- Entorno, dependencias, coherencia del harness y **build**: verdes.
- **`cargo test` completo: verde** (866 s, 0 failed en todas las suites,
  incluidas `corte_*`, `convivencia_*`, `esquema_paridad`, `auth_rls` y
  `entorno_dev` ya con la plantilla migrada).
- **Vitest completo: 1301 passed, 0 failed** (127 archivos) y **lint** (`oxlint
  --deny-warnings`): verdes.
- **Formato (`scripts/format --check`): FALLÓ** — único rojo de la corrida:
  `rustfmt` marca `api/src/domain/corte.rs` sin formato en tres hunks
  (`:222`, `:234`, `:244`; condiciones largas que rustfmt parte en varias
  líneas). El init salió con `1` ahí y no ejecutó las etapas siguientes
  (Playwright completo ni auditoría de dependencias), así que de esta corrida
  no hay conteo de Playwright que asentar: no se inventa ninguno.
- Árbol limpio al cerrar (las capturas no se tocaron porque Playwright no corrió).

## Verificación contra los acceptance criteria de `feature_list.json` (17)

| Criterio | Estado en esta revisión |
|---|---|
| Cada endpoint de `docs/api-legacy.md` con equivalente o decisión de retiro aprobada | **Cumplido en local.** Inventario cotejado: 84 ids, 78 con equivalente y 6 sin sustituto; los 15 retiros/deprecaciones individuales (9, 28, 39, 41, 42, 47, 48, 50, 51, 52, 55, 56, 57, 69, 71) están aprobados por fila en `docs/corte-decisiones.md` §Retiros (R2, trazabilidad de la feature). |
| Ensayo completo en staging con conteos verificados | **Cumplido en local; staging real queda para producción.** `scripts/ensayo-corte` verde con evidencia versionada: importación completa de 29 tablas con `huella_cuadra` y sumas origen/destino iguales (`ensayo-importar.json`), reversa ida+simulación+doble aplicación sin duplicar y congelación simulada (`ensayo-corte.json`, resultado «verde»). El ensayo contra el entorno real de staging/producción es checklist de producción. |
| Script de reversa probado | **Cumplido en local.** CLI `reversa` (exportar/simular/aplicar/verificar, recibo único, rechazos de huella/destino) en `2044665` con `corte_reversa.rs` y doble aplicación en el ensayo. La reversa real de la ventana productiva es checklist. |
| Decisión tomada sobre Google Sheets y Make | **Decidido y documentado.** Sheets se retira por completo (R6) y Make se retira con receptor revocado sin reactivación (R7), en `docs/corte-decisiones.md` con motivos por id (9, 28, 55 y el envío desde el navegador). El cese efectivo en Apps Script/Make y la revocación en el proveedor son ejecución de producción (checklist), no de esta rama. |

Quedan para producción (no bloquean este veredicto, sí bloquean el corte real):
fechas y responsables de la ventana (T), firmas, congelación y cierre
efectivos de ambos PHP, inventario y revisión de excepciones con datos reales,
custodia cifrada/WAL y trámite real de Clerk, cese de Apps Script/Make en los
proveedores y la activación productiva de la fase. Todo eso está en la
checklist de `docs/corte-decisiones.md`, como marca la propia trazabilidad.

## Hallazgo bloqueante

1. **`api/src/domain/corte.rs` sin formato de rustfmt** (gate «Formato» del
   init, hunks en `:222`, `:234` y `:244`).
   - **Arreglo:** `bash scripts/format api/src/domain/corte.rs`, verificar
     `bash scripts/format --check api/src/domain/corte.rs` en verde y repetir
     `./init.sh` completo (con esta misma base y puerto) hasta el final,
     incluido el Playwright completo que el gate de formato cortó antes de correr.

Sin ese arreglo el init no puede cerrar en verde, así que el veredicto no
puede ser APROBADO aunque el resto de la corrida (build, `cargo test`
completo, Vitest y lint) haya pasado.

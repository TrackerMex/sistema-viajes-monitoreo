# Enmiendas A–I aplicadas a la 21

Worktree `specs-16-23`, 2026-12-16. Solo se tocaron `specs/migracion-limpieza/{requirements,design,tasks}.md`; no se escribió código. Formato: `bash scripts/format` sobre los tres archivos → «OK formato aplicado».

| Enmienda | Dónde quedó | Notas |
|---|---|---|
| A | `requirements.md` R4 (viñeta nueva de módulos comunes, fixtures y pruebas con `BaseMaria`); `design.md` «Archivos afectados». | Se conservan y adaptan `auth_rls`, `auth_usuario`, `clerk_cli`, `convivencia_comandos`, `entorno_dev` y `calidad`. |
| B | `requirements.md` R5 (reescrito); `design.md` §«Desacoplamiento de los tests de paridad»; `tasks.md` R5. | Con la decisión del leader: es la primera tarea, en local antes de retirar; `comun/lectura.rs` y `comun/mod.rs` son el núcleo, y mientras haya dos siembras una prueba demuestra que dejan los mismos datos. |
| C | `requirements.md` R3; `design.md` §«Limpieza de `Cargo.toml` y configuración»; `tasks.md` R3. | Se retira también el vigía de refresco de `alertas.rs`. `/fase` conserva su forma; el detalle de `tracker_ultimo_refresco()` nulo queda en el design con la migración 0022. |
| D | `requirements.md` R3; `design.md`; `tasks.md` R3. | Se retiran `clerk importar`, `clerk sincronizar` y `scripts/clerk-prueba-real`; se conservan `clerk invitar`, `vincular`, `reconciliar` y `correo` (verificados en `feat/migracion-administracion`). |
| E | `requirements.md` R4; `design.md` «Archivos afectados»; `tasks.md` R4. | Se retiran `compose.ensayo.yml`, el override `legacy-db` de `compose.local.yml`, el servicio `refresco`, `scripts/ensayo-convivencia` y `scripts/grabar-fixtures.test.mjs`; se adaptan `tracker-local`, `prueba-imagen` e `init.config.sh`. |
| F | `requirements.md` R4 y R7; `design.md`. | CI (`legacy-db`, `submodules`, auditoría de `legacy/`), `.cargo/config.toml` y `.gitleaks.toml`. |
| G | `requirements.md` R4; `design.md` §«Limpieza…»; `tasks.md` R4. | `0022_limpieza.sql` suelta `importador_corridas` y `migration_map`, redefine `tracker_ultimo_refresco()` a nulo y conserva `tocar_updated_at()`; `0002_importador.sql` no se edita. Comprobado: `tocar_updated_at` la usan los triggers de `0001_base.sql` y `migration_map` solo el importador. |
| H | `requirements.md` R6; `design.md` §«Volumen sintético para métricas finales»; `tasks.md` R6. | El volumen se genera en PostgreSQL antes de retirar el importador y el comando queda en `docs/stack.md` §6.3. |
| I | `requirements.md` R7 (lista de documentos); `design.md` «Archivos afectados»; `tasks.md` R7. | Mapas y `graphify-out/` quedan en R8. Se conservan como historia `docs/api-legacy.md`, `PLAN.md`, `PROMPTS.md`, `progress/` y `specs/`. |

## No aplicado y por qué

- **Números de línea de `progress/preparacion/21.md`:** no van a la spec (decisión del leader); se nombraron archivos y piezas.
- **Casilla de aprobación y «Decisiones (2026-12-16)»:** intactas, como pedía el encargo.
- **Código, documentación real y CI:** no se tocan en este encargo; solo se especifican.
- **`db/dev/volumen/`:** queda como «se retira si no se reescribe como generador PostgreSQL de R6», porque esa decisión depende de cómo se resuelva R6.

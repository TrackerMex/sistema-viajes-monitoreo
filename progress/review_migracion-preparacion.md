# review: migracion-preparacion

Fecha: 2026-12-11 16:40 (America/Mexico_City)
Veredicto: **RECHAZADO**

Alcance revisado: rama `feat/migracion-preparacion`, commits `50fe7c1..0a0f455`
(15 commits, 57 archivos). Los cambios sin commitear del leader en
`docs/stack.md`, `feature_list.json` y `progress/current.md` no forman parte de
la entrega y no se juzgan aquí.

Resumen: el código cumple R1–R13 tal como están escritos y mi `./init.sh` sale
en verde. Rechazo por dos motivos que se corrigen rápido:

1. **R14 en GitHub Actions.** El job de cada PR va a fallar por la auditoría
   de `legacy/`.
2. **C8.** Falta registrar la entrada externa nueva `GET /api/v2/salud`.

---

## Verificación de cada requisito (EARS contra el código y los tests)

| R | ¿Se cumple tal como está escrito? | Evidencia (leí el test y el código) |
|---|---|---|
| R1 | Sí | `esquema_paridad.rs:125-216` compara tablas, columnas, PK, UNIQUE e índices (con nombre) y FK (con `ON DELETE` y `ON UPDATE`) contra la MariaDB real de `legacy-db`. Las listas de excepciones son simétricas: si se quita de PG una columna o índice que también está en MariaDB, la otra dirección del `difference` la marca como faltante. No hay exclusiones de más: `TABLAS_EXTRA` (1), `COLUMNAS_EXTRA` (11), `FORANEAS_EXTRA` (2) e `INDICES_EXTRA` (2) son exactamente las 12 diferencias del explorer y sus FK e índices. Las únicas tablas de infraestructura son `spatial_ref_sys` y `_sqlx_migrations`. `01_schema.sql` no tiene CHECK (salvo JSON), triggers ni vistas que se queden sin comparar. |
| R2 | Sí, con una excepción documentada | `r2_cada_columna_…` recorre todas las columnas de MariaDB y compara tipo, nulabilidad, identity y DEFAULT. `r2_los_enum_…` revisa valores y orden. `r2_las_tablas_aceptan_todas_las_filas_del_seed_legacy` copia todo el seed a PG y cuenta las filas por tabla. Excepción: `viaje_tramos.ruta` es `varchar(500)` y no 100 (decisión del leader; ver observación 4). |
| R3 | Sí | Son 14 triggers, uno por cada `ON UPDATE` de MariaDB (el test los cuenta contra `information_schema`). `RETURNING updated_at = now()` tras el UPDATE. Se replica la semántica de MariaDB (un UPDATE sin cambios no toca la fila; se respeta un valor explícito). La diferencia de borde está anotada en el README. |
| R4 | Sí | Las 12 diferencias están en la migración y en `db/migrations/README.md`. El test abre cada `archivo.php:línea` citado y comprueba que menciona la columna. Revisé a mano viajes.php:4071, 4057, 701, 108 y 3437, y planificador.php:1031: correctos. |
| R5 | Sí | `operadores` tiene `id`, `cliente_id` (FK `fk_operadores_cliente` → `clientes`), `nombre`, `telefonos`, `activo DEFAULT true`, `created_at` y `updated_at`. Lo comprueban los 3 tests `r5_*`. |
| R6 | Sí | `CREATE EXTENSION postgis` en 0001. La imagen de desarrollo quita `10_postgis.sh`, así que el `#[sqlx::test]` sobre una base nueva demuestra que la crea la migración (versión 3.7 y `ST_MakePoint`). |
| R7 | Sí | `uq_usuarios_email` da 23505 con dos correos que solo difieren en mayúsculas. `=` y `LIKE` funcionan sin acentos. La lista de columnas `ci_ai` se verifica de forma exacta. |
| R8 | Sí | `docker compose ps` muestra `db` y `legacy-db` en `healthy`. PG 18 + PostGIS 3.7.0 con `_sqlx_migrations` = 0001 aplicada (lo consulté yo mismo). MariaDB 11.8.6 con 28 tablas y 4 viajes del seed. Healthcheck de `db`: migraciones aplicadas = archivos `.sql`. |
| R9 | Sí | 200 con `{"estado":"ok","base":"ok"}` y `application/json`, por el Router y por el binario real en `API_ADDR`. |
| R10 | Sí | El test del servidor mudo exige que la respuesta llegue entre 1,9 y 2,9 s, con el cuerpo exacto. Lo reproduje a mano: binario con `DATABASE_URL` a un puerto cerrado → 503 con el cuerpo exacto en 2,002 s; `POST` → 405. El cuerpo no trae detalles internos. |
| R11 | Sí | Los tests lanzan el binario con `env_clear()`. Lo reproduje con `env -i api/target/debug/tracker-api`: sale con código 1 y el mensaje «falta la variable de entorno obligatoria DATABASE_URL». Una URL `mysql://` o un `API_ADDR` inválido también nombran la variable, y la contraseña de la URL no aparece en el mensaje. |
| R12 | Sí | El test usa el caso exacto de la spec, `2026-12-11T15:30:00Z` → `11/12/2026 09:30`. También cubre el horario de verano de 2022 (zona real, no desfase fijo), la medianoche y `-06:00`. |
| R13 | Sí (local) | Mi `./init.sh` completo sale en verde. Instala, compila, prueba, y revisa lint, tipos y formato de `api/` y `web/` (salida abajo). |
| R14 | **No** | El workflow tiene los disparadores y los pasos correctos, pero el job de PR no terminará en verde: ver la observación bloqueante 1. |

---

## Checklist C1 — Harness (primera feature)

- [x] Archivos base, los 9 docs, `specs/_template/` y los 5 agentes presentes
- [x] `./init.sh` termina con exit code 0 (local, ver salida)

## Checklist C2 — Estado coherente

- [x] Solo 1 feature `in_progress` (`migracion-preparacion`); 20 `pending`
- [x] `progress/current.md` describe la sesión activa (con cambios sin commitear del leader)
- [x] `progress/history.md` sin entradas: todavía no se cerró ninguna sesión

## Checklist C3 — Arquitectura

- [x] `domain/` sin imports: está vacío, solo fija la capa
- [x] Contratos en domain: N/A todavía (no hay traits; `docs/architecture.md` justifica no usar traits de repositorio)
- [x] `casos/salud/comprobar_base.rs` llama a `db::salud::ping`: es la excepción explícita de `docs/architecture.md` («casos usa db directamente»). Devuelve `AppError`, como fija `docs/conventions.md`
- [x] Infrastructure sin lógica de negocio: `routes/salud.rs` no escribe SQL y delega en `casos`; `db/salud.rs` solo hace `SELECT 1`

## Checklist C4 — TDD

- [x] Cada R1–R14 tiene tests que lo nombran (`r<n>_…` en Rust, `it("R12: …")` en Vitest). Las 47 referencias `archivo::nombre` de Rust en `traceability.md` existen
- [x] Hay un commit por requisito, o grupo de requisitos relacionados, en el orden de `tasks.md` (R8 → R11 → R9,R10 → R1,R2 → R3 → R4,R5 → R6 → R7 → R12 → R13 → R14). No está todo en un commit. Cada commit lleva su test y su implementación juntos, tras el refactor, como dice `implementer.md` paso 4. Por eso la fase roja no se ve en el historial: la declara el implementer

## Checklist C5 — Trazabilidad

- [x] `traceability.md` sin filas «pendiente» (la única aparición es la línea de la regla). Los hashes existen y corresponden a sus commits
- [x] Commits con el formato `feat(migracion-preparacion): <desc> (R…)`; los de soporte son `chore`/`docs`

## Checklist C6 — Spec aprobada

- [x] `requirements.md` con `status: approved` y la casilla marcada (2026-12-11). Ver la observación 7 sobre quién la marcó
- [x] `requirements.md` y `design.md` no cambian en `50fe7c1..HEAD`

## Checklist C7 — Sin código huérfano

- [x] N/A: la feature no reemplaza nada existente

## Checklist C8 — Seguridad

- [x] `audit-deps` limpio en local: cargo audit 0 vulnerabilidades (180 crates), pnpm audit sin vulnerabilidades. **Pero** composer no está instalado en local, y en CI sí lo está: ver la bloqueante 1
- [x] Sin secretos en el diff. Solo credenciales de desarrollo de compose (`tracker/tracker`, `bitacora/bitacora`, `root/root`), sin archivo de entorno real. `gitleaks` no está instalado. El `Debug` de `Config` oculta la URL y el mensaje de R11 no repite la URL
- [x] Entradas nuevas validadas con test de rechazo:
  - `DATABASE_URL` y `API_ADDR`: tests R11 (vacía, `mysql://`, dirección inválida);
  - `GET /api/v2/salud`: no recibe parámetros; otros métodos dan 405;
  - la respuesta de error es fija (R10).
- [x] Autorización: la salud es pública a propósito. No lee ni modifica datos de usuarios
- [x] Ningún control de seguridad desactivado. `API_ADDR` escucha por defecto solo en 127.0.0.1. `unsafe_code = forbid`; `unwrap_used` y `expect_used` en deny
- [ ] **Las entradas nuevas no están en la tabla «Entradas externas» de `docs/security.md`**: ver la bloqueante 2

## Checklist C9 — Stack y dependencias

- [x] Stack conforme a `docs/stack.md` (`migrating`, aprobado): Rust 1.100.1, Axum 0.8.9, Tokio 1.54.1, SQLx 0.9.1, PG 18 + PostGIS 3.7, MariaDB 11.8.6, React 19.3.1, Vite 8.4.2, TanStack Router 1.171.0 y Query 5.108.7, Tailwind 4.3.5, TS 7.0.2, Vitest 5.1.2, oxlint 1.97.0, oxfmt 0.82.0, pnpm 12.26.0, todas exactas
- [x] Lockfile en el mismo commit que su manifiesto:
  - pnpm: `b20a7da` y `1e89c32`;
  - Cargo: `f3c7c61`, `1c1e2d5` y `33b3e4a`.
- [x] Versiones estables, licencias MIT/Apache, binarios precompilados. `@tanstack/router-plugin` va en 1.170.1: comprobé en el registro que 1.171.0 no existe (`latest` = 1.170.1, peer `@tanstack/react-router ^1.171.0`). **Desviación aceptable**
- [x] Sin librerías duplicadas. Los acompañantes son necesarios y no duplican nada: `tracing-subscriber`, `tower` (dev, ya transitiva), la feature `mysql` de sqlx (dev, prevista en §5), `@vitejs/plugin-react` y `@types/react*`
- [x] `bash scripts/stack-check`: sin avisos («higiene del stack sin avisos»)
- [x] Fase de migración: verde en local; los tests de paridad del esquema pasan; rollback = revertir los commits (fase 1, nada en producción); no se adelantó trabajo de otras fases (sin importador, auth ni endpoints de negocio). El verde en CI queda pendiente de la bloqueante 1

## Checklist C10 — Formato del código

- [x] `bash scripts/format --check` sobre los archivos de la feature: «OK formato al día» (oxfmt 19, rustfmt 19, shfmt 2). `routeTree.gen.ts` está excluido con motivo
- [x] Sin formateador:
  - `0001_base.sql` y `db/dev/Dockerfile` revisados a mano: alineados, ninguna línea de más de 100 caracteres, sin tabuladores, bloques separados;
  - `compose.dev.yml` y los `.sh` también tienen líneas de 100 o menos.
- [x] El único reformateo ajeno es la tabla de `README.md` en `87b8a0b` (R13): solo espacios (lo comprobé con `--word-diff -w`), pequeño y justificado en el mensaje del commit. Aceptable

## Checklist C11 — Producto y diseño propios

- [x] `docs/product.md` `approved`. Vocabulario del dominio en tablas, código y error (`operadores`, `unidades`, `viajes`, `tramos`, `salud`, `base_no_disponible`). Nada fuera de alcance
- [x] N/A (interfaz): la spec dice «sin interfaz»; `web/` solo tiene una ruta técnica sin estilos. La búsqueda de colores, paleta de Tailwind y valores arbitrarios no encuentra nada
- [x] Textos reales en español de México: «La nueva versión está en preparación.» y el mensaje de R10 de la spec. `lang="es-MX"`, un `h1`
- [x] No hay skill de revisión de interfaz instalada; no hay pantallas que pasar por e2e

---

## Observaciones

### Bloqueantes (el implementer las corrige; después, nueva revisión)

**1. R14: el job de cada PR fallará por la auditoría de `legacy/`.**

Archivos:
- `.github/workflows/harness.yml:90-91`
- `.github/workflows/harness.yml:129-132`
- `init.config.sh:60`
- `api/tests/calidad.rs:164`

Por qué falla:
- El job `harness` corre `bash ./init.sh`. Su `AUDIT_CMD="bash scripts/audit-deps"` audita **todo** `composer.lock` que encuentra, y con `submodules: true` (`harness.yml:52`) eso incluye `legacy/bitacora/composer.lock` y `legacy/planificador/composer.lock`.
- En local no se notó: composer no está instalado («2 sin herramienta»).
- En CI sí corre: el runner `ubuntu-latest` trae Composer 2.11.3 (lo comprobé en `actions/runner-images`, `Ubuntu2404-Readme.md`).
- Consulté OSV el 2026-12-11 sobre `legacy/planificador/composer.lock`. Tiene 19 avisos, 3 de ellos HIGH:

  | Paquete | Avisos |
  |---|---|
  | `guzzlehttp/guzzle` 7.10.0 | 9, entre ellos GHSA-v5mv-p594-2x33 (HIGH) |
  | `phpseclib/phpseclib` 3.0.48 | 5, entre ellos GHSA-3qpq-r242-jqj7 y GHSA-94g3-g5v7-q4jg (HIGH) |
  | `guzzlehttp/psr7` 2.8.0 | 4 moderados |
  | `firebase/php-jwt` 6.11.1 | 1 bajo |

- `composer audit` sale con error ante cualquier aviso. `audit-deps` solo lo deja pasar si todos los IDs están en «Riesgos aceptados» de `docs/security.md`, y no lo están.
- Resultado: `./init.sh` falla en el primer PR y R14 («lo mismo que R13», que termina en verde) no se cumple.
- El job semanal (`harness.yml:129-132`, `--strict`) también fallaría por `legacy/`.

Lo que ya decidió el humano (`progress/current.md`, «Decisiones del humano tras la entrega del implementer»):
- el CI de cada PR audita solo `api/` y `web/`;
- la auditoría semanal también revisa `legacy/` y solo avisa;
- todo se anota en `docs/security.md`.

La corrección debe cumplir estas condiciones:
- (a) el job de PR sigue corriendo `cargo audit` y `pnpm audit` como bloqueantes (lo exige R14) y no falla por avisos de `legacy/`;
- (b) el job semanal se comporta según la decisión del humano;
- (c) los tests `r14_*`/`r13_*` de `api/tests/calidad.rs` verifican el comportamiento nuevo. Hoy `r14_la_auditoria_semanal_instala_cargo_audit_y_es_estricta` (línea 164) exige `bash scripts/audit-deps --strict`;
- (d) `docs/security.md` lo registra;
- (e) `./init.sh` completo sigue en verde.

**2. C8: falta `GET /api/v2/salud` en la tabla «Entradas externas» de `docs/security.md` (líneas 21-34).**

- Es un endpoint nuevo, público y sin sesión.
- La fila de la línea 29 dice que las rutas `/api/v2/…` piden «sesión + rol», así que la tabla queda inexacta para la primera ruta real de la API.
- Falta una fila con:
  - validación: sin parámetros; solo GET (405 con otros métodos); respuesta de error fija sin detalles internos (R10);
  - autorización: pública.
- Conviene anotar también las variables de arranque `DATABASE_URL` y `API_ADDR`, validadas en `api/src/config.rs` con los tests de R11.

### No bloqueantes (para el leader o el humano)

1. **Puertos de las bases.** `compose.dev.yml:25-26` y `:48-49` publican 5433 y 3307 en todas las interfaces (`0.0.0.0`, visto en `docker compose ps`). Las credenciales son de desarrollo: `tracker` es superusuario y MariaDB tiene `root/root`. El `compose.dev.yml` de legacy hace lo mismo. Es un riesgo en redes compartidas que el humano debería conocer.
2. **`docs/stack.md` §5 desactualizado.**
   - Dice «`packageManager` en `web/package.json`», pero el diseño aprobado lo pone en el `package.json` de la raíz, que es donde está.
   - Falta registrar `@tanstack/router-plugin` 1.170.1 y los acompañantes (pregunta 4 del implementer, pendiente).
3. **R14: mecanismo y ejecución real.**
   - Usa `compose.dev.yml` en lugar de `services:` de GitHub. Lo acepto: los `services:` arrancan antes del checkout y no pueden montar el seed. «Las dos bases como servicios» se cumple con los servicios de compose, y de paso se ejercita R8. `design.md` sigue diciendo `services`.
   - Comprobé que existen los repos legacy (públicos, con los commits fijados `e642ebd` y `9589aa6` en el remoto) y los tags de las Actions (`cache@v6`, `setup-node@v7`, `pnpm/action-setup@v6`, `checkout@v5`).
   - El workflow nunca ha corrido en GitHub. El primer PR debe salir en verde antes de fusionar.
   - Confirmar en esa corrida que el aviso de pnpm 12 «Packages awaiting approval … skills» no rompe `pnpm install --frozen-lockfile` con `CI=true`.
4. **`viaje_tramos.ruta` en `varchar(500)`.** `01_schema.sql` dice 100 y la tabla de traducción de R2 diría `varchar(100)`. Es una decisión del leader, documentada en el README y en `TIPOS_DISTINTOS` del test, que hay que confirmar con el volcado de producción. Ensanchar no rechaza datos: la acepto.
5. **Línea base de §6.3, a medias.**
   - El peso del frontend se midió sobre el código fuente más el CDN, no «contra los PHP levantados en Docker».
   - La latencia y la memoria se aplazan a `migracion-importador` por decisión del humano. Esa decisión vive solo en los cambios sin commitear del leader (`docs/stack.md`, `feature_list.json`), y hay que commitearlos.
6. **R3, un caso de borde.** Un `updated_at` explícito igual al anterior se pisa con `now()`, y MariaDB lo respetaría. Está documentado en el README y ningún PHP lo hace.
7. **C6, quién marcó la casilla.** La casilla «Aprobado por humano» de `requirements.md` la marcó el leader a pedido del humano. `CLAUDE.md` dice que solo la marca el humano; conviene que la confirme.
8. **Carpeta vacía en `legacy/`.** Existe `legacy/bitacora/docker/db/.claude/.cc-writes/`, vacía y sin seguimiento en git. Es un artefacto de Claude Code de las 15:17, anterior al inicio de la feature, y está dentro de la carpeta que se monta como `docker-entrypoint-initdb.d`. Es inofensiva (el entrypoint ignora carpetas). No se commiteó ningún archivo fantasma del sandbox, y `legacy/` no cambia en el diff (los punteros de los submódulos son iguales en `50fe7c1` y `HEAD`).

---

## Output de ./init.sh

Ejecutado por mí, fuera del sandbox, sobre `0a0f455`, con `db` y `legacy-db`
en `healthy`. Salida resumida: quité los colores y las líneas `test … ok`
individuales.

```
══════════════════════════════════════════
  INIT — tracker (Harness SDD)
══════════════════════════════════════════
→ Verificando entorno...
✅ git disponible (/usr/bin/git)
✅ cargo disponible (/usr/bin/cargo)
✅ pnpm disponible (/home/pakotako/.local/share/pnpm/bin/pnpm)
✅ docker disponible (/usr/bin/docker)
→ Verificando variables de entorno...
⚠️  Sin variables de entorno requeridas configuradas en init.config.sh
→ Instalando dependencias...
✓ Lockfile passes supply-chain policies
· Lockfile is up to date, resolution step is skipped
Packages awaiting approval:
  @tanstack/react-router  skills
  @tanstack/router-plugin  skills
Done in 46ms using pnpm v12.26.0
✅ Dependencias instaladas (0 s)
→ Verificando coherencia del harness...
✅ Archivos del harness presentes
✅ Sin secretos versionados
✅ feature_list.json válido
⚠️  Feature en progreso: migracion-preparacion
✅ Feature 'migracion-preparacion' supera los gates para in_progress
✅ STATUS.md sincronizado con feature_list.json
✅ Sin riesgos aceptados vencidos
Skills verificadas contra .claude/skills/skills.lock
✅ Sandbox de Claude Code: bubblewrap y socat disponibles
✅ Herramientas: no falta ninguna
✅ Producto definido (docs/product.md)
⚠️  Propuesta de skills para la migración esperando aprobación humana en .claude/stack-profile.md
✅ Migración de stack en curso (docs/stack.md §6). ...
✅ Dirección visual definida (docs/visual-direction.md: centro-de-control-claro)
✅ Stack: pnpm fijado (pnpm@12.26.0)
✅ Stack: versión de Node fijada
✅ Stack: imágenes base de Docker con versión fija
✅ Stack: higiene del stack sin avisos
⚠️  Mapas: grafo: graphify está instalado pero no hay grafo. ...
→ Build...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
$ vite build
✓ 159 modules transformed.
dist/assets/index-Bow86K-v.js   321.55 kB │ gzip: 102.87 kB
✓ built in 164ms
✅ Build exitoso (1 s)
→ Ejecutando tests...
tests/calidad.rs         test result: ok. 11 passed; 0 failed
tests/config.rs          test result: ok.  6 passed; 0 failed
tests/entorno_dev.rs     test result: ok.  3 passed; 0 failed
tests/esquema_paridad.rs test result: ok. 23 passed; 0 failed (2.47s)
tests/salud.rs           test result: ok.  4 passed; 0 failed (2.00s)
$ vitest run
 Test Files  1 passed (1)
      Tests  5 passed (5)
✅ Tests pasados (5 s)
→ Lint...
$ oxlint --deny-warnings
✅ Lint sin errores
→ Formato...
→ oxfmt (JS/TS y web): 20 archivo(s)
→ rustfmt (Rust): 19 archivo(s)
→ shfmt (Shell): 2 archivo(s)
AVISO sin formateador automático: Dockerfile (1), SQL (1). ...
OK formato al día
✅ Código con formato
→ Typecheck...
$ tsc --noEmit
✅ Typecheck sin errores
→ Auditoría de dependencias...
→ cargo-audit (api/Cargo.lock)
    Scanning Cargo.lock for vulnerabilities (180 crate dependencies)
  ✅ sin vulnerabilidades sobre el umbral (high)
→ composer (legacy/bitacora/composer.lock)
  ⚠️  composer no está instalado: no se auditó legacy/bitacora/composer.lock
→ composer (legacy/planificador/composer.lock)
  ⚠️  composer no está instalado: no se auditó legacy/planificador/composer.lock
→ pnpm (./pnpm-lock.yaml)
  $ pnpm audit --audit-level high
No known vulnerabilities found
  ✅ sin vulnerabilidades sobre el umbral (high)
Resumen: 0 con hallazgos, 0 solo con riesgos aceptados, 2 sin herramienta.
✅ Sin vulnerabilidades sobre el umbral (o solo riesgos aceptados y vigentes)
══════════════════════════════════════════
✅ Todo verde. Listo para trabajar.
  Features: 0/21 completadas | 20 pendientes
[exited with code 0]
```

Otras comprobaciones independientes:
- `bash scripts/stack-check`: sin avisos.
- `bash scripts/format --check` sobre los archivos de la feature: OK.
- `docker compose -f compose.dev.yml ps`: `db` y `legacy-db` en `healthy`.
- `_sqlx_migrations` de la base de desarrollo: versión 1, con éxito.
- Prueba manual de R10 y R11 con el binario: descrita arriba.
- OSV de los `composer.lock` de `legacy/`: bloqueante 1.

---

# Revisión 2

Fecha: 2026-12-11 16:55 (America/Mexico_City)
Veredicto: **APROBADO**

Revisé `3b537f7..058f95d` (sobre `6d3cc41` del leader), es decir, `HEAD` = `058f95d`.

Archivos que cambian desde la revisión 1:
- `harness.yml`, `init.config.sh` y `compose.dev.yml`;
- los tests `calidad.rs`, `entorno_dev.rs` y `salud.rs`;
- `docs/security.md`, `docs/stack.md` y `traceability.md`;
- el informe del implementer.

No hay cambios en `api/src`, `web/`, `db/` ni `legacy/`, y no se commiteó ningún archivo fantasma. El único archivo sin commitear es `progress/current.md`, del leader.

## Bloqueante 1 (R14): corregida

**Job de PR.** Sigue siendo `bash ./init.sh`, y su auditoría ahora es:
`AUDIT_CMD='cargo audit --file api/Cargo.lock && pnpm audit --audit-level "${AUDIT_LEVEL:-high}"'` (`init.config.sh:65`).
- Los dos auditores bloquean, y `legacy/` no se toca. En mi `./init.sh` ya no aparecen líneas de composer: solo `Scanning api/Cargo.lock…` y `No known vulnerabilities found`.
- El job `harness` no menciona `audit-deps`. El runner trae Composer, pero ya no se le llama en los PR.

**Job semanal.** Tiene dos pasos:
- «Audit legacy/ (solo avisa)»: corre `audit-deps --strict` por cada repo con `|| echo "::warning …"`, así que nunca falla. Lo probé en local con `bash scripts/audit-deps --strict legacy/bitacora`: sale con 3 (falta composer), y en el workflow eso deja el aviso.
- «Audit api/ y web/ (bloquea)»: es la misma línea que ejecuta `init.sh` (`source ./init.config.sh && (eval "$AUDIT_CMD")`), comparada con `init.sh:506-512`.

**Tests que lo prueban de verdad, no solo el texto.**
- `calidad.rs` pone en el PATH un `cargo`, un `pnpm` y un `composer` falsos que registran cómo los llaman y salen con el código pedido. Así ejecuta:
  - la línea exacta de `init.sh`, con cuatro tests `r13_…`. Comprueban que llama a `cargo audit --file api/Cargo.lock` y a `pnpm audit --audit-level high`, y nunca a composer; que respeta `AUDIT_LEVEL`; que falla si falla cargo; y que falla si falla pnpm;
  - el guion real del paso semanal, extraído del YAML (`r14_la_auditoria_semanal_revisa_legacy_y_solo_avisa`). Con composer fallando, el paso sale en 0, deja dos `::warning` y llama dos veces a `composer audit`, ninguna a cargo.
- `r14_la_auditoria_semanal_bloquea_por_api_y_web_…` exige que el paso bloqueante sea idéntico a la línea de `init.sh`.
- `r14_el_job_de_init_sh_…` exige que el job de PR no contenga `audit-deps`.

**Mecanismo nuevo y riesgos aceptados (coherencia con `docs/security.md` y C8).** Es aceptable.
- El motivo es real. `audit-deps` desde la raíz llega hasta `legacy/*/composer.lock` (`--list` lo muestra), y el `pnpm-lock.yaml` vive en la raíz. No se modificó `scripts/audit-deps`.
- Quedan dos controles:
  - `init.sh` sigue haciendo fallar la entrega si una fila de «Riesgos aceptados» tiene la fecha `revisar:` vencida (`init.sh:203-217`). Eso no depende de `AUDIT_CMD`;
  - el reviewer sigue corriendo `bash scripts/audit-deps` en C8, y ese comando sí cruza cada ID con `docs/security.md`.
- La regla de registrar el riesgo en dos sitios (la fila en `docs/security.md` más el ID en `[advisories] ignore` de `.cargo/audit.toml` o en `auditConfig.ignoreGhsas` de `pnpm-workspace.yaml`) está escrita en `docs/security.md` y en `init.config.sh`.
- Hoy no hay ninguna lista de ignorados: no existe `.cargo/audit.toml` y `pnpm-workspace.yaml` no tiene `auditConfig`. No hay ningún aviso silenciado.
- Queda una debilidad, que anoto como observación: ninguna comprobación automática verifica que cada ID ignorado tenga su fila con fecha. Lo cubre la revisión de C8 cuando se agregue el primero.

## Bloqueante 2 (C8): corregida

`docs/security.md`:
- La tabla «Entradas externas» registra `GET /api/v2/salud`: pública, sin parámetros ni cuerpo, solo GET (405), respuesta fija sin detalles internos (R9, R10).
- También registra las variables de arranque validadas en `config.rs` (R11).
- La frase de las rutas `/api/v2/…` ya es exacta: todas piden sesión salvo login y salud.
- Nueva sección «Dependencias de legacy/» con la decisión del humano y los 3 avisos HIGH conocidos.
- Lo respalda el test nuevo `r9_salud_solo_acepta_get` (POST, PUT y DELETE → 405).

## No bloqueantes aplicados

- **Puertos.** `compose.dev.yml` publica `127.0.0.1:5433` y `127.0.0.1:3307`. `docker compose ps` lo confirma, con las dos bases en `healthy`. Lo verifica el test `r8_las_bases_solo_se_publican_en_127_0_0_1`, con `docker compose port`.
- **`docs/stack.md` §5.**
  - `packageManager` en el `package.json` de la raíz, con Node 26.14.0;
  - router-plugin 1.170.1, con el motivo;
  - `tracing-subscriber` 0.3.23;
  - filas de acompañantes y de herramientas (`sqlx-cli` 0.9.1, `cargo-audit` 0.23.0), que coinciden con los manifiestos;
  - fila de CI con la decisión sobre `legacy/`.
- **Decisión de la línea base** (§6.3 y `feature_list.json`): commiteada en `6d3cc41`.
- **Casilla de la spec.** `progress/current.md` anota que el humano reconfirmó sus aprobaciones.

## Sin regresiones (R1–R13) y checklists

- `./init.sh` completo en verde. Rust: 15 calidad + 6 config + 4 entorno_dev + 23 esquema_paridad + 5 salud = 53. Vitest: 5. Los 47 tests de la revisión 1 siguen pasando.
- C4 y C5:
  - las 53 referencias `archivo::nombre` de `traceability.md` existen;
  - no hay filas «pendiente»;
  - los commits nuevos llevan sus R-ids: `fix(…) (R13,R14)`, `fix(…) (R8)` y `docs(…) (C8)`.
- C9: `bash scripts/stack-check` sin avisos. No hay dependencias nuevas.
- C10: `bash scripts/format --check` sobre los archivos cambiados → «OK formato al día».
- C1, C2, C3, C6, C7 y C11 quedan como en la revisión 1. Todas las casillas de C1–C11 están marcadas.

## Observaciones (no bloquean)

1. **Ejecución real en GitHub.** R14 se validó por el texto del YAML y con auditores falsos. El primer PR debe correr el workflow en verde antes de fusionar. Conviene confirmar en esa corrida que el aviso de pnpm 12 «Packages awaiting approval … skills» no rompe `pnpm install --frozen-lockfile` con `CI=true`.
2. **Riesgos aceptados de `api/` y `web/`.** Al aceptar el primero, el reviewer de esa feature debe comprobar que cada ID ignorado en `.cargo/audit.toml` o en `pnpm-workspace.yaml` tiene su fila con `revisar:` vigente en `docs/security.md`.
3. **Avisos HIGH de `legacy/planificador`.** Los 3 avisos (guzzle y phpseclib) quedan registrados en `docs/security.md` para corregirlos en el repo original. No los bloquea este CI, por decisión del humano.

## Output de ./init.sh (revisión 2)

Ejecutado por mí, fuera del sandbox, sobre `058f95d`, con `db` y `legacy-db`
en `healthy` en 127.0.0.1. Salida resumida: sin colores, con los nombres de
los tests de R13 y R14 y solo los totales del resto.

```
══════════════════════════════════════════
  INIT — tracker (Harness SDD)
══════════════════════════════════════════
→ Verificando entorno...
✅ git disponible (/usr/bin/git)
✅ cargo disponible (/usr/bin/cargo)
✅ pnpm disponible (/home/pakotako/.local/share/pnpm/bin/pnpm)
✅ docker disponible (/usr/bin/docker)
→ Verificando variables de entorno...
⚠️  Sin variables de entorno requeridas configuradas en init.config.sh
→ Instalando dependencias...
✓ Lockfile passes supply-chain policies
· Lockfile is up to date, resolution step is skipped
Packages awaiting approval:
  @tanstack/react-router  skills
  @tanstack/router-plugin  skills
Done in 48ms using pnpm v12.26.0
✅ Dependencias instaladas (0 s)
→ Verificando coherencia del harness...
✅ Archivos del harness presentes
✅ Sin secretos versionados
✅ feature_list.json válido
⚠️  Feature en progreso: migracion-preparacion
✅ Feature 'migracion-preparacion' supera los gates para in_progress
✅ STATUS.md sincronizado con feature_list.json
✅ Sin riesgos aceptados vencidos
Skills verificadas contra .claude/skills/skills.lock
✅ Sandbox de Claude Code: bubblewrap y socat disponibles
✅ Herramientas: no falta ninguna
✅ Producto definido (docs/product.md)
⚠️  Propuesta de skills para la migración esperando aprobación humana en .claude/stack-profile.md
✅ Migración de stack en curso (docs/stack.md §6). ...
✅ Dirección visual definida (docs/visual-direction.md: centro-de-control-claro)
✅ Stack: pnpm fijado (pnpm@12.26.0)
✅ Stack: versión de Node fijada
✅ Stack: imágenes base de Docker con versión fija
✅ Stack: higiene del stack sin avisos
⚠️  Mapas: grafo: graphify está instalado pero no hay grafo. ...
→ Build...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
$ vite build
✓ 159 modules transformed.
dist/assets/index-Bow86K-v.js   321.55 kB │ gzip: 102.87 kB
✓ built in 167ms
✅ Build exitoso (1 s)
→ Ejecutando tests...
tests/calidad.rs
test r14_el_ci_corre_en_cada_pr_y_en_cada_push_a_main ... ok
test r13_init_config_revisa_el_formato_de_rust_y_de_web ... ok
test r13_init_config_revisa_el_lint_de_api_y_web_sin_avisos ... ok
test r13_init_config_prueba_api_y_web ... ok
test r13_init_config_instala_con_el_lockfile_congelado ... ok
test r13_init_config_revisa_los_tipos_de_web ... ok
test r13_init_config_compila_api_y_web ... ok
test r14_el_job_de_init_sh_levanta_las_dos_bases_y_corre_init_sh ... ok
test r14_rust_toolchain_fija_la_version_de_stack_md_con_clippy_y_rustfmt ... ok
test r14_la_auditoria_semanal_bloquea_por_api_y_web_con_la_auditoria_de_init_sh ... ok
test r13_la_auditoria_de_init_sh_falla_si_cargo_audit_encuentra_algo ... ok
test r13_la_auditoria_de_init_sh_corre_cargo_audit_y_pnpm_audit_y_no_legacy ... ok
test r13_la_auditoria_de_init_sh_respeta_audit_level ... ok
test r13_la_auditoria_de_init_sh_falla_si_pnpm_audit_encuentra_algo ... ok
test r14_la_auditoria_semanal_revisa_legacy_y_solo_avisa ... ok
test result: ok. 15 passed; 0 failed
tests/config.rs          test result: ok.  6 passed; 0 failed
tests/entorno_dev.rs     test result: ok.  4 passed; 0 failed (incluye r8_las_bases_solo_se_publican_en_127_0_0_1)
tests/esquema_paridad.rs test result: ok. 23 passed; 0 failed (2.39s)
tests/salud.rs           test result: ok.  5 passed; 0 failed (2.00s; incluye r9_salud_solo_acepta_get)
$ vitest run
 Test Files  1 passed (1)
      Tests  5 passed (5)
✅ Tests pasados (6 s)
→ Lint...
$ oxlint --deny-warnings
✅ Lint sin errores
→ Formato...
→ oxfmt (JS/TS y web): 20 archivo(s)
→ rustfmt (Rust): 19 archivo(s)
→ shfmt (Shell): 2 archivo(s)
AVISO sin formateador automático: Dockerfile (1), SQL (1). ...
OK formato al día
✅ Código con formato
→ Typecheck...
$ tsc --noEmit
✅ Typecheck sin errores
→ Auditoría de dependencias...
    Scanning api/Cargo.lock for vulnerabilities (180 crate dependencies)
No known vulnerabilities found
✅ Sin vulnerabilidades sobre el umbral (o solo riesgos aceptados y vigentes)
══════════════════════════════════════════
✅ Todo verde. Listo para trabajar.
  Features: 0/21 completadas | 20 pendientes
[exited with code 0]
```

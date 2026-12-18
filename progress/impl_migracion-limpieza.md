# Implementación local — migracion-limpieza (2026-12-18)

Parte local de la 21 en `feat/migracion-limpieza` (worktree `limpieza-21`,
desde `a79a535`). Sin producción: el PHP apagado y el archivo del respaldo
real quedan en la checklist del humano (§Pendiente).

## Qué se retiró

- **Sincronización**: subcomando `refrescar`, `casos/refrescar`, `db/refresco`,
  dominio de ciclo/refresco, el vigía de atraso de `alertas` y el servicio
  `refresco` de `compose.produccion.yml` (con `REFRESCO_*`).
- **Importador**: `api/src/importador/`, `tracker-api importar`, los trámites
  heredados `clerk importar`/`clerk sincronizar` (se conservan invitar,
  vincular, reconciliar y correo), `scripts/clerk-prueba-real`, la feature
  `mysql` de sqlx y `regex-automata` directo. También salió la reversa de la
  17 (`scripts/reversa-corte` y su CLI): su ventana se cerró con el corte y
  escribía en MariaDB, que ya no existe en el stack; la captura de la 0023
  queda definida pero sin consumidor de reversa.
- **Migración 0024**: suelta `migration_map` e `importador_corridas` y
  redefine `tracker_ultimo_refresco()` a NULL; `GET /api/v2/fase` conserva
  su forma (`ultimo_refresco` nulo, `atrasado` falso). `0002` no se editó.
- **`legacy/`**: submódulos y `.gitmodules` fuera, tras crear la etiqueta
  anotada `pre-limpieza-legacy` sobre `b905fc1` (último commit que los
  conservaba). Fuera también `compose.{linea-base,fixtures,ensayo}.yml`,
  `db/dev/produccion/` (con su `estructura.sql`, que alimentaba
  `produccion_esquema`), `db/dev/volumen/`, los scripts de fixtures/línea
  base/volumen/ensayo y el servicio `legacy-db` de los compose de dev/local.
- **Pruebas**: se eliminaron las exclusivas del importador/MariaDB
  (`importador_*`, `esquema_paridad`, `produccion_*`, `legacy_*`,
  `convivencia_refresco`, `comun/{maria,importador,legacy}.rs` y sus
  fixtures). Las compartidas se adaptaron: la siembra de paridad de
  `comun/lectura.rs` ahora carga `escenario_postgres.sql` directo en
  PostgreSQL (dump de la misma siembra importada, ya con usuarios,
  vínculos y decisiones), y los ayudantes de proceso (`binario`, `todo`,
  `filas`) viven en `comun/mod.rs`. `medir_lectura.rs` se conserva como
  benchmark de PostgreSQL con la fecha ancla local.
- **Configuración y CI**: sin `LEGACY_*` en `.cargo/config.toml`,
  `.env.example`, CI (sin submodules ni legacy-db ni auditoría de legacy),
  `.gitleaks.toml` (sin las credenciales mysql de desarrollo) ni docs vivas
  (conventions, security, verification, despliegue, AGENTS, README, STATUS,
  stack-profile). `scripts/tracker-local` siembra PostgreSQL directo.
  Los históricos (`docs/api-legacy.md`, `docs/PLAN.md`, `docs/PROMPTS.md`,
  `progress/`, `specs/`) se conservan como historia.

## Verificación local

- Etiqueta `pre-limpieza-legacy` antes del `git rm` de `legacy/` (R2).
- Respaldo local ensayado (`scripts/respaldo-mariadb`): volcado, SHA-256 y
  restauración aislada con conteos idénticos en 28 tablas
  (`progress/migracion-limpieza/respaldo-local.json`).
- Métricas de cierre (R6, `docs/stack.md` §6.3 nota 5): volumen sintético
  regenerado e importado antes de retirar el importador; listado p95
  56.39 ms (mejor que la línea base PHP de 122 ms) y detalle p95 7.21 ms
  (peor que los 4 ms del PHP y que la nota 4 de 2.99 ms): diferencia
  documentada para aceptación del responsable en la checklist.
- Paridad en verde sin MariaDB ni `legacy/`: lectura 3, notificaciones 12,
  monitoreo 4, escrituras PHP 1. `auth_rls` 16/16, convivencia
  (escritura/fase/web/comandos) en verde, `entorno_dev` y `calidad` adaptados.
- `scripts/stack-check` sin avisos, `skills-lock verify` sin bajas (ninguna
  skill temporal del origen estaba instalada), `stack-profile` y `stack.md`
  en modo normal, grafo regenerado con `scripts/project-maps`.

## Pendiente (solo producción, del humano)

- Respaldo completo de la MariaDB de producción: volcado tras congelar,
  SHA-256, restauración comprobada y archivo cifrado 1 año fuera del
  servidor (el procedimiento local quedó ensayado en `scripts/respaldo-mariadb`).
- Apagar los servicios PHP en los alojamientos, aviso a clientes con 7 días
  y redirección temporal de 30 días hacia la app nueva.
- Aceptación de la diferencia de latencia del detalle (7.21 ms frente a la
  línea base de 4 ms) o su corrección antes de cerrar §6.6.
- Custodia del respaldo y de los originales hasta entregar a la fase de
  cierre definitivo que corresponda.

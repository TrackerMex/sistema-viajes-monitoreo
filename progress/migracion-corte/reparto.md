# Reparto de migracion-corte (17)

Worktree: `.claude/worktrees/corte-17` (a crear cuando se implemente, tras cerrar la 16). Base: `postgres://tracker:tracker@localhost:5433/tracker_dev_17`. Manda la [spec](../../specs/migracion-corte/requirements.md); la comprobación previa contra el código está en [17-y-20.md](../preparacion/17-y-20.md) y sus enmiendas en [enmiendas-17-20.md](../preparacion/enmiendas-17-20.md).

Esta feature se construye y se ensaya **en local** con datos sintéticos, `compose.ensayo.yml` y dobles de servicios externos; el corte real de producción queda separado hasta que la persona dueña del proyecto entregue sus accesos, dominio, fecha y responsables.

| Parte | Requisitos | Archivos |
|---|---|---|
| **1 · Captura transaccional y reversa** | R28 a R35 | `db/migrations/0020_corte.sql`, `db/migrations/README.md`, `api/src/domain/corte.rs`, `api/src/domain/mod.rs`, `api/src/db/corte.rs`, `api/src/db/mod.rs`, `api/src/casos/reversa/{mod,exportar,simular,aplicar,verificar}.rs`, `scripts/reversa-corte`, `api/tests/corte_{captura,reversa}.rs`, `api/tests/auth_rls.rs` |
| **2 · Fase, última corrida y accesos** | R14, R17 a R26 | `api/src/importador/{reporte,verificacion}.rs`, `api/src/casos/corte_operacion/{mod,fase,ultimo_corte}.rs`, `api/src/casos/mod.rs`, `api/src/cli/{corte,mod}.rs`, `api/src/main.rs`, `compose.produccion.yml`, `api/tests/corte_{fase,importador,clerk}.rs` |
| **3 · Inventario, paridad y datos operativos** | R1 a R7 | `api/tests/corte_{inventario,equivalencia,datos_operativos}.rs`, `docs/corte/matriz-equivalencias.md` |
| **4 · Ventana, ensayo, telemetría web y cierre** | R8 a R13, R15, R16, R27, R36, R37 | `web/package.json` (`@sentry/react` 11.27.0), `web/src/lib/telemetria.ts`, `web/src/lib/telemetria.test.ts`, `web/src/lib/csp.ts`, `web/e2e/corte_apertura.spec.ts`, `scripts/ensayo-corte`, `compose.ensayo.yml` (solo si el ensayo exige servicios PHP nuevos; si se reutilizan los de `compose.linea-base.yml`, no se edita), `api/tests/corte_ventana.rs`, `docs/corte/{procedimiento-ventana,acta-en-blanco}.md`, `docs/security.md` |

Playwright: la parte 4 usa `E2E_PUERTO=4177` (o el puerto asignado al worktree) e instala sus respuestas simuladas en `web/e2e/corte_apertura.spec.ts`, sin tocar `web/e2e/api-sintetica.ts`.

## Orden

1. **La parte 1 publica primero** la migración `db/migrations/0020_corte.sql` (registro transaccional de captura para la ventana, privilegios y preparación de FK diferidas de `decisiones_rol` y `vinculos_clerk`), `api/src/domain/corte.rs` y `api/src/db/corte.rs`.
2. **Las partes 2, 3 y 4 empiezan en paralelo desde el día 1** sin esperar a la parte 1:
   - La parte 2 trabaja sobre `api/src/importador/{reporte,verificacion}.rs`, los comandos de fase/Clerk de `11`/`4`/`14` y `compose.produccion.yml`.
   - La parte 3 trabaja sobre `docs/api-legacy.md`, `api/tests/fixtures/paridad/casos.json`, `feature_list.json` y el núcleo de `13` (`domain/horarios.rs`, `db/programacion.rs`, `db/vinculos.rs`).
   - La parte 4 trabaja sobre la telemetría web (`@sentry/react`), `scripts/ensayo-corte` sobre `compose.ensayo.yml`, el acta y el procedimiento de ventana.
3. **Al final (integración local):** la parte 4 ejecuta el ensayo completo de ida y vuelta sobre `compose.ensayo.yml` usando el `scripts/reversa-corte` de la parte 1 y los reportes de la parte 2.

## Separación: local vs. persona dueña del proyecto

| Se construye y prueba en local | Espera datos o accesos del dueño del proyecto |
|---|---|
| Migración `0020_corte.sql`, registro de captura, `scripts/reversa-corte` contra MariaDB local con seed (`compose.dev.yml` / `compose.ensayo.yml`). | Acceso remoto solo `SELECT` a MariaDB de Hostinger con IP de Dokploy restringida y TLS verificado (R17). |
| Ampliación de `verificacion.rs` / `reporte.rs` (ambas sumas + JSON), pruebas de códigos 0–5 y `tracker_cambiar_fase` de la 11. | Dominio de la app, DNS, acceso a Dokploy para `stop` de `refresco`, promoción de imagen y retiro tras cierre positivo (R14, R36). |
| Ensayo del trámite de Clerk (`clerk invitar\|vincular\|reconciliar\|correo` de la 14) contra instancia de desarrollo o doble de pruebas. | Instancia de Clerk de producción, `CLERK_SECRET_KEY` del proceso de operador y cuentas de prueba por perfil (R12, R20–R22, R26). |
| Matriz R1–R7, diagnóstico R5, ensayos de corte/reversa R10–R13 con reloj, responsables y fallos simulados en `compose.ensayo.yml`. | Fecha real de ventana (segundo domingo tras ensayo aprobado, 02:00 CDMX), titular, suplente, canales de aviso T−48 h (R8). |
| Telemetría web `@sentry/react` depurada con transporte falso y pruebas de CSP/filtros de confidencialidad R37. | Revocación real del receptor Make y cese de Apps Script de Google Sheets en proveedor y hosting PHP (R6, R7, R15). |
| Pruebas de restauración y réplica simulada sobre copias locales aisladas (R12, R16). | Custodia cifrada fuera del dominio de fallo primario y réplica síncrona WAL en alojamiento PostgreSQL (R12, R16, R33). |

Ninguna parte hace commit en este ensayo de reparto; al implementar, las partes 1 y 2 hacen commit por nombre de archivo (`git add <archivo>`, nunca `-A`) cuando publiquen sus piezas compartidas.

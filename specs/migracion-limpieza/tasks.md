---
feature: "migracion-limpieza"
status: draft
tags: [harness, spec]
---

# Tareas — [[migracion-limpieza]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> conserva sus sub-items en el orden preparar → comprobar → retirar
> (enmienda técnica del leader, 2026-12-16).
> Fases (enmienda técnica del leader, 2026-12-16): cada tarea dice `local`
> (se puede hacer antes del corte, sin retirar nada) o `tras el corte`
> (necesita el corte real, el respaldo verificado y el periodo de estabilidad).
> Dentro de cada R van en el orden preparar → comprobar → retirar. Cada tarea
> nueva dice su prueba y qué la haría fallar.

## R1 — Verificación de precondiciones (`migracion-corte`, estabilidad y `api-legacy.md`)

- [ ] `local` (1) Escribir el script de verificación de precondiciones. Prueba: se ejecuta hoy; falla porque `migracion-corte` no está `done`, y pasa cuando lo esté, hayan pasado 14 días sin incidentes críticos y cada endpoint de `docs/api-legacy.md` tenga equivalente o retiro aprobado. Falla si deja pasar cualquiera de las tres condiciones.
- [ ] `tras el corte` (2) Ejecutar la verificación de inventario `docs/api-legacy.md` y el checklist de estabilidad sobre el estado real.
- [ ] `tras el corte` (3) Documentar la evidencia de cumplimiento.

## R2 — Respaldo verificado de MariaDB y etiqueta git pre-limpieza

- [ ] `local` (1) Definir el procedimiento y su prueba de verificación (checksum + restauración) y ensayarlo con datos sintéticos del compose local. Falla si el restaurado no coincide en conteos por tabla con el origen.
- [ ] `tras el corte` (2) Generar el respaldo de producción, verificar integridad, archivarlo cifrado fuera del servidor y crear la etiqueta git anotada. Necesita los accesos de la persona dueña.
- [ ] `tras el corte` (3) Confirmar el registro del respaldo y la etiqueta sin errores; si la verificación falla, detenerse sin apagar MariaDB ni tocar `legacy/`.

## R3 — Apagado de PHP y retiro de sincronización periódica y `LEGACY_DATABASE_URL`

- [ ] `local` (1) Escribir la prueba que exige la ausencia de `LEGACY_DATABASE_URL` y `LEGACY_ADMIN_DATABASE_URL`, de los subcomandos `refrescar`, `importar`, `clerk importar` y `clerk sincronizar`, de `scripts/clerk-prueba-real` y del servicio `refresco` de `compose.produccion.yml`, y la presencia de `clerk invitar`, `vincular`, `reconciliar` y `correo`. Hoy falla (existen); pasa tras el retiro.
- [ ] `local` (2) Preparar el recorte de configuración: `.env.example`, `.cargo/config.toml` y la documentación de variables, y el destino de `GET /api/v2/fase` (forma conservada: `ultimo_refresco` nulo, `atrasado` falso).
- [ ] `tras el corte` (3) Apagar PHP, retirar la sincronización, `importar`, `clerk importar|sincronizar` y el vigía de refresco de `alertas.rs`; refactor de configuración y pruebas verdes.

## R4 — Eliminación de `legacy/`, `api/src/importador/`, `sqlx/mysql` y scripts legacy

- [ ] `local` (1) Escribir la prueba/check de ausencia de los artefactos legacy y de la feature `mysql` (hoy roja: existen).
- [ ] `local` (2) Reescribir `scripts/tracker-local` para sembrar PostgreSQL sin `legacy-db` ni `tracker-api importar`. Prueba: arranca el entorno local; falla si pide el puerto 3306, `LEGACY_DATABASE_URL` o `importador_corridas`.
- [ ] `local` (3) Escribir la migración `0022_limpieza.sql`. Prueba: tras migrar, `importador_corridas` y `migration_map` no existen, `GET /api/v2/fase` responde con su forma (`ultimo_refresco` nulo, `atrasado` falso) y `tocar_updated_at()` sigue existiendo por los triggers de las tablas vivas. Falla si falta cualquiera de las cuatro. `0002_importador.sql` no se edita.
- [ ] `local` (4) Adaptar la CI y la configuración: `.github/workflows/harness.yml` (sin `legacy-db`, sin `submodules` y sin la auditoría de `legacy/`), `init.config.sh`, `.gitleaks.toml` y `scripts/prueba-imagen`. Prueba: el CI local (`./init.sh --harness-only` y `scripts/prueba-imagen`) pasa; falla si queda una referencia viva a MariaDB o al refresco.
- [ ] `tras el corte` (5) Retirar submódulos y `.gitmodules`, módulos del importador y de las marcas retiradas, compose de fixtures, línea base y ensayo, scripts de medición y fixtures exclusivos.
- [ ] `tras el corte` (6) Limpiar `Cargo.toml`/`Cargo.lock` (sin `mysql`, sin `regex-automata`) con build verde.

## R5 — Tests de paridad en verde sobre PostgreSQL sin MariaDB ni `legacy/`

- [ ] `local` (1) Escribir el escenario PostgreSQL en `api/tests/fixtures/paridad/` y la nueva siembra de `api/tests/comun/lectura.rs` sin `BaseMaria` ni `tracker_api::importador`. Prueba: las pruebas de paridad corren con MariaDB apagada; falla mientras la siembra dependa de MariaDB.
- [ ] `local` (2) Escribir la prueba de equivalencia entre las dos siembras (misma base de tablas y filas que usan las de paridad). Falla si difieren aunque sea una fila.
- [ ] `local` (3) Separar en `api/tests/comun/mod.rs` lo que usa MariaDB: los módulos `maria`, `importador` y `legacy` los declara solo cada prueba que los necesita, no el módulo común. Prueba: las pruebas que se conservan compilan y pasan en una copia del repo sin `legacy/`; falla si alguna todavía arrastra esos módulos. Las del importador siguen en verde hasta el corte.
- [ ] `tras el corte` (4) Retirar `comun/maria.rs`, `comun/importador.rs` y `comun/legacy.rs` junto con las pruebas que los usan.
- [ ] `tras el corte` (5) Verificar toda la suite de paridad en verde sin MariaDB ni `legacy/` (`lectura_paridad`, `notificaciones_paridad`, `monitoreo_paridad`, `monitoreo_escrituras_php`).

## R6 — Medición de métricas finales y actualización de `docs/stack.md` §6.3

- [ ] `local` (1) Generar el volumen sintético en PostgreSQL antes de retirar el importador (hoy `db/dev/volumen/generar.sql` es una plantilla de MariaDB). Prueba: el volumen se crea y se consulta solo con PostgreSQL; falla si requiere `legacy-db`.
- [ ] `local` (2) Ejecutar las mediciones con `medir_lectura.rs` y el build de `web/`, y registrar la columna «Al terminar» y el comando en `docs/stack.md` §6.3.
- [ ] `local` (3) Confirmar métricas iguales o mejores que la línea base del PHP (o diferencia documentada y aceptada). Falla si la columna queda vacía o si empeora sin justificación.

## R7 — Higiene de stack, `cargo deny`, `./init.sh` y documentación limpia

- [ ] `local` (1) Verificar `stack-check`, `audit`, `gitleaks` y la ausencia de referencias legacy en la documentación listada por R7 (incluidos `docs/verification.md`, `docs/despliegue.md`, `README.md`, `STATUS.md`, `CLAUDE.md`, `AGENTS.md` y `.claude/stack-profile.md`). Falla si queda una referencia viva fuera de los documentos históricos.
- [ ] `tras el corte` (2) Actualizar `.env.example`, `docs/conventions.md`, `docs/security.md` y CI.
- [ ] `tras el corte` (3) Confirmar `./init.sh` completo en verde, sin `LEGACY_DATABASE_URL` ni dependencias MySQL/MariaDB.

## R8 — Cierre a `mode: normal`, skills y regeneración de mapas

- [ ] `local` (1) Verificar el estado de `stack-profile.md`, `skills-lock` y los mapas desactualizados.
- [ ] `tras el corte` (2) Pasar `stack-profile.md` a `mode: normal`, limpiar skills temporales y correr `scripts/project-maps`.
- [ ] `tras el corte` (3) Confirmar `./init.sh --harness-only` en verde.

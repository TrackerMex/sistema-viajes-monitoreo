---
feature: "migracion-limpieza"
status: draft        # draft | approved
tags: [harness, spec]
---

# Tareas — [[migracion-limpieza]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.

## R1 — Verificación de precondiciones (`migracion-corte`, estabilidad y `api-legacy.md`)

- [ ] (1) Escribir test/script de verificación de precondiciones que falla si falta corte o equivalencia
- [ ] (2) Ejecutar verificación de inventario `docs/api-legacy.md` y checklist de estabilidad
- [ ] (3) Documentar evidencia de cumplimiento

## R2 — Respaldo verificado de MariaDB y etiqueta git pre-limpieza

- [ ] (1) Definir procedimiento y prueba de verificación (checksum + restauración)
- [ ] (2) Generar respaldo verificado, archivar y crear etiqueta git anotada
- [ ] (3) Confirmar registro de respaldo y etiqueta sin errores

## R3 — Apagado de PHP y retiro de sincronización periódica y `LEGACY_DATABASE_URL`

- [ ] (1) Escribir test que verifica ausencia de `LEGACY_DATABASE_URL` y subcomando `importar`
- [ ] (2) Apagar PHP, retirar sincronización, `importar` y `clerk sincronizar`
- [ ] (3) Refactor de configuración y tests verdes

## R4 — Eliminación de `legacy/`, `api/src/importador/`, `sqlx/mysql` y scripts legacy

- [ ] (1) Escribir test/check de ausencia de artefactos legacy y feature `mysql`
- [ ] (2) Retirar submódulos, módulos, compose y scripts de migración
- [ ] (3) Limpiar `Cargo.toml` / `Cargo.lock` con build verde

## R5 — Tests de paridad en verde sobre PostgreSQL sin MariaDB ni `legacy/`

- [ ] (1) Adaptar carga del escenario de paridad para ejecutarse solo contra PostgreSQL (test rojo sin MariaDB)
- [ ] (2) Desacoplar `lectura_paridad.rs` y pares de `BaseMaria`
- [ ] (3) Verificar toda la suite de paridad en verde

## R6 — Medición de métricas finales y actualización de `docs/stack.md` §6.3

- [ ] (1) Definir script/comando de medición final sobre PostgreSQL y `web/dist`
- [ ] (2) Ejecutar mediciones y registrar columna «Al terminar» en `docs/stack.md` §6.3
- [ ] (3) Confirmar métricas iguales o mejores que la línea base

## R7 — Higiene de stack, `cargo deny`, `./init.sh` y documentación limpia

- [ ] (1) Verificar `stack-check`, `audit`, `gitleaks` y ausencia de referencias legacy en docs
- [ ] (2) Actualizar `.env.example`, `docs/conventions.md`, `docs/security.md` y CI
- [ ] (3) Confirmar `./init.sh` completo en verde

## R8 — Cierre a `mode: normal`, skills y regeneración de mapas

- [ ] (1) Verificar estado de `stack-profile.md`, `skills-lock` y mapas desactualizados
- [ ] (2) Pasar `stack-profile.md` a `mode: normal`, limpiar skills temporales y correr `scripts/project-maps`
- [ ] (3) Confirmar `./init.sh --harness-only` en verde

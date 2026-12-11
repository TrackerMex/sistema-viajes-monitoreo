# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## Plantilla (sesión sin iniciar)

```
feature: —
inicio: —
agentes lanzados: —
estado: sin sesión activa
```

## Sesión activa (2026-12-11)

```
feature: migracion-preparacion
id: 1
rama: feat/migracion-preparacion
inicio: 2026-12-11 15:50
plan:
  - explorer: tablas y columnas que el PHP usa y faltan en 01_schema.sql (R4) → hecho
  - implementer: TDD en el orden de tasks.md (R8, R11, R9–R10, R1–R7, R12, R13–R14)
  - reviewer: ./init.sh independiente y veredicto en progress/review_migracion-preparacion.md
estado: in_progress
bloqueos: —
spec_author: done (aprobada en el chat el 2026-12-11)
explorer: done → progress/explore_migracion-preparacion.md (12 diferencias, todas del Planificador)
implementer: en curso → progress/impl_migracion-preparacion.md
reviewer: pendiente
skills: Fase 1 hecha → .claude/stack-profile.md (revisión en progress/skills_candidatas.md);
  el humano aprobó las 12 skills y las 6 herramientas. Fase 2 (instalar) al cerrar esta feature
```

Decisiones del leader sobre las dudas del explorer (pendientes de confirmar con el volcado de estructura de producción):
- Se agregan las 12 diferencias (R4, R5). Los tipos se ensanchan cuando dos fuentes difieren (`viaje_tramos.ruta` a 500).
- No se agregan restricciones que no estén en `01_schema.sql` y que podrían rechazar datos de producción al importar (UNIQUE `uq_viaje_tramo`, UNIQUE de `legacy_key`, FK `fk_viajes_created_by`, nombre único de operador): quedan anotadas en `db/migrations/README.md` hasta tener el volcado.
- Sí se agregan las FK `operadores.cliente_id → clientes` (ON DELETE CASCADE, igual que `unidades`) y `unidades.operador_id → operadores` (ON DELETE SET NULL), que pide R5.
- `migracion_backup_corp_oj011_20260826` queda fuera.

---

_Cuando inicies una sesión, reemplaza la plantilla con:_

```
feature: <nombre de la feature>
id: <id en feature_list.json>
inicio: <fecha y hora>
plan:
  - <paso 1>
  - <paso 2>
estado: pending / spec_ready / in_progress / done
bloqueos: —
spec_author: pendiente / en curso / done
implementer: pendiente / en curso / done
reviewer: pendiente / en curso / aprobado / rechazado
```

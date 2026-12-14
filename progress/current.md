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

## Sesión activa (2026-12-14)

```
feature: migracion-esquema-produccion
id: 22
rama: feat/migracion-esquema-produccion
inicio: 2026-12-14
plan:
  - implementer: TDD en el orden de specs/migracion-esquema-produccion/tasks.md (R1–R15)
  - reviewer: ./init.sh independiente y veredicto en progress/review_migracion-esquema-produccion.md
estado: in_progress
bloqueos: —
spec_author: done (aprobada por el humano en el chat el 2026-12-14 con las 4 recomendaciones)
specs anotadas: migracion-importador (R5, R6, R13, R14, R16, R17, R19, R20) y migracion-preparacion (R8)
implementer: entregado (b0858a8) → progress/impl_migracion-esquema-produccion.md; R1–R15 en TDD; 188 pruebas de Rust en verde
reviewer: en curso → progress/review_migracion-esquema-produccion.md (incluye la corrida real contra el volcado de producción, aislada)
aparte: 2026-12-15 07:07, verificación posterior de R23 de migracion-inventario-legacy en otro día
```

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

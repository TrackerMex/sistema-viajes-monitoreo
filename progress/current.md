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
feature: migracion-inventario-legacy
id: 3
rama: feat/migracion-inventario-legacy
inicio: 2026-12-14
plan:
  - implementer: TDD en el orden de specs/migracion-inventario-legacy/tasks.md (R1–R25)
  - reviewer: ./init.sh independiente y veredicto en progress/review_migracion-inventario-legacy.md
estado: in_progress
bloqueos: —
spec_author: done (aprobada por el humano en el chat el 2026-12-14, con las recomendaciones; JWT_SECRET compartido: no se sabe)
implementer: entregado (812d39c) → progress/impl_migracion-inventario-legacy.md; 2 desviaciones de TDD declaradas; 4 fallas Altas nuevas en legacy por verificar
reviewer: en curso → progress/review_migracion-inventario-legacy.md
seguridad: 3 fallas del PHP de producción en docs/security.md; el humano avisa a los dueños de los repos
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

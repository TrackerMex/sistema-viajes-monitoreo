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

## Sesión activa (2026-12-13)

```
feature: migracion-importador
id: 2
rama: feat/migracion-importador
inicio: 2026-12-13
plan:
  - implementer: TDD en el orden de specs/migracion-importador/tasks.md (R1–R25) + entregables de línea base
  - reviewer: ./init.sh independiente y veredicto en progress/review_migracion-importador.md
estado: in_progress
bloqueos: — (volcado de estructura de producción: si llega antes de terminar, solo se alinea lo que impida importar)
spec_author: done (aprobada por el humano en el chat el 2026-12-13, con las 4 recomendaciones)
implementer: en curso → progress/impl_migracion-importador.md
reviewer: pendiente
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

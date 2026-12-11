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

## Esperando al humano (2026-12-11)

```
feature: migracion-preparacion
id: 1
estado: pending (spec escrita, sin aprobar)
bloqueos: gate humano
  - docs/product.md          → marcar «Aprobado por humano» y status: approved
  - docs/stack.md            → marcar «Aprobado por humano» (al aprobar pasa a status: migrating)
  - docs/visual-direction.md → marcar «Aprobado por humano» y status: approved
  - specs/migracion-preparacion/requirements.md → marcar la casilla y status: approved
siguiente: harness-stack-skills (propuesta de skills en .claude/stack-profile.md), luego implementer
spec_author: done (escrita por el leader con el contexto del kit)
implementer: pendiente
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

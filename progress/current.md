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

## Sesión activa (2026-12-15, desde las 10:15)

Sin feature `in_progress`: se preparan specs en paralelo (AGENTS.md §3 y §4, decisiones del humano del 2026-12-15).

| Spec | Agente | Dónde |
|---|---|---|
| `migracion-lectura-viajes` (5) | spec_author (subagente de Claude) | `specs/migracion-lectura-viajes/` |
| `sistema-de-diseno` (6) | spec_author (subagente de Claude) | `specs/sistema-de-diseno/` |
| `migracion-administracion` (14) | Codex en herdr (`tracker-codex`, espacio `tracker`) | resumen en `progress/spec_migracion-administracion_resumen.md` |
| `migracion-notificaciones` (12) | Antigravity en herdr (`tracker-agy`) | resumen en `progress/spec_migracion-notificaciones_resumen.md` |

- Codex corre con `--sandbox workspace-write --ask-for-approval never`, sin confiar en hooks.
- Ninguno de los agentes de herdr hace commits ni toca código: el leader revisa y commitea.
- Plan: aprobar las specs 5 y 6 (aprobación delegada si solo traen decisiones técnicas) e implementarlas en paralelo, cada una en su rama y su worktree.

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

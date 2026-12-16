# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## Sesión 2026-12-16 — 5 agentes en herdr

Workspace `tracker` de herdr (w5). El leader (Claude) coordina, revisa, hace los commits y además
implementa con sus subagentes (petición del humano del 2026-12-16).

| Agente | Trabajo | Escribe en |
|---|---|---|
| Claude: implementer en worktree | `migracion-lectura-viajes` (5), rama `feat/migracion-lectura-viajes`; dueño de Docker | worktree propio |
| Claude: implementer en worktree | `sistema-de-diseno` (6), rama `feat/sistema-de-diseno`; no toca Docker | worktree propio |
| `tracker-codex` (Codex) | spec_author de `migracion-escritura-monitoreo` (13) | `specs/migracion-escritura-monitoreo/` |
| `tracker-oc` (OpenCode) | spec_author de `pantalla-inicio` (7) | `specs/pantalla-inicio/` |
| `tracker-oc2` (OpenCode) | spec_author de `pantalla-detalle-viaje` (9) | `specs/pantalla-detalle-viaje/` |
| `tracker-agy` (Antigravity) | spec_author de `pantalla-mis-viajes` (10) | `specs/pantalla-mis-viajes/` |

Siguientes specs en cola: 8, 15, 11, 16, 24, 23, 19.

Los agentes de herdr no tienen el guardián del harness. Se les dio por escrito: no leer archivos de
entorno ni secretos, no hacer commit, push ni cambios de rama, no tocar `legacy/`, `api/`, `web/`,
`db/` ni `feature_list.json`, y no correr Docker ni `./init.sh`. El leader revisa cada spec antes de
hacer su commit.

```
feature: migracion-lectura-viajes
id: 5
inicio: 2026-12-16
estado: in_progress
implementer: en curso
reviewer: pendiente
```

```
feature: sistema-de-diseno
id: 6
inicio: 2026-12-16
estado: in_progress
implementer: en curso
reviewer: pendiente
```

---

## Plantilla (sesión sin iniciar)

```
feature: —
inicio: —
agentes lanzados: —
estado: sin sesión activa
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

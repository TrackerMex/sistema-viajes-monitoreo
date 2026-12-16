# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## Sesión 2026-12-16 — 5 agentes en herdr

Workspace `tracker` de herdr (w5). El leader (Claude) coordina, revisa, hace los commits y además
implementa con sus subagentes (petición del humano del 2026-12-16).

| Agente | Trabajo | Estado |
|---|---|---|
| Claude: implementer en worktree | `migracion-lectura-viajes` (5), rama `feat/migracion-lectura-viajes`; dueño de Docker | en curso |
| Claude: implementer en worktree | `sistema-de-diseno` (6), rama `feat/sistema-de-diseno`; no toca Docker | en curso |
| Claude: spec_author | `migracion-portal-cliente` (15) | en curso |
| Claude: spec_author | `migracion-convivencia-lectura` (11) | en curso |
| `tracker-codex` (Codex) | specs 13 (borrador listo) y 16 | 16 en curso |
| `tracker-oc` (OpenCode) | specs 7 (borrador, revisión 1 lista) y 19 | 19 en curso |
| `tracker-oc2` (OpenCode) | specs 9 (borrador, revisión 1 lista) y 18 | 18 en curso |
| `tracker-agy` (Antigravity) | specs 10 (revisión 1 lista), 8 y 24 (borradores listos) y 23 | 23 en curso |

Orden y dueño de las piezas compartidas de las pantallas: `progress/pantallas-componentes.md`.
Quedan sin spec: 17 (corte), 20 (mapa en vivo, espera acceso al proveedor GPS) y 21 (limpieza).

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

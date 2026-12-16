# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## Sesión 2026-12-16 — 5 agentes en herdr

Workspace `tracker` de herdr (w5). El leader (Claude) coordina, revisa, hace los commits y además
implementa con sus subagentes (petición del humano del 2026-12-16).

| Agente | Trabajo | Estado |
|---|---|---|
| Claude: implementer en worktree | `migracion-lectura-viajes` (5), rama `feat/migracion-lectura-viajes`; dueño de Docker. Corrige la revisión temprana de Codex y la enmienda E1–E4 | en curso |
| Claude: implementer en worktree | `sistema-de-diseno` (6), rama `feat/sistema-de-diseno`; no toca Docker. Corrige la revisión temprana de OpenCode 2 | en curso |
| `tracker-codex` (Codex) | revisión de coherencia de las decisiones entre specs → `progress/revision-coherencia-decisiones.md` | en curso |
| `tracker-oc` (OpenCode, Muse Ember 1.1) | exploración de la 15 → `progress/explore_migracion-portal-cliente.md` | en curso |
| `tracker-oc2` (OpenCode, Muse Ember 1.1) | decisiones en la spec 18 | en curso |
| `tracker-agy` (Antigravity) | exploración de la 13 → `progress/explore_migracion-escritura-monitoreo.md` | en curso |

**Decisiones del día.**
- El humano aceptó todas las recomendaciones de `progress/preguntas-negocio.md` y delegó en el leader las decisiones futuras (AGENTS.md §3). Las reglas que cambian están en `docs/product.md` §6.
- Orden de la API y dueños de las piezas compartidas: `progress/orden-api.md` (5 → 11 → 13 → 14 → 12 → 15 → 16 → 17 → 19 → 23 → 18 → 20 → 24 → 21). Las pantallas, en `progress/pantallas-componentes.md` (6 → 7 → 8 → 9 → 10).
- Specs aprobadas por el leader el 2026-12-16 (pasan a `spec_ready`): 7, 8, 9, 10, 11, 13, 15, 16, 17, 19, 20, 21, 23 y 24. Se reaprobaron las enmiendas de 12 y 14. Solo falta la 18.
- Datos pendientes del humano (no bloquean specs, sí el despliegue): el subdominio y el DNS, el acceso remoto a la MariaDB de Hostinger, el proveedor de GPS y la fecha y los responsables del corte.
- Siguiente oleada de implementación: la 11 al cerrar la 5, y la 7 al cerrar la 6.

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

# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## Coordinación · 2026-12-16, 10:29 CDMX

El usuario delegó la coordinación en esta consola de Codex. En `main` las features
5 y 6 figuran listas hasta integrar sus ramas. Cada rama mantiene una sola en curso.
El plan es corregir R1 y R2, revisar visibilidad y paridad en la 5, y verificar la 6
con revisión independiente. Solo la 5 administra Docker. Los cuatro agentes de Herdr
revisan aislamiento (Codex), paridad (OpenCode), sistema de diseño (OpenCode 2)
y cobertura R11–18 (Antigravity).

## Relevo de Claude a Codex · 2026-12-16, 10:25 CDMX

En `main` (`6d809b2`) hay 5 features terminadas, 2 en curso y 17 con spec lista.
La 18 ya quedó aprobada. La tabla de abajo conserva el reparto original de Claude.
Herdr muestra los cuatro agentes de `tracker` (`w5`) en espera y ningún panel de Claude
en ese espacio. Los cuatro encargos y tres informes están sin agregar a Git en `progress/`.
Revisar los 35 hallazgos de `revision-coherencia-decisiones.md` por feature, empezando
por 01 y 03 de la 5. El contrato de incidencias de cliente aún incluye dirección e
identificadores que no figuran en la lista de `docs/product.md` §6.

**Dónde retomar**

1. Conservar los dos worktrees en `.claude/worktrees/`. Ambos parten de una versión
   15 commits anterior a `main`. Los tres árboles declaran la 5 y la 6 en curso.
   Por eso `./init.sh --harness-only` se detiene en `init.sh` 158–167. Alinear el
   registro con AGENTS.md §4, una feature activa por rama, antes de la verificación completa.
2. API 5 en `agent-a4af3c2366888aa7a` (`feat/migracion-lectura-viajes`, `223e025`).
   Hay cinco archivos modificados sin commit. Retomar R1 y R2 en `api/tests/lectura_comun.rs`.
   De cinco pruebas sin base con Clerk simulado pasaron tres. Con el pool inaccesible,
   `HEAD /api/v2/viajes` devolvió 503 en vez de 405 y `GET /api/v2/viajes?cualquiera=1`
   devolvió 503 en vez de 400. Revisar el orden de validación, completar la paridad,
   el contrato OpenAPI y los tipos web, y actualizar la trazabilidad (20 filas pendientes).
3. Web 6 en `agent-aed3332a928241dbd` (`feat/sistema-de-diseno`, `a6ef965`).
   Árbol limpio, 43 requisitos con trazabilidad. Pasaron typecheck, lint, build y
   189 pruebas de Vitest en 35 archivos. Falta la verificación completa y la revisión
   independiente para cerrar. Inicio aún muestra «En preparación».

En este diagnóstico no se ejecutó la suite con bases ni se modificaron las ramas de
implementación. Después de la 5 sigue la 11. Después de la 6 sigue la 7, con el contrato
de viajes y KPIs de la 5.

## Reparto inicial de Claude · 2026-12-16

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
- El leader aprobó las specs 7, 8, 9, 10, 11, 13, 15, 16, 17, 18, 19, 20, 21, 23 y 24 el 2026-12-16 y reaprobó las enmiendas de 12 y 14.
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

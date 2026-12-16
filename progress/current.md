# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## 2026-12-16 · Lectura de viajes (5)

Codex coordina desde las 10:29 CDMX. La 6 se cerró con revisión independiente.
La rama `feat/migracion-lectura-viajes` conserva el trabajo activo de la 5,
incluidas las correcciones de R1–R4 y E1–E4. Pasaron los 52 casos de paridad.
Queda medir R25, integrar la web de la 6, verificar y revisar la entrega.
Los entregables de Herdr están en los dos informes de exploración de 13 y 15 y en
`progress/revision-coherencia-decisiones.md`. Revisar los hallazgos pertinentes
antes de implementar cada spec. El orden está en `progress/orden-api.md` y
`progress/pantallas-componentes.md`.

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

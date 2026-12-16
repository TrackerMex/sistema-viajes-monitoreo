# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## Sesión en curso

```
feature: migracion-portal-cliente
id: 15
inicio: 2026-12-16 14:25 (America/Mexico_City)
plan:
  - contrato de la API primero, para que la web avance a la vez
  - API, web y pruebas por partes (progress/migracion-portal-cliente/)
  - integración, ./init.sh completo y revisión independiente
estado: in_progress
bloqueos: ninguno
spec_author: done
implementer: en curso: dos Claude (API) y dos opencode (web)
reviewer: pendiente
```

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

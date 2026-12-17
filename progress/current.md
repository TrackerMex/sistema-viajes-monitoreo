# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## Sesión en curso

```
feature: mapa-en-vivo
id: 20
inicio: 2026-12-16 23:25 CDMX
plan:
  - Migración 0021, receptor GPS y purga (subagente)
  - ETA, rutas del mapa y contrato (subagente)
  - Mapa, ficha y Seguimiento en vivo (agente de herdr)
  - Mapa y ETA en las pantallas existentes y en el enlace público (agente de herdr)
  - Integración con ./init.sh y revisión independiente
estado: in_progress
bloqueos: —
implementer: en curso
reviewer: pendiente
```

```
feature: mensajes-viaje
id: 23
inicio: 2026-12-16 21:30 (America/Mexico_City)
plan:
  - API, migración 0018 y contrato primero
  - conversación y aviso al operador; campana de mensajes
  - integración con ./init.sh completo y revisión independiente
base: la unión de la 14, la 24, la 12, la 15 y la 19; las correcciones de la 15 y la 19 se traen al terminar
estado: in_progress
bloqueos: ninguno
spec_author: done
implementer: en curso
reviewer: pendiente
```

## Plantilla (sesión sin iniciar)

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

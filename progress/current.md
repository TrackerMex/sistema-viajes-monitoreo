# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## Sesión en curso

```
feature: enlace-publico-seguimiento
id: 19
inicio: 2026-12-16 17:00 CDMX
plan:
  - Contrato, migración 0016 y enlace con sesión (Claude)
  - Enlace público y límite de peticiones en la API (tracker-oc2)
  - Diálogo «Compartir seguimiento» (tracker-oc3)
  - Vista pública (tracker-sq1)
  - Integración con ./init.sh y revisión independiente
estado: in_progress
bloqueos: —
implementer: en curso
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

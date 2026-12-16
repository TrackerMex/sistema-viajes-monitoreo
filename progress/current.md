# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## Sesión en curso

```
feature: migracion-administracion
id: 14
inicio: 2026-12-16 13:50 CDMX
plan:
  - Contrato y reparto en progress/migracion-administracion/contrato.md
  - API y base (Claude), operador de Clerk y fotografías PHP (Claude)
  - Web: usuarios (tracker-oc), resumen, clientes y guarda (tracker-oc2)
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

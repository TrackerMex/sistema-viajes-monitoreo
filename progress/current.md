# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## Sesión en curso

```
feature: migracion-importar-informes
id: 16
inicio: 2026-12-16 21:34 (America/Mexico_City)
plan:
  - contrato, migración 0017 e importación de Excel primero
  - informes, KPI y archivos PDF y CSV
  - pantallas de importación e informes; paridad con el PHP
  - integración con ./init.sh completo y revisión independiente
base: la unión de la 14, la 24, la 12, la 15 y la 19; las correcciones de la 15 y la 19 se traen al terminar
estado: in_progress
bloqueos: ninguno
spec_author: done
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

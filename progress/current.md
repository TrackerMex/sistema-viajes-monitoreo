# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## 2026-12-16 · pantalla-detalle-viaje (9)

Inicio 11:51 CDMX. En curso, con spec aprobada.
Codex integra la ruta, la consulta y sus estados. Herdr reparte el segmentado, la tabla, la bitácora y las pruebas de navegador. Verificación en cuatro anchos con datos sintéticos.
Primera pasada de Chromium con 136 casos correctos. En la revisión se reprodujeron
tres fallas en el tratamiento de incidencias y de tramos con huecos o cancelaciones.
Corregidas en 4f1cee1. En curso la segunda pasada y la revisión independiente.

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

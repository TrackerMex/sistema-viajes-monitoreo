# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## 2026-12-16 · pantalla-mis-viajes (10)

Inicio 12:00 CDMX. En curso, con spec aprobada.
La cola y el detalle comparten una sola consulta con alcance de cliente. Herdr reparte filtros, resumen, integración y navegador. Codex integra la ruta y revisa estados, selección y paginación.
Se reprodujo el uso de la caché anterior al cambiar de sesión. El ajuste de
206838d obliga a consultar de nuevo la identidad antes de mostrar la lista.
Se corrigió el regreso a origen con horas faltantes o heredadas. En ejecución
la verificación completa, la segunda pasada de navegador y la revisión.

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

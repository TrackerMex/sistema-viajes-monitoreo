# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## 2026-12-16 · pantalla-despacho (8)

Inicio a las 11:19 CDMX. Spec aprobada con la delegación del 16.
Implementación en feat/pantalla-despacho. Codex y Herdr se reparten las
rutas, la cola, el listado y la prueba de navegador. Se reutiliza Inicio,
incluidos sus enlaces de indicadores, los filtros y el cliente tipado.
Docker está reservado para la 11. Revisión independiente pendiente.

---

A las 11:26 quedaron entregadas las dos rutas. El listado cubre los estados
vacío, error y carga. Se comprobaron los identificadores de otras páginas,
el rechazo de fechas inexistentes y la distinción entre señal y validación
manual. Los tres componentes tienen 19 pruebas y las rutas 37 pruebas.
Se ejecutan Chromium y la suite del proyecto sobre la entrega.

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

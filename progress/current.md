# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## 2026-12-16 · pantalla-inicio (7)

Inicio a las 10:54 CDMX. Coordinación desde Codex mediante Herdr.
Estado en implementación en rama propia. Montar la vista de monitoreo, probar estados, teclado y las cuatro anchuras con datos simulados del contrato.
La 11 coordina Docker. La 7 trabaja con la web y evita tocar las bases.
El implementer comprobó los contratos de lectura, la sesión de Clerk y las capturas. Empieza con pruebas de permisos, fecha, estado y diferencias entre hitos. El equipo de Herdr prepara Playwright en paralelo.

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

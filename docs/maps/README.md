---
tags: [harness, maps]
---

# Mapas de tracker

> Diagramas para entender el proyecto sin leer el código. Ábrelos en el
> navegador: funcionan sin conexión. Los mantiene la skill `docs-project-maps`
> y se actualizan a medida que el proyecto crece.

tracker une la Bitácora (monitoreo) y el Planificador (clientes) en una sola
app: el cliente captura lo programado y monitoreo registra lo real. Si es tu
primera vez, empieza por los casos de uso y sigue con el flujo de vida de un
viaje.

## Diagramas

<!-- maps:index -->
_Todavía no hay diagramas. Se generan con `bash scripts/project-maps render`._
<!-- /maps:index -->

## Cómo funciona (Mermaid)

Diagramas escritos como texto: se ven en Obsidian, en VS Code (con soporte de
Mermaid en la vista previa) y en GitHub. Se editan a mano, en el mismo cambio
que modifica lo que describen.

| Diagrama | Qué explica |
|---|---|
| [Casos de uso por rol](casos-de-uso.md) | Quién usa tracker y para qué: clientes, monitoreo, admin y enlace público |
| [Flujo de vida de un viaje](flujo-viaje.md) | De la captura del cliente al cierre de monitoreo, con cambios, cancelación y reapertura |
| [Estados](estados-viaje.md) | Estados del viaje, del tramo y de la solicitud de edición, y qué los mueve |
| [Login y permisos](secuencia-login.md) | Clerk, la API, los roles, el filtro por cliente y RLS, paso a paso |
| [Flujo de la migración](flujo-migracion.md) | Las fases del PHP a tracker, el corte, el rollback y quién escribe dónde |
| [Convivencia](convivencia.md) | Servidor, refresco, almacenamiento y servicios externos antes del corte |

## Cómo se mantienen

- La fuente de cada diagrama está en `src/` y el HTML se genera a partir de
  ella: un JSON para los de archify, y un borrador `.stack.html` con su lista
  de iconos `.icons` para el diagrama del stack.
- Se revisan al cerrar cada feature que cambia la arquitectura.
- Si ves algo desactualizado, avisa: `./init.sh` también lo detecta.

---
tags: [harness, maps]
---

# Mapas de tracker

> Diagramas para entender el proyecto sin leer el código. Ábrelos en el
> navegador: funcionan sin conexión. Los mantiene la skill `docs-project-maps`
> y se actualizan a medida que el proyecto crece.

<!-- Escribe aquí, a mano, dos o tres frases de bienvenida: qué hace el proyecto
y por qué diagrama conviene empezar. -->

## Diagramas

<!-- maps:index -->
_Todavía no hay diagramas. Se generan con `bash scripts/project-maps render`._
<!-- /maps:index -->

## Cómo se mantienen

- La fuente de cada diagrama está en `src/` y el HTML se genera a partir de
  ella: un JSON para los de archify, y un borrador `.stack.html` con su lista
  de iconos `.icons` para el diagrama del stack.
- Se revisan al cerrar cada feature que cambia la arquitectura.
- Si ves algo desactualizado, avisa: `./init.sh` también lo detecta.

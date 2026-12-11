# Guía de migración dirigida

Material de apoyo del **Modo C** de `harness-stack-advisor`: el humano ya eligió
a qué stack migrar (p. ej. "de Express a Fastify", "de CRA a Vite", "de
JavaScript a TypeScript", "de Vue 2 a Vue 3", "de npm a pnpm", "de Flask a
FastAPI", "de MySQL a PostgreSQL"). El trabajo es que llegue sin romper nada,
no reabrir la elección.

## 1. Validar el destino (sin reabrir la decisión)

Puntúa el stack actual y el destino con la matriz de `criteria.md`. Después:

- **Destino sin señales de alerta:** sigue. No propongas alternativas que no se
  pidieron.
- **Destino con señales de alerta** (`criteria.md` §Señales de alerta: beta o
  rc, fin de soporte cercano, compilación nativa problemática, incompatible con
  otra pieza que se queda): escríbelo en §3 con la evidencia y ofrece **una**
  alternativa en la misma dirección (p. ej. la LTS anterior, o el framework
  hermano estable). Decide el humano. **Nunca sustituyas el destino por tu cuenta.**
- **Destino peor que el actual** en Estabilidad o Instalación (nota < 2): dilo
  claramente y propón también "conservar y endurecer". Si el humano mantiene el
  destino, se respeta.

## 2. Tabla de equivalencias

Una fila por pieza afectada. Lee el grafo (`graphify-out/GRAPH_REPORT.md`) para
no olvidar módulos que dependen de la pieza.

| Tipo de equivalencia | Significado | Coste |
|---|---|---|
| directa | Mismo concepto, otra API (renombrar, adaptar firmas) | bajo |
| adaptar | Existe, pero con otro modelo (middleware → hooks, callbacks → async) | medio |
| reescribir | No hay equivalente; se rehace la pieza | alto |
| sin equivalente | El destino no lo cubre: elegir librería (con `criteria.md`) o eliminar la funcionalidad | decisión humana |

Para cada pieza, busca y **enlaza la guía oficial de migración** y, si existe, el
**codemod oficial** del proveedor. Comprueba que corresponde a las versiones de
origen y destino exactas. Nunca escribas un comando de codemod de memoria.

## 3. Estrategia

| Estrategia | Cuándo | Cómo |
|---|---|---|
| **Incremental (por defecto)** | Casi siempre | Lo nuevo convive con lo viejo y se migra módulo a módulo. Gracias a la Clean Architecture, el cambio suele quedar en `infrastructure/`: se escribe un adaptador nuevo que implementa el mismo puerto y se cambia la inyección. |
| **Estrangulamiento (strangler fig)** | Servicios web o APIs | Un enrutador o proxy envía cada ruta al sistema nuevo o al viejo; las rutas pasan de uno a otro de una en una. |
| **Big bang** | Proyecto pequeño (pocas features `done`), o la convivencia es imposible (cambio de lenguaje en un binario, por ejemplo) | Una rama, una sola fase de cambio, y una red de seguridad completa antes de empezar. |
| **Datos: expandir y contraer** | Cambia el esquema o la base de datos | 1) añadir lo nuevo sin quitar lo viejo, 2) escribir en ambos, 3) migrar datos y verificar, 4) leer de lo nuevo, 5) retirar lo viejo. Cada paso es desplegable y reversible. |

Si el código tiene dependencias circulares entre capas (las detecta
`bash scripts/project-maps analysis`), rómpelas **antes** de migrar: impiden
mover un módulo sin arrastrar a los demás.

## 4. Red de seguridad (antes de tocar nada)

1. **Tests de paridad (caracterización).** Para cada flujo crítico, un test que
   fija el comportamiento **actual** (entradas → salidas, códigos HTTP, datos
   guardados) a través de interfaces que no cambian con la migración (HTTP, CLI,
   puertos de `application/`). Deben pasar antes y después de cada fase.
2. **Línea base de métricas** en §6.3 de `docs/stack.md`, medidas en el momento:
   tiempo de instalación limpia y de build, tiempo de tests, tamaño del bundle o
   del binario, latencia p95 de 2 o 3 endpoints, memoria en reposo, arranque en frío.
   Solo las que apliquen.
3. **Rollback:** cómo se vuelve atrás en cada fase (revertir el commit de la fase,
   bandera de configuración o de feature, ruta del proxy, copia de la base de
   datos). Una fase sin rollback claro se divide.

## 5. Fases → features

Orden estándar. Cada fase es una feature `pending` con su spec y su gate, y debe
dejar el proyecto **en verde** (build, tests y tests de paridad). Es un punto de
rollback.

| Orden | Feature | Qué incluye |
|---|---|---|
| 0 | `migracion-preparacion` | Higiene previa (`stack-check` sin avisos, pnpm si es JS/TS, versiones fijadas), tests de paridad de los flujos críticos, línea base de métricas |
| 1 | `migracion-convivencia` | Instalar el destino junto al origen; build y tests de ambos; primer adaptador o ruta en lo nuevo |
| 2..n | `migracion-<modulo>` | Un módulo o grupo por feature, en el orden del grafo: primero las hojas (los que nadie importa), después los de mucho fan-in |
| n+1 | `migracion-corte` | Cambiar puntos de entrada, rutas, despliegue y CI al destino; rollback probado |
| n+2 | `migracion-limpieza` | Quitar dependencias, código, configuración y skills del stack viejo; actualizar docs; regenerar mapas; comparar métricas con la línea base |

Requisito EARS de paridad que llevan todas las fases 1..n+1:

- **WHEN** se ejecutan los tests de paridad **THE SYSTEM SHALL** producir los
  mismos resultados que antes de la migración.

## 6. Criterios de terminado

- No queda ninguna pieza del stack viejo: dependencias, archivos de
  configuración, imágenes base ni pasos de CI. `detect-stack` ya no lo muestra.
- `bash scripts/stack-check` sin avisos.
- Tests de paridad en verde y conservados como tests de regresión.
- Métricas iguales o mejores que la línea base, o la diferencia aceptada por el
  humano y anotada en §6.3.
- `docs/stack.md` pasa de `migrating` a `approved` con el `fingerprint` nuevo;
  `AGENTS.md`, `STATUS.md`, `docs/architecture.md`, `docs/conventions.md`,
  `init.config.sh` y el CI describen solo el stack nuevo.
- Las skills temporales de la migración y las del stack viejo están
  desinstaladas (`harness-stack-skills`), y los mapas regenerados
  (`docs-project-maps`). Si había diagramas del stack, `stack-destino` pasa a
  ser el único (renómbralo a `stack`) y se borra `stack-actual`.

## Señales para frenar y volver a consultar al humano

- Una fase necesita más de dos intentos para quedar en verde.
- Los tests de paridad revelan diferencias de comportamiento que no estaban en
  la tabla de equivalencias.
- Aparece una pieza "sin equivalente" que no estaba prevista.
- Las métricas empeoran más de un 20 % respecto a la línea base.

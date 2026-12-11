# tracker — Bitácora + Planificador unificados

Plataforma de monitoreo logístico de TRACKER MEXICO GPS. Reemplaza a la
**Bitácora** (centro de monitoreo) y al **Planificador de Flotas** (captura del
cliente) con una sola app: el cliente captura lo programado y monitoreo
registra lo real, sobre el mismo viaje.

Estado: arranque. Ver [`STATUS.md`](STATUS.md).

## Dónde está cada cosa

| Archivo o carpeta                                              | Para qué sirve                                                                                                                         |
| -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `AGENTS.md`                                                    | Punto de entrada para personas y agentes: mapa del harness y, en §9, dominio, regla de oro, stack, estructura, comandos y convenciones |
| `CLAUDE.md`                                                    | Rol `leader` para Claude Code; importa `AGENTS.md`                                                                                     |
| `STATUS.md`, `feature_list.json`, `progress/`                  | Estado del proyecto y de cada feature (ciclo SDD)                                                                                      |
| `specs/<feature>/`                                             | Requisitos EARS, diseño, tareas y trazabilidad de cada feature                                                                         |
| `docs/product.md`, `docs/stack.md`, `docs/visual-direction.md` | Producto, decisión de stack y plan de migración, dirección visual (requieren aprobación humana)                                        |
| `docs/PLAN.md`, `docs/DISENO.md`, `docs/PROMPTS.md`            | Plan del equipo, detalle de componentes visuales y prompts por fase                                                                    |
| `docs/referencia/`                                             | Capturas del video de referencia y prototipo (`.dc.html`)                                                                              |
| `legacy/bitacora`, `legacy/planificador`                       | Los repos PHP como submódulos de solo lectura                                                                                          |

## Para empezar

```bash
git clone --recurse-submodules <repo>   # o, ya clonado: git submodule update --init
./init.sh --harness-only
```

El trabajo sigue el harness SDD (`AlexisSM377/harness-ssd-template`): una
feature a la vez, con spec aprobada por un humano antes de escribir código.

---
feature: "enlace-publico-seguimiento"
status: draft        # draft | approved
tags: [harness, spec]
---

# Tareas — [[enlace-publico-seguimiento]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.
>
> **Antes de R1:**
>
> - Rama `feat/enlace-publico-seguimiento` en su propio worktree. Esta feature toca
>   API y web; no toca `legacy/`, `db/` salvo su migración, ni `web/src/lib/api/`
>   (esa carpeta es de `migracion-lectura-viajes`). No recrea las bases sin avisar
>   al leader (otras features web corren en paralelo).
> - La capacidad de escritura nativa ([[design]] «Fase»): si
>   `migracion-notificaciones` o `migracion-administracion` ya la introdujeron, se
>   reutiliza; si no, esta feature la introduce (migración + `AppState` +
>   `AppError::SoloLectura`) y lo anota en `progress/impl_enlace-publico-seguimiento.md`.
> - `Dialogo`, `Esqueleto`, `Vacio`, `estados.ts` y `fechas.ts` de `pantalla-inicio`
>   (7) y el compuesto «Programado vs. real» de `pantalla-detalle-viaje` (9) deben
>   existir; si la 9 no está, el compuesto lo introduce esta feature y la 9 lo
>   reusa (regla de `progress/pantallas-componentes.md`). La tabla
>   `bitacora_eventos` es de `migracion-escritura-monitoreo` (13); si no está, se
>   crea mínima y la 13 la reutiliza.
> - Con el CLI fijado (`pnpm exec shadcn add` desde `web/`, solo registro oficial):
>   `switch` a `web/src/lib/ui/shadcn/`, adaptado (44 px, `borde-control`, foco 2 px
>   en `acento`). `checkbox` y `toast` los agrega `migracion-escritura-monitoreo`
>   (13), que se implementa antes; si faltaran, se avisa al leader en vez de
>   duplicarlos.
>
> **Orden sugerido:**
>
> 1. Migración `enlaces` + RLS + capacidad (si la introduce).
> 2. R1–R6 (crear, ver, actualizar, revocar, validación, aislamiento) con `domain`,
>    casos y `db`.
> 3. R7–R10 (vista pública, 404 único, límite, `noindex`, interino sin mapa).
> 4. R13 (`Interruptor`; `Casilla` y `Toast` reusados de la 13) y R11–R12 (diálogo + toasts).
> 5. R14 (contrato con cualquier pantalla huésped: 9, 10 y ficha de la 20), R15–R16 (estados y accesibilidad); R19 (revocación al enviar a papelera, con la 13).
> 6. R18 (cliente tipado), R17 (Playwright + axe).
> 7. Entregables: `docs/security.md`, `docs/api-v2.md` y los demás de [[design]].

## R1 — `POST` crear enlace: token de 32 bytes, vigencia, evento; 503 si apagada

- [ ] (1) Escribir test que falla para R1
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R2 — `GET` enlace activo del viaje o 404 sin oráculo

- [ ] (1) Escribir test que falla para R2
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R3 — `PATCH` actualizar permisos y vigencia, mismo token

- [ ] (1) Escribir test que falla para R3
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R4 — `DELETE` revocar: el token pasa a 404

- [ ] (1) Escribir test que falla para R4
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R5 — Cuerpo inválido: 400 `datos_invalidos` con parámetro y regla

- [ ] (1) Escribir test que falla para R5
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R6 — `cliente_editor` solo sus clientes (404 ajeno + RLS); `cliente_lector` 403

- [ ] (1) Escribir test que falla para R6
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R7 — Vista pública filtrada por permisos, sin IDs ni operador por defecto

- [ ] (1) Escribir test que falla para R7
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R8 — Token malo, inexistente, revocado o vencido: el mismo 404

- [ ] (1) Escribir test que falla para R8
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R9 — `noindex`, 120/min por IP con 429 y `Retry-After`, sin bitácora de lecturas

- [ ] (1) Escribir test que falla para R9
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R10 — Interino sin mapa (Cita + `Vacio`); mapa y ETA con la 20

- [ ] (1) Escribir test que falla para R10
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R11 — Diálogo sobre `Dialogo`: enlace, permisos, vigencia, aviso, tres acciones

- [ ] (1) Escribir test que falla para R11
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R12 — `Toast` (de la 13) de creado, guardado, copiado y desactivado; alternativa sin portapapeles

- [ ] (1) Escribir test que falla para R12
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R13 — `Interruptor` sobre Base UI para la 18 (`Casilla` y `Toast` son de la 13)

- [ ] (1) Escribir test que falla para R13
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R14 — Contrato con cualquier pantalla huésped (9, 10, ficha de la 20): botón único y diálogo con el viaje

- [ ] (1) Escribir test que falla para R14
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R15 — Teclado, foco, 44 × 44, texto + ícono y `prefers-reduced-motion`

- [ ] (1) Escribir test que falla para R15
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R16 — Errores junto a donde ocurrieron; vista vencida con `Vacio`

- [ ] (1) Escribir test que falla para R16
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R17 — Playwright de estructura + axe contra las dos capturas, artefactos

- [ ] (1) Escribir test que falla para R17
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R18 — Cliente `openapi-fetch` con sesión; vista pública sin sesión ni Bearer

- [ ] (1) Escribir test que falla para R18
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R19 — Papelera revoca el enlace; al restaurar no revive

- [ ] (1) Escribir test que falla para R19 (enviar a papelera con la 13 revoca el enlace; restaurar no lo revive)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

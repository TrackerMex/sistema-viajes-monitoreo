---
feature: "enlace-publico-seguimiento"
status: approved        # draft | approved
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
>   salvo `enlaces.ts`, `publico.ts` y los generados `openapi.json` y `tipos.ts`. No recrea las bases sin avisar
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
> - `Interruptor` va directo sobre `@base-ui/react/switch`, como `Casilla` sobre `checkbox` (sin `shadcn/switch.tsx`; Enmienda técnica del 2026-12-16, aprobada por el leader con la aprobación general del humano del 2026-12-16). `checkbox` y `toast` los agrega `migracion-escritura-monitoreo` (13).
>
> **Orden sugerido:**
>
> 1. Migración `0016_enlaces.sql` + RLS + función `SECURITY DEFINER` de lectura pública + capacidad (si la introduce).
> 2. R1–R6 (crear, ver, actualizar, revocar, validación, aislamiento; `Idempotency-Key` de la 14 sin `If-Match`) con `domain`, casos y `db`.
> 3. R7–R10 (vista pública, `AppError::EnlaceNoDisponible`, `AppError::Limite` + `Retry-After` + `API_PROXIES_DE_CONFIANZA`, `noindex`, interino sin mapa con `TablaProgramadoVsReal` opcional).
> 4. R13 (`Interruptor` sobre Base UI; `Casilla` y `Toast` reusados de la 13) y R11–R12 (diálogo con subtítulo como contenido sin cambiar `Dialogo` + toasts).
> 5. R14 (colocar botón en detalle del viaje y en Mis viajes con `acciones` de `ResumenMisViajes`, sin reabrir 9 ni 10), R15–R16 (estados y accesibilidad); R19 (revocación al enviar a papelera, con la 13).
> 6. R18 (cliente tipado y excepción de `/s/<token>` en `__root.tsx`), R17 (Playwright + axe).
> 7. Entregables: `docs/security.md` (incluida la frase de `/api/v2`), `docs/conventions.md` (`API_PROXIES_DE_CONFIANZA`, `EnlaceNoDisponible`, `Limite`), `docs/api-v2.md` y los demás de [[design]].

## R1 — `POST` crear enlace: token de 32 bytes, vigencia, evento; 503 si apagada

- [x] (1) Escribir test que falla para R1
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R2 — `GET` enlace activo del viaje o 404 sin oráculo

- [x] (1) Escribir test que falla para R2
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R3 — `PATCH` actualizar permisos y vigencia, mismo token

- [x] (1) Escribir test que falla para R3
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R4 — `DELETE` revocar: el token pasa a 404

- [x] (1) Escribir test que falla para R4
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R5 — Cuerpo inválido: 400 `datos_invalidos` con parámetro y regla

- [x] (1) Escribir test que falla para R5
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R6 — `cliente_editor` solo sus clientes (404 ajeno + RLS); `cliente_lector` 403

- [x] (1) Escribir test que falla para R6
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R7 — Vista pública filtrada por permisos, sin IDs ni operador por defecto

- [x] (1) Escribir test que falla para R7
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R8 — Token malo, inexistente, revocado o vencido: el mismo 404

- [x] (1) Escribir test que falla para R8
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R9 — `noindex`, 120/min por IP con 429 y `Retry-After`, sin bitácora de lecturas

- [x] (1) Escribir test que falla para R9
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R10 — Interino sin mapa (Cita + `Vacio`); mapa y ETA con la 20

- [x] (1) Escribir test que falla para R10
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R11 — Diálogo sobre `Dialogo`: enlace, permisos, vigencia, aviso, tres acciones

- [x] (1) Escribir test que falla para R11
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R12 — `Toast` (de la 13) de creado, guardado, copiado y desactivado; alternativa sin portapapeles

- [x] (1) Escribir test que falla para R12
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R13 — `Interruptor` sobre Base UI para la 18 (`Casilla` y `Toast` son de la 13)

- [x] (1) Escribir test que falla para R13
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R14 — Botón «Compartir» en detalle y Mis viajes (`acciones` de `ResumenMisViajes`) + contrato con 20

- [x] (1) Escribir test que falla para R14
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R15 — Teclado, foco, 44 × 44, texto + ícono y `prefers-reduced-motion`

- [x] (1) Escribir test que falla para R15
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R16 — Errores junto a donde ocurrieron; vista vencida con `Vacio`

- [x] (1) Escribir test que falla para R16
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R17 — Playwright de estructura + axe contra las dos capturas, artefactos

- [x] (1) Escribir test que falla para R17
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R18 — Cliente `openapi-fetch` con sesión; vista pública sin sesión ni Bearer

- [x] (1) Escribir test que falla para R18
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

## R19 — Papelera revoca el enlace; al restaurar no revive

- [x] (1) Escribir test que falla para R19 (enviar a papelera con la 13 revoca el enlace; restaurar no lo revive)
- [x] (2) Implementación mínima que lo pasa
- [x] (3) Refactor con tests verdes

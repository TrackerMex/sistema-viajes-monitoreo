---
feature: "sistema-de-diseno"
status: draft # draft | approved
tags: [harness, spec]
---

# Tareas — [[sistema-de-diseno]]

> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden.
>
> **Antes de R1:**
>
> - Rama `feat/sistema-de-diseno` en su propio worktree. Esta feature va en paralelo a `migracion-lectura-viajes`: no toques `api/`, `db/`, `compose*.yml`, Docker ni `web/src/lib/api/`, y no recrees las bases de `compose.dev.yml` ([[design]], «Coordinación»).
> - Las tres dependencias de [[design]] («Dependencias nuevas de `web/`»), con versión exacta y verificada en el registro de npm:
>   - `pnpm --dir web add --save-exact` para la fuente y los íconos;
>   - `pnpm --dir web add -D --save-exact` para `@testing-library/user-event`;
>   - luego `bash scripts/stack-check` y `pnpm audit`.
> - Confirma en el paquete instalado:
>   - el `font-family` que declara `@fontsource-variable/inter` y la ruta de su CSS del eje `wght`;
>   - el nombre de su archivo de licencia;
>   - si `lucide-react` exporta rutas por ícono.
>
>   Anótalo en `progress/impl_sistema-de-diseno.md`.
> - Las filas nuevas de `docs/visual-direction.md` §3 (`--color-blanco` y la tabla de radios con `--radius-campo`) van **antes** de R1: su prueba lee esa tabla.
>
> **Orden sugerido:**
>
> 1. R1, R2 y R3: los tokens. Luego R4, primero con su tabla de ejemplos. El recorrido de `web/src` falla hasta que R33 quite las clases sueltas de las pantallas que ya existen: es lo esperado, y se anota.
> 2. R5 y R6: la fuente y su licencia, con la prueba de la salida del build.
> 3. R7–R12 (botones), R13–R18 (campos), R19–R20 (chip) y R21–R25 (tarjeta, encabezado, aviso, marcos y contenido largo). Después, R26 y R28.
> 4. R35, R36 y R27: la muestra y el recorrido con el teclado.
> 5. R29, R30, R31 y R32: Clerk aparte, con su apariencia y su presupuesto.
> 6. R33 y R34: revestir las pantallas que ya existen. Con eso, el recorrido de R4 sobre `web/src` queda en verde.
> 7. Entregables de [[requirements]]: los documentos, `web/.oxlintrc.json`, la verificación manual en la muestra y la revisión con `web-design-guidelines`.
>
> Si una prueba de migracion-auth-roles necesita otro cambio que el montaje común de `prueba/entorno.tsx`, se detiene la feature y se vuelve a la spec (R34).

## R1 — Los tokens de color de visual-direction §3, exactos y sin la paleta de Tailwind

- [ ] (1) Escribir test que falla para R1
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R2 — Tipografía solo con tokens: Inter, tres pesos y ocho tamaños por rol

- [ ] (1) Escribir test que falla para R2
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R3 — Espaciado, radios, sombras, movimiento y la utilidad `foco`

- [ ] (1) Escribir test que falla para R3
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R4 — La prueba de valores sueltos falla con archivo, línea y valor

- [ ] (1) Escribir test que falla para R4
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R5 — Inter desde la salida del build, con `font-display: swap` y sin CDN

- [ ] (1) Escribir test que falla para R5
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R6 — La licencia OFL de Inter en `dist/licencias/`

- [ ] (1) Escribir test que falla para R6
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R7 — `Boton` con sus cinco variantes, en píldora y de 44 px

- [ ] (1) Escribir test que falla para R7
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R8 — Foco visible en `Boton` y `EnlaceBoton`

- [ ] (1) Escribir test que falla para R8
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R9 — `Boton` deshabilitado

- [ ] (1) Escribir test que falla para R9
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R10 — `Boton` cargando: mismo texto y ancho, enfocable y sin acción

- [ ] (1) Escribir test que falla para R10
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R11 — `Boton` solo con ícono exige su nombre accesible

- [ ] (1) Escribir test que falla para R11
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R12 — `EnlaceBoton` navega con el aspecto de `Boton`

- [ ] (1) Escribir test que falla para R12
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R13 — `Campo` con sus cinco tipos y la etiqueta asociada

- [ ] (1) Escribir test que falla para R13
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R14 — La ayuda de un `Campo`, enlazada con `aria-describedby`

- [ ] (1) Escribir test que falla para R14
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R15 — El error de un `Campo`: texto, ícono, borde y `aria-invalid`

- [ ] (1) Escribir test que falla para R15
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R16 — `Campo` obligatorio: `required` y «(obligatorio)»

- [ ] (1) Escribir test que falla para R16
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R17 — `Campo` de búsqueda: lupa y etiqueta para el lector de pantalla

- [ ] (1) Escribir test que falla para R17
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R18 — `Campo` deshabilitado

- [ ] (1) Escribir test que falla para R18
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R19 — `ChipEstado` con sus cuatro tonos, siempre con texto

- [ ] (1) Escribir test que falla para R19
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R20 — Un `ChipEstado` sin texto no se dibuja

- [ ] (1) Escribir test que falla para R20
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R21 — `Tarjeta` normal y de acento

- [ ] (1) Escribir test que falla para R21
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R22 — `EncabezadoPagina` con título regular, etiqueta, descripción y acciones

- [ ] (1) Escribir test que falla para R22
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R23 — `Aviso` de error e informativo

- [ ] (1) Escribir test que falla para R23
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R24 — `MarcoApp` y `PantallaDePaso`

- [ ] (1) Escribir test que falla para R24
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R25 — El texto largo se parte sin desbordar

- [ ] (1) Escribir test que falla para R25
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R26 — Contraste AA calculado desde `tokens.css`

- [ ] (1) Escribir test que falla para R26
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R27 — La muestra se recorre con el teclado en orden, con objetivos de 44 px

- [ ] (1) Escribir test que falla para R27
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R28 — Sin transiciones ni giro con `prefers-reduced-motion`

- [ ] (1) Escribir test que falla para R28
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R29 — Clerk recibe los colores y el radio de `tokens.css`

- [ ] (1) Escribir test que falla para R29
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R30 — Clerk se carga con `import()` en un chunk aparte

- [ ] (1) Escribir test que falla para R30
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R31 — Si el chunk de Clerk falla o tarda 10 s, se avisa

- [ ] (1) Escribir test que falla para R31
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R32 — Bundle principal de 500 000 bytes como máximo y sin Clerk

- [ ] (1) Escribir test que falla para R32
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R33 — Las pantallas que ya existen, revestidas con los componentes

- [ ] (1) Escribir test que falla para R33
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R34 — Las pruebas de migracion-auth-roles pasan sin cambiar sus aserciones

- [ ] (1) Escribir test que falla para R34 (correr las pruebas de `web/src/lib/auth/` con la carga aparte y sin la precarga: las síncronas fallan)
- [ ] (2) Implementación mínima que lo pasa (la precarga en `prueba/entorno.tsx`)
- [ ] (3) Refactor con tests verdes

## R35 — La muestra con cada componente, variante y estado

- [ ] (1) Escribir test que falla para R35
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R36 — La muestra no llega a la salida del build

- [ ] (1) Escribir test que falla para R36
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

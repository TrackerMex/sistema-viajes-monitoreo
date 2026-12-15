---
feature: "sistema-de-diseno"
status: draft # draft | approved
tags: [harness, spec]
---

# Tareas — [[sistema-de-diseno]]

> **Revisadas el 2026-12-15: prototipo nuevo y shadcn/ui (decisiones del humano en el chat).**
>
> Disciplina TDD. Cada tarea corresponde a un requisito de [[requirements]] y
> tiene siempre los mismos 3 sub-items, en este orden. Las tareas van en el
> orden en que conviene hacerlas (no en el de los R-ids).
>
> **Antes de R1:**
>
> - Rama `feat/sistema-de-diseno` en su propio worktree. Esta feature va en paralelo a `migracion-lectura-viajes`: no toques `api/`, `db/`, `compose*.yml`, Docker ni `web/src/lib/api/`, y no recrees las bases de `compose.dev.yml` ([[design]], «Coordinación»).
> - El CLI de shadcn como dependencia de desarrollo con versión exacta (`pnpm --dir web add -D --save-exact shadcn@<versión>`, el número verificado en el registro de npm). Desde `web/`, `pnpm exec shadcn init` con la base Base UI y el estilo `maia`, y los alias de [[design]] («`web/components.json`»). Nunca `npx`, `@latest`, otro registro, `shadcn mcp init` ni `--overwrite` sin revisar el diff.
> - El alias `@/` en `web/tsconfig.json` (`paths`) y en `web/vite.config.ts` (`resolve.alias`).
> - Revisa lo que `init` escribió en `styles.css` y en `package.json`: las variables con valor pasan a alias en `tokens.css` (R1), y se quitan `tw-animate-css`, el bloque `.dark` y cualquier dependencia que no esté en [[design]] («Dependencias nuevas»).
> - Las demás dependencias de [[design]], con versión exacta: `pnpm --dir web add --save-exact` para `@base-ui/react` (si el CLI no la agregó), `class-variance-authority`, `clsx`, `tailwind-merge`, `lucide-react` y `@fontsource-variable/inter`; `pnpm --dir web add -D --save-exact @testing-library/user-event`. Luego `bash scripts/stack-check` y `pnpm audit`.
> - Confirma en lo instalado y anótalo en `progress/impl_sistema-de-diseno.md`:
>   - cómo escribe el CLI la base y el estilo en `components.json` (R37);
>   - el `font-family` de `@fontsource-variable/inter`, la ruta de su CSS del eje `wght` y el nombre de su archivo de licencia;
>   - los nombres de los íconos de Lucide de [[design]] («Íconos»);
>   - si el `Link` de TanStack Router pone `aria-current="page"` en el destino activo;
>   - si los menús y tooltips de Base UI funcionan en happy-dom ([[design]], «Riesgos»).
> - `docs/visual-direction.md` ya tiene las tablas de color, alias, tipografía, radios y sombras de esta versión: las pruebas de R1–R3 las leen.
>
> **Orden sugerido:**
>
> 1. R1, R2, R3, R38 y R37: tokens, alias, `cn()` y límites de shadcn. Luego R4, primero con su tabla de ejemplos. El recorrido de `web/src` falla hasta que R33 quite las clases sueltas de las pantallas que ya existen: es lo esperado, y se anota.
> 2. R5, R6 y R43: la fuente, su licencia y el logo, con la prueba de la salida del build.
> 3. Los componentes: `pnpm exec shadcn add` de cada base de shadcn, adaptarla ([[design]], «Qué se adapta») y envolverla. R7–R12 (botones), R13–R18 (campos), R19–R20 (chip), R21–R23 (tarjeta, encabezado, aviso), R42 (avatar), R24 y R39–R41 (marco, destinos, «Más», menú de la cuenta) y R25. Después, R26 y R28.
> 4. R35, R36 y R27: la muestra y el recorrido con el teclado.
> 5. R29, R30, R31 y R32: Clerk aparte, con su apariencia y su presupuesto.
> 6. R33 y R34: revestir las pantallas que ya existen. Con eso, el recorrido de R4 sobre `web/src` queda en verde.
> 7. Entregables de [[requirements]]: los documentos, `web/.oxlintrc.json`, la verificación manual en la muestra y la revisión con `web-design-guidelines`.
>
> Si una prueba de migracion-auth-roles necesita otro cambio que el montaje común de `prueba/entorno.tsx` y la apertura del menú en `cerrar-sesion.test.tsx`, se detiene la feature y se vuelve a la spec (R34).

## R1 — Los tokens de color y los alias de shadcn/ui, exactos y sin la paleta de Tailwind

- [ ] (1) Escribir test que falla para R1
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R2 — Tipografía solo con tokens: Inter, tres pesos y ocho roles con su valor de celular

- [ ] (1) Escribir test que falla para R2
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R3 — Espaciado, medidas del marco, radios, sombras, ancho de página, movimiento, foco y trazo de íconos

- [ ] (1) Escribir test que falla para R3
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R38 — `cn()` con `tailwind-merge` configurado con los tokens de tracker

- [ ] (1) Escribir test que falla para R38
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R37 — Límites de shadcn: `components.json`, clases semánticas e importaciones

- [ ] (1) Escribir test que falla para R37
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R4 — La prueba de valores sueltos falla con archivo, línea y valor (incluido `lib/ui/shadcn/` y el lima fuera del logo)

- [ ] (1) Escribir test que falla para R4 (con su tabla de ejemplos prohibidos y permitidos; el recorrido de `web/src` falla hasta R33)
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R5 — Inter servida desde la salida del build

- [ ] (1) Escribir test que falla para R5
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R6 — La licencia OFL de Inter en la salida

- [ ] (1) Escribir test que falla para R6
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R43 — Logo de TrackerMex y favicon

- [ ] (1) Escribir test que falla para R43
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R7 — `Boton` sobre el `button` de shadcn: seis variantes, píldora y 44 px

- [ ] (1) Escribir test que falla para R7
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R8 — Foco visible en `Boton`, `EnlaceBoton` y todo `lib/ui`

- [ ] (1) Escribir test que falla para R8
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R9 — `Boton` deshabilitado sin opacidad

- [ ] (1) Escribir test que falla para R9
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R10 — `Boton` cargando: conserva el foco y no repite la acción

- [ ] (1) Escribir test que falla para R10
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R11 — `Boton` solo con ícono: nombre accesible obligatorio y 44 × 44

- [ ] (1) Escribir test que falla para R11
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R12 — `EnlaceBoton`: enlace de TanStack Router con el aspecto de `Boton`

- [ ] (1) Escribir test que falla para R12
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R13 — `Campo` sobre el `Field` de shadcn: cinco tipos, etiqueta y borde `borde-control`

- [ ] (1) Escribir test que falla para R13
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R14 — Ayuda del `Campo` enlazada con `aria-describedby`

- [ ] (1) Escribir test que falla para R14
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R15 — Error del `Campo` junto al control, con ícono y texto

- [ ] (1) Escribir test que falla para R15
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R16 — `Campo` obligatorio con «(obligatorio)» y `required`

- [ ] (1) Escribir test que falla para R16
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R17 — `Campo` de búsqueda con lupa en `input-group`

- [ ] (1) Escribir test que falla para R17
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R18 — `Campo` deshabilitado

- [ ] (1) Escribir test que falla para R18
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R19 — `ChipEstado` sobre `badge`: cinco tonos (con programado) e ícono obligatorio

- [ ] (1) Escribir test que falla para R19
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R20 — `ChipEstado` sin texto no se dibuja

- [ ] (1) Escribir test que falla para R20
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R21 — `Tarjeta` sobre `card`: normal, acento y hoja

- [ ] (1) Escribir test que falla para R21
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R22 — `EncabezadoPagina`: miga, título 500, «Volver» y herramientas

- [ ] (1) Escribir test que falla para R22
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R23 — `Aviso` sobre `alert`: error, informativo y éxito

- [ ] (1) Escribir test que falla para R23
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R42 — `Avatar` con iniciales, sin foto

- [ ] (1) Escribir test que falla para R42
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R24 — `MarcoApp` (riel y barra inferior en un solo `nav`, «Ir al contenido») y `PantallaDePaso`

- [ ] (1) Escribir test que falla para R24
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R39 — Destinos del marco: enlace, tooltip, activo, separador y contador

- [ ] (1) Escribir test que falla para R39
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R40 — Barra inferior con «Más» cuando hay más de cinco destinos

- [ ] (1) Escribir test que falla para R40
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R41 — Menú de la cuenta en el avatar: nombre, «Mi cuenta» y «Cerrar sesión»

- [ ] (1) Escribir test que falla para R41
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R25 — El texto largo se parte, no se trunca

- [ ] (1) Escribir test que falla para R25
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R26 — Contraste AA de los pares de los componentes y de los alias de shadcn

- [ ] (1) Escribir test que falla para R26
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R28 — Menos movimiento con `prefers-reduced-motion`

- [ ] (1) Escribir test que falla para R28
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R35 — La muestra con cada componente, variante y estado, y el marco con siete destinos

- [ ] (1) Escribir test que falla para R35
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R36 — La muestra no llega a la salida del build

- [ ] (1) Escribir test que falla para R36
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R27 — Recorrido de la muestra con el teclado, menú incluido

- [ ] (1) Escribir test que falla para R27
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R29 — La apariencia de Clerk sale de los tokens

- [ ] (1) Escribir test que falla para R29
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R30 — Clerk en un chunk aparte

- [ ] (1) Escribir test que falla para R30
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R31 — Falla o demora del chunk de Clerk

- [ ] (1) Escribir test que falla para R31
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R32 — Bundle principal de 500 000 bytes como máximo y sin Clerk

- [ ] (1) Escribir test que falla para R32
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R33 — Las pantallas que ya existen, revestidas con los componentes y el marco

- [ ] (1) Escribir test que falla para R33
- [ ] (2) Implementación mínima que lo pasa
- [ ] (3) Refactor con tests verdes

## R34 — Las pruebas de migracion-auth-roles pasan; solo `cerrar-sesion.test.tsx` abre el menú de la cuenta

- [ ] (1) Escribir test que falla para R34 (correr las pruebas de `web/src/lib/auth/` con la carga aparte y sin la precarga, y `cerrar-sesion.test.tsx` con el menú de la cuenta: fallan)
- [ ] (2) Implementación mínima que lo pasa (la precarga en `prueba/entorno.tsx` y la apertura del menú en `cerrar-sesion.test.tsx`, sin tocar sus aserciones)
- [ ] (3) Refactor con tests verdes

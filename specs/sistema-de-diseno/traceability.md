---
feature: "sistema-de-diseno"
status: draft # draft | approved
tags: [harness, spec]
---

# Trazabilidad — [[sistema-de-diseno]]

> Revisada el 2026-12-15: prototipo nuevo y shadcn/ui (R37–R43 nuevos).

| Requisito | Test (archivo::nombre) | Commit (hash + mensaje) |
|---|---|---|
| R1 | `web/src/styles/tokens.test.ts::R1: tokens.css tiene exactamente los tokens de «Color» y los alias de «Alias de shadcn/ui»`, `::R1: la revisión detecta cada caso prohibido`, `::R1: --radius es el alias de --radius-campo en :root` | `1e0907a` feat(sistema-de-diseno): colores de visual-direction y alias de shadcn/ui en tokens.css (R1) |
| R2 | `web/src/styles/tokens.test.ts::R2: tokens.css tiene la familia de Inter, los pesos y cada rol con su valor de celular`, `::R2: la revisión detecta un valor distinto, un rol que falta y un tamaño fluido` | `2fb5674` feat(sistema-de-diseno): tipografía con Inter, tres pesos y ocho roles con su valor de celular (R2) |
| R3 | `web/src/styles/tokens.test.ts::R3: tokens.css tiene la escala, las medidas del marco y las utilidades de visual-direction`, `::R3: la revisión detecta un radio de más, una sombra distinta y un foco sin separar` | `f19c9c1` feat(sistema-de-diseno): espaciado, marco, radios, sombras, movimiento, foco y trazo de íconos (R3) |
| R4 | `web/src/styles/valores-sueltos.test.ts::R4: ningún archivo de web/src ni .html de web/ tiene un valor suelto`, `::R4: el lima del logo solo está en web/public/marca/tracker.svg`, `::R4: la búsqueda detecta cada caso prohibido con archivo, línea y valor`, `::R4: la búsqueda deja pasar los casos permitidos parecidos`, `::R4: el lima se detecta fuera del logo, sin distinguir mayúsculas` | `d6b55f4` feat(sistema-de-diseno): prueba de valores sueltos con archivo, línea y valor (R4) |
| R5 | pendiente | pendiente |
| R6 | pendiente | pendiente |
| R7 | pendiente | pendiente |
| R8 | pendiente | pendiente |
| R9 | pendiente | pendiente |
| R10 | pendiente | pendiente |
| R11 | pendiente | pendiente |
| R12 | pendiente | pendiente |
| R13 | pendiente | pendiente |
| R14 | pendiente | pendiente |
| R15 | pendiente | pendiente |
| R16 | pendiente | pendiente |
| R17 | pendiente | pendiente |
| R18 | pendiente | pendiente |
| R19 | pendiente | pendiente |
| R20 | pendiente | pendiente |
| R21 | pendiente | pendiente |
| R22 | pendiente | pendiente |
| R23 | pendiente | pendiente |
| R24 | pendiente | pendiente |
| R25 | pendiente | pendiente |
| R26 | pendiente | pendiente |
| R27 | pendiente | pendiente |
| R28 | pendiente | pendiente |
| R29 | `web/src/lib/auth/apariencia-de-clerk.test.tsx::R29: appearance.variables tiene el valor de tokens.css de cada token de la tabla`, `::R29: localization sigue en es-MX y Clerk hereda la fuente de la página`, `::R29: valorDeToken lanza un error si el token no existe` | `4885ff6` feat(sistema-de-diseno): la apariencia de Clerk sale de tokens.css (R29) |
| R30 | pendiente | pendiente |
| R31 | pendiente | pendiente |
| R32 | pendiente | pendiente |
| R33 | pendiente | pendiente |
| R34 | pendiente | pendiente |
| R35 | pendiente | pendiente |
| R36 | pendiente | pendiente |
| R37 | `web/src/lib/ui/limites-shadcn.test.ts::R37: web/components.json declara Base UI, Lucide, sin RSC, los alias y sin registros`, `::R37: ninguna clase semántica de shadcn ni importación de lib/ui/shadcn/ sale de su lugar`, `::R37: la revisión detecta cada caso prohibido y deja pasar los permitidos` | `7694700` test(sistema-de-diseno): límites de shadcn: components.json, clases semánticas e importaciones (R37); components.json en `94d37f0` |
| R38 | `web/src/lib/utils.test.ts::R38: tamaño y color de texto no chocan`, `::R38: dos tamaños, dos fondos, dos radios o dos sombras: gana el último`, `::R38: une condiciones como clsx`, `::R38: los nombres que conoce la configuración son exactamente los de tokens.css` | `cd17fee` feat(sistema-de-diseno): cn() con tailwind-merge configurado con los tokens de tracker (R38) |
| R39 | pendiente | pendiente |
| R40 | pendiente | pendiente |
| R41 | pendiente | pendiente |
| R42 | pendiente | pendiente |
| R43 | pendiente | pendiente |

Regla: el reviewer no aprueba si alguna fila queda "pendiente".
Convención de commit: `feat(sistema-de-diseno): <desc> (R1,R2)`.
El implementer actualiza esta tabla tras cada commit; el reviewer la valida
al aprobar (ver [[../../docs/specs|specs]] y [[../../CHECKPOINTS|CHECKPOINTS]] C5).

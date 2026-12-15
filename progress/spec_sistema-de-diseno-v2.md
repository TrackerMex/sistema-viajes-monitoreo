# sistema-de-diseno v2: prototipo nuevo y shadcn/ui (2026-12-15)

Revisión hecha por `spec_author` a pedido del leader. Fuentes: `progress/explorer_prototipo-nuevo.md`, las capturas de `docs/referencia/capturas/`, el prototipo y la documentación de shadcn/ui. No se tocó código, `docs/stack.md`, `AGENTS.md`, `feature_list.json` ni `legacy/`. No se marcó ninguna casilla.

## Qué cambió en cada documento

- **`docs/visual-direction.md`** (`updated: 2026-12-15`, misma estructura de secciones):
  - §1–2: concepto con la estructura del prototipo; fila nueva en «Direcciones consideradas».
  - §3 Color: ningún valor cambia. Se quitan `fondo-app`, `marco` (pasa a `fondo`), `chip` (se une a `fondo`) y los tres `*-punto`; `blanco` entra a la tabla; el tono «programado» usa `acento-suave`/`acento`. Tabla de contraste medida de nuevo con un script propio. El lima `#C2F649` solo en el logo.
  - §3 nueva tabla «Alias de shadcn/ui»: cada variable semántica de shadcn apunta a un token (sin valores propios), y advierte que `accent` de shadcn no es `acento`.
  - §3 Tipografía: escala fija con valor de escritorio y de celular por rol, títulos en 500 con tracking negativo, cuerpo de 16 px, mínimo de 11 px.
  - §3 Espaciado y forma: lo del prototipo redondeado a la escala; radios sin `marco`; tres sombras (`flotante` nueva, `modal`, `toast`); `--container-pagina`; `--spacing-riel` y `--spacing-barra-inferior`; foco de 2 px en `acento` (no `#9f8eff`).
  - §3 Movimiento, iconos (Lucide, trazo 1.75), logo, tracto con su procedencia y dónde va, avatares con iniciales, mapa.
  - §4 Layout: riel de 80 px, barra inferior en celular, encabezado con herramientas, breakpoints y la navegación de cada grupo.
  - §5 Componentes sobre shadcn/ui; §6 tabla de estados con texto, tono e ícono; §7 un nombre por acción; §8 accesibilidad; §9 prohibidos nuevos (retratos, esfera de «IA», selector Monitoreo/Vista cliente, títulos en negrita, opacidades, clases de shadcn fuera de su carpeta).
  - §10: casilla y fecha originales intactas, con la nota de actualización pedida debajo.
- **`docs/DISENO.md`**: reescrito. Cómo se construye (shadcn → componentes de tracker → compuestos del dominio), la base de shadcn de cada componente, los componentes de las features siguientes y los compuestos del dominio (fila de KPIs, tarjeta de viaje destacado, línea de avance, panel de reglas, acción propuesta, cola, ficha de unidad, programado vs. real, cronograma, mapa y leyenda, bitácora del viaje) con su captura.
- **`specs/sistema-de-diseno/requirements.md`**: nota de revisión en la cabecera, casilla sin marcar y `status: draft` (ver «Validación»). Referencias rotas corregidas.
- **`specs/sistema-de-diseno/design.md`**: reescrito sobre shadcn/ui con Base UI (base, estilo, `components.json`, alias `@/`, nombres de archivos, qué se adapta en lo generado, política de clases, `cn()`), los tokens nuevos, los componentes con su base de shadcn, `MarcoApp`, Clerk con `fondo`, dependencias y alternativas.
- **`specs/sistema-de-diseno/tasks.md`**: precondiciones nuevas (CLI fijado, `init`, alias, limpieza de lo que agregue `init`) y R1–R43 en orden TDD.
- **`specs/sistema-de-diseno/traceability.md`**: R1–R43, todas las filas pendientes.

## R-ids

- **Cambian:** R1 (alias de shadcn, sin `.dark`), R2 (escala nueva con valor de celular, sin `clamp`), R3 (radios sin `marco`, sombra `flotante`, ancho de página, medidas del marco, trazo de íconos), R4 (recorre `lib/ui/shadcn/`, `dark:`, espaciados con nombre, el lima fuera del logo), R7 (sobre `button`, variante `enlace`, sin tamaños menores de 44 px), R8 (también `lib/ui/shadcn/`), R9 (sin opacidad), R10 (`spinner`), R11 (ícono de Lucide), R13 (sobre `Field`, fondo `fondo`), R15 (`data-invalid`), R17 (`input-group`), R18 (`data-disabled`), R19 (sobre `badge`, tono `programado`, ícono obligatorio, ocho estados en la muestra), R21 (tono `hoja`, relleno de 16/24 px), R22 (miga, título en 500, «Volver», herramientas), R23 (tono éxito), R24 (sin marco: riel y barra inferior en un solo `nav`, «Ir al contenido», `PantallaDePaso` con el logo como imagen), R25 (menú de la cuenta, tooltip, «Más»), R26 (pares nuevos, alias resueltos), R27 (menú con el teclado), R28 (menús y tooltips), R29 (`fondo` en lugar de `marco`), R33 (layouts con `MarcoApp`, destinos y menú de la cuenta), R34 (excepción para `cerrar-sesion.test.tsx`), R35 (el marco con siete destinos).
- **Sin cambios de fondo:** R5, R6, R12, R14, R16, R20, R30, R31, R32, R36.
- **Nuevos:** R37 (límites de shadcn: `components.json`, clases semánticas solo en `lib/ui/shadcn/`, importaciones), R38 (`cn()` con `tailwind-merge` configurado), R39 (destinos: enlace, tooltip, activo, separador, contador), R40 (barra inferior con «Más»), R41 (menú de la cuenta), R42 (`Avatar` con iniciales), R43 (logo y favicon).
- **Quitados:** ninguno.

## Base de shadcn: Base UI

Base por defecto del CLI y de la documentación actual (que además publica la migración de Radix a Base UI); un solo paquete; trae toast (sin `sonner`) y un proveedor para el `nonce` de la CSP; compone con `render`, que encaja con los enlaces de TanStack Router; WAI-ARIA y React 19; tiene todo lo que pide esta feature y las siguientes. Riesgos aceptados: menos ejemplos que Radix, `Select` con `items` (se usa `native-select`) y menús y tooltips en happy-dom (diagnóstico antes de cambiar nada). Estilo `maia`.

## Para que el leader actualice `docs/conventions.md` (l. 64)

- Los componentes que genera el CLI viven en `web/src/lib/ui/shadcn/` y **conservan el nombre de archivo y las exportaciones del CLI** (`button.tsx`, `Button`), para que `pnpm exec shadcn add` y `--diff` sigan funcionando.
- Los de tracker siguen en `web/src/lib/ui/<NombreEnPascal>.tsx`, con propiedades en español, y son lo único que importan las pantallas. Solo `lib/ui` importa de `lib/ui/shadcn/` (R37). Sin archivo índice.
- Clases semánticas de shadcn (`bg-primary`…) solo dentro de `lib/ui/shadcn/`; fuera, los nombres de tracker.
- Íconos de Lucide con importación nombrada desde `lucide-react` (lo que escribe el CLI). Esto reemplaza la regla anterior de esta spec de importar un ícono por módulo.
- Alias `@/` → `web/src/` (tsconfig y Vite). También va en `docs/architecture.md`, con `lib/ui/shadcn/`, `lib/utils.ts`, `lib/navegacion.ts` y `web/components.json`.

## Decisiones técnicas que van más allá de la lista del encargo

Las tomé por accesibilidad o por consistencia; el leader puede revisarlas:

- Quitar los tres `*-punto` (los de riesgo y ok no pasan 3:1 sobre blanco) y unir `chip` a `fondo`.
- Agregar `--spacing-riel`, `--spacing-barra-inferior` y `--container-pagina`, para no escribir valores arbitrarios.
- Variante de botón `enlace` (la de «Ver bitácora», «Abrir despacho») y tono de aviso «éxito».
- Un solo `nav` para el riel y la barra inferior (sin elementos duplicados en el DOM); tooltip solo desde 768 px; «Más» cuando hay más de 5 destinos.
- Ícono `OctagonAlert` para el destino «Incidencias», porque `TriangleAlert` es el de «En riesgo» y visual-direction pide un ícono por estado sin otros usos.
- Sin `tw-animate-css`, `sonner`, `Sidebar` ni `form` de shadcn.
- `requirements.md` queda en `status: draft` (ver «Validación»).

## Cambio en una prueba de `migracion-auth-roles`

Con el menú de la cuenta (decisión 11 del humano), el nombre del usuario, «Mi cuenta» y «Cerrar sesión» solo están en el menú abierto y tienen el rol `menuitem`. `cerrar-sesion.test.tsx` (`getByText("Ana Pérez")` y `getByRole("button", …)`) no puede pasar sin abrir el menú. R34 permite **solo** ese cambio: abrir el menú antes de buscar y de cada clic, y buscar por `menuitem`; lo que se comprueba después de cada clic no cambia. migracion-auth-roles R34 se sigue cumpliendo (los tres están en el layout). `entrar.test.tsx` no cambia. `sin-acceso.test.tsx` exige cero enlaces: el logo de `PantallaDePaso` es una imagen.

## Decisiones de negocio o de alcance que no tomé

Quedan fuera de la spec y se las tiene que preguntar el leader al humano:

1. «Nuevo viaje» o «Planificar viaje» desde monitoreo, y su lugar en el riel.
2. La página «Bitácora» global en el riel de monitoreo y «Añadir nota» manual en la bitácora del viaje.
3. Qué destinos tienen Ayuda y Ajustes. Sin destino, no se dibujan.
4. La imagen del tracto en la ficha de unidad: el prototipo también la pone ahí. Visual-direction la limita a la tarjeta de viaje destacado (Inicio y detalle).
5. Los textos que ve el cliente para cada estado («Con retraso», «En patio», «Cancelado», «Sin GPS») y si el cliente ve «En riesgo».
6. Los temas que el explorer ya listó (§6 y §9 de su informe): enlaces que comparte el cliente, mensajería, estados y prioridad de incidencias, carretera, distancia y ventana, empalme por operador, desvío sugerido.
7. `docs/referencia/README.md` dice que el prototipo está adaptado al contraste, y no lo está (explorer §7c). Lo corrige el leader.

## Validación

- `bash scripts/validate-feature-gates sistema-de-diseno spec_ready` → falla con «debe tener status: approved en el frontmatter». `requirements.md` queda en `status: draft` porque la aprobación anterior quedó reemplazada; su pie dice que quien aprueba marca la casilla y cambia `draft` por `approved`.
- En una copia con `status: approved`, el validador solo se queja de la casilla («necesita la aprobación humana marcada con fecha»).
- `bash scripts/format --check` → «OK formato al día».

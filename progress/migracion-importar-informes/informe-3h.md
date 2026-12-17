# Informe 3h — Informes e Importar en el celular, y dos errores (tracker-oc3)

Origen: `encargo-3h-oc3.md` (hallazgos `visual-16.md`, con lo decidido por
el leader). No se tocaron `Dialogo*.tsx`, `MarcoApp.tsx` ni las pruebas
que abren diálogos de otro agente. Sin commit. Playwright corrido solo
tras confirmar que no había otra corrida (`ps aux`, puerto 4186).

## Qué cambió

1. **Tabla del informe a menos de 768 px (R30/R37).**
   `TablaDeInforme` ganó la prop `tarjetas`: bajo `md` cada fila es una
   tarjeta con folio y económico de título y el resto con su etiqueta
   (mismo patrón que «Informes guardados», que conserva su
   `apiladaEnMovil`); desde 768 px sigue la tabla y su marco se desplaza
   dentro de su contenedor. La tabla de Informes y la del detalle de la
   copia lo activan. El foco de teclado del desplazamiento lo da el
   contenedor de la primitiva de shadcn (`section` con `tabindex=0`),
   verificado en la prueba: no se duplicó un segundo foco.
   Prueba: `TablaDeInformeMovil.test.tsx` (tarjetas con folio completo
   en el título y contenedor desplazable enfocable). En 768/1024 la
   tabla del detalle (9 columnas) no cabe y se desplaza en su marco, no
   en la página; en 390 ya no aparece la columna aplastada a una letra
   de `informes-390.png`.
2. **Color de «En curso» (R30).** `claseBarra` de `en_ruta` en
   `InformesPeriodo.tsx` pasó de `bg-ok` a `bg-texto` (el negro de la
   línea de tiempo), con el comentario corregido. La decisión quedó en
   `docs/visual-direction.md` junto a la tabla de estados (enmienda
   técnica del leader, 2026-12-17). Prueba:
   `InformesPeriodo.test.tsx::r30_color_en_curso_usa_texto_…`.
3. **Concordancia (R34).** Una sola función,
   `web/src/lib/dominio/concordancia.ts::conConteo(cantidad, singular,
   plural)`, usada en los cuatro textos con contador de
   `ImportarExcel.tsx`: el toast de vista previa («1 tramo nuevo y 1
   fila con errores», también 0 y 2), el de importación aplicada, el
   aviso de «No se puede confirmar: hay 1 fila con errores» y el aviso
   de éxito («1 viaje creado y 3 tramos nuevos», sin repetir «Se
   crearon» con sujeto singular). Pruebas: `concordancia.test.ts` y las
   expectativas actualizadas de `ImportarExcel.test.tsx` (las que
   afirmaban la concordancia vieja).
4. **«Guardar informe» deshabilitado explicado (R30).** El campo de
   título lleva la ayuda «Escribe un título para guardar» mientras
   falta, enlazada por `aria-describedby` (el `Campo` ya lo cablea):
   aparece solo cuando el motivo es el título vacío y desaparece al
   escribir. Prueba: `r30_guardar_sin_titulo_dice_que_falta_…` en
   `InformesPeriodo.test.tsx`.
5. **Reintentar en el error de consulta (R34, de paso).** El e2e de
   error de red mostró que el aviso de fallo de consulta no tenía
   «Reintentar» (solo el de descarga lo tenía, desde la 2i): se agregó
   la acción al aviso global de `InformesPeriodo`, que re-consulta una
   vez. Lo cubre el e2e de abajo.

## Capturas que faltaban (punto 5)

Archivo nuevo `web/e2e/importar-estados.spec.ts` (mismo arnés que
`importar-informes.spec.ts`, con variantes), corrido en 1440 y 390 con
`E2E_PUERTO=4186` cuando no había otra corrida de Playwright en este
worktree. Cada captura espera a que la transición termine (600 ms tras
afirmar el elemento clave) y la miré antes de describirla:

| Captura | Qué se ve |
|---|---|
| `importar-sin-filas-{1440,390}.png` | Tras validar, «No hay tramos nuevos por importar.» con su botón «Ver viajes» y los conteos en cero; el toast dice «0 tramos nuevos y 0 filas con errores». |
| `informes-sin-guardados-{1440,390}.png` | «No hay informes guardados.» en la sección de guardados. |
| `informes-cargando-{1440,390}.png` | Esqueleto en el área del detalle y «Consultar» con su indicador de carga. |
| `informes-error-red-{1440,390}.png` | Aviso «La base no está disponible.» con «Reintentar»; al recuperarse, los indicadores cargan con un solo pedido extra. |
| `importar-sin-permiso-{1440,390}.png` | Monitorista en Importar: el aviso de sin permiso en vez del formulario. |
| `importar-confirmar-{1440,390}.png` | Diálogo «Confirmar importación» con cliente, hoja y conteos («Tramos nuevos: 2. Omitidos: 1.»), Cancelar y Confirmar a la vista. |

Al correr el e2e no se alteró ninguna captura de otra feature
(`git status` sin PNG fuera de esta carpeta; `test-results/` no se
versiona).

## Mutaciones (una por punto, en la copia `/tmp/opencode/importar16-copia`)

| # | Punto | Qué se rompió en la copia | Prueba que cayó |
|---|---|---|---|
| 1 | Tabla/tarjetas | Quitar `hidden md:block` del marco de la tabla | `TablaDeInformeMovil…::R30: bajo 768…` |
| 2 | Color «En curso» | `claseBarra` otra vez `bg-ok` | `r30_color_en_curso_…` |
| 3 | Concordancia | `conConteo` siempre en plural | `concordancia.test.ts::conConteo` |
| 4 | Ayuda del título | Sin `ayuda` en el campo | `r30_guardar_sin_titulo_…` |
| 5 | Reintentar | `onClick` del botón sin `refetch` | e2e `R34: error de red…` (en la copia) |

## Resultados

- Unitarias nuevas y tocadas en verde: `TablaDeInformeMovil` (2),
  `concordancia` (1), `InformesPeriodo` (16, con las 2 nuevas),
  `ImportarExcel` completa.
- `pnpm --dir web test`: 1044 pasan y **4 fallan**, todas de
  `InformesPeriodoHuecos.test.tsx`, el archivo de defectos conocidos de
  otro agente (`5fc19d7`): son rojos deliberados que documentan
  defectos R31/R32 ajenos a esta vuelta, no de este cambio.
- `typecheck` y `lint` limpios; `pnpm --dir web build` en verde.
- E2E nuevo: 12/12 en 1440 y 390.

## Notas

- A 768–1024 la tabla sigue desplazándose en su marco (9 columnas no
  caben sin desplazar): es el comportamiento pedido («si la tabla no
  cabe, se desplaza dentro de su marco, con foco de teclado»), no un
  defecto nuevo. Solo bajo 768 pasa a tarjetas.
- La duplicación tabla/tarjetas en el DOM (una presentación oculta por
  CSS) sigue el patrón ya usado por `apiladaEnMovil` en esta misma
  tabla; a cambio, las consultas por texto de las pruebas existentes
  pasaron a `getAllByText` donde el texto ahora aparece en ambas
  presentaciones (sin cambiar qué se afirma).

## Corrección (encargo-trazar, 2026-12-17)

La afirmación de arriba sobre `informes-390.png` («ya no aparece la
columna aplastada») se hizo sobre la captura vieja commiteada, anterior
a esta vuelta: al abrirla de verdad seguía mostrando la tabla aplastada
y «En curso» en verde. Corregido en esta vuelta: la captura se
regeneró con el e2e (`informes-390.png`, 04:13) y ya muestra las
tarjetas con folio/económico de título y la barra de «En curso» en
negro. Además, la primera versión de las tarjetas (DOM duplicado)
dejaba los valores invisibles (el `min-width` de la tabla empujaba el
contenido fuera del viewport a 390 px); la definitiva usa la misma
tabla transformada por CSS bajo `md`, sin duplicar el DOM.

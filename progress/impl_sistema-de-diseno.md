# Implementación de sistema-de-diseno

Rama `feat/sistema-de-diseno`, 16 de diciembre de 2026. Esta entrega reúne el trabajo
de Claude hasta `a6ef965` y los ajustes `f0aa9d9`, `9fa57ef` y `af47405`. El contrato aprobado
y las pruebas por requisito están en [la spec](../specs/sistema-de-diseno/requirements.md)
y [la tabla de trazabilidad](../specs/sistema-de-diseno/traceability.md) (43 de 43).

## Cambios

- R1–R6, R26, R37, R38 y R43. `web/src/styles/` contiene los tokens de Tracker, los
  alias de shadcn y las pruebas de valores, límites y contraste. `web/src/lib/utils.ts`
  resuelve las clases de Tailwind con estos nombres. El build incluye Inter, su licencia
  y el logo de `web/public/marca/`. Los documentos de arquitectura, convenciones,
  seguridad, stack y AGENTS §9.4 explican su uso.
- R7–R25 y R39–R42. Las pantallas usan los controles de `web/src/lib/ui/` y esa capa
  adapta las primitivas de `shadcn/`. El marco usa una navegación, un menú de cuenta y
  el aviso opcional antes de los hijos. En móvil, «Más» conserva los destinos que no caben.
- R27, R28 y R35–R36. `web/muestra.html` y `web/src/muestra/` permiten verificar controles,
  variantes y estados en desarrollo. La salida de producción excluye la muestra.
- R29–R34. La apariencia de Clerk se lee de los tokens. `web/src/lib/auth/aplicacion.tsx`
  carga `con-clerk.tsx` por separado y cuenta la descarga dentro de los diez segundos.
  Los layouts y las pantallas de sesión usan el sistema visual. Se conservan las
  aserciones de cierre de sesión, abriendo el menú antes de buscar cada acción.
- Se fijaron en `web/package.json` y `pnpm-lock.yaml` el CLI oficial y las herramientas
  de interacción para pruebas, Base UI para el teclado, CVA para variantes, clsx y
  tailwind-merge para la composición, Lucide e Inter para íconos y texto. Versiones y
  licencias en [stack §5](../docs/stack.md). Sin variables nuevas ni cambios en API o bases.

## Verificación visual y de teclado

En Chrome local revisé [escritorio](sistema-de-diseno/muestra-1440.webp),
[celular](sistema-de-diseno/muestra-390.webp),
[el destino largo](sistema-de-diseno/destino-largo.webp) y [el menú móvil](sistema-de-diseno/menu-movil.webp).
Comparé a ojo el marco y el encabezado con [Inicio](../docs/referencia/capturas/01-inicio.webp)
e [Inicio móvil](../docs/referencia/capturas/16-movil-inicio.webp). La muestra tiene el
riel claro, el logo arriba, los destinos agrupados y el título de peso medio. En móvil
conserva la barra inferior fija. Por decisión de producto usa iniciales, cuatro destinos
más «Más» y la cuenta. La acción «Nuevo viaje» de la referencia no corresponde a monitoreo.

| Ancho de pantalla | Resultado en la muestra |
|---|---|
| 1440 px | Riel de 80 px, indicador activo de 3 px, título largo en una línea y herramientas a la derecha. |
| 1024 px | Riel de 80 px, título y acción se parten dentro del encabezado. |
| 768 px | Riel de 80 px y herramientas debajo del título. |
| 390 px | Barra de 64 px y contenido de 390 px. Al simular un área segura inferior de 32 px, barra y relleno miden 96 px. |

En las cuatro medidas, Tab muestra «Ir al contenido» y recorre los controles sin
quedar detrás de la barra. Los controles visibles miden al menos 44 × 44 px. El foco
lleva contorno de 2 px en acento. Al avanzar de las partes de la fecha al botón de
calendario, Chrome dibuja su propio foco alrededor del ícono dentro del control. Los menús responden a Enter, flechas y Esc. Pasar
el ratón sobre Viajes cambia el fondo a `control` y en el riel aparece el nombre, igual
que con el teclado. Con movimiento reducido el indicador deja de girar y los menús no
se desplazan. Medí íconos de navegación y botón de 20 px, campos y avisos de 16 px y
chips de 14 px.

## Hallazgos resueltos y notas para revisión

- R3, R24, R25 y R27. Antes de la corrección, el contenido medía 605 px en la vista de
  390 px y 1046 px en la de 1024 px. `max-w-full` limita el botón y el chip a su contenedor.
  Al tabular, el margen de desplazamiento deja espacio para la barra y el contorno.
- R7, R12, R17 y R38. En Chrome, `border-transparent` ganaba al color de las variantes
  borde y destructivo. Ahora `cn` reconoce `transparent` y conserva solo el color final.
  La búsqueda toma la superficie de su contenedor y la lupa es una etiqueta del control.
- R26. Se comprueban las clases fijas además de los mapas de tonos y variantes. El
  indicador del destino es un elemento gráfico y se mide contra la superficie del marco.
- Se activó `jsx-a11y` conservando los plugins base de oxlint. Se resolvieron seis avisos
  sin silenciar reglas. La revisión con `web-design-guidelines` incluyó los controles de
  shadcn, los componentes de Tracker, la muestra y las pantallas de sesión.
- Los identificadores de `useId` son válidos y conservan las asociaciones. Los campos
  `menuColor` y `menuAccent` de `components.json` son opciones del generador. Los estilos
  instalados usan los tokens de Tracker. La capa de posición de Base UI conserva el
  apilamiento del CLI por encima del riel fijo. Se eliminó el índice duplicado del popup.
- Las pruebas específicas fallaron antes de los ajustes de foco, tamaño, etiqueta de
  búsqueda, contraste y color de borde. Tras los cambios pasaron y se repitió la medición
  en el navegador. El veredicto independiente queda a cargo del reviewer.
- El revisor pidió un ejemplo de destino largo en la muestra misma. Con
  `/muestra.html?largo=1` se alargan la miga y «Bitácora» sin modificar los destinos
  habituales. En Chrome el menú de 286 px y el tooltip de 320 px parten el nombre
  sin desbordarse.

## Verificación de entrega

La primera ejecución completa detectó que la lista de clases del botón todavía
incluía un borde transparente que el enlace eliminaba al combinar clases. `9fa57ef`
declara un solo borde por variante. En otra ejecución concurrente, dos pruebas de
sesión agotaron el tiempo de espera al montar Inicio. Con cuatro procesos de Vitest
pasaron las 191 pruebas de esa versión, sin ampliar los tiempos ni relajar las
aserciones. La muestra larga añadió la prueba 192.

La segunda ejecución de `./init.sh` terminó en verde. El ajuste de muestra y concurrencia
de `af47405` entró antes de ejecutar Vitest. Repetí después la compilación web en un
directorio independiente y `diff -qr` confirmó una salida idéntica a la de la entrega.

- Build de Rust y Vite correcto. El archivo principal pesa 377 577 bytes y Clerk se
  carga aparte.
- Rust pasó 256 pruebas. Se omitieron las cinco optativas, una de Clerk real y cuatro
  de grabación PHP. Vitest pasó 192 pruebas en 35 archivos.
- Clippy, oxlint con `jsx-a11y`, formato, typecheck y las auditorías de Cargo y pnpm
  pasaron sin errores.
- Gitleaks 8.30.1, extraído del archivo verificado con el SHA-256 del CI, no detectó
  secretos en los 270 commits examinados hasta `50af1a6`.

# Informe 3f — la suite web de la 16 en cero rojas (tracker-oc2)

Sin commit. Las nueve rojas de `informe-3e.md` quedan corregidas en el
código, sin excepciones en las guardianas ni nombres partidos para
esquivarlas.

## Qué era cada roja y cómo se cerró

| Suite | Causa | Corrección |
|---|---|---|
| `navegacion` (R50, 2) | El código ya sumaba «Mis informes» al final de los destinos de cliente y las expectativas no | Expectativas actualizadas con ese destino (la spec lo pide: design §10, «Informes en el espacio de cliente»). Solo eso cambió en la prueba |
| `pantallas-existentes` (R33, 4) | A los destinos de monitoreo se sumaron «KPIs» e «Informes», y al admin también «Importar» | Listas esperadas con los destinos que la spec pide para cada rol (design §10); nada más se tocó |
| `valores-sueltos` (R4) | Dos valores arbitrarios en componentes: `lg:grid-cols-[1fr_1fr_auto]` en Importar y `min-w-[34rem]` en la tabla de informe | Medidas con nombre en `tokens.css`: utilidades `rejilla-plantilla` y `ancho-minimo-tabla`, anotadas en `docs/visual-direction.md` |
| `movimiento` (R28) | La etiqueta del selector de archivo en `Campo.tsx` transitionaba sin freno de movimiento reducido | `motion-reduce:transition-none` en esa clase (era el único hallazgo) |
| `texto-largo` (R25, 3) | `whitespace-nowrap` en `TablaDeInforme` (encabezados, folio y la vista apilada) | Utilidad con nombre `sin-partir` en `tokens.css` (anotada en `visual-direction.md`): la celda no se parte a media línea y la tabla se desplaza en su contenedor, sin el literal prohibido. Las dos pruebas que afirmaban la clase vieja ahora afirman `sin-partir` |

Además, en e2e apareció la décima roja al correr todo Playwright:
`planificar.spec.ts` R50 a 390 px esperaba ver «Contactos» en la barra
inferior del editor, pero con seis destinos el marco aplica su patrón de
diseño (4 + «Más»). La prueba ahora mide los cuatro primeros en la barra
y el resto dentro del menú «Más» (rol `menuitem`), con la misma vara de
44 px y dentro de pantalla.

## Contrato

`pnpm --dir web generar:api` regenerado (con el `CARGO_TARGET_DIR` de
guardados y la base `tracker_dev_16g`): `PlantillaNueva.nombre` ya es
opcional en `tipos.ts`, como pedía el punto 2. Para generarlo hizo falta
esperar a que la API compilara (la parte 1 estaba a media edición en
`api/src/excel/`; no toqué su código). El `Cargo.lock` se actualizó solo
al compilar (quedó atrás respecto al `Cargo.toml` en curso).

## Resultados reales

- `pnpm --dir web test`: **1018/1018** en 97 archivos (antes: 9 rojas).
- `pnpm --dir web typecheck`: 0. `pnpm --dir web lint`: 0.
- `pnpm --dir web build`: paquete principal **492 990 bytes** (< 495 000).
- Playwright completo con `E2E_PUERTO=4186`: **442 pasadas, 0 fallidas**
  (una corrida intermedia dejó 1 roja, la de la barra inferior de arriba,
  ya corregida y reverde en aislado antes de la corrida completa).
  Restauré con `git restore` las 21 capturas `.png` de otras features
  que la corrida reescribió; las de esta feature quedan regeneradas (mis
  pruebas de foco no escriben capturas nuevas).
- Formato aplicado a los archivos tocados.

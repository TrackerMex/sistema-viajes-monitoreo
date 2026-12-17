# Informe: pruebas que faltan en la web de la 19

2026-12-16, según `encargo-pruebas-faltantes.md` (hallazgos de `informe-trazabilidad.md` sobre R12–R15, R17, R18). Solo `web/`, `specs/enlace-publico-seguimiento/traceability.md` y este informe; sin commits. No se tocó `api/` ni `db/`.

## Error encontrado y corregido (R14)

En Mis viajes el botón «Compartir seguimiento» se dibujaba para todo `cliente_editor` sobre el viaje seleccionado, sin comparar el cliente del viaje con los de la sesión. La prueba de pantalla «un editor en viaje de otro cliente» fue roja de entrada (el botón se dibujaba, conteo 1 en vez de 0), así que es un error real, no solo una prueba ausente. Corrección en `web/src/routes/_cliente/mis-viajes.tsx`: las `acciones` de `ResumenMisViajes` solo llevan el diálogo si `rol === "cliente_editor"` **y** `clientes.some(c => c.id === viaje.cliente_id)`, comparado en la pantalla.

Consecuencia en las pruebas: la API sintética sirve los cuatro viajes sin filtrar por cliente y la pantalla seleccionaba el primero (de otro cliente para el editor), así que las pruebas de Mis viajes que abren el diálogo ahora entran por `/mis-viajes?viaje=102` (el viaje del cliente 2 de la sesión sintética, el propio del editor). Es el caso «sí se dibuja para el cliente_editor del cliente».

## Pruebas nuevas o reforzadas (nombres exactos)

**R15/R17 en navegador (diálogo y vista pública, 1440/1024/768/390 px):**

- `web/e2e/enlace-dialogo.spec.ts::R15/R17: los objetivos del diálogo miden al menos 44 × 44` — Cerrar, Crear enlace, la selección de vigencia, el área completa de cada interruptor (su `label`), y tras crear: Copiar enlace, Vista previa y Guardar cambios.
- `web/e2e/enlace-dialogo.spec.ts::R15: el foco con teclado se ve de 2 px en acento y recorre el diálogo en orden del documento` — Tab paso a paso siguiendo los índices de la lista de enfocables del DOM (fuera ocultos `tabindex="-1"` de Base UI y deshabilitados), y el contorno del interruptor con foco: `2px solid` y el color ya asentado igual a `var(--color-acento)` (se espera con `poll` porque `transition-colors` lo anima al recibir el foco).
- `web/e2e/enlace-dialogo.spec.ts::R15: <Esc> cierra el diálogo y devuelve el foco al botón en Mis viajes`
- `web/e2e/enlace-dialogo.spec.ts::R15: <Esc> cierra el diálogo y devuelve el foco al botón en el detalle de monitoreo`
- `web/e2e/enlace-dialogo.spec.ts::R15: con prefers-reduced-motion no hay transiciones en el diálogo` — sin movimiento = propiedad en `none` o duración calculada 0 (con la propiedad en `none` el navegador conserva la duración declarada, así que la duración sola no es la métrica).
- `web/e2e/enlace-publico.spec.ts::R15/R17: los objetivos de la vista pública miden al menos 44 × 44, con pestañas de tramo` — las pestañas «Tramo 1/2» del `Segmentado`, también tras alternar de tramo.
- `web/e2e/enlace-publico.spec.ts::R15: el foco con teclado se ve de 2 px en acento en la vista pública`
- `web/e2e/enlace-publico.spec.ts::R15: con prefers-reduced-motion no hay transiciones en la vista pública`

**R13:** `web/src/lib/ui/Interruptor.test.tsx::R13: apagado lleva borde-control, encendido acento, área de 44 × 44 y foco visible` — borde `border-borde-control` apagado, `data-checked:bg-acento` encendido, `min-h-11`/`min-w-11` en el área del `label` y `focus-visible:foco` en el control (los colores calculados en navegador los miden las pruebas R15 de arriba).

**R12:** `web/src/lib/ui/DialogoCompartir.test.tsx::R12: guardar cambios muestra el Toast «Cambios guardados en el enlace.»`

**R14 en las pantallas:**

- Sí: `web/e2e/enlace-dialogo.spec.ts::R11–R16: el diálogo crea el enlace, lo muestra para copiar y pasa axe` (cliente_editor en viaje de su cliente, abre desde Mis viajes), `web/e2e/enlace-dialogo.spec.ts::R11/R14: desde el detalle de monitoreo el botón abre el diálogo con el subtítulo del tramo elegido` (monitorista), `web/e2e/enlace-dialogo.spec.ts::R14: el admin ve el botón de compartir en el detalle del viaje`.
- No: `web/e2e/enlace-dialogo.spec.ts::R14: cliente_lector no ve el botón de compartir` (ya existía), `web/e2e/enlace-dialogo.spec.ts::R14: un cliente_editor no ve el botón en un viaje de otro cliente (Mis viajes)`, `web/e2e/enlace-dialogo.spec.ts::R14: en la papelera no se dibuja el botón de compartir` (pantalla `/papelera` de monitoreo con un elemento borrado visible y ningún botón).

**R18:** `web/e2e/enlace-publico.spec.ts::R18: la lista de peticiones a la API es exactamente la de la vista pública` — el conjunto de rutas pedidas a `/api/v2/` es exactamente `{GET /api/v2/s/<token>}`: ni `/api/v2/fase` ni ninguna otra (en desarrollo la petición puede repetirse por el doble montaje, por eso se compara el conjunto).

## Mutaciones (romper → rojo → revertir)

Cada mutación se aplicó, se corrió su prueba en rojo y se revirtió editando de vuelta (`git diff` quedó vacío en los archivos mutados):

| Qué se rompió | Prueba que fue roja | Revertido |
|---|---|---|
| `Interruptor`: `min-h-11 min-w-11` → `min-h-6` y `border-borde-control` → `border-borde` | unitaria R13 y e2e «los objetivos del diálogo miden al menos 44 × 44» | Sí, a mano |
| `Interruptor`: fuera `focus-visible:foco` del control | unitaria R13 (roja). El e2e de foco **no** fue rojo: el contorno de 2 px en acento llega también sin esa clase en el navegador; queda anotado, la aserción de tokens es la que manda ahí | Sí, a mano |
| `Interruptor`: fuera `motion-reduce:transition-none` del pulgar | e2e «con prefers-reduced-motion no hay transiciones en el diálogo» | Sí, a mano |
| `enlaces.ts`: el Toast pasa a «Cambios guardados.» | unitaria «R12: guardar cambios muestra el Toast…» | Sí, a mano |
| `Dialogo.tsx`: `finalFocus` apuntando a un `header` falso | e2e «<Esc> … en Mis viajes» (el foco no volvió al botón). Quitar `finalFocus` a secas **no** lo rompió: Base UI devuelve el foco al disparador por su cuenta | Sí, a mano |
| `VistaPublica`: una petición extra a `/api/v2/fase` en el efecto | e2e «R18: la lista de peticiones…» | Sí, a mano |
| (sin mutación: el error ya estaba) Mis viajes sin comparar el cliente | e2e «R14: un cliente_editor no ve el botón en un viaje de otro cliente» fue rojo antes de la corrección (conteo 1) | Corregido en la pantalla, no revertido |

## Trazabilidad

Actualizadas las filas **R12, R13, R14, R15, R17 y R18** de `specs/enlace-publico-seguimiento/traceability.md`: fuera las cláusulas «falta: …», dentro los nombres exactos de arriba y «pendiente» en la columna de commit (estas pruebas aún no tienen commit).

## Resultados reales

- `pnpm vitest run src/lib/ui/Interruptor.test.tsx src/lib/ui/DialogoCompartir.test.tsx src/lib/api/publico.test.ts src/routes/-s.$token.test.tsx src/salida-del-build.test.ts` → **5 archivos, 46 pruebas, todas pasan** (incluido el presupuesto R32 de `salida-del-build`, sin tocar el límite).
- `pnpm vitest run src/routes src/lib/ui/misViajes.test.tsx src/lib/ui/ResumenMisViajes.test.tsx` → **3 archivos, 57 pruebas** (la corrección de Mis viajes no rompe las pantallas vecinas).
- `pnpm typecheck` → sin errores. `pnpm lint` → sin avisos.
- `E2E_PUERTO=4180 pnpm --dir web test:e2e e2e/enlace-dialogo.spec.ts e2e/enlace-publico.spec.ts` → **86 pasan, 2 omitidas** (las de captura a 1440/390 por diseño de la prueba), en los cuatro anchos.
- `bash scripts/format --check` sobre lo tocado → «OK formato al día». `git diff --check` sin errores.

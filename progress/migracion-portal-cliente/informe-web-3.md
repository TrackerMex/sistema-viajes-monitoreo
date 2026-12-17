# Informe web-3 — dos fallas de la web del portal (15)

2026-12-16, según `encargo-web-3.md`. Solo se tocó `web/src` (sin `openapi.json` ni `tipos.ts` de la API, sin renombrar pruebas existentes) y sin commits.

## N1 (R62): corregir con un tramo sin un horario no revienta ni culpa a la conexión

- `web/src/routes/_cliente/-planificar/envio.ts`: `cuerpoCorregir` ya no arma el payload completo con `rfcExigido` (que lanzaba «Falta un horario completo.» para **todos** los tramos). Ahora compara campo por campo con valores anulables (`rfc()`): un tramo sin cambios nunca entra en el cuerpo, aunque le falten horarios guardados, y un tramo con cambios de texto manda solo esos campos. Un horario borrado en un tramo editable se sigue marcando junto a su campo por la validación existente (`validarProgramacion` solo exige horarios en los tramos editables, y `procesar` bloquea el envío con el error visible).
- `FormularioViaje.tsx`: un error que no es `ErrorDeApi` ya no se presenta como falla de conexión con «Reintentar». El cliente tipado ya envuelve la red en `ErrorDeApi`, así que lo que no viene de la API es un error propio de la web al preparar el envío: muestra «No se pudo preparar el envío. Revisa los datos capturados e inténtalo de nuevo.» sin «Reintentar».

Pruebas nuevas (rojo previo: 3 de las 4 fallaban; la del horario borrado ya pasaba por la validación vigente y queda como guarda):

- `envio.test.ts::N1/R62: un tramo sin cambios con un horario faltante no lanza ni entra en el cuerpo`
- `FormularioViaje.test.tsx::N1/R62: un tramo terminado sin un horario no revienta el guardado ni se disfraza de falla de conexión`
- `FormularioViaje.test.tsx::N1/R55: borrar un horario en un tramo editable es error junto a su campo, sin PATCH`
- `FormularioViaje.test.tsx::N1/R58: un error de la propia web no se presenta como falla de conexión con «Reintentar»`

## N2 (R66, R9): «Seguir editando» reconcilia la versión recargada

- `web/src/lib/api/portal.tsx`: nuevo `forzarConflicto()` en `useOperacionPortal` (marca el 409 `conflicto` de R9 con su mensaje, para que el aviso existente ofrezca «Recargar datos»).
- Los diálogos de unidad, operador y contacto conservan la fila con la que se abrieron como base (`useState`), guardan lo último enviado (`enviadoRef`) y, cuando el reintento pendiente se descarta y la recarga desbloquea los campos, comparan la fila recargada con la base más lo enviado: si coincide, adoptan la fila nueva como base (conservando lo capturado, y el siguiente guardado usa su versión); si trae otra cosa o ya no está, fuerzan el conflicto de hoy con «Recargar datos» y nunca adoptan en silencio. Si la versión no cambió, se sigue igual que antes.
- `DialogoBaja` sigue la misma regla con la fila recargada: si ya no está en el listado, la baja sí llegó y el diálogo se cierra; si cambió el contenido, hay conflicto; si solo cambió la versión, adopta y confirma con la versión nueva. Las pantallas pasan la fila fresca desde sus consultas tipadas y la baja confirma con la versión de la base conciliada.

Pruebas nuevas (rojo previo: las cuatro fallaban):

- `PantallaUnidades.test.tsx::N2/R66: si el guardado sí llegó, «Seguir editando» adopta la fila recargada y el siguiente guardado usa su versión`
- `PantallaUnidades.test.tsx::N2/R66: si la fila cambió a otra cosa, no se adopta en silencio: conflicto con «Recargar datos»`
- `PantallaUnidades.test.tsx::N2/R66: el operador adopta su fila recargada tras «Seguir editando»`
- `PantallaContactos.test.tsx::N2/R66: si el guardado sí llegó, «Seguir editando» adopta el contacto recargado y el siguiente guardado usa su versión`

## Resultados reales

- `pnpm --dir web test` → **725 pruebas pasan** (suite completa).
- `pnpm --dir web typecheck` → sin errores. `pnpm --dir web lint` → sin avisos (tras quitar tres fallbacks de spread que marcaba oxlint).
- `bash scripts/format --check` sobre lo tocado → «OK formato al día». `git diff --check` sin errores.
- `E2E_PUERTO=4176 pnpm --dir web test:e2e e2e/planificar.spec.ts e2e/portal-catalogos.spec.ts` → **33 pasan, 15 omitidas** (las omitidas son las condiciones por ancho ya existentes en `planificar.spec.ts`), sin fallos.

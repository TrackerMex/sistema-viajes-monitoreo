# Informe — Remate de la 19 tras la revisión

Encargo: `encargo-remate.md`. Sin commits. Nadie más trabajó en este worktree durante la
sesión; los archivos de la web de la 19 y de la spec eran míos.

## 1. Confirmación de baja que se cierra solo cuando el enlace deja de existir (R15/R16)

En `web/src/lib/ui/DialogoCompartir.tsx`: se sigue el enlace anterior con una referencia; si
el panel de confirmación está abierto y la consulta posterior (tras el 404/409 de
`desactivar()`, que ya reconsulta en el gancho) confirma que el enlace ya no existe, el panel
se cierra solo, el aviso «Ese enlace ya no está activo.» se queda a la vista y el foco va a
ese aviso (envoltorio con `tabIndex={-1}` y referencia), no a `body`. Confirmar y cancelar a
mano no cambiaron.

Prueba roja primero, con su R-id:
`web/src/lib/ui/DialogoCompartir.test.tsx::R15/R16: un 404 al desactivar cierra la confirmación tras reconsultar, avisa que el enlace ya no está activo y el foco va al aviso, no a body`
(extiende la previa del 404 al desactivar: ahora exige además el panel cerrado tras la nueva
consulta, el aviso visible y `document.activeElement` en el aviso). Falló antes del cambio y
pasa después; las 25 pruebas del archivo están verdes.

## 2. `Diferencia` reutiliza `ContenidoDiferencia` (`TablaProgramadoVsReal.tsx`)

La celda de la tabla clásica dejó de repetir el cálculo (signo, minutos y color): ahora
renderiza `<ContenidoDiferencia>` dentro de una celda que conserva exactamente sus clases
(`text-right tabular-nums` y el color por retraso), así que el DOM visible no cambia. Las
suites de los consumidores pasan tal cual: `TablaProgramadoVsReal.test.tsx`,
`detalleViaje.test.tsx` y `misViajes.test.tsx` están verdes dentro de la corrida completa.

## 3. Trazabilidad (`specs/enlace-publico-seguimiento/traceability.md`)

- Agregadas las pruebas nuevas de los tres informes (`informe-revision-api.md`,
  `informe-revision-dialogo.md`, `informe-revision-vista.md`) a R7, R8, R9, R10, R11, R12, R15
  y R16, con los commits `c2ce595` (API/contrato v2), `4624cb4` (diálogo) y `01cf5cc` (vista)
  en las filas que corresponden. La prueba nueva del punto 1 quedó en R15 y R16 con el hash en
  blanco («sin commit aún: remate»), como pide el encargo.
- R4 no suma prueba nueva porque ninguno de los tres informes trajo una para el `DELETE` con
  unidad/cliente inactivos (la enmienda de R4 lo deja como límite aceptado); quedó anotado
  como «falta» en su fila en vez de darse por cubierto.
- Verificación mecánica al cerrar: **132 citas `archivo::nombre` y ninguna falta** (grep del
  nombre exacto en el árbol; la prueba `it.each` del 404/409 al guardar se cita con su literal
  `%i` tal cual está en el archivo) y los tres hashes existen en esta rama (`git cat-file`).
  Ninguna cita anterior dejó de existir: no hubo que quitar ninguna (la antigua
  `detalles-4/4` no estaba citada; su sucesora sí se agregó en R10).

## 4. Spec al día (`design.md`, `tasks.md`, `traceability.md`)

- `status: approved` en los tres documentos (los tres traían `draft`; el de `requirements.md`
  ya estaba aprobado y su casilla no se tocó).
- `tasks.md`: las 57 casillas (19 requisitos × 3 sub-items) quedaron marcadas `[x]` tras
  comprobar que cada tarea está hecha e implementada con sus pruebas en verde (trazabilidad
  sin filas pendientes, salvo la «falta» anotada de R4, que no es una tarea de implementación
  sino una ausencia de prueba sobre la ruta DELETE).
- `design.md` describe ahora, con nota de enmienda del leader tras la revisión:
  - `mostrar_mapa` (siempre presente) y `tramo_en_curso` (regla de Mis viajes, calculado en el
    servidor aunque `mostrar_horarios` esté apagado) en la respuesta pública;
  - `Referrer-Policy: no-referrer` y `X-Robots-Tag` en la API pública y en el HTML de `/s/*`
    desde la primera respuesta, también en 404/429/503, sin pisar la cabecera de las demás rutas;
  - qué hará la 20 con el mapa: sustituir el `Vacio` por el mapa con leyenda y la ETA usando
    ese mismo `mostrar_mapa`, sin cambiar el contrato; sin el permiso, la sección no se dibuja.

## Resultados reales

- Rojo → verde del punto 1: la prueba nueva falló antes del cambio (panel abierto) y pasa
  después; `DialogoCompartir.test.tsx` completo: **25 passed**.
- `pnpm --dir web test` completo → **86 archivos, 795 tests passed** (incluye
  `web/src/salida-del-build.test.ts`, corrido también dentro de esta suite).
- `pnpm --dir web typecheck` → limpio. `pnpm --dir web lint` → limpio.
- `E2E_PUERTO=4180 pnpm --dir web test:e2e e2e/enlace-dialogo.spec.ts` → **52 passed** en los
  cuatro anchos, sin reintentos por colisión de servidor esta vez.
- `bash scripts/format` sobre lo tocado → aplicado.

## Archivos

`web/src/lib/ui/DialogoCompartir.tsx`, `web/src/lib/ui/DialogoCompartir.test.tsx`,
`web/src/lib/ui/TablaProgramadoVsReal.tsx`, `specs/enlace-publico-seguimiento/design.md`,
`specs/enlace-publico-seguimiento/tasks.md`,
`specs/enlace-publico-seguimiento/traceability.md` y este informe.

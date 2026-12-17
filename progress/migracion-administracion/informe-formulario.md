# Informe — dos detalles de la revisión de Administración (O1 y O2)

Rama `fix/administracion-formulario`. Solo se tocaron
`web/src/lib/ui/admin/Usuarios.tsx` y `web/src/lib/ui/admin/Usuarios.test.tsx`
(más este informe). Sin commit, como pide el encargo.

## O1 (R24): el error de «Clientes asignados» ahora se anuncia

**Qué cambié** (`Usuarios.tsx`): los dos grupos «Clientes asignados» (el del
alta y el de «Asignar clientes») llevaban el error en un `<p>` suelto. Ahora el
`fieldset` lleva `aria-describedby` (y `aria-invalid`) apuntando al error
renderizado con el mismo `FieldError` que usa `Campo`
(`web/src/lib/ui/shadcn/field.tsx`, ya importado en este archivo vía
`../shadcn/table` para la tabla) y el mismo ícono
(`CircleAlert size-4 shrink-0`): un `useId()` genera dos ids estables,
`…error-clientes-alta` y `…error-clientes-asignar`, espejo del patrón de
`Campo.tsx:55-65,111-116` (error asociado por `aria-describedby`, sin
`role="alert"`). Al marcar o desmarcar clientes el error no se borra solo:
como en el resto del formulario, desaparece al corregir y reenviar o al
cambiar el campo, sin tocar esa lógica existente.

**Pruebas (rojas primero):**

- `Usuarios.test.tsx::R24: el error de «Clientes asignados» se anuncia en el grupo (alta)`
  — busca el grupo por su nombre accesible (`getByRole("group", { name:
  "Clientes asignados" })`), comprueba que `aria-describedby` apunta al
  elemento con el texto del error y que ese elemento trae el ícono `svg`.
  Antes del arreglo: `expected null to be truthy` (sin `aria-describedby`).
- `Usuarios.test.tsx::R24: el error de «Clientes asignados» se anuncia en el grupo (asignar clientes)`
  — el mismo camino desmarcando el único cliente activo en «Asignar
  clientes» y confirmando. Antes del arreglo: el mismo fallo.

## O2: la prueba del guardado rechazado ahora espera a que termine la petición

**Qué cambié** (`Usuarios.test.tsx`, solo el cuerpo de la prueba, sin cambiar
su nombre): `alCrear` ahora es una promesa diferida controlada por la propia
prueba. Tras pulsar «Confirmar» se espera a que la petición se haya hecho una
vez, se resuelve `false`, se vacían los microtasks con `act` sobre esa misma
promesa y **después** se comprueba que el diálogo y lo capturado siguen
ahí. Antes las aserciones corrían en cuanto se veía la llamada, con la
petición aún en vuelo.

**Demostración (qué rompí para verla fallar):** cambié temporalmente
`alEnviarAlta` para cerrar el diálogo aunque el guardado falle
(`if (ok) setDialogo(null)` → `setDialogo(null)` incondicional). Con ese
cambio, la prueba corregida falla con
`Unable to find an accessible element with the role "dialog"` al comprobar
que el diálogo sigue abierto. Restaurado el código original, la prueba pasa.
El código de producción quedó como estaba (el diff de `alEnviarAlta` está
vacío).

## Resultados reales

- Pruebas rojas de O1 antes del arreglo: 2 fallidas
  (`expected null to be truthy` en `aria-describedby`), y la de O2 en verde
  sobre el código correcto.
- Mutación de O2: 1 fallida (`Unable to find … role "dialog"`) con el alta
  cerrando al fallar; verde tras revertir.
- `pnpm --dir web exec vitest run src/lib/ui/admin` → **49/49 pasan**
  (47 existentes + las 2 nuevas de R24).
- `pnpm --dir web typecheck` → exit 0. `pnpm --dir web lint` → exit 0.
- `bash scripts/format` sobre los dos archivos → aplicado, sin cambios
  posteriores (`--check` en verde al terminar).

## Lo que falta

Nada de O1/O2. Queda fuera de este encargo la observación menor de la
revisión sobre `spellCheck={false}` en el campo «Correo» (`Usuarios.tsx:541`
en la revisión): no se tocó porque el encargo limita los archivos a estos
dos detalles y ese campo no es uno de ellos.

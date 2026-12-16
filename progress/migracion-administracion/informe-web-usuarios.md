# Informe: web de Usuarios (14) — tracker-oc

Fecha: 2026-12-16. Worktree: `.claude/worktrees/administracion-14`.
Alcance: la parte de usuarios de R3, R7, R9, R11, R12 y R19–R24.

## Archivos creados

- `web/src/lib/dominio/administracion.ts` — textos puros: `textoRol`, `estadoDeAcceso` («Activo», «Inactivo», «Pendiente de vinculación», «Pendiente de rol» con motivo legible por enum `admin_legacy`/`editor_legacy`/`lector_sin_clientes`/`rol_legacy_cambio`), `validarNombre` (1–150) y `validarCorreo` (≤190), más los tipos locales iguales al contrato (`RolEfectivo`, `RolAsignable`, `CuentaAdmin`, `ClienteAsignado`, `ClienteParaAsignar`, `ActorAdmin`) y `esDeOperador` (cuenta admin o propia).
- `web/src/lib/ui/admin/Usuarios.tsx` — catálogo en `Tabla` de shadcn con filas apiladas en móvil (`block md:table-row`, celdas `block md:table-cell` con etiqueta visible solo en móvil, encabezado oculto bajo md); alta, edición de nombre y rol, asignación de clientes con `Casilla`, baja y reactivación. Todos los diálogos usan `Dialogo` con «Cancelar» y «Confirmar» y devuelven el foco al botón que abrió (`devolverFoco`). Las operaciones llegan por callbacks (`OperacionesDeUsuarios`: `alCrear`, `alEditar`, `alReemplazarClientes`, `alCambiarActivo`, cada una `Promise<boolean>`; si devuelve `false` el diálogo y la captura se conservan).
- `web/src/routes/_monitoreo/admin/usuarios.tsx` — ruta delgada: consulta `GET /api/v2/admin/usuarios` y `GET /api/v2/admin/clientes` (para el selector), y conecta las mutaciones con `useOperacionAdmin(api)` de `web/src/lib/api/administracion.tsx` (tracker-oc2, ya presente en este worktree): `crear` para el alta (mensaje «Usuario guardado en Usuarios. Su acceso está pendiente de vinculación.»), `editar` (PATCH) para nombre/rol y activo, y `reemplazar` (PUT) para `cliente_ids`. Pasa `guardando`, `deshabilitado`, `aviso`, `soloLectura`, `cargando` y `errorDeConsulta` con reintento.
- `web/src/lib/dominio/administracion.test.ts` y `web/src/lib/ui/admin/Usuarios.test.tsx` — pruebas de abajo.
- `web/src/routeTree.gen.ts` — regenerado con `pnpm --dir web build` para registrar `/admin/usuarios` (también lo necesitaba el layout `admin.tsx` de tracker-oc2, que enlaza a esta ruta).

## Decisiones

- **Cuenta propia por correo:** `UsuarioDeSesion` no trae `id`, así que `esDeOperador` compara el correo normalizado de la sesión (la ruta pasa `sesion.correo`); también acepta `id` si la API lo agrega.
- **Solo nombre en cuentas admin, propias e inactivas:** en el diálogo de edición no aparece el selector de rol; el resto (rol, clientes, activación) dice que lo hace el operador. La edición de rol exige cuenta activa (design §«PostgreSQL…»: «La edición de rol web exige un usuario activo»), por eso una cuenta inactiva también queda de solo nombre. En la fila no hay botones de asignar/baja/reactivar para estas cuentas, solo el texto del operador.
- **Prioridad del estado de acceso:** inactivo > pendiente de rol > pendiente de vinculación > activo, porque la decisión de rol es lo que el admin sí puede resolver en la web.
- **Confirmación al retirar clientes (R23):** si el conjunto nuevo quita alguno de los asignados, el diálogo de asignaciones pasa a un paso de confirmación que nombra a la persona y los clientes retirados y su efecto en el acceso; «Cancelar» ahí vuelve al formulario conservando la selección.
- **Solo lectura:** el aviso «Administración está en modo de solo lectura» lo muestra el layout `_monitoreo/admin.tsx` (tracker-oc2); este componente, con `soloLectura`, omite las acciones de escritura (mismo criterio que `Clientes.tsx` de tracker-oc2).
- **Correo solo en el alta:** ningún diálogo expone campo de correo editable ni de contraseña (probado con `queryByLabelText(/contraseña/i)` nulo); el rol `admin` nunca es opción asignable en la web.
- **Tipos locales:** `web/src/lib/api/tipos.ts` todavía no tiene las rutas `/api/v2/admin/*`, así que se mantienen los tipos locales iguales al contrato, como manda el encargo; al generarse, se cambian por `components["schemas"]` (el hook de tracker-oc2 trae los suyos equivalentes en `api/administracion.tsx`).

## R-ids y su prueba

Dominio (`web/src/lib/dominio/administracion.test.ts`):

- R3: `textoRol` nombra los cuatro roles y la ausencia de rol.
- R3: `estadoDeAcceso` distingue activo, inactivo, pendiente de vinculación y pendiente de rol; la inactividad manda; sin rol manda el pendiente de rol con su motivo legible (los cuatro motivos).
- R15: `validarNombre` admite 1–150 tras recortar; `validarCorreo` admite hasta 190 con formato básico.
- R9: `esDeOperador` reservada si es admin o si coincide el correo del actor.

Componente (`web/src/lib/ui/admin/Usuarios.test.tsx`):

- R3: el catálogo muestra nombre completo, correo, rol, estado de acceso, clientes asignados, fecha de alta en CDMX y acciones; pendiente de rol muestra su motivo; cliente asignado con coma en el nombre se conserva completo.
- R7/R15: el alta captura nombre, correo y rol; con rol cliente envía los `cliente_ids` marcados (el cliente inactivo no se puede añadir); con rol monitorista envía `[]` y explica el alcance global; valida nombre, correo, rol y al menos un cliente activo antes de enviar.
- R9: la edición cambia nombre y rol sin campo de correo y sin opción de administrador; en cuentas admin y en la propia solo edita el nombre (sin propiedad `rol` en el envío) y el resto lo hace el operador; en una cuenta inactiva solo edita el nombre.
- R11: guardar sin ningún cliente activo en una cuenta cliente activa se rechaza en el formulario; retirar asignaciones exige confirmación nombrando a la persona, con cancelación que conserva la captura; un monitorista no tiene asignación (alcance global por rol).
- R12: la baja confirma nombrando a la persona y el efecto («perderá el acceso… incluso con una sesión ya iniciada», ficha e historial se conservan) y cancelar no guarda; reactivar confirma el efecto y envía `activo: true`.
- R20: cargando muestra «Cargando administración…» visible con la región `aria-busy="true"` y sin vacío anticipado.
- R21/R22: vacío «Aún no hay usuarios.» con «Agregar usuario»; error de consulta junto a la sección con «Reintentar»; en solo lectura se omiten las acciones de escritura.
- R22/R23: un guardado rechazado (aviso de ficha cambiada) conserva el diálogo abierto y el nombre capturado, con el aviso junto al formulario; el envío doble se impide mientras guarda (una sola llamada); al confirmar con éxito el diálogo se cierra.
- R24: las filas se apilan en móvil (clases `md:table-row`/`md:table-cell`, encabezado `max-md:hidden`), los textos largos no se truncan y los controles son los `Boton`/`Casilla` del sistema (44 × 44, foco visible).

## Verificación (comandos corridos, resultados reales)

```
pnpm --dir web exec vitest run src/lib/dominio/administracion.test.ts src/lib/ui/admin/Usuarios.test.tsx
→ 2 archivos, 25 pruebas, todas verdes.

pnpm --dir web exec vitest run src/lib/ui/admin/ src/lib/api/administracion.test.tsx src/lib/dominio/administracion.test.ts
→ 7 archivos, 51 pruebas, todas verdes (incluye las de tracker-oc2 en la carpeta admin).

pnpm --dir web typecheck   → sin errores.
pnpm --dir web lint        → sin avisos.
bash scripts/format --check <mis 5 archivos> → «OK formato al día».
pnpm --dir web build       → compila; regenera routeTree.gen.ts con /admin/usuarios.
```

No se corrió Playwright (lo hace tracker-oc2, según el encargo) ni la suite completa (la corre quien integra).

## Dudas y lo que falta

- **Tipos generados:** cuando `tipos.ts` tenga `/api/v2/admin/*`, cambiar los tipos locales de `dominio/administracion.ts` (y los del hook de tracker-oc2) por `components["schemas"]`.
- **Cuenta propia por id:** si `UsuarioDeSesion` gana `id`, la ruta puede pasar `actor: { id }` y dejar el correo como respaldo.
- **Conflicto 412 en la práctica:** el aviso lo compone `useOperacionAdmin` («Esta ficha cambió. Vuelve a cargarla antes de guardar.», con botón «Recargar»); el componente conserva la captura porque el callback resuelve `false`. Conviene que la revisión conjunta lo ejerza contra la API real.
- La baja/reactivación y la asignación pasan por el mismo `editar`/`reemplazar`; los errores 409 de la API (`sin_cliente_activo`, `cliente_inactivo`, `reservado_al_operador`, `ultimo_admin`) se muestran tal cual mediante el aviso del hook.

## Correcciones

Segunda ronda (encargo-web-usuarios-2), cada punto con su prueba en rojo antes del arreglo:

1. **Retirados contra la ficha vigente (R11, R23).** Se quitó `inicialesClientes`; los retirados se calculan contra `cuentaDelDialogo.clientes`, que se actualiza con las props. Prueba: `Usuarios.test.tsx::si otra persona añade un cliente mientras asignas, al guardar pide confirmación y lo nombra` (abre el diálogo, Prop cambia la cuenta con un cliente más, guardar pide confirmación nombrando al cliente añadido y no llama a `alReemplazarClientes`).
2. **Salida del diálogo con la red caída (R22).** Se quitaron `enviando`/`enviandoRef` del componente; el bloqueo y el indicador salen solo de `guardando` del hook, así que con la promesa pendiente de «Reintentar» se puede cancelar. Prueba con el hook real y API falsa que rechaza las mutaciones: `::con la API rechazando, se puede cancelar el alta y no hay envío doble` (un solo POST pese a dos clics, «Cancelar» habilitado y cierra el diálogo). El test de envío doble con callbacks ahora verifica el contrato por la prop `guardando`.
3. **Guardar solo lo que cambió (R9).** `alEnviarEditar` manda `nombre` solo si el texto recortado difiere del actual y `rol` solo si difiere; sin cambios, cierra sin llamar. Prueba: `::al cambiar solo el rol envía solo el rol; sin cambios cierra sin llamar a la API`.
4. **Catálogo de clientes caído (R20, R22).** Nuevas props `clientesCargando`, `errorCatalogoClientes` y `alReintentarClientes` (la ruta las alimenta desde su consulta de clientes): en el alta y en asignaciones se muestra «Cargando clientes…» o el error con «Reintentar», y «Aún no hay clientes para asignar» solo cuando la consulta terminó sin error y vacía. Pruebas: `::mientras carga el catálogo de clientes…` y `::si el catálogo de clientes falla, el alta y las asignaciones muestran el error con Reintentar`.
5. **Monitorista con clientes preparados (R11).** «Asignar clientes» también aparece para `monitorista`; su diálogo muestra «Su alcance es global mientras sea monitorista. Estos clientes se usarán si cambia a un rol de cliente.» y el conjunto puede quedar vacío (la exigencia de un cliente activo sigue aplicando solo a roles de cliente). Prueba: `::un monitorista sí puede preparar clientes para un futuro rol de cliente, con conjunto vacío`.
6. **Error al recargar con datos (R22).** `errorDeConsulta` ya no reemplaza el catálogo si hay datos: el aviso con «Reintentar» va sobre la tabla y el diálogo abierto conserva su captura. Prueba: `::con datos ya cargados, un error al recargar conserva tabla y diálogo y muestra el error aparte`.
7. **Tipos generados.** `dominio/administracion.ts` y la ruta usan `components["schemas"]` (`RolEfectivo`, `RolAsignable`, `CuentaAdmin`, `ClienteAsignado`, `ClienteAdmin` vía `Pick`, `ListaCuentasAdmin`, `ListaClientesAdmin`); se conservan los alias exportados para no cambiar los consumidores. `textoRol` y `ROLES_ASIGNABLES` no cambiaron de nombre ni de textos («Cliente editor», «Cliente lector»).
8. **Comentarios.** Sin nombres de agentes en los comentarios de `Usuarios.tsx`, `administracion.ts` y la ruta de usuarios.

Verificación de esta ronda: `pnpm --dir web exec vitest run` de mis pruebas → 31 verdes (dominio + componente); carpeta `lib/ui/admin/` completa → 46 verdes; `pnpm --dir web typecheck` y `pnpm --dir web lint` sin errores; `bash scripts/format --check` sobre mis archivos → «OK formato al día».

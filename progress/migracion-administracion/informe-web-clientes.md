# Informe: web de Resumen y Clientes, guarda y navegación (14)

Encargo: `encargo-web-clientes.md`. Worktree: `.claude/worktrees/administracion-14`.
Requisitos trabajados: la parte de clientes y resumen de R2, R4, R5, R6, R10, R13
y R19–R24. Sin commit, sin tocar `legacy/`, sin dependencias nuevas.

## Archivos

| Archivo | Qué hace |
|---|---|
| `web/src/lib/api/administracion.tsx` | `useOperacionAdmin(api)` → `{ crear, editar, reemplazar, guardando, deshabilitado, aviso }`. `crear` es POST con `Idempotency-Key`; `editar` (PATCH) y `reemplazar` (PUT) llevan `If-Match` entre comillas. Solo resuelve `true` con éxito confirmado: ante red o 5xx la promesa queda pendiente y «Reintentar» repite el mismo envío serializado con la misma clave; 412 muestra «Esta ficha cambió. Vuelve a cargarla antes de guardar.» y bloquea hasta «Recargar»; 409 muestra el mensaje de la API y permite corregir; 403 retira la caché `["admin", …]`. Bloquea el doble envío, lee la fase con `useFase()`, invalida solo `["admin", …]` y anuncia con `useConfirmacion`. Parte de `operacion.tsx` sin modificarlo. Exporta además los tipos locales del contrato y `useDenegacionAdmin()` (la usa el layout). |
| `web/src/lib/navegacion.ts` | Destino «Administración» (`/admin`) solo en `DESTINOS_DE_ADMIN`. |
| `web/src/routes/_monitoreo/admin.tsx` | Layout con guarda: sin rol `admin` (o tras un 403 de la API, que retira la caché `["admin", …]` antes de mostrar el aviso) no monta el `Outlet` ni sus consultas y muestra «Tu rol no tiene permiso para esta sección» con vuelta al inicio del rol. Con admin: encabezado, pestañas Resumen / Usuarios / Clientes y aviso «Administración está en modo de solo lectura». |
| `web/src/routes/_monitoreo/admin/index.tsx` | Ruta delgada de Resumen (`VistaResumenAdmin`): consulta `["admin", "resumen"]`, carga con «Cargando administración…» y región `aria-busy`, error con «Reintentar». |
| `web/src/routes/_monitoreo/admin/clientes.tsx` | Ruta delgada de Clientes (`VistaClientesAdmin`): consulta `["admin", "clientes"]` y cablea el hook con los mensajes de éxito de R23. |
| `web/src/lib/ui/admin/Clientes.tsx` | Catálogo (nombre, estado con texto e icono, slug, alta en CDMX, unidades y usuarios), alta, renombrar, baja y reactivación con confirmación («Cancelar» / «Confirmar», nombre y efecto), y alta combinada con cliente existente por id o nuevo. Vacío «Aún no hay clientes»; en solo lectura omite las acciones. Recibe datos y callbacks por props. |
| `web/src/lib/ui/admin/Resumen.tsx` | Totales (clientes, usuarios, unidades activos y despachos hoy) y recientes de clientes y usuarios con estado, correo, rol y fecha; listas vacías sin perder los conteos. |
| `web/src/lib/ui/admin/Permiso.tsx` | `SinPermisoAdministracion`: aviso R19 con «Volver a Inicio» o «Volver a Mis viajes» según el rol. |
| `web/e2e/administracion.spec.ts` | E2E con `api-sintetica.ts` más rutas propias `/api/v2/admin/**`: las tres rutas en 1440/1024/768/390, teclado y retorno de foco, axe AA, 44 × 44, sin desborde horizontal y capturas. |
| `web/src/routeTree.gen.ts` | Regenerado por el plugin de TanStack Router al correr vitest/vite (incluye `admin`, `admin/clientes` y `admin/usuarios`). |
| Pruebas | `web/src/lib/api/administracion.test.tsx`, `web/src/lib/ui/admin/{Clientes,Resumen,Permiso,rutas}.test.tsx`, `web/src/lib/navegacion.test.ts`. |

Capturas (12, en esta carpeta): `administracion-{resumen,clientes,usuarios}-{1440,1024,768,390}.png`.

## R-ids y su prueba

- **R2** (catálogo): `Clientes.test.tsx::muestra nombre, estado con texto, fecha de alta y ambos conteos`; e2e recorrido de pestañas.
- **R4** (resumen): `Resumen.test.tsx::muestra los cuatro totales y los recientes con estado, correo, rol y fecha`; `rutas.test.tsx::con éxito muestra los totales del resumen`.
- **R5** (alta de cliente): `administracion.test.tsx::crear es POST con Idempotency-Key…`; `Clientes.test.tsx::valida el nombre junto al campo…`; e2e `alta por teclado…` (POST con cuerpo y clave capturados).
- **R6** (renombrar): `administracion.test.tsx::editar es PATCH y reemplazar es PUT, ambos con If-Match…`; `Clientes.test.tsx::conserva la captura en el diálogo cuando el guardado no se confirma`.
- **R10** (alta combinada): `Clientes.test.tsx::con cliente nuevo envía cliente_nombre…` y `::con cliente existente lo envía por id…`; e2e `alta combinada con cliente nuevo y con cliente existente por id` (cuerpos exactos y clave capturados).
- **R13** (baja/reactivación): `Clientes.test.tsx::desactivar nombra al cliente…` y `::reactivar un cliente inactivo…`; e2e de baja confirmada (PATCH `{activo:false}` con `If-Match`).
- **R17** (solo lectura): `administracion.test.tsx::en solo lectura deshabilita y no envía nada`; e2e `en solo lectura se muestra el aviso y se omiten las acciones de escritura`.
- **R19** (guarda y navegación): `navegacion.test.ts::solo está en DESTINOS_DE_ADMIN…`; `Permiso.test.tsx` (ambos roles); `administracion.test.tsx::useDenegacionAdmin…` y `::un 403 de la API retira las consultas admin…`; e2e `otro rol ve el aviso sin permiso y jamás se consulta la administración` (cero GET `/admin/*` capturados).
- **R20** (carga): `rutas.test.tsx::mientras carga muestra «Cargando administración…» con la región ocupada…`.
- **R21** (vacíos y solo lectura): `Clientes.test.tsx::vacío muestra «Aún no hay clientes»…` y `::en solo lectura omite las acciones…`; `Resumen.test.tsx::sin registros conserva los conteos…`; `rutas.test.tsx::en solo lectura muestra el catálogo sin acciones…`; aviso del layout en el e2e de solo lectura.
- **R22** (error con recuperación): `administracion.test.tsx` (412 con «Recargar», 409 que permite corregir con clave nueva, red/5xx con «Reintentar» y misma clave); `rutas.test.tsx::ante un fallo ofrece «Reintentar» y recupera la consulta`.
- **R23** (confirmación y guardado): `Clientes.test.tsx::desactivar nombra al cliente, explica el efecto y pide Cancelar o Confirmar`; doble envío bloqueado en `administracion.test.tsx::red caída o 5xx…`; e2e de alta (Escape devuelve el foco a «Agregar cliente», alta y baja cerrando el diálogo solo tras éxito, con toast de confirmación).
- **R24** (accesibilidad): e2e `admin recorre Resumen, Clientes y Usuarios…` en los 4 anchos (axe `color-contrast` y reglas ARIA sin violaciones, controles ≥ 44 × 44, sin desborde horizontal, nombre largo completo visible); fechas CDMX con `formatearFechaHora` en `Resumen.test.tsx` y `Clientes.test.tsx`.

## Comandos corridos y resultado real

- TDD rojo primero: las pruebas nuevas fallaron por módulo ausente antes de implementar.
- `pnpm --dir web exec vitest run` (mis 6 archivos): **6 archivos, 27 pruebas en verde**.
- Regresión cercana: `MarcoApp.test.tsx`, `valores-sueltos.test.ts`, `limites-shadcn.test.ts` y `navegacion.test.ts`: **28 en verde**.
- `pnpm --dir web typecheck`: **limpio** (tras llegar la ruta de Usuarios del otro agente; antes fallaba solo por su archivo ausente).
- `pnpm --dir web lint`: **limpio**.
- `bash scripts/format <mis 15 archivos>`: aplicado; verificación repetida tras formatear (vitest + typecheck + lint en verde).
- `pnpm --dir web exec playwright test e2e/administracion.spec.ts`: **20/20 en verde** (5 pruebas × 1440/1024/768/390, 56 s). El puerto 4173 estaba libre al arrancar; en los comandos se esperó sin matar procesos si estaba ocupado.
- No corrí la suite completa ni `./init.sh`: la corre quien integra (encargo-común).

## Dudas, decisiones y lo que falta

- **Tipos locales, todavía (resuelto en «Correcciones» §6).** Al primer cierre `tipos.ts` aún no tenía `/api/v2/admin/*`; ya los trae y los tipos pasaron a alias de `components["schemas"]`.
- **403 en el layout.** La guarda por rol de sesión no monta el `Outlet`; la pérdida de rol en caliente la detecta `useDenegacionAdmin()` vigilando la caché `["admin", …]`: retira esas consultas y el layout muestra el aviso sin volver a montarlas. Un 403 en una mutación también retira la caché en el hook.
- **Alta combinada:** el selector lista solo clientes activos; uno inactivo no se puede elegir (su reactivación es el botón explícito de su ficha, R10). Si la API aun así responde `cliente_inactivo`, el hook muestra su mensaje y conserva la captura.
- **Coordinación en el mismo worktree:** durante la sesión llegaron los archivos de Usuarios del otro agente web (`dominio/administracion.*`, `ui/admin/Usuarios*`, `routes/_monitoreo/admin/usuarios.tsx` y su informe) y trabajo de API; no edité ninguno. El e2e final quedó integrado con su pestaña (20/20 y sus 4 capturas). Los cambios ajenos en `git status` (api/, scripts/) no son de este encargo.
- **Falta para integrar:** correr `./init.sh` completo y la revisión independiente. Nada de esto quedó pendiente en los archivos de este encargo.

## Correcciones

Segunda vuelta (`encargo-web-clientes-2.md`). Cada falla tuvo primero su prueba en rojo (8 rojas al inicio; las viejas seguían verdes).

1. **Mismo nombre de rol en toda la sección.** Borré el `textoRol` local de `Resumen.tsx` y las opciones fijas del alta combinada; ahora Resumen y Clientes importan `textoRol` y `ROLES_ASIGNABLES` (filtrados a roles cliente con `esRolCliente`) de `web/src/lib/dominio/administracion.ts`: «Cliente editor» y «Cliente lector» en los dos lados. Pruebas: `Resumen.test.tsx::muestra los cuatro totales…` (espera «Cliente editor» y rechaza «Editor de cliente») y `Clientes.test.tsx::con cliente nuevo envía cliente_nombre…` (opciones «Cliente editor»/«Cliente lector» presentes, «Editor de cliente» y «Monitorista» ausentes).
2. **Un error al recargar borraba la captura (R22).** En `admin/clientes.tsx` y `admin/index.tsx` el error ya no reemplaza el contenido cuando hay datos: el catálogo/resumen y el diálogo abierto con su captura se conservan, y el error va aparte con su «Reintentar». Sin datos, el error sigue siendo toda la sección. Pruebas: `rutas.test.tsx::con datos, un error de recarga conserva el resumen…` y `::con datos y el diálogo abierto, un error de recarga conserva catálogo y captura…` (tras cerrar el modal, el fondo inerte libera el «Reintentar» y la consulta se recupera).
3. **El aviso de refresco nunca salía (R22).** `refrescar()` ahora invalida con `{ throwOnError: true }` como segundo argumento, y «Recargar» conserva el bloqueo del conflicto y muestra «No se pudo recargar la ficha. Vuelve a intentarlo.» si el refresco falla. Pruebas: `administracion.test.tsx::si el refresco tras guardar falla, muestra «Cambio guardado. No se pudo actualizar la consulta.»` y `::si «Recargar» falla conserva el bloqueo…; al recargar bien, desbloquea`.
4. **Enter no guardaba.** Los diálogos con campos de Clientes (alta, renombrar y combinada) ahora son `<form onSubmit>` con `noValidate` y botón `type="submit"`, como Usuarios; la confirmación de baja/reactivación no tiene campos y sigue con clic en «Confirmar». Pruebas: `Clientes.test.tsx::el alta guarda al enviar el formulario…` y `::renombrar y la alta combinada también se envían con el formulario`; en el e2e el alta se guarda con Enter dentro del campo.
5. **403 por doble factor.** `useDenegacionAdmin()` (y el retiro de caché ante un 403 de mutación) ignoran el código `doble_factor_requerido`: no marcan denegación de rol ni retiran la caché; actúa el manejo común de la sesión (`lib/api/cliente.ts` → pantalla de doble factor). Prueba: `administracion.test.tsx::un 403 doble_factor_requerido no marca denegación de rol ni retira la caché`.
6. **Tipos generados.** `administracion.tsx` ya no define interfaces locales: `ClienteAdmin`, `CuentaAdmin`, `ResumenAdmin`, `ListaClientesAdmin`, `ListaCuentasAdmin`, `AltaClienteUsuario`, los roles y demás son alias de `components["schemas"]` de `tipos.ts` (la entrada combinada es la unión de exactamente un campo sobre `ClienteYUsuarioNuevos`). Lo prueban `pnpm --dir web typecheck` en limpio y el resto de la suite sin cambios de forma.
7. **axe completo.** `axeSinViolaciones` ya no usa `withRules`: corre axe completo también con cada diálogo abierto (alta, renombrar, baja y combinada) y en verde. Dos hallazgos ajenos, no corregidos aquí: **(a)** en el marco, `label-content-name-mismatch` en el botón «Menú de la cuenta» (sus iniciales visibles no están en el nombre accesible; es de sistema-de-diseno, el mismo caso que ya anota `web/e2e/inicio.spec.ts`) — la spec lo excluye por selector y lo demás sí se exige; **(b)** en `Usuarios.tsx`, `landmark-is-unique` (dos `section` con `aria-label="Usuarios"`: la del catálogo y la interna de la tabla) — verificado corriendo axe completo en esa página; la spec no exige axe ahí para no quedar en rojo por lo ajeno y este es el aviso.
8. **Capturas a media transición.** `captura()` espera a que terminen las animaciones en curso (`document.getAnimations()`) antes de disparar, y las 12 capturas se repitieron en la corrida final (opacidad plena, verificada a ojo en 1440 y 390 px).

Resultados de esta vuelta (reales): rojo inicial 8 fallas nuevas → `vitest` de mis 6 archivos **34/34 en verde**; `pnpm --dir web typecheck` **limpio**; `pnpm --dir web lint` **limpio**; `bash scripts/format --check` sobre mis archivos **al día** (el `--check` de todo el repo solo marca un `.rs` ajeno aún sin formatear); `playwright test e2e/administracion.spec.ts` **20/20 en verde** en los 4 anchos, después de que el otro agente entregó su informe de correcciones. El puerto 4173 estaba libre; se esperó sin matar procesos. Sin commit.

## Cierre

Tercera vuelta (`encargo-web-cierre.md`); la parte web ya estaba en el commit `d39922b` y no hice commit nuevo.

1. **Landmarks únicos en Usuarios.** La tabla del catálogo pasó de llamarse «Usuarios» a «Tabla de usuarios» (`web/src/lib/ui/admin/Usuarios.tsx`); la sección exterior conserva «Usuarios». Revisados Clientes y Resumen: Clientes tiene una sola región llamada «Clientes» (la de carga de la ruta y la del componente nunca coexisten) y Resumen solo «Totales de administración» más secciones con encabezado sin nombre repetido; el axe completo de ambas páginas pasa. Prueba: `web/src/lib/ui/admin/Usuarios.test.tsx::la sección y la tabla tienen nombres de región distintos y útiles (sin landmark duplicado)` (roja antes del cambio: las dos regiones se llamaban «Usuarios»).
2. **axe completo también en Usuarios.** La spec exige axe completo (única exclusión: el botón «Menú de la cuenta» del marco, ya anotado) en la pestaña de Usuarios y con cada uno de sus diálogos abierto: alta, editar, asignar clientes y dar de baja; también se agregó en Resumen. El helper espera además a que terminen las transiciones antes de analizar (si no, axe mide colores a mitad de camino y reporta contrastes falsos). Con el landmark corregido ya no queda ningún hallazgo de «Correcciones» §7b.
3. **Estados que faltaban en el navegador.** Tres pruebas nuevas, las tres en verde en los 4 anchos: `web/e2e/administracion.spec.ts::R17 R22: una escritura que responde 503 solo_lectura muestra el mensaje y conserva la captura` (la API responde 503 `solo_lectura` a un alta: el diálogo queda abierto con el mensaje y el texto intacto); `::R22: un conflicto 412 conserva la captura, «Recargar» trae la versión vigente y el guardado prospera` (primer PATCH 412, «Recargar» trae la versión nueva y el segundo guardado lleva su `If-Match`); `::R22: la red cae al guardar; el diálogo se puede cancelar y «Reintentar» reusa la misma clave` (primer POST abortado en la red: se cancela el diálogo y «Reintentar» repite cuerpo y `Idempotency-Key` capturados). Al escribir la del 503 apareció un defecto de la propia API sintética —su `ultimo_refresco` cambiaba en cada respuesta y la app lo tomaba por una copia nueva, desmontando la vista—; quedó constante en el spec, sin tocar la app.
4. **Trazabilidad.** Nuevo `progress/migracion-administracion/trazabilidad-web.md`: una fila por requisito de pantalla (R2–R7, R9–R13, R19–R24; R1, R8 y R14–R18 no tienen superficie de pantalla y así se declara), con archivo y prueba por fila. Verificación mecánica al cierre: **46 citas, 0 faltantes** (cada nombre existe tal cual en su archivo). Ningún requisito de pantalla quedó sin prueba.

Resultados del cierre (reales): `vitest` de mis archivos más `Usuarios.test.tsx` **59/59 en verde** (34 + 25); `pnpm --dir web typecheck` **limpio**; `pnpm --dir web lint` **limpio**; `bash scripts/format --check` sobre los archivos tocados **al día**; `playwright test e2e/administracion.spec.ts` **32/32 en verde** (8 pruebas × 4 anchos; la primera corrida completa dio 30/32 por dos flakes de timing a 1440 px —contraste medido a media transición, ya estabilizado en el helper, y una carga inicial lenta no reproducida— y las capturas se repitieron en la corrida final). Puerto 4173 libre al arrancar, sin matar procesos. Solo se tocaron `Usuarios.tsx`/`Usuarios.test.tsx` en lo que pide el punto 1; el resto de lo ajeno quedó intacto.

# Encargo: web de Usuarios (14)

Worktree: `.claude/worktrees/administracion-14`. Lee antes `encargo-comun.md` y `contrato.md` (misma carpeta).
Requisitos: la parte de usuarios de R3, R7, R9, R11, R12 y R19–R24.

1. `web/src/lib/dominio/administracion.ts`: textos puros de rol, estado de acceso («Activo», «Inactivo», «Pendiente de vinculación», «Pendiente de rol» con su motivo legible) y validación de nombre (1–150) y correo (hasta 190).
2. `web/src/lib/ui/admin/Usuarios.tsx`: catálogo en `Tabla` (filas apiladas en móvil), alta, edición de nombre y rol, asignación de clientes con `Casilla`, baja y reactivación. `Dialogo` para formularios y confirmaciones con «Cancelar» y «Confirmar», que nombran a la persona afectada y su efecto en el acceso. El foco vuelve al botón que abrió.
3. Cuentas `admin` y la cuenta propia: solo se edita el nombre; lo demás dice que lo hace el operador.
4. El correo se captura solo en el alta. Nunca hay campos de contraseña.
5. `web/src/routes/_monitoreo/admin/usuarios.tsx`: ruta delgada.

Arranca ya con componentes que reciben datos y callbacks por props, con tipos locales iguales al contrato. Cuando `web/src/lib/api/tipos.ts` tenga las rutas `/api/v2/admin/*` (las genera la API), cámbialos por `components["schemas"]`.
Las mutaciones usan el hook de `web/src/lib/api/administracion.tsx`, que hace `tracker-oc2`: `useOperacionAdmin(api)` → `{ crear, editar, reemplazar, guardando, deshabilitado, aviso }`. Si todavía no existe, avanza con callbacks y conéctalo al final.

Verifica con `pnpm --dir web exec vitest run <tus archivos>`, `pnpm --dir web typecheck` y `pnpm --dir web lint`. No corras Playwright: lo hace `tracker-oc2`.
Informe: `progress/migracion-administracion/informe-web-usuarios.md`.

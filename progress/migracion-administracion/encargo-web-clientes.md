# Encargo: web de Resumen y Clientes, guarda y navegación (14)

Worktree: `.claude/worktrees/administracion-14`. Lee antes `encargo-comun.md` y `contrato.md` (misma carpeta).
Requisitos: la parte de clientes y resumen de R2, R4, R5, R6, R10, R13 y R19–R24.

1. **Primero**, porque `tracker-oc` lo espera: `web/src/lib/api/administracion.tsx` con `useOperacionAdmin(api)` → `{ crear, editar, reemplazar, guardando, deshabilitado, aviso }`.
   - `crear(ruta, cuerpo, exito)` es POST con `Idempotency-Key`; `editar(ruta, version, cuerpo, exito)` es PATCH y `reemplazar(ruta, version, cuerpo, exito)` es PUT, los dos con `If-Match`. Resuelven `true` solo con éxito confirmado.
   - 412 muestra «Esta ficha cambió. Vuelve a cargarla antes de guardar», conserva la captura y ofrece recargar. 409 muestra el mensaje de la API y permite corregir. Red caída o 5xx: «Reintentar» repite el mismo envío con la misma clave. Bloquea el envío doble.
   - Lee la fase con `useFase()`. Invalida `["admin", …]` y anuncia con `useConfirmacion`. Parte de `web/src/lib/api/operacion.tsx`, sin modificarlo.
2. `web/src/lib/navegacion.ts`: destino «Administración» solo en `DESTINOS_DE_ADMIN`.
3. `web/src/routes/_monitoreo/admin.tsx`: guarda de `admin` con «Tu rol no tiene permiso para esta sección» y acción para volver al inicio del rol, sin montar consultas. Si la API responde 403, retira las consultas `["admin", …]` de la caché y luego muestra el aviso. Pestañas Resumen, Usuarios y Clientes.
4. `admin/index.tsx` (resumen y recientes) y `admin/clientes.tsx` (catálogo, alta, renombrar, baja y reactivación con confirmación, y alta combinada de cliente más usuario, con cliente existente por id o nuevo).
5. Carga «Cargando administración…» con región ocupada, vacíos de R21, aviso de solo lectura y errores con «Reintentar».
6. `web/e2e/administracion.spec.ts` con `api-sintetica.ts`: las tres rutas a 1440, 1024, 768 y 390 px, teclado y retorno de foco, axe AA, 44 × 44 px, sin desborde horizontal y capturas en `progress/migracion-administracion/`. El puerto 4173 se comparte con otro worktree: si está ocupado, espera; no mates el proceso.

Arranca con tipos locales iguales al contrato y cámbialos por `components["schemas"]` cuando `tipos.ts` tenga `/api/v2/admin/*`.
Verifica con vitest de tus archivos, `pnpm --dir web typecheck`, `pnpm --dir web lint` y tu spec de Playwright.
Informe: `progress/migracion-administracion/informe-web-clientes.md`.

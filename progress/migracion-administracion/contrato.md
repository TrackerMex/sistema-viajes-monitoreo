# Contrato y reparto — Administración (14)

> Decisión técnica del leader del 2026-12-16 para que API, operador y web trabajen a la vez.
> Manda la [spec](../../specs/migracion-administracion/requirements.md) y su
> [diseño](../../specs/migracion-administracion/design.md). Si algo choca, dilo en tu informe y sigue con la spec.

## Esquemas (nombres en OpenAPI)

Nombres de campo exactos. Fechas RFC 3339, booleanos reales, `version` de 64 hexadecimales opacos.

```
ClienteAdmin   { id, nombre, slug, activo, created_at, unidades_activas, usuarios_asignados, version }
ClienteAsignado{ id, nombre, activo }
CuentaAdmin    { id, nombre, correo, activo, created_at,
                 rol: admin|monitorista|cliente_editor|cliente_lector|null,
                 origen: decision|automatico|null,
                 motivo: admin_legacy|editor_legacy|lector_sin_clientes|rol_legacy_cambio|null,
                 vinculado, clientes: ClienteAsignado[], version }
ListaClientesAdmin { clientes: ClienteAdmin[], escritura_nativa }
ListaCuentasAdmin  { usuarios: CuentaAdmin[], escritura_nativa }
ResumenAdmin   { clientes_activos, usuarios_activos, unidades_activas, despachos_hoy,
                 clientes_recientes: { id, nombre, activo, created_at }[],
                 usuarios_recientes: { id, nombre, correo, rol|null, activo, created_at }[],
                 escritura_nativa }
AltaClienteUsuario { cliente_id, usuario_id }
```

## Rutas (`/api/v2/admin`)

| Método y ruta | Cuerpo | Cabecera | Éxito |
|---|---|---|---|
| `GET /resumen`, `GET /clientes`, `GET /usuarios` | — | — | 200 `ResumenAdmin`, `ListaClientesAdmin`, `ListaCuentasAdmin` |
| `POST /clientes` | `{nombre}` | `Idempotency-Key` | 201 `ClienteAdmin` |
| `PATCH /clientes/{id}` | exactamente uno: `{nombre}` o `{activo}` | `If-Match` | 200 `ClienteAdmin` |
| `POST /usuarios` | `{nombre, correo, rol, cliente_ids}` (`[]` para `monitorista`) | `Idempotency-Key` | 201 `CuentaAdmin` |
| `PATCH /usuarios/{id}` | `{nombre?, rol?}` (al menos uno) o solo `{activo}` | `If-Match` | 200 `CuentaAdmin` |
| `PUT /usuarios/{id}/clientes` | `{cliente_ids}` conjunto completo | `If-Match` | 200 `CuentaAdmin` |
| `POST /cliente-usuario` | exactamente uno de `cliente_id` o `cliente_nombre`, más `nombre, correo, rol` (rol cliente) | `Idempotency-Key` | 201 `AltaClienteUsuario` |

La clave es obligatoria en las tres altas (400 si falta). `If-Match` lleva la versión entre comillas dobles.

## Errores nuevos (`AppError`, los crea la API)

| Estado | `code` | Cuándo |
|---|---|---|
| 428 | `version_requerida` | falta `If-Match` |
| 412 | `ficha_actualizada` | versión vieja. Mensaje: «Esta ficha cambió. Vuelve a cargarla antes de guardar.» |
| 409 | `cliente_ya_existe` | nombre repetido, en alta o al renombrar |
| 409 | `correo_ya_registrado` | correo existente, aunque la ficha esté inactiva |
| 409 | `cliente_inactivo` | se añade un cliente inactivo |
| 409 | `sin_cliente_activo` | un rol cliente activo se quedaría sin cliente activo |
| 409 | `reservado_al_operador` | cambio de acceso de un `admin`, conceder `admin` o la cuenta propia |
| 409 | `ultimo_admin` | quitaría el último `admin` efectivo, activo y vinculado |

Los demás ya existen: 400 `datos_invalidos`, 401, 403, 404, 405, 413, 503 `solo_lectura`.

## Acciones en `bitacora_eventos`

`cliente_creado`, `cliente_renombrado`, `cliente_desactivado`, `cliente_reactivado`, `usuario_creado`,
`usuario_renombrado`, `rol_cambiado`, `clientes_asignados`, `usuario_desactivado`, `usuario_reactivado`,
`usuario_vinculado`, `correo_cambiado`. Entidades: `cliente` y `usuario`. Sin correo en `antes` ni `despues`.

## Dueño de cada archivo

| Quién | Archivos |
|---|---|
| **API** (Claude) | `db/migrations/0012_administracion.sql`, `api/src/{error.rs,domain/,db/,casos/administracion/,routes/}`, `api/src/importador/`, `api/tests/administracion_*.rs`, `web/src/lib/api/{openapi.json,tipos.ts}`, `docs/api-v2.md`, `docs/security.md` |
| **Operador** (Claude) | `api/src/cli/`, `api/src/clerk/`, `api/src/casos/{clerk,accesos}/`, `api/src/main.rs`, `api/tests/{clerk_operador,accesos_cli,clerk_cli}.rs`, fotografías PHP de las tres escrituras, `docs/despliegue.md` |
| **Web usuarios** (`tracker-oc`) | `web/src/lib/ui/admin/Usuarios*`, `web/src/lib/dominio/administracion*`, `web/src/routes/_monitoreo/admin/usuarios.tsx` y sus pruebas |
| **Web clientes** (`tracker-oc2`) | `web/src/lib/ui/admin/{Clientes,Resumen,Permiso}*`, `web/src/lib/api/administracion*`, `web/src/lib/navegacion.ts`, `web/src/routes/_monitoreo/admin.tsx` y `admin/{index,clientes}.tsx`, `web/e2e/administracion.spec.ts` |

Nadie edita un archivo ajeno: si lo necesita, lo escribe en su informe.

# SQL compartido de `0012_administracion.sql` (API → operador)

Estable. Si cambia algo de aquí, se avisa en este archivo.

## Para el operador

Corren con el rol de la conexión (el dueño de las tablas), sin `SET ROLE`. Ningún rol de la API tiene
`EXECUTE` sobre las dos últimas.

| SQL | Para qué | Envoltura en Rust (`api/src/db/operador.rs`) |
|---|---|---|
| `tracker_bloquear_administracion() → void` | Bloqueo administrativo único, `pg_advisory_xact_lock(0x7472_6163_6b61_646d)` («trackadm»). Dura hasta el `COMMIT` | `bloquear_administracion(&mut conn)` |
| `tracker_es_ultimo_admin(p_usuario_id bigint) → boolean` | Si es el único admin efectivo, activo, vinculado y sin baneo registrado. Sin ningún admin con acceso (arranque) da `false` | `es_ultimo_admin(&mut conn, id)` |
| `tracker_evento_operador(p_operacion uuid, p_operador text, p_accion text, p_entidad text, p_entidad_id bigint, p_antes jsonb, p_despues jsonb, p_motivo text DEFAULT NULL) → bigint` | Evento en `bitacora_eventos` con `actor_id` nulo y `actor_nombre = 'Operador: ' \|\| p_operador`. Falla (23514) con el operador vacío | `registrar_evento(&mut conn, &EventoDeOperador { … })` (entidad `usuario`) |

Orden dentro de cada transacción, siempre en `READ COMMITTED` (la de siempre):

1. Lado compartido del bloqueo de fase: lo lleva la conexión propia del comando durante todo el comando (design §5).
2. `tracker_bloquear_administracion()`, **antes** de leer lo que se va a cambiar.
3. Leer y comprobar. Si el cambio quita el rol, el estado o el vínculo de alguien: `tracker_es_ultimo_admin(id)`
   antes de escribir, y si da `true` se rechaza.
4. Escribir y, en la misma transacción, `tracker_evento_operador(…)`. Sin cambio no hay evento.

No se retiene el bloqueo mientras responde Clerk: se toma otra vez y se vuelve a leer al volver.

## Columna de origen

`usuarios.origen text NOT NULL DEFAULT 'legacy'`, con `CHECK (origen IN ('legacy', 'nativo'))`. Una alta nativa
tiene `origen = 'nativo'`, `password_hash` nulo, `role = 'editor'` y su decisión en `decisiones_rol`. Solo una
nativa puede tener `password_hash` nulo (`ck_usuarios_password_hash`).

- «Ficha nativa pendiente de vincular»: `origen = 'nativo' AND activo` y sin fila en `vinculos_clerk`.
- `db::vinculos::para_sincronizar` y `db::vinculos::uno` (los comandos heredados `importar` y `sincronizar`)
  solo ven fichas `legacy`: una nativa no se importa con contraseña ni se banea por no tener hash.

## Acciones de la bitácora

`ck_bitacora_eventos_administracion` cierra el catálogo para las entidades `cliente` y `usuario`: las doce acciones
del contrato y ninguna más, también para el operador. `antes` y `despues` no admiten las claves `correo`, `email`,
`password`, `password_hash`, `huella_clave`, `token`, `url` ni `enlace`. `clerk_user_id` sí se admite.

Los leen `admin` y `monitorista`, con la política `lectura_monitoreo` de la 0007 sin cambios. Ningún rol cliente los ve.

Un cambio de rol o de estado hecho por el operador usa las mismas acciones que la web (`rol_cambiado`,
`usuario_desactivado`, `usuario_reactivado`). Formas que escribe la web, para que el operador use las mismas:

| Acción | `antes` | `despues` |
|---|---|---|
| `rol_cambiado` | `{"rol": "monitorista", "origen": "decision"}` (nulos si estaba pendiente) | `{"rol": "cliente_editor", "origen": "decision"}` |
| `usuario_desactivado`, `usuario_reactivado` | `{"activo": true}` | `{"activo": false}` |
| `clientes_asignados` | `{"clientes": [1]}` | `{"clientes": [1, 2]}` |

## Consultas propias del operador

`api/src/db/operador.rs` ya está en `db/mod.rs`. Desde aquí es del implementer de operador: agregue ahí sus
consultas de invitación, vínculo, correo y baneo sin tocar los demás archivos de `db/`.

## Solo de la web

`tracker_admin_*`: `SECURITY DEFINER` de `tracker_administracion`, con el actor de `tracker.usuario_id`. No sirven
sin una transacción de usuario `admin`: el operador no las llama.

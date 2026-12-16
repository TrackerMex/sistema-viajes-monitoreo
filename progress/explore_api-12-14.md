# explore: migracion-notificaciones (12) y migracion-administracion (14)

Fecha: 2026-12-16

## 1. Migraciones

- **`main` actual:** `0001_base.sql`, `0002_importador.sql`, `0003_esquema_produccion.sql`, `0004_auth_roles.sql`.
- **Feature 5 (`feat/migracion-lectura-viajes`):** ya creó **`db/migrations/0005_lectura_viajes.sql`** (commit `3c11c5e`).
- **Feature 12 (`specs/migracion-notificaciones/design.md` §5):** planeaba `0005_notificaciones_lecturas_rls.sql` (**choca con la 5**).
- **Feature 14 (`specs/migracion-administracion/design.md`):** indica «migración numerada posterior a autenticación» (sin número fijo).

**Numeración propuesta (si se implementan en orden 12 → 14 tras cerrar la 5):**
- `0005_lectura_viajes.sql` (5, ya en su rama)
- `0006_notificaciones_lecturas_rls.sql` (12, incluyendo la migración de la capacidad de escritura nativa)
- `0007_administracion.sql` (14, reutilizando la capacidad de escritura nativa de `0006`)

*(Si la 14 fuera antes que la 12, intercambian `0006` y `0007` y la que vaya en `0006` crea la capacidad de escritura nativa).*

## 2. Archivos compartidos (`5`, `12` y `14`)

| Archivo | Qué cambió la 5 (`feat/migracion-lectura-viajes`) | Qué necesita la 12 | Qué necesita la 14 | Conflicto / atención al unir |
|---|---|---|---|---|
| `api/src/error.rs` | Quitó `Copy` (`Cow<'static, str>`); agregó `NoEncontrado` (404) e `Invalido { parametro, regla }` (400 `datos_invalidos`) | `Invalido` (400 `invalido` en su spec) y `SoloLectura` (503 `solo_lectura`) | `SoloLectura` (503), además de 409/412 `ficha_actualizada`/428 | **Choque de código en `Invalido`:** la 5 usa `"datos_invalidos"` y la 12 R5/R6 pide `"invalido"`. Conviene alinear a `"datos_invalidos"` o agregar variante separada |
| `api/src/db/sesion.rs` | Agregó `ZONA_HORARIA` (`America/Mexico_City`) y `transaccion_de_lectura` (`REPEATABLE READ READ ONLY` + `TimeZone`) | La usa para `GET /api/v2/notificaciones/planificaciones` y `America/Mexico_City`; `transaccion_de_usuario` para `POST` | La usa para `GET /api/v2/admin/*` y fecha CDMX; `transaccion_de_usuario` para mutaciones | Sin conflicto si 12 y 14 parten de 5 ya mergeada |
| `api/src/routes/mod.rs` | Agregó `AppState.reloj`, sub-router `lectura` con `respuestas::sin_cache` y 9 módulos | Agrega `pub mod notificaciones;` y 4 rutas | Agrega `pub mod administracion;` y 9 rutas bajo `/api/v2/admin` | Conflicto menor de merge en `Router` y `pub mod` si corren en paralelo; orden de implementación secuencial lo evita |
| `api/src/routes/openapi.rs` | Crea `ApiDoc` con utoipa y `GET /api/v2/openapi.json` | Registra rutas/DTOs de notificaciones | Registra rutas/DTOs de admin y regenera `web/src/lib/api/{openapi.json,tipos.ts}` | Ambas tocan `ApiDoc` y `openapi.json`/`tipos.ts` |
| `api/src/main.rs` | Agregó subcomando `openapi` y `reloj` en `AppState` | Arranca tarea periódica en Tokio (cada 30 s) | Agrega subcomandos de operador en `tracker-api clerk` (`invitar`, `vincular`, `reconciliar`) | Conflicto menor si van en paralelo |
| `api/tests/comun/` | Agregó `comun/lectura.rs` y actualizó `comun/clerk.rs` (con `reloj`) | Usa `comun/clerk.rs` para tokens/usuarios | Usa `comun/clerk.rs` y pruebas de permisos `auth_rls.rs` | La 14 modifica permisos de `tracker_app` que prueban los tests de `auth_rls.rs` |

## 3. Capacidad de escritura nativa (12 vs. 14 y `progress/revision-cruzada-api.md`)

- `progress/revision-cruzada-api.md` **no existe** todavía en el repositorio.
- Comparando `specs/migracion-notificaciones/design.md` (§1) y `specs/migracion-administracion/design.md` (§5) contra `docs/stack.md` §6.2 («Fase de escritura»):
  - **Son exactamente la misma pieza:** una capacidad booleana guardada en PostgreSQL, instalada apagada, que solo el rol de despliegue enciende en `migracion-corte`.
  - Con ella apagada, cualquier ruta que escribe (y los comandos nativos de operador de la 14) responde **503 `solo_lectura`** (`AppError::SoloLectura`), evaluando primero la sesión y la guarda de rol (`UsuarioMonitoreo` en 12, `UsuarioAdmin` en 14).
  - **Quién la crea:** ambas specs dicen que «la introduce la primera que se implemente y la segunda la reutiliza». Como la 12 es menor (`S`) y no depende de `bitacora_eventos` (de la 13), **la 12 debería crearla primero** en `0006` y la 14 reutilizarla en `0007`.
  - **Inconsistencia menor en la 12:** `migracion-notificaciones/design.md` §2 (L33) menciona `!config.solo_lectura` al lanzar la tarea de Tokio, lo cual contradice §1 y `docs/stack.md` §6.2 (que prohíbe controlarlo por variable de entorno). Debe consultar la capacidad de escritura nativa en PostgreSQL en cada pasada (o al menos no depender de una env var).

## 4. Lo que la 12 y la 14 necesitan de la 5 (estado en `feat/migracion-lectura-viajes`)

- **Ya está en la rama de la 5:**
  - `AppError::Invalido` (`api/src/error.rs`)
  - `transaccion_de_lectura` y `ZONA_HORARIA` (`api/src/db/sesion.rs`)
  - `AppState.reloj` (`api/src/routes/mod.rs`, `api/src/main.rs`)
  - `respuestas::sin_cache` (`api/src/routes/respuestas.rs`)
  - `ApiDoc` y `tracker-api openapi` (`api/src/routes/openapi.rs`, `api/src/main.rs`)
- **Falta todavía en la rama de la 5:**
  - `web/src/lib/api/{openapi.json,tipos.ts,cliente.ts}` (todavía no existe `web/src/lib/api/` en `.claude/worktrees/agent-a4af3c2366888aa7a`). La 12 y la 14 necesitan que la 5 cierre y fusione esto a `main`.

## 5. Riesgos para los implementers (con propuesta)

1. **Dependencia de la 14 con `bitacora_eventos` (feature 13):** `migracion-administracion/design.md` indica reutilizar `bitacora_eventos` de `migracion-escritura-monitoreo` (13). Si la 14 se implementa antes que la 13, esa tabla no existirá. **Propuesta:** implementar en orden `12 → 13 → 14`, o acordar que la 14 cree `bitacora_eventos` si va antes que la 13.
2. **Código de error `invalido` vs `datos_invalidos` en la 12:** `migracion-notificaciones` R5/R6 pide `400 invalido`, pero la 5 ya fijó `AppError::Invalido` con `"datos_invalidos"` en `docs/conventions.md`. **Propuesta:** confirmar con el leader antes de implementar la 12 si sus pruebas usan `"datos_invalidos"` (para no duplicar variantes 400).
3. **Bucle de Tokio en la 12 con `solo_lectura`:** si la 12 leyera una env var en lugar de la base, un cambio de fase en caliente en staging/corte requeriría reiniciar o podría divergir del importador. **Propuesta:** consultar la capacidad en PostgreSQL al inicio de cada iteración de 30 s en `detectar_planificaciones`.
4. **Conflictos si 12 y 14 se implementan en paralelo:** ambas tocan `0006`, `error.rs`, `routes/mod.rs`, `main.rs`, `openapi.rs` y la capacidad de escritura nativa. **Propuesta:** no correr 12 y 14 en paralelo; hacer primero la 12 y luego 13/14 sobre `main` actualizado.

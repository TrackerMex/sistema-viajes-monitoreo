# Revisión cruzada del reparto — motor-reglas (18)

Solo lectura de las ramas y de `main` en `.claude/worktrees/specs-16-23`. No se editó el reparto ni el código.

## 1. R-ids o frases de R-ids omitidos o distintos de la spec

1. **`reparto.md:7-8` y `encargo-3.md` — Mitad web y rutas de `R8` omitidas en la tabla:**
   - **Spec (`specs/motor-reglas/requirements.md:116-119`):** «WHILE la capacidad de escritura nativa está apagada THE SYSTEM SHALL no correr el job. `GET /api/v2/alertas`, `GET /api/v2/acciones` y el resumen responden 200 con listas vacías; la web mantiene el aviso de que las acciones propuestas llegan con el motor.»
   - **Hallazgo:** `reparto.md:7` asigna `R8 (job)` a la parte 1, pero omite `R8 (rutas)` en la parte 2 (aunque `encargo-2.md:34` lo menciona dentro de `R3/R25`) y omite en la parte 3 la frase «la web mantiene el aviso de que las acciones propuestas llegan con el motor» cuando `useFase()` reporta convivencia.
   - **Reemplazo en `reparto.md:8-9`:** añadir `R8 (rutas)` en la parte 2 y `R8 (aviso en convivencia)` en la parte 3 (con la prueba de `PanelReglas` cuando `solo_lectura = true`).

2. **`encargo-2.md:42` — Decisión #3 del leader sobre `R17` (cierre en cada latido de 15 s) no está en la prueba de R17:**
   - **Spec (`requirements.md:202`) + Decisión del leader (`progress/motor-reglas/dudas.md:24`):** «el flujo se cierra de verdad. La parte 2 revalida la sesión y el rol en cada latido de 15 s y cierra si la persona dejó de ser de monitoreo o su cuenta se desactivó. La prueba baja el rol con el flujo abierto y comprueba que se cierra en el siguiente latido.»
   - **Hallazgo:** `encargo-2.md:42` describe R17 probando `401`/`403`/latido/reconexion, pero omite exigir el cierre del flujo abierto en el siguiente latido de 15 s al revocar rol o desactivar cuenta.
   - **Reemplazo en `encargo-2.md:42`:** añadir al final de R17: «; si se baja el rol o desactiva la cuenta con el flujo abierto, se revalida en el latido de 15 s y se cierra la conexión (`dudas.md` decisión 3). Si se rompe: un usuario dado de baja sigue recibiendo eventos en la conexión abierta».

## 2. Archivos en dos partes o archivos necesarios ausentes

1. **Faltan `web/src/routes/_monitoreo/admin.tsx` y `web/src/routeTree.gen.ts` en la parte 4 (`reparto.md:10`):**
   - **Spec (`requirements.md:236-238`):** «WHEN un `admin` abre Administración THE SYSTEM SHALL mostrar la sección «Reglas» (ruta `_monitoreo/admin/reglas.tsx`, sobre el layout y las guardas de `migracion-administracion`)».
   - **Hallazgo:** en `feat/migracion-administracion:web/src/routes/_monitoreo/admin.tsx:19-23`, `PESTANAS` solo contiene `Resumen`, `Usuarios` y `Clientes`. Sin añadir la pestaña `{ texto: "Reglas", a: "/admin/reglas" }` en `admin.tsx` y regenerar `routeTree.gen.ts`, la ruta queda huérfana y no aparece en Administración.
   - **Reemplazo en `reparto.md:10`:** añadir `web/src/routes/_monitoreo/admin.tsx` (pestaña «Reglas» en `PESTANAS`) y `web/src/routeTree.gen.ts` a los archivos de la parte 4.

2. **Falta `api/src/casos/reglas/mod.rs` en el traspaso de parte 1 a parte 2 (`reparto.md:7-8`):**
   - **Hallazgo:** la parte 1 es dueña de `api/src/casos/reglas/mod.rs`, y la parte 2 añade 7 archivos nuevos en `api/src/casos/reglas/` (`listar_acciones`, `listar_alertas`, `resumen_alertas`, `aprobar_accion`, `editar_accion`, `descartar_accion`, `actualizar_regla`).
   - **Reemplazo en `reparto.md:7-8`:** especificar que la parte 1 deja declarados los `pub mod` (o que la parte 2 actualiza `api/src/casos/reglas/mod.rs` tras el commit de la parte 1, igual que los provisionales de `routes/`).

3. **Faltan `docs/architecture.md` y `docs/conventions.md` (`requirements.md:302-311`):**
   - **Spec (`requirements.md:302-311`):** lista entregables explícitos en `docs/conventions.md` (hook SSE en `web/src/lib/tiempo-real/`) y `docs/architecture.md` (`domain/reglas/`, `routes/`, `crate::db::alertas`, job en `main.rs`, canal SSE en `AppState`).
   - **Reemplazo en `reparto.md:7`:** incluir `docs/architecture.md` y `docs/conventions.md` en la parte 1 (o en la parte 4 junto con `progress/impl_motor-reglas.md`).

## 3. Rutas, funciones, tablas, columnas o pruebas citadas

Todas las rutas, líneas y símbolos verificados en `main` y en las ramas `feat/migracion-administracion`, `feat/migracion-notificaciones` y `feat/migracion-portal-cliente` existen donde se citan (`api/src/db/fase.rs:12,58`, `api/src/db/eventos.rs:51`, `api/tests/comun/clerk.rs:279,289,298`, `api/tests/salud.rs:35`, `api/src/routes/mod.rs:36`, `api/src/main.rs:268,273`, `api/Cargo.toml:58`, `api/src/routes/escritura.rs:12`, `api/src/routes/auth.rs:89,93`, `api/src/db/incidencias.rs:142`, `api/src/error.rs:124`, `api/src/domain/viajes.rs:179`, `api/src/routes/viajes.rs:472`, `web/src/lib/ui/FilaKpis.tsx:7`, `feat/migracion-notificaciones:web/src/lib/api/notificaciones.ts:14,170`, `feat/migracion-notificaciones:api/src/main.rs:273-283`, `feat/migracion-administracion:api/src/casos/monitoreo.rs:62-70,264`, `feat/migracion-portal-cliente:api/src/error.rs:220` y `web/src/lib/api/portal.tsx:58`), salvo el detalle ya anotado en `dudas.md` §4 (`Interruptor` vive en el reparto de la 19, aún no en su tip).

## 4. Pruebas propuestas que seguirían en verde con el requisito roto

- **`R17` (`encargo-2.md:42`):** sin probar la revocación de rol / baja de cuenta **con el flujo SSE ya abierto** esperando el siguiente latido de 15 s, una implementación que solo revalide al conectar seguiría en verde con R17 (decisión #3 del leader) roto. El reemplazo en §1.2 lo cierra.
- **`R8` (`encargo-3.md`):** sin una prueba en `PanelReglas.test.tsx` con `solo_lectura = true`, desaparecer el aviso provisional de convivencia dejaría la suite web en verde. El reemplazo en §1.1 lo cierra.

## 5. Exposición de datos de cliente, teléfonos o permisos

- Sin exposiciones nuevas si se aplican los encargos junto con el cierre de `R17` (§1.2): `citas_empalmadas` separa por viaje/cliente (`encargo-2.md:24`), `en_riesgo` no se proyecta al portal cliente (`encargo-3.md:18`), el SSE solo emite `tipo` + `ids` sin token en URL (`encargo-2.md:25,42`), y `tracker_servicio` no recibe `UPDATE` directo de negocio ni `tracker_app` escribe alertas/acciones (`encargo-1.md:36`).

## Aplicado

- **§1.1 (R8 en rutas y web):** aplicado — `reparto.md` suma `R8 (rutas)` a la parte 2 y `R8 (aviso en convivencia)` a la 3; `encargo-2.md` lo nombra en su bullet R3/R25/R8 (GETs en 200 con listas vacías) y `encargo-3.md` suma el bullet R8 (web) con la prueba de `PanelReglas` en `solo_lectura` mostrando el aviso «Las acciones propuestas llegan con el motor de reglas.» que hoy trae `PanelOperativo.tsx:37`.
- **§1.2 y §4/R17 (cierre en el latido):** aplicado — `encargo-2.md` exige revalidar sesión y rol en cada latido de 15 s y cerrar el flujo si la persona dejó de ser de monitoreo o su cuenta se desactivó (decisión 3 de `dudas.md`), con la prueba de baja de rol con el flujo abierto en su bullet R17 y la trampa correspondiente.
- **§2.1 (pestaña y árbol de rutas):** aplicado — la parte 4 suma `web/src/routes/_monitoreo/admin.tsx` (pestaña «Reglas» en `PESTANAS`, verificado en la rama 14: hoy solo Resumen/Usuarios/Clientes) y `web/src/routeTree.gen.ts` en `reparto.md` y en `encargo-4.md`.
- **§2.2 (traspaso de `casos/reglas/mod.rs`):** aplicado — la parte 1 lo crea solo con `evaluar_reglas` y la 2 lo amplía tras ese commit con sus `pub mod`, anotado como excepción secuencial en `reparto.md` junto a los provisionales de `routes/`.
- **§2.3 (docs):** aplicado con reparto — `docs/architecture.md` quedó en la parte 2 (las rutas ya son definitivas ahí: módulos, `crate::db::alertas`, job y canal) y `docs/conventions.md` (hook SSE) en la parte 4, que es quien entrega `useEventos`.
- **§3 (citas):** sin cambio — verificado, todas existen salvo la nota ya conocida de `Interruptor` (`dudas.md` 4).
- **§4/R8 y §5 (pruebas y exposición):** cerrados por §1.1/§1.2; sin hallazgos nuevos de exposición.
- **Decisión 6 del leader (firma de `publicar_aviso_regla`):** aplicada en `encargo-2.md`: recibe la transacción activa, el viaje, la clave de la regla, su nombre visible y el mensaje.

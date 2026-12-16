# Revisión cruzada del reparto — mapa-en-vivo (20)

Revisor: lectura de la spec completa (`requirements.md`, `design.md`, `tasks.md`), `reparto.md`, `encargo-comun.md`, `encargo-1.md` … `encargo-4.md` y `dudas.md` (con sus decisiones del leader), contra `main` y los tips de `feat/migracion-notificaciones`, `feat/migracion-administracion`, `feat/migracion-portal-cliente`, `feat/enlace-publico-seguimiento` y `feat/pantalla-bitacora` (`git show`/`git ls-tree`, sin cambiar de rama). Solo se escribió este archivo.

## Hallazgos

### H1. Alta — El SSE de R7 está planteado con `EventSource`, que no puede autenticar, y la 18 no emite evento de mapa

- Dónde: `encargo-4.md:7` («verifica con prueba unitaria de `EventSource` falso») y `:11` («suscribe al canal SSE de `motor-reglas` (18)… (`EventSource` / `text/event-stream`)»); la prueba propuesta en `:22` (`r7_invalida_por_sse_y_respaldo_30s`) pasaría contra ese doble falso aunque la integración real fuera imposible.
- Spec: R7 (`requirements.md:55`) dice que el sondeo de 30 s es la base y que «el canal SSE de `motor-reglas` (18) lo acelera cuando esté disponible». El canal de la 18 exige sesión solo en cabecera `Authorization: Bearer` y responde 400 a credenciales en la URL (18, R17; su design usa `fetch` con streaming porque `EventSource` no admite cabeceras). `EventSource` no puede enviar `Authorization`: contra el endpoint real siempre daría 401.
- Además, los tipos de evento de la 18 son `alerta`, `accion`, `planificacion` y `ping` (18, R17): ninguno anuncia una posición nueva, así que tampoco hay evento que invalide las queries de mapa.
- Texto de reemplazo para `encargo-4.md:7,11`:

  > **Solo la aceleración por SSE de R7** depende de la 18: se conecta a su hook `useEventos` (`web/src/lib/tiempo-real/`, con `fetch` y Bearer, nunca `EventSource`) invalidando las queries de mapa cuando llegue un evento que la 18 defina para posiciones; si la 18 no emite ese tipo de evento, la aceleración queda solo con el sondeo de 30 s de `mapa.ts` y se anota en tu informe. No inventes un endpoint ni un tipo de evento nuevo en la 20.

### H2. Media-alta — La parte 1 no puede compilar: faltan tres archivos de registro en su lista

- Dónde: `reparto.md:7` (archivos de la parte 1) no incluye `api/src/lib.rs`, `api/src/casos/mod.rs` ni `api/src/main.rs`; `api/src/casos/mod.rs` está solo en la parte 2 (`reparto.md:8`).
- Spec: el design (`design.md:20-21`) crea el módulo nuevo `api/src/gps/` (hay que declararlo en `api/src/lib.rs`, que hoy declara los módulos raíz) y los casos `api/src/casos/gps/` (hay que declararlos en `casos/mod.rs`); la tarea periódica de purga/receptor se arranca en `main.rs`, como el detector de la 12 (`feat/migracion-notificaciones:api/src/main.rs:273-279`). Sin esos tres registros, las pruebas de la parte 1 no compilan hasta que la parte 2 toca `casos/mod.rs`, y el encargo 1 no pide arrancar ninguna tarea.
- Texto de reemplazo, para añadir a la fila de la parte 1 en `reparto.md:7`: «`api/src/lib.rs` (declara `pub mod gps;`), `api/src/casos/mod.rs` (declara `pub mod gps;`; la parte 2 agrega su `pub mod mapa;` encima del mismo archivo después del commit de la 1) y `api/src/main.rs` (spawn de la purga y de la consulta periódica si el receptor la necesita)».

### H3. Media — La prueba de R3 no detecta una purga que bloquea las lecturas

- Dónde: `encargo-1.md:19` nombra la prueba `r3_purga_noventa_dias_sin_bloquear_y_en_convivencia`, pero los casos que enumera son borrar las viejas y no pararse en convivencia.
- Spec: R3 (`requirements.md:41`) exige «eliminar únicamente las posiciones anteriores a 90 días **sin bloquear las lecturas en vivo**». Una implementación con un solo `DELETE` masivo bajo lock pasaría esa prueba tal como está descrita.
- Texto de reemplazo para `encargo-1.md:19`:

  > - **R3** (`api/tests/mapa_en_vivo_datos.rs::r3_purga_noventa_dias_sin_bloquear_y_en_convivencia`): falla si borra posiciones `<= 90` días, si se detiene con la capacidad nativa apagada, o si una lectura de última posición no responde mientras la purga está en curso (pruébalo con la purga corriendo en paralelo o con su transacción abierta a la vez que la lectura).

### H4. Media — La ingesta GPS no dice cómo se autentica el proveedor (riesgo de posiciones falsificadas)

- Dónde: `encargo-1.md:12` pide «receptor HTTP/tarea configurable» sin mecanismo; las pruebas de la línea 18 mencionan «proveedor no autenticado» sin decir contra qué se autentica.
- Spec: R2 (`requirements.md:40`) exige «rechazar reportes inválidos o **de proveedor no autenticado**». Si el receptor queda abierto, cualquiera puede inyectar posiciones de cualquier económico y la feature entera (ETA, trazas, «Detenido») pasa a ser falsificable. Tampoco se pide probar un `economico_o_equipo` desconocido (ninguna unidad lo tiene): debe rechazarse sin insertar.
- Texto de reemplazo para añadir a `encargo-1.md` (tras la línea 12):

  > El receptor HTTP se autentica con un secreto compartido del proveedor (cabecera dedicada, configurado por variable de entorno documentada en `docs/conventions.md` y el archivo de ejemplo, nunca en el repo): sin secreto configurado no acepta reportes. Un reporte cuyo `economico_o_equipo` no corresponde a una unidad conocida se rechaza sin insertar. La prueba de R2 cubre ambos casos además de los rangos.

### H5. Baja — Cita equivocada de los extractores de rol en el encargo 2

- Dónde: `encargo-2.md:21` cita `Usuario`, `UsuarioMonitoreo`, `UsuarioCliente` en `api/src/domain/roles.rs:82-88`. Verificado: `domain/roles.rs:82-88` es el struct `Usuario`; los extractores están en `api/src/routes/auth.rs:89` (`UsuarioMonitoreo`) y siguientes (en `main`).
- Texto de reemplazo para esa línea: «Reusa `UsuarioMonitoreo` y `UsuarioAdmin` (`main:api/src/routes/auth.rs:89,93`) y el struct `Usuario` con sus `clientes` (`main:api/src/domain/roles.rs:82-88`)».

### H6. Baja — «Compartir seguimiento» de la ficha no nombra la pieza de la 19 que lo abre

- Dónde: `encargo-3.md:9` pide el botón «Compartir seguimiento» (de la 19) en `FichaUnidad` sin nombrar el componente: es `DialogoCompartir` de la 19 (su reparto, parte 3), que necesita el viaje (id/folio) para abrirse.
- Spec: R10 (`requirements.md:66`) exige el botón «reusando `enlace-publico-seguimiento` (19)».
- Texto de reemplazo para ese fragmento: «y «Compartir seguimiento» que abre `DialogoCompartir` de la 19 con el viaje de la ficha (si tu base no lo trae, deja el botón deshabilitado con su nombre accesible y anótalo; no implementes un diálogo propio)».

## Puntos comprobados sin hallazgo

1. **Cobertura de R-ids (punto 1):** todos los R1–R13 tienen parte y encargo con su prueba; R7 queda en la 4 con el sondeo base ya entregado por la 3 (`mapa.ts`), R13 se parte por superficie (señalado en `reparto.md:9-10`) y las frases concretas de R2 (convivencia), R4 (umbral único >10/60), R6 (403 cliente) y R12 (`mostrar_mapa`/`mostrar_operador`) están en sus encargos.
2. **Archivos compartidos (punto 2), salvo H2:** registro (`routes/mod.rs`, `openapi.rs`, contrato generado) solo en la 2; `package.json` y `routeTree.gen.ts` solo en la 3; rutas existentes solo en la 4; la 1 no toca rutas. El `0021` de la migración está libre en `main` y en las cinco ramas comprobadas.
3. **Citas que sí existen donde se dice:** `CREATE EXTENSION postgis` en `db/migrations/0001_base.sql:27`; `tracker_es_monitoreo()` en `0004_auth_roles.sql:238`; `usuario_clientes` en `0001_base.sql`; `maplibre-gl` 6.22.0 en `docs/stack.md:114`; `web/public/tracto.webp` ya existe en `main`; el vacío «El mapa de despacho llegará…» en `despacho.tsx:57`; `umbralMinutos = 30` en `web/src/lib/dominio/estados.ts:20-31`; `GET /api/v2/seguimiento` ya existe y no colisiona con `seguimiento-vivo` (`api/src/routes/mod.rs`).
4. **Pruebas que sí muerden (punto 4), salvo H1/H3:** R1 exige índices/única/RLS por rol, R4 exige el factor 1.25, el umbral 10/60 y los nulos sin inventar, R5 exige 401/2FA/404/no-store y el texto de falta de coordenadas, R6 exige el 403 al cliente en GET y PATCH, y R12 exige que `/s/$token` oculte el operador con `mostrar_operador=false`.
5. **Exposición (punto 5), salvo H4:** `ubicaciones` queda solo para monitoreo (R6 en el encargo 2), las posiciones de cliente van filtradas por `Usuario.clientes` + RLS (R5/R1), y el enlace público respeta `mostrar_mapa`/`mostrar_operador` (R12). Nada de lo demás filtra datos de un cliente a otro ni a un rol menor.

## Aplicado

- **H1:** Aplicado en `reparto.md` y `encargo-4.md` según la decisión del leader en `dudas.md` (se sustituye `EventSource` por `useEventos` con `fetch` + Bearer, evento `posicion` con ids de unidad al integrarse con la 18, y sondeo de 30 s como base suficiente para cerrar la 20).
- **H2:** Aplicado en `reparto.md` y `encargo-1.md` (se añaden `api/src/lib.rs`, `api/src/casos/mod.rs` con `pub mod gps;` y `api/src/main.rs` en la parte 1; la parte 2 añade `pub mod mapa;` tras el commit de la parte 1).
- **H3:** Aplicado en `encargo-1.md` (la prueba de `R3` verifica lectura concurrente de última posición mientras la purga corre).
- **H4:** Aplicado en `reparto.md` y `encargo-1.md` según la decisión del leader en `dudas.md` (cabecera con secreto compartido desde variable de entorno documentada en `docs/conventions.md` y `.env.example`, rechazo si falta y rechazo de `economico_o_equipo` desconocido).
- **H5:** Aplicado en `encargo-2.md` (citas corregidas a `UsuarioMonitoreo`, `UsuarioAdmin`, `UsuarioCliente` en `api/src/routes/auth.rs:89,93,97` y struct `Usuario` en `api/src/domain/roles.rs:82-88`).
- **H6:** Aplicado en `encargo-3.md` (`DialogoCompartir` de la 19 en `FichaUnidad`, o botón deshabilitado con nombre accesible si la 19 aún no está en la base).

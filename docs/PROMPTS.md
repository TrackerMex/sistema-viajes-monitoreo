# Prompts para Claude Code, fase por fase

> **Actualizado el 2026-12-11** para el harness SDD, React y PostgreSQL (ver
> `docs/stack.md`). Ya no se pegan en plan mode: cada fase es una feature de
> `feature_list.json`. Pídele al leader «escribe la spec de `<feature>`» y estos
> textos le sirven a `spec_author` como contexto. Tú apruebas la spec y después
> se implementa. Una feature por rama.

---

## Fase 0 · `migracion-preparacion`

```
Lee AGENTS.md §9, docs/stack.md y docs/PLAN.md (sección 4, Fase 0).
Los repos viejos están en legacy/bitacora y legacy/planificador; no los modifiques.

1. Crea api/ (crate Rust con Axum 0.8, Tokio, SQLx 0.9 con Postgres, tracing; toolchain en api/rust-toolchain.toml)
   y web/ (React 19 + Vite, TanStack Router por archivo, TanStack Query, TypeScript estricto, Tailwind 4, oxlint, oxfmt, Vitest; pnpm).
2. Arma db/migrations/0001_base.sql traduciendo a PostgreSQL legacy/bitacora/docker/db/01_schema.sql:
   ENUM → tipo enum, AUTO_INCREMENT → identity, ON UPDATE CURRENT_TIMESTAMP → trigger, TINYINT(1) → boolean,
   DATETIME → timestamptz, JSON → jsonb. Comprueba que cada legacy/bitacora/src/migracion/*.sql ya esté reflejado.
   Agrega la tabla operadores: deduce sus columnas de las consultas en legacy/planificador/src/api/*.php.
3. compose.dev.yml con db (postgis/postgis:18-3.7, aplica db/migrations) y legacy-db (mariadb:11.8.6 con
   legacy/bitacora/docker/db/*.sql).
4. Un endpoint GET /api/v2/salud que haga SELECT 1 a Postgres.
5. Comandos en init.config.sh y CI en .github/workflows/harness.yml (Rust + pnpm), cargo audit y pnpm audit.
6. Mide la línea base de docs/stack.md §6.3 contra los PHP en Docker.
Al final dime qué columnas de operadores dedujiste y de qué archivo salió cada una, y qué tipos traduje distinto de lo obvio.
```

## Fase 0 · `migracion-importador`

```
Lee docs/stack.md §6.2 y docs/conventions.md (Fechas).
Importador MariaDB → Postgres en api/src/importador/, ejecutable como subcomando del binario:
- modo completo y modo incremental (por updated_at); las tablas con borrado físico
  (viaje_incidencias, unidades, despachos, usuario_tabs, informes_guardados, seguimiento_incidencias, migration_map)
  se recargan completas;
- conserva los IDs y ajusta las secuencias; convierte los DATETIME con el desfase fijo -06:00;
- al terminar compara conteos y sumas de verificación por tabla y falla si no cuadran;
- idempotente: correrlo dos veces deja lo mismo.
Pruebas con el seed de legacy-db.
```

## Fase 0 · `migracion-inventario-legacy`

```
Usa subagentes para leer en paralelo cada endpoint PHP de legacy/bitacora/src (excepto migracion/) y legacy/planificador/src/api.
Para cada endpoint o action escribe en docs/api-legacy.md:
- ruta y action, método HTTP
- parámetros de entrada con tipo
- forma del JSON de salida (ejemplo real)
- qué roles lo usan y qué filtro por cliente aplica (o si no aplica ninguno)
- tablas que lee y escribe
Marca con ⚠️ las acciones duplicadas entre los dos repos y las que no filtran por cliente.
Graba las respuestas de los endpoints de lectura sobre el seed en api/tests/fixtures/ (script en scripts/grabar_fixtures.sh).
No cambies código de legacy/.
```

## Fase 1 · `migracion-auth-roles`

```
Lee AGENTS.md §9, docs/PLAN.md (secciones 2 y 7), docs/security.md y docs/api-legacy.md (login y session).
Implementa en api/:
- POST /api/v2/auth/login, POST /api/v2/auth/logout, GET /api/v2/auth/yo.
- Verifica los hashes bcrypt $2y$ existentes; si la contraseña es correcta, guarda el hash argon2id en una columna
  aparte (password_hash_v2) que el importador no toca, hasta migracion-corte.
- Sesión en cookie httpOnly, Secure y SameSite=Strict, con token CSRF para POST/PUT/PATCH/DELETE.
- Límite de intentos por IP y por correo.
- Extractor Usuario { id, rol, clientes: Vec<i64> } y guardas por rol: admin, monitorista, cliente_editor, cliente_lector.
- RLS en las tablas con cliente_id, con la variable de sesión que fija el extractor.
- Migración que cambia el rol a los cuatro valores nuevos. NO conviertas los 'editor' automáticamente: genera
  scripts/editores_a_revisar.sql que liste cada editor con sus clientes para que lo decidamos a mano.
Pruebas primero: login correcto, contraseña mala, bloqueo por intentos, cookie con banderas correctas, que un
cliente_lector no pueda llamar rutas de monitoreo y que RLS detenga una consulta sin filtro.
```

## Fase 2 · `migracion-lectura-viajes`

```
Lee docs/api-legacy.md (obtener_viajes con paginación, obtener_despachos, obtener_seguimiento, api/viajes.php listar).
1. Implementa GET /api/v2/viajes (filtros: fecha, estado, cliente, monitorista; paginado), GET /api/v2/viajes/{folio},
   GET /api/v2/viajes/{folio}/tramos, GET /api/v2/kpis/hoy.
2. Pruebas de paridad contra los fixtures (puedes renombrar campos; documenta el mapeo en docs/api-v2.md).
3. Pruebas de aislamiento: un cliente nunca ve viajes de otro cliente.
Expón OpenAPI con utoipa y genera web/src/lib/api/tipos.ts con openapi-typescript.
```

## Fase 2 · `sistema-de-diseno` y pantallas (una feature por pantalla)

```
Lee docs/visual-direction.md y docs/DISENO.md. Mira docs/referencia/capturas/01-inicio.webp y 16-movil-inicio.webp, y el
prototipo docs/referencia/prototipo/ (HTML y JS sin framework: es referencia visual, no código a copiar).
Construye web/src/routes/_monitoreo/inicio.tsx con componentes reutilizables en web/src/lib/ui/: MenuLateral,
BarraSuperior, FilaKpis, TarjetaViajeDestacado, LineaAvance, PanelReglas, LineaTiempoOperadores, MapaMini.
- Usa solo los tokens de web/src/styles/tokens.css.
- Datos reales de /api/v2 con TanStack Query (KPIs, viajes en riesgo). Mientras el motor de reglas no exista, el
  PanelReglas muestra los viajes en riesgo calculados en el servidor.
- Debe verse bien a 1440px y apilarse en celular.
- Accesible: botones y enlaces reales, estados con texto, contraste AA.
Al terminar toma capturas con Playwright a 1440 y 390 de ancho y compáralas con la imagen de referencia; dime qué difiere.
```

Repite cambiando la pantalla:
- `pantalla-despacho` → `02-despacho.webp`, `03-propuesta-motor-reglas.webp`, `06-viajes.webp` → `_monitoreo/despacho.tsx`
- `pantalla-detalle-viaje` → `07-detalle-viaje.webp`, `17-movil-detalle-viaje.webp` → `_monitoreo/viajes.$viajeId.tsx`
- Seguimiento en vivo (en `mapa-en-vivo`) → `04-seguimiento-en-vivo.webp`, `05-seguimiento-panel-unidad.webp` (MapLibre + OpenFreeMap)
- `pantalla-mis-viajes` → `13-cliente-mis-viajes.webp`, `18-movil-cliente.webp` → `_cliente/mis-viajes.tsx`
- Planificar viaje (en `migracion-portal-cliente`) → `14-cliente-planificar.webp` → `_cliente/planificar.tsx`

La tabla completa de capturas por feature está en `docs/referencia/README.md`.

## Fase 2 · `migracion-convivencia-lectura`

```
Despliega la imagen en Dokploy contra Postgres de Dokploy, en modo solo lectura (las rutas que escriben responden 503
con un mensaje claro). Programa el importador incremental cada N minutos (N según el tamaño de la base medido en
migracion-preparacion) y muestra en la barra superior la hora del último refresco. Configura el proxy para que
/api/v2/* y la web nueva vayan a Rust y lo demás siga en PHP.
```

## Fase 3 · `migracion-escritura-monitoreo` y `migracion-administracion`

```
Porta guardar_seguimiento, cambiar_estado_viaje, reabrir_viaje, agregar_incidencia, eliminar_incidencia, completar_tramo,
guardar_gps, papelera y solicitudes de edición de tramo (y en la feature siguiente: usuarios, clientes y cliente_usuario).
Hay acciones duplicadas en los dos repos PHP (ver ⚠️ en docs/api-legacy.md): compara las dos versiones, dime en qué
difieren y propón cuál comportamiento conservar ANTES de escribir código.
Cada escritura registra un evento en bitacora_eventos (migración nueva) con usuario, acción, antes y después.
Un rol cliente que intente escribir reales, GPS o incidencias recibe 403: pruébalo.
Se prueba en staging; en producción sigue en solo lectura hasta migracion-corte.
```

## Fase 4 · `migracion-portal-cliente` y `migracion-importar-informes`

```
Porta del Planificador: crear viaje con tramos, actualizar, duplicar, verificar_conflictos, buscar_rutas (rutas
frecuentes), operadores, unidades y contactos.
Valida en el servidor que los horarios de cada tramo estén en orden (salida de patio < cita de carga < salida de carga
< descarga) y que la unidad no tenga otro viaje que se empalme.
Pantalla Planificar viaje según docs/referencia/capturas/14-cliente-planificar.webp, con validaciones en vivo
(TanStack Form + Zod) y el resumen a la derecha.
En la feature siguiente: importar programación desde Excel (calamine), informes PDF y KPIs.
```

## `migracion-corte`

```
Lee docs/stack.md §6.2 y §6.5.
Prepara y ensaya en staging: PHP en solo lectura, importación final, verificación de conteos, activar escrituras en la
app nueva, mover el hash argon2 a la columna definitiva, script de reversa (exportar a MariaDB lo escrito después del
corte) y lista de verificación de la ventana. Confirma que cada endpoint de docs/api-legacy.md tiene equivalente o
una decisión de retiro aprobada. Propón qué hacer con Google Sheets y los webhooks de Make.
```

## Fase 5 · `motor-reglas`

```
Lee docs/PLAN.md sección 6.
- Migración: tablas reglas (clave, umbral, activa), alertas y acciones_propuestas (estado: pendiente/aprobada/descartada,
  aprobada_por, aprobada_en).
- Job de Tokio cada minuto que evalúa las reglas sobre tramos en curso. Sin efectos dobles: el mismo disparo no crea dos alertas.
- Endpoints para listar, aprobar, editar y descartar acciones; cada decisión va a bitacora_eventos.
- SSE en /api/v2/eventos para que Inicio y Despacho se actualicen solos (invalidan queries de TanStack Query).
- Pruebas por regla con casos en el límite del umbral (reloj inyectable).
```

## Fase 5 · `enlace-publico-seguimiento`

```
POST /api/v2/viajes/{folio}/enlaces crea un enlace con token aleatorio de 32 bytes, vencimiento y permisos (mapa y ETA,
programado vs. real, datos del operador: apagado por defecto).
GET /s/{token} es una página pública sin login que muestra solo lo permitido. El enlace se puede revocar; tiene límite
de peticiones y no expone IDs internos.
UI: el diálogo «Compartir seguimiento» y la vista pública de docs/referencia/capturas/08-compartir-seguimiento.webp y
15-enlace-publico.webp.
```

## Fase 5 · `mapa-en-vivo`

```
Lee docs/PLAN.md sección 5. Tablas ubicaciones y posiciones_gps con PostGIS (geography), ingesta desde el proveedor GPS
(API o webhook, según lo que confirme el proveedor), ETA simple (distancia restante / velocidad promedio) y pantalla
de Seguimiento en vivo con MapLibre + OpenFreeMap.
```

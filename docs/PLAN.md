# Plan: unir Bitácora + Planificador con el estilo del video

Estado: propuesta · diciembre 2026
Prototipo navegable: `docs/referencia/prototipo/TrackerMex-Prototipo.html` (adoptado el 2026-12-15; reemplaza al canvas «Tracker — prototipo unificado»). Capturas de cada pantalla en `docs/referencia/capturas/`.

> **Actualizado el 2026-12-11.** Dos decisiones del equipo cambian este plan, y
> la versión vigente de cada una está en `docs/stack.md`:
> - la web va en **React + Vite + TanStack** en lugar de SvelteKit;
> - la base pasa a **PostgreSQL + PostGIS**, con convivencia de solo lectura y un
>   corte único de escrituras, en lugar del estrangulador sobre la base
>   compartida.
>
> Las fases de §4 son ahora las features de `feature_list.json`.

---

## 1. Qué hay hoy

| | Bitácora (TrackerMex/Bitacora) | Planificador (AlexisSM377/planificador-flotas) |
|---|---|---|
| Quién la usa | Centro de monitoreo (admin) y clientes en lectura (`lector`) | Cliente que captura (`editor`) y admin |
| Frontend | `src/index.html` de ~25,600 líneas (Tailwind CDN, Chart.js, dayjs, SheetJS, jsPDF) | `src/index.html` de ~7,700 líneas |
| Backend | PHP con ~25 endpoints sueltos (`src/despachos`, `src/seguimiento`, `src/informe`, `src/api/viajes.php`…) | PHP: `api/viajes.php` (~4,300 líneas) y `api/planificador.php` con `?action=` |
| Base | MariaDB 12.3.4 en Hostinger compartido (`u558294948_bitacora_dev` (el nombre dice dev, pero es la que usan las apps: confirmado por el humano el 2026-12-14)): `viajes`, `viaje_tramos`, `unidades`, `clientes`, `usuarios`, `despachos`, `seguimiento_despacho`, `viaje_incidencias`, `tramos_catalogo`, `notificaciones`… | **La misma base**, más la tabla `operadores` |
| Despliegue | Docker en Dokploy | Guías para Hostinger |
| Runtime | PHP 8.2.35 + Apache | PHP 8.2.35 + Apache |

La rama `feat/paginacion-notificaciones` de Bitácora (la que se toma como base) agrega el **listado paginado de viajes** y las **notificaciones de «planificación registrada»**: 4 tablas (`notificaciones`, `notificacion_viajes`, `notificacion_lecturas`, `notificaciones_estado`), migración `2026-12-09`.

Hallazgos que el plan corrige:

1. **Lógica duplicada.** Las dos APIs implementan `actualizar_tramo`, `completar_tramo`, `agregar_incidencia`, `eliminar_incidencia`, `guardar_gps` y `listar_solicitudes_edicion` por separado. Un cambio de regla hoy se tiene que hacer dos veces.
2. **El rol `editor` significa dos cosas.** En el seed de Bitácora es «Editor Monitoreo» y `login.php` lo rechaza con 403. En el Planificador `editor` es el cliente que captura.
3. **La tabla `operadores`** la usa el Planificador, pero no está en `docker/db/01_schema.sql` de Bitácora. El esquema de desarrollo no refleja producción.
4. **CORS abierto.** 24 archivos PHP de Bitácora responden `Access-Control-Allow-Origin: *`. Como usan token Bearer no es un hueco por sí solo, pero conviene limitarlo a sus dominios **ya**, aun antes de migrar.
5. **El token de sesión** se guarda en `localStorage` y en una cookie escrita por JavaScript (no httpOnly), así que un XSS podría leerlo.
6. **No hay coordenadas.** Origen, carga y destino son texto, y `gps_estado` es TEXT. El mapa del video necesita lat/lng (sección 5).
7. Hostinger compartido solo corre PHP. Para un backend en Rust el Planificador tiene que pasar a Dokploy, igual que la Bitácora.
8. **PHP 8.2 deja de recibir parches de seguridad el 31-12-2026** (php.net). Ya salió 8.2.36 y los dos repos siguen en 8.2.35. Mientras convivan, hay que subirlos (en sus propios repos).
9. La base de producción está en hosting compartido: no hay acceso al binlog, así que no se puede replicar en vivo a otra base.

---

## 2. Recomendación: una sola app con dos espacios

Una sola base de código, un solo login y una sola API. El rol decide qué espacio ves.

| Espacio | Roles | Pantallas | Viene de |
|---|---|---|---|
| **Centro de monitoreo** | `admin`, `monitorista` | Inicio, Despacho, Seguimiento en vivo, Detalle de viaje (la bitácora), Incidencias, Validaciones GPS, KPIs, Informes, Importar programación, Papelera, Administración | Bitácora |
| **Portal del cliente** | `cliente_editor` | Mis viajes, Planificar viaje, Unidades y operadores, Contactos, Informes | Planificador + vista lector de Bitácora |
| **Portal del cliente (lectura)** | `cliente_lector` | Mis viajes, Informes | Bitácora (`lector`) |
| **Enlace público** | sin cuenta | Mapa y ETA de un viaje, con vencimiento | Nuevo (modal «Compartir seguimiento» del video) |

**Por qué una sola app y no dos con el mismo diseño:** los dos lados trabajan sobre los mismos viajes. El cliente programa, monitoreo registra lo real y el cliente vuelve a mirar el avance. Con una sola API la regla «el cliente captura lo programado, monitoreo registra lo real» se aplica en un solo lugar, y desaparece el código duplicado.

**Migración de roles** (`usuarios.role`):
- `admin` → `admin`
- `lector` → `cliente_lector`
- `editor` → revisar uno por uno: si tiene clientes en `usuario_clientes` y usa el Planificador → `cliente_editor`; si es personal de monitoreo → `monitorista`. Generen la lista con una consulta antes de migrar; no lo decidan por código.

---

## 3. Stack: ligero, rápido, bonito y seguro

**Backend en Rust:** Axum 0.8 + SQLx sobre PostgreSQL.
- Sale un solo binario con poca memoria y sin intérprete. La imagen Docker queda pequeña.
- SQLx revisa las consultas contra la base al compilar: un nombre de columna mal escrito no llega a producción.
- Axum no usa código `unsafe` y se apoya en Tokio/Tower, que es lo más usado del ecosistema.
- Las contraseñas actuales (bcrypt `$2y$` de PHP) se pueden verificar desde Rust. Al entrar se vuelven a guardar con argon2, sin pedir a nadie que las cambie.
- Si Rust se les hace pesado para el equipo, la alternativa razonable es **Go** (chi + sqlc) con el mismo frontend. El plan por fases es idéntico.

**Base de datos: PostgreSQL 18 + PostGIS** en Dokploy (decisión del 2026-12-11; antes: la MariaDB compartida).
- **PostGIS** para el mapa: geocercas, distancia restante, ETA y la regla «detenido fuera de geocerca».
- **`timestamptz`**: se acaba el truco de guardar `DATETIME` local con `SET time_zone = '-06:00'`.
- **RLS** por cliente como segunda barrera, además del filtro en cada consulta.
- Índices parciales (`WHERE eliminado_at IS NULL`), `jsonb` y respaldos propios en Dokploy.
- Costo: la base sale de Hostinger y deja de ser compartida con PHP. Eso cambia la estrategia de §4.

**Frontend: React 19 + Vite + TanStack Router + TanStack Query** como SPA estática que sirve el mismo binario (decisión del 2026-12-11; antes: SvelteKit).
- Es el ecosistema más grande para lo que necesitamos: mapa (MapLibre), tablas (TanStack Table para Despacho, papelera y listados paginados) y formularios (TanStack Form + Zod para Planificar viaje).
- TanStack Router da tipos a las rutas y a los filtros de la URL (fecha, estado, cliente, monitorista); TanStack Query guarda en caché y los eventos SSE marcan qué recargar.
- Es lo que más gente conoce y lo que mejor escriben los agentes de IA; el harness ya trae skills revisadas para React.
- Costo aceptado: más peso de JavaScript que Svelte y más cuidado con los re-renders en el mapa y en Despacho (los marcadores de MapLibre viven fuera del estado de React).
- ¿Por qué no un frontend 100 % Rust (Leptos/Dioxus)? Existen y son buenos, pero tienen menos librerías de mapas, gráficas y Excel, y menos gente que los conoce. La API no cambia si algún día lo reconsideran.

**Mapa:** MapLibre GL JS con tiles de OpenFreeMap (gratis, sin API key ni cookies). Más adelante pueden hospedar sus propios tiles.

**Tiempo real:** Server-Sent Events (SSE). Para un tablero que solo recibe cambios es más simple que WebSockets.

---

## 4. Migración por fases (sin apagar nada de golpe)

**Estrategia (actualizada el 2026-12-11):** convivencia de **solo lectura** y un **corte único de escrituras**. El estrangulador pantalla por pantalla del plan original dependía de que la app nueva y PHP compartieran la base. Con PostgreSQL ya no la comparten, y el hosting compartido no permite replicar en vivo (§1, hallazgo 9). Entonces:

1. Un **importador** trae los datos de MariaDB a Postgres con los mismos IDs: completo para desarrollo y pruebas, incremental cada pocos minutos en producción.
2. La app nueva sale a producción **en solo lectura**: los monitoristas usan Inicio, Despacho y el detalle con datos reales mientras siguen escribiendo en PHP.
3. Todo lo que hoy escribe PHP se porta y se prueba en staging.
4. **Corte:** ventana anunciada, PHP en solo lectura, importación final y se activan las escrituras en la app nueva. MariaDB queda congelada para volver atrás.
5. Lo nuevo (reglas, enlace público, mapa en vivo) vive solo en Postgres.

Cada fase es una feature de `feature_list.json` con su spec aprobada (detalle, esfuerzo, riesgo y rollback en `docs/stack.md` §6).

### Fase 0 · Preparación ✅ (terminada el 2026-12-14)
- `migracion-preparacion`: monorepo `api/` + `web/` + `db/migrations/` (esquema de Bitácora traducido a Postgres + `operadores`), `compose.dev.yml` con Postgres y MariaDB legacy, `GET /api/v2/salud`, CI y línea base de métricas.
- `migracion-importador`: MariaDB → Postgres repetible, validado con conteos y sumas por tabla.
- `migracion-inventario-legacy`: el contrato de cada endpoint PHP en `docs/api-legacy.md` y las fotografías de respuestas sobre el seed para las pruebas de paridad (como hicieron con `validar_paralelo.php`).

### Fase 1 · Login, roles y aislamiento por cliente
- `migracion-auth-roles`: login con **Clerk** (plan Pro, doble factor obligatorio para `admin` y `monitorista`): la API verifica el token de sesión de Clerk con su JWKS, sin `POST /api/v2/auth/login`, cookie propia, CSRF ni `password_hash_v2`. Los usuarios del PHP se importan a Clerk con su bcrypt y se sincronizan hasta el corte (`tracker-api clerk`). Roles nuevos (sección 2) con rol efectivo y revisión humana (`tracker-api accesos`), extractor `Usuario { id, rol, clientes }`, `GET /api/v2/auth/yo` y RLS de lectura en las 26 tablas.

### Fase 2 · Lectura, pantallas y convivencia
- `migracion-lectura-viajes`: GET de viajes (paginado), tramos, incidencias, unidades, KPIs y catálogo de tramos, con paridad.
- `sistema-de-diseno`, después `pantalla-inicio`, `pantalla-despacho` (solo lectura), `pantalla-detalle-viaje` y `pantalla-mis-viajes`.
- `migracion-convivencia-lectura` completada en local el 2026-12-16 con dos perfiles y ensayo de sincronización. La [verificación de producción](../progress/produccion-pendiente.md) se aplaza hasta el lanzamiento.
- `migracion-notificaciones`: las notificaciones de «planificación registrada» de la rama nueva.

### Fase 3 · Escritura de monitoreo (en staging)
- `migracion-escritura-monitoreo`: guardar seguimiento (reales), cambiar estado, reabrir viaje, incidencias, papelera y solicitudes de edición de tramo; todo con `bitacora_eventos`.
- `migracion-administracion`: usuarios, clientes y asignación de clientes.

### Fase 4 · Portal del cliente (en staging)
- `migracion-portal-cliente`: crear viaje con tramos, `verificar_conflictos` de unidad, rutas frecuentes (`tramos_catalogo`), duplicar viaje, operadores, unidades y contactos. Validación de horarios en orden en el servidor.
- `migracion-importar-informes`: importar programación desde Excel (`calamine`), informes PDF y KPIs.

### Corte
- `migracion-corte`: ensayo completo en staging, ventana, importación final, se activan las escrituras y PHP queda en solo lectura. Criterio: cada endpoint de `docs/api-legacy.md` tiene equivalente o se retira con aprobación. Aquí se decide qué pasa con Google Sheets y los webhooks de Make.

### Fase 5 · Lo nuevo del video
- `motor-reglas` (sección 6), con acciones propuestas que se aprueban y quedan en la bitácora; SSE.
- `enlace-publico-seguimiento`: token aleatorio, vencimiento y revocación; por defecto no muestra los datos del operador.
- `mapa-en-vivo` (sección 5).

### Cierre
- `migracion-limpieza`: apagar PHP, retirar la sincronización, archivar MariaDB y quitar `legacy/`.

## 5. Datos para el mapa

Hoy no hay coordenadas. Se necesitan dos cosas:

1. **Lugares fijos** (patios, plantas, CEDIS): nueva tabla `ubicaciones` (`id`, `texto_normalizado`, `punto geography(Point, 4326)`, `geocerca geography(Polygon)` opcional, `fuente`, `verificado`) ligada a `tramos_catalogo` y `despacho_origen_destino`. Se geocodifica una vez por dirección única, con una pantalla de revisión manual para los casos dudosos.
2. **Posición de cada unidad**: tabla `posiciones_gps` (`unidad_id`, `ts timestamptz`, `punto geography(Point, 4326)`, `velocidad`, `rumbo`), con PostGIS, alimentada por la plataforma GPS de Tracker México vía API o webhook, con retención por fecha. **Esto lo tienen que confirmar con el proveedor GPS: es la dependencia principal del mapa en vivo.**

La ETA puede empezar simple (distancia restante entre velocidad promedio) y después pasar a un motor de rutas propio como OSRM.

---

## 6. Motor de reglas (en lugar de los «agentes de IA» del video)

Las decisiones operativas salen de reglas claras y auditables, no de un modelo:

| Regla | Dispara cuando | Propone |
|---|---|---|
| Salida de carga tarde | `salida_carga_real − salida_carga` > 30 min | Marcar viaje en riesgo, abrir incidencia media |
| Cita en riesgo | ETA > fin de la ventana de descarga | Avisar nueva ETA al cliente (borrador listo) |
| GPS sin reporte | último reporte > 30 min | Llamar al operador, validar equipo |
| Detenido | velocidad 0 fuera de geocerca > 20 min | Llamar al operador |
| Citas empalmadas | 2+ citas de carga en el mismo lugar con < 30 min | Avisar al cliente |
| Monitorista saturado | tramos activos de un GEO > umbral | Reasignar viajes a otro GEO |

- Se guardan en una tabla `reglas` (umbral editable por admin) y un job de Tokio las evalúa cada minuto.
- Cada disparo crea una alerta y, si aplica, una **acción propuesta** que alguien aprueba, edita o descarta (el panel lila del prototipo).
- Todo queda en `bitacora_eventos`: regla, quién aprobó y a qué hora.
- Opcional, más adelante: usar un LLM solo para **redactar** el resumen del día o el borrador del mensaje al cliente. La decisión sigue siendo de la regla y de la persona.

---

## 7. Seguridad (lista de verificación)

- [ ] CORS con lista blanca de dominios (arreglarlo ya en PHP también).
- [ ] Sesión en cookie httpOnly + Secure + SameSite=Strict; CSRF en métodos que escriben.
- [ ] argon2id para contraseñas; rehash de las bcrypt viejas al entrar.
- [ ] Filtro por cliente en cada consulta y RLS en Postgres como segunda barrera, con pruebas por rol.
- [ ] El servidor rechaza escrituras de reales/GPS/incidencias de un rol cliente.
- [ ] Límite de intentos en login y en el enlace público.
- [ ] Validación de entrada con tipos (serde + validator); nada de SQL armado con texto.
- [ ] Tabla de auditoría `bitacora_eventos`.
- [ ] Enlace público: token de 128 bits o más, vencimiento, revocable, sin datos del operador por defecto.
- [ ] Secretos solo en variables de entorno de Dokploy; `cargo audit` y `pnpm audit` en CI.
- [ ] Encabezados: CSP estricta, HSTS, X-Content-Type-Options, Referrer-Policy.

---

## 8. Cómo trabajarlo con Claude Code

1. ✅ Repo creado con el kit, los dos repos viejos en `legacy/` como submódulos y el harness SDD aplicado (2026-12-11).
2. Trabajen **una feature por rama**, en el orden de `feature_list.json`. El harness hace el ciclo: Claude (rol `leader`) pide la spec a `spec_author`, ustedes la aprueban marcando la casilla en `specs/<feature>/requirements.md`, y luego `implementer` y `reviewer` la cierran. Los prompts de `docs/PROMPTS.md` sirven como contexto de cada spec.
3. Pidan **pruebas primero**: paridad contra PHP y aislamiento por cliente (`docs/verification.md`).
4. Para pantallas, denle la imagen y el prototipo: «mira `docs/referencia/capturas/02-despacho.webp` y el prototipo en `docs/referencia/prototipo/`».
5. Si quieren avanzar en paralelo (por ejemplo API y pantallas), usen sesiones en worktrees separados (`claude --worktree nombre`) para que no choquen. El harness permite solo una feature `in_progress` por árbol de trabajo.
6. Cuando tomen una decisión nueva, pidan a Claude Code que la agregue a `AGENTS.md` §9 o al documento de `docs/` que corresponda.

---

## Fuentes

- Axum 0.8 (docs.rs): https://docs.rs/crate/axum/latest
- SQLx (docs.rs): https://docs.rs/crate/sqlx/latest
- OpenFreeMap con MapLibre: https://openfreemap.org/quick_start/
- Claude Code, flujos comunes (plan mode, imágenes, worktrees): https://code.claude.com/docs/en/common-workflows
- Claude Code, CLAUDE.md: https://code.claude.com/docs/en/memory
- Claude Code, buenas prácticas: https://code.claude.com/docs/en/best-practices

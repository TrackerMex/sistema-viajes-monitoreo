# Historial de sesiones

> Bitácora append-only. Cada sesión cerrada agrega una entrada al final.
> No se editan entradas anteriores.

## Convención de archivos en progress/

Cada tipo de artefacto de sesión tiene su propio prefijo (observado y
consolidado a partir de proyectos reales que usan este harness):

| Archivo | Quién lo escribe | Contenido |
|---|---|---|
| `explore_<feature>.md` | `explorer` | Investigación previa a implementar una feature ambigua |
| `impl_<feature>.md` | `implementer` | Qué se creó/modificó, decisiones, output de build/tests |
| `review_<feature>.md` | `reviewer` | Veredicto (aprobado/rechazado) contra CHECKPOINTS.md |
| `qa_<feature>.md` | quien haga QA manual (opcional) | Resultados de verificación manual/exploratoria |

Formato de cada entrada de `history.md` (una por sesión cerrada):

```
## Sesión <fecha> — <feature> (id: <id>)

- **Feature:** <resumen>
- **Spec:** [[specs/<feature>/requirements|spec]]
- **Acciones:** <qué se hizo>
- **Resultado:** <build/tests, aprobado/rechazado>
- **Commits:** <hash(es) + mensaje(s)>
- **Estado final:** <in_progress|done>
```

---

## Sesión 2026-12-11 — migracion-preparacion (id: 1)

- **Feature:** monorepo `api/` + `web/`, esquema de la Bitácora traducido a PostgreSQL 18 + PostGIS con las 12 diferencias del Planificador (`operadores`, `unidades.operador_id`, …), `compose.dev.yml` con Postgres y MariaDB, `GET /api/v2/salud`, CI y comandos de `init.sh`.
- **Spec:** [[specs/migracion-preparacion/requirements|spec]] (aprobada por el humano en el chat el 2026-12-11)
- **Acciones:** explorer → `progress/explore_migracion-preparacion.md`; implementer (TDD R1–R14) → `progress/impl_migracion-preparacion.md`; reviewer → `progress/review_migracion-preparacion.md` (revisión 1 rechazada: auditoría de `legacy/` rompía el CI y faltaba registrar la ruta de salud en `docs/security.md`; revisión 2 aprobada). Skills: perfil en `.claude/stack-profile.md`, 12 skills y 6 herramientas aprobadas.
- **Decisiones del leader:** no se añaden restricciones ausentes en `01_schema.sql` que podrían rechazar datos de producción (UNIQUE `uq_viaje_tramo`, `legacy_key`, FK `fk_viajes_created_by`, nombre único de operador) hasta tener el volcado de estructura; `viaje_tramos.ruta` se ensancha a 500; FK de `operadores` (CASCADE) y de `unidades.operador_id` (SET NULL).
- **Decisiones del humano:** auditoría de `legacy/` avisa sin bloquear; latencia p95 y memoria del PHP se miden en `migracion-importador`; bases de desarrollo solo en 127.0.0.1.
- **Resultado:** `./init.sh` completo en verde (53 pruebas de Rust, 5 de Vitest, clippy, oxlint, tsc, formato, cargo audit y pnpm audit). Reviewer: APROBADO (revisión 2, sobre `058f95d`). Pendiente: primer run del CI en GitHub (no hay remoto).
- **Commits:** `f3c7c61` (R8), `1c1e2d5` (R11), `33b3e4a` (R9,R10), `23728d2` (R1,R2), `61be079` (R3), `33d2f51` (R4,R5), `7ed5b9b` (R6), `8749b62` (R7), `1e89c32` (R12), `87b8a0b` (R13), `a2d7614` (R14); correcciones `3b537f7`, `16052b9`, `d77b9d5`, `2d4f3be`.
- **Estado final:** done

## Sesión 2026-12-13/14 — skills, herramientas y migracion-importador (id: 2)

- **Harness (2026-12-13):** 12 skills instaladas con `skills-lock` (perfil aprobado en `.claude/stack-profile.md`); dependabot; cargo-deny, gitleaks (binario con sha256) y zizmor en el CI, con las acciones fijadas por SHA (`progress/impl_herramientas-seguridad.md`). archify revisado (53/100) y pospuesto por el humano (`progress/archify_revision.md`). gitleaks encontró una posible API key de Google en la documentación de `legacy/bitacora` (pendiente del humano, en `STATUS.md`).
- **Feature:** `migracion-importador`, subcomando `tracker-api importar completo|incremental` de MariaDB a PostgreSQL, más el volumen sintético y la línea base del PHP.
- **Spec:** [[specs/migracion-importador/requirements|spec]] (aprobada por el humano en el chat el 2026-12-13 con las 4 recomendaciones: volumen sintético, política de datos R12–R14, alineación mínima con el volcado, corrida de prueba del humano)
- **Acciones:** implementer → `progress/impl_migracion-importador.md`; reviewer → `progress/review_migracion-importador.md` (revisión 1 rechazada: `setval` no se deshacía con el rollback en R18 y R13 en incremental terminaba con código 1; revisión 2 aprobada).
- **Decisiones del humano (2026-12-14):** desviación de TDD aceptada (el código de R4–R25 entró en `c90c300` antes de sus pruebas; las correcciones sí fueron con la prueba primero); `tracker.importando` como riesgo aceptado (revisar 2027-03-14), se cierra en `migracion-auth-roles`; despachos y unidades siguen en recarga completa, se revisa en `migracion-convivencia-lectura`.
- **Decisiones del leader:** identidades con `ALTER SEQUENCE … RESTART` (transaccional) en `design.md`; falso positivo conocido de R13 en incremental anotado en `design.md`, con reintento en modo completo como criterio de `migracion-convivencia-lectura`.
- **Resultado:** `./init.sh` completo en verde (122 pruebas de Rust, 58 del importador; 5 de Vitest). Línea base: listado p95 122 ms, detalle p95 4 ms, memoria 24.5 y 17.7 MiB; importador completo ~22 s / incremental ~10.5 s con 73 154 viajes sintéticos.
- **Commits:** c90c300 9937987 b1689dd 940e104 867bce3 d4b48d2 baad660 0338e9d b9006a0; correcciones b2f6395 259bb4a 92ffdd0 b6ea900 2810e3a.
- **Estado final:** done

## Sesión 2026-12-14 — migracion-inventario-legacy (id: 3)

- **Feature:** inventario de los endpoints PHP en `docs/api-legacy.md` (84: 45 de la Bitácora y 39 del Planificador, cada uno con su feature de destino y sus marcas) y fotografías de paridad (190 de 35 lecturas) sobre `escenario.sql` con fecha ancla y reloj fijo (`compose.fixtures.yml`, `scripts/grabar-fixtures`).
- **Spec:** [[specs/migracion-inventario-legacy/requirements|spec]] (aprobada por el humano en el chat el 2026-12-14 con las recomendaciones; `JWT_SECRET` compartido: no se sabe).
- **Acciones:** implementer → `progress/impl_migracion-inventario-legacy.md`; reviewer → `progress/review_migracion-inventario-legacy.md` (revisión 1 rechazada: 60 hallazgos de gitleaks, falsos positivos que bloqueaban el CI, y una respuesta mal descrita de `admin/usuarios.php`; revisión 2 aprobada).
- **Seguridad:** 3 fallas del PHP de producción confirmadas por el leader y 4 Altas más confirmadas por el reviewer, en `docs/security.md`; el humano avisa a los dueños de los repos. 3 falsos positivos de gitleaks permitidos con regla, ruta y patrón exactos, en «Riesgos aceptados».
- **Decisiones del humano:** Clerk para la autenticación; el volcado `u558294948_bitacora_dev` es el de producción (MariaDB 12.3.4); cerrar sin esperar al otro día para R23, que se corre el 2026-12-15 como verificación posterior.
- **Aparte:** explorer sobre el volcado de producción (`progress/explore_dump-bitacora-dev.md`, sin datos); prueba real desechable del importador: 480 911 filas en ~6 s con el esquema alineado. Nueva feature `migracion-esquema-produccion` (id 22), spec aprobada. Diagramas Mermaid en `docs/maps/`.
- **Resultado:** `./init.sh` completo en verde y `gitleaks git` limpio sobre todo el historial (revisión 2).
- **Commits:** a04e6c7 … 812d39c (implementación); 97a9b6e, b684716, a0ec47b (corrección); db5f381 (veredicto); merge 9fc5e66.
- **Estado final:** done

## Sesión 2026-12-14 — migracion-esquema-produccion (id: 22)

- **Feature:** alinear PostgreSQL y el importador con la estructura real de producción (`u558294948_bitacora_dev`, MariaDB 12.3.4): `scripts/estructura-produccion` y `db/dev/produccion/estructura.sql` (solo estructura, sin datos), migración `0003`, exclusiones del importador (respaldos, `contacto_*`, `import_lote_errores`), huérfanas CASCADE omitidas con sus dependientes, únicas parciales, fechas implausibles como observaciones, `legacy-db` en `mariadb:12.3.4`.
- **Spec:** [[specs/migracion-esquema-produccion/requirements|spec]] (aprobada por el humano en el chat el 2026-12-14 con las 4 recomendaciones). Specs anotadas: `migracion-importador` (R5, R6, R13, R14, R16, R17, R19, R20) y `migracion-preparacion` (R8).
- **Acciones:** implementer → `progress/impl_migracion-esquema-produccion.md`; reviewer → `progress/review_migracion-esquema-produccion.md` (revisión 1 rechazada: sin prueba de la cascada a varios niveles de R10; revisión 2 aprobada).
- **Decisiones del leader:** riesgo aceptado de R10 en `docs/security.md` (`revisar: 2027-03-14`); totales de `informes_guardados` siguen `NOT NULL DEFAULT 0`; índices no únicos de las FK nuevas pasan a `migracion-lectura-viajes`; excepciones de R5 en `migration_map` aceptadas en design.md.
- **Corrida real (reviewer, aislada y desechable):** código 0 en completo y en dos incrementales; 29/29 huellas (23 054 filas sin `import_lote_errores`); huérfana 15 omitida; 16 fechas observadas; ~1 s y 28 MiB.
- **Resultado:** `./init.sh` completo en verde (189 pruebas de Rust, 5 de Vitest); `gitleaks git` limpio en 136 commits.
- **Commits:** 0246794 … b0858a8 (implementación); ac92aa9, 878c1d2, bdff21c, 379cdd7 (corrección); 86aa073 (veredicto); merge 7c81bca.
- **Estado final:** done

## Sesión 2026-12-15 — migracion-auth-roles (id: 4)

- **Feature:** login con Clerk y roles: verificador del token con JWKS en caché, extractor `Usuario`, guardas por rol y `GET /api/v2/auth/yo`; roles `admin`, `monitorista`, `cliente_editor`, `cliente_lector` (vista `accesos_efectivos`); doble factor obligatorio para monitoreo; RLS de lectura en las 26 tablas para `tracker_app`; `tracker.importando` solo para `tracker_importador`; `tracker-api accesos lista|asignar`; `tracker-api clerk importar|sincronizar`; login, rutas protegidas, `/sin-acceso` y `/doble-factor` en la web.
- **Spec:** [[specs/migracion-auth-roles/requirements|spec]] (aprobada por el humano en el chat el 2026-12-15): Clerk Pro, doble factor para monitoreo, sesión de 12 h, solo `lector` con clientes se convierte solo, una cuenta por monitorista, `@clerk/react`, licencia ISC, sincronizar contraseñas, tres riesgos aceptados hasta 2027-03-14.
- **Acciones:** implementer → `progress/impl_migracion-auth-roles.md`; reviewer → `progress/review_migracion-auth-roles.md` (revisión 1 rechazada por C10, C11 y dos textos de security.md, más el formato de la spec que corrigió el leader; revisión 2 aprobada).
- **Decisiones del leader:** se queda `ring`; cliente HTTP propio sobre hyper hacia Clerk, sin aprobar CDLA; partir el bundle de Clerk y alinear `COLOR_ACENTO` pasan a `sistema-de-diseno`.
- **Corrección de una afirmación anterior del leader:** el doble factor y las passkeys de Clerk no vienen en el plan gratuito (Hobby); por eso Pro.
- **Aparte:** R23 de `migracion-inventario-legacy` corrido el 2026-12-15 sobre main: sin diferencias (`64cee1c`).
- **Resultado:** `./init.sh` completo en verde (256 pruebas de Rust, 41 de la web); `gitleaks git` limpio en 183 commits; 15 mutaciones de seguridad detectadas. Pendiente: prueba real con Clerk (`scripts/clerk-prueba-real`) cuando el humano cree la aplicación.
- **Commits:** acea9b8 … c29a558 (implementación); b535f31, 5ce373d, c595402, a8d429f (corrección); ce784c4 (formato de la spec); e1079b1, 528f10f (veredictos); merge 3557b88.
- **Estado final:** done

## Sesión 2026-12-15 (tarde) — specs en paralelo y publicación del repo

- **Decisiones del humano:** hasta 2 features en paralelo si son independientes; el leader aprueba specs con solo decisiones técnicas y pregunta las de negocio, dinero o alcance (AGENTS.md §3 y §4, commit `5490a8d`). El volcado es copia de la base real; el PHP no se parchea desde aquí.
- **Specs aprobadas:**
  - `migracion-lectura-viajes` (5, 28 R): detalle por id; el cliente ve menos que en el PHP (papelera, lectores, 404), aceptado por el humano.
  - `sistema-de-diseno` (6, 36 R): aprobación delegada.
  - `migracion-notificaciones` (12, 16 R): escrita por Antigravity en herdr. El leader pidió sacar la detección del GET y separar convivencia de corte. Respuestas del humano: todo monitoreo, campana y aviso discreto, clientes sin notificaciones.
  - `migracion-administracion` (14, 24 R): escrita por Codex en herdr. Respuestas del humano: solo admin, permisos por rol, invitación de Clerk por el operador, bajas reversibles.
- **Decisión del leader:** una sola capacidad de escritura nativa guardada en la base, apagada hasta `migracion-corte`; con ella apagada las escrituras responden 503 `solo_lectura` (`docs/stack.md` §6.2).
- **herdr:** espacio `tracker` con `tracker-codex` (Codex en `workspace-write`, sin confiar en hooks) y `tracker-agy` (Antigravity). Escribieron solo specs; el leader las revisó y commiteó.
- **Publicación:** remoto `TrackerMex/sistema-viajes-monitoreo` (público). Antes de subir: gitleaks 8.30.1 limpio en toda la historia; correos solo de prueba. El humano aceptó publicar el detalle de las fallas del PHP (riesgo aceptado en `docs/security.md`, revisar 2027-01-15).
- **Estado final:** 5/22 done; 5, 6, 12 y 14 en `spec_ready`.


## Sesión 2026-12-15 (noche) — prototipo nuevo y shadcn/ui

- **Prototipo nuevo:** el humano trajo un prototipo mejorado con ChatGPT. Reemplaza a los `.dc.html` y a las capturas del video en `docs/referencia/` (`prototipo/` y 18 capturas en `capturas/`, generadas con `scripts/capturas-prototipo`; guía en `docs/referencia/README.md`). La carpeta local del zip queda fuera de git (`.git/info/exclude`); `docs/referencia/*` fuera del formateo y del grafo.
- **Explorer** (`progress/explorer_prototipo-nuevo.md`): la paleta casi no cambia (ΔE < 2.8) y lo nuevo es la estructura. El prototipo no cumple contraste, 44×44 ni estados con texto en varios puntos, trae retratos y una foto sin procedencia, y sugiere 8 decisiones de negocio (listadas en STATUS.md, se preguntan en su feature).
- **Decisiones del humano:** avatares con iniciales, imagen del tracto (generada con ChatGPT), logo y nombre «TrackerMex», shadcn/ui para los componentes, y la skill `shadcn` con parche.
- **Skill `shadcn`:** `shadcn-ui/ui@e6e247e`, MIT. En skills.sh tiene Socket `fail` y Snyk `warn` por la directiva que corre `npx shadcn@latest` al cargarse y por `allowed-tools`. Se instaló con `skills-lock` y un parche local que quita las dos y fija `pnpm exec shadcn`, solo el registro oficial y sin `mcp init` (`relock`, motivo en el catálogo).
- **Documentos:** `docs/stack.md` §5 (fila «Componentes de interfaz»), `AGENTS.md` §9.2/§9.3, `docs/architecture.md`, `docs/conventions.md` (`lib/ui/shadcn/` con nombres del CLI). spec_author reescribió `docs/visual-direction.md` (mismos valores, sin `fondo-app`/`marco`/`chip`/`*-punto`, alias de shadcn, sombra `flotante`), `docs/DISENO.md` y la spec de `sistema-de-diseno` (R1–R43, Base UI con estilo `maia`). El leader la aprobó por delegación (solo decisiones técnicas sobre las del humano).
- **Estado final:** 5/22 done; 5, 6, 12 y 14 en `spec_ready`. Siguiente: implementar 5 y 6 en paralelo.
- **Decisiones de negocio del prototipo (después del push `f8ed75a`):**
  - monitoreo no crea viajes;
  - el `cliente_editor` comparte enlaces (función nueva);
  - mensajes: conversación por viaje en la app y aviso al operador por WhatsApp con enlace (feature nueva 23 `mensajes-viaje`);
  - página Bitácora para monitoreo (feature nueva 24 `pantalla-bitacora`) y notas que no se editan ni se borran;
  - se valida el empalme por operador y el orden entre tramos;
  - sin carretera, distancia ni ventana de entrega;
  - sin desvío sugerido.
  Todo quedó en `docs/product.md`, `feature_list.json` (5/24), `docs/stack.md` §6 y STATUS. Después, el humano decidió: incidencias con estado (abierta, en seguimiento, resuelta; lo cambia monitoreo) y `cliente_lector` lee y escribe mensajes.


## 2026-12-16 · Sistema de diseño (6)

Codex retomó las dos ramas de Claude y la coordinación de los cuatro agentes de Herdr.
Se registró una sola implementación por rama y se incorporaron las specs vigentes.
La 6 quedó aprobada con 43 requisitos, 256 pruebas Rust y 192 web en ambas verificaciones.
Se corrigieron desbordamientos, foco en móvil, contraste y variantes de controles.
Informes en `progress/impl_sistema-de-diseno.md` y `progress/review_sistema-de-diseno.md`.
Sigue la 5 en su rama, después Inicio (7) y convivencia (11).

## 2026-12-16 · Lectura de viajes (5)

Se retomó la rama de Claude a las 10:29 CDMX y se integró el sistema de diseño.
Se corrigieron el orden de validación, el aislamiento por cliente, los vínculos
ambiguos, los campos internos, la documentación y la latencia del detalle.
Se verificaron 52 casos de paridad, seis fallos controlados del listado y los 32
requisitos y enmiendas. El informe de implementación explica los límites de la
evidencia histórica de TDD. Pasaron dos verificaciones completas con 327 pruebas
Rust y 197 web. El volumen sintético local quedó actualizado a la migración 0005.
La producción y las aplicaciones PHP siguen sin cambios.

- [Implementación y mediciones](impl_migracion-lectura-viajes.md)
- [Revisión independiente](review_migracion-lectura-viajes.md)
- [Revisión cruzada de Herdr](revision-coherencia-decisiones.md). Se resolvieron
  01 y 03 del lado de la 5. Mantener sus comprobaciones para los consumidores
  futuros y atender los demás hallazgos al abrir las features correspondientes.
- El segundo Codex comprobó el aislamiento y E2. Los otros tres agentes revisaron
  la integración web y las dependencias de Inicio y convivencia. Las exploraciones
  de 13 y 15 se conservan en `progress/`.

### Relevo para Inicio (7) y convivencia (11)

Ambas specs están aprobadas. Antes de escribir código en cada rama, incorporar
las precisiones que correspondan en su spec y pruebas.

- En la 7, la guarda de Inicio impide montar la pantalla de monitoreo para clientes.
  Las lecturas compartidas siguen disponibles con su filtro de cliente. Un 403
  conserva la sesión y un 401 la cierra una vez. El buscador pide hasta diez
  viajes con `con_tramos=true` y toma la ruta del tramo en curso.
- Preservar fechas y cliente en los enlaces a Despacho. La 8 debe aceptar
  `solo_activos`, `estado`, `con_retraso` y `con_incidencias`. Para el KPI de
  retrasos combinar `estado=en_curso` y `con_retraso=true`. Incidencias cuenta
  eventos y abre los viajes afectados. Probar dos eventos en un mismo viaje.
- N40 fija «Sin GPS» al cumplir 30 minutos sin posición del proveedor. Distinguir
  la validación manual de la posición. Sin reporte se omite la antigüedad.
- La 11 reutiliza `MarcoApp.aviso` de la 6 y contempla también la transacción
  de detalle introducida por la 5. Reservar la próxima migración libre. Validar
  la fase al autorizar y dentro de la transacción. Una fase desconocida impide
  escribir. La 11 coordina Docker mientras la 7 trabaja en la web.
- Mantener el orden de `progress/orden-api.md`. Aún se necesitan los datos de
  infraestructura y la verificación de Clerk real antes del despliegue.


## 2026-12-16 · pantalla-inicio (7)

Coordinación desde Codex con Herdr. Se integraron la pantalla de monitoreo,
las consultas y estados, la navegación por teclado y las pruebas de accesibilidad.
En un día con viajes completados se conserva el cronograma. La validación
manual del GPS se muestra por separado de la señal del proveedor. Un 403
conserva la sesión y los demás bloques siguen disponibles.
Implementación de referencia `4847134`. Revisión independiente aprobada.
Pasaron 327 pruebas Rust, 226 web y 28 de navegador en cuatro anchuras.
Quedan la convivencia en su rama y Despacho como siguiente pantalla.


## 2026-12-16 · pantalla-despacho (8)

Codex coordinó Despacho y Viajes desde Herdr. Se reaprovecharon los componentes
y las consultas de Inicio, se añadió la cola seleccionable y se integró
el listado paginado de 50 viajes. Se corrigieron las fechas, los filtros
de los indicadores, el ancho de folios, la distinción entre señal y validación
manual y los enlaces a viajes fuera de la primera página.
Entrega `d330b8e` y evidencias en `3f17d08`. Revisión independiente aprobada.
Pasaron 327 pruebas Rust, 282 web y 116 de navegador en cuatro anchos.

En paralelo, la 11 quedó verificada en local con Inicio en su propia rama.
Los dos pases completos dieron 373 pruebas Rust y 255 web. Se ejecutaron
28 pruebas de Inicio, 14 del servidor en navegador y el ensayo de Docker.
R27 y R28 siguen abiertos hasta la comprobación real. No se publicó la
imagen ni se modificó producción. En la web sigue Detalle de viaje (9).


## 2026-12-16 · pantalla-detalle-viaje (9)

El equipo integró el detalle en `/viajes/$viajeId` y corrigió la proyección de incidencias y la numeración de tramos. Pasaron 327 pruebas de Rust, 320 de Vitest y los 20 casos de Chromium de esta pantalla.
Revisión independiente aprobada. Comprobaciones con datos sintéticos.
Mis viajes (10) y ensayos reales de convivencia (11).


## 2026-12-16 · pantalla-mis-viajes (10)

Se integró Mis viajes para clientes y se corrigió la persistencia de datos al cambiar de cuenta. Pasaron 327 pruebas Rust, 373 web y 152 de Chromium con cuatro anchos de pantalla.
Revisión independiente aprobada. Comprobaciones con datos sintéticos.
Convivencia de lectura (11), seguida de escritura de monitoreo en pruebas (13).


## 2026-12-16 · migracion-convivencia-lectura (11)

Inicio a las 10:54 CDMX. Coordinación desde Codex mediante Herdr.
Estado en implementación en rama propia. Separar el rol de API, proteger el corte con una fase, servir la web y verificar el refresco en local. Sin despliegue real.
La 11 coordina Docker. La 7 trabaja con la web y evita tocar las bases.

---

A las 11:07 pasaron las pruebas específicas de corte, refresco y reconciliación,
incluidos los tres comandos bloqueados a mitad de corrida y la prueba de pánico.
El ensayo aislado pasó las 30 comprobaciones. Falta integrar la 7 y repetir
las verificaciones. La prueba de producción sigue pendiente de DNS, permisos,
Clerk y autorización del despliegue.

---

A las 11:12 la prueba de R13 reprodujo la separación de sesiones antes del
arreglo. En bf610b3 el trabajo y la protección del corte comparten la misma
conexión. Pasaron los tres comandos y las tres interrupciones de R18.
El ensayo de la rama usa tracker_dev_11 en el PostgreSQL local, sin aplicar
0006 a la base de desarrollo compartida.

A las 11:22 quedó integrada Inicio. Pasaron el ensayo de Docker, la batería
del proyecto, 28 pruebas de Inicio y 14 del binario con CSP. Se midieron
388 079 bytes de recursos en la carga fría local. La revisión independiente confirmó la verificación local. Ver el informe de implementación para el alcance comprobado.

A las 11:25 quedó en curso por las pruebas reales R27 y R28.
La revisión independiente de `a9121e6` con documentación en `a3d4d3f` registró
373 pruebas Rust, 255 web y la comprobación adicional del índice generado.
Para repetir la comprobación con el entorno local de esta rama, usa la base
vacía `tracker_dev_11` en la URL de desarrollo de la plantilla en lugar de
`tracker`. Tras recrear el contenedor, aplica primero las seis migraciones
en la base de esta rama. No se debe aplicar la 0006 en la base de otras ramas.
No publicar ni cambiar el origen real sin coordinar el despliegue.

A las 11:54 comenzó la integración de Despacho y Viajes desde `287461b`.
Se conserva la protección del refresco de R17 y el registro de filtros de
monitoreo en `docs/security.md`. La 11 sigue en curso. Se revisan las
consultas de fase y la navegación de la web con pruebas locales.

A las 11:55 la sincronización local pasó `pnpm build`, `pnpm typecheck`,
`pnpm lint`, las 312 pruebas de Vitest, el formato de web y el harness
(9/24). Se corrigieron las 25 pruebas de Despacho y Viajes que no simulaban
`GET /api/v2/fase`. R24 ahora comprueba que una nueva copia refresca la cola
una vez y retira el enlace del viaje que dejó de estar disponible. Se añadieron
los dos destinos a las pruebas CSP del servidor. Falta ejecutarlas, repetir
la verificación integral y completar R27–28 en el entorno real autorizado.
Grafo regenerado sin modelos. El extractor local omitió los 17 archivos SQL
por falta del módulo opcional `tree_sitter_sql`.

A las 12:01 empezó la integración del detalle de viaje de `c58aa90` con la
consulta de fase, la recarga por cambio de copia y las pruebas CSP locales.

A las 12:02 se completó la integración del detalle. La prueba de R24 confirma
que una nueva copia actualiza sus instrucciones una sola vez y conserva el
tramo elegido. Pasaron compilación, tipos, lint, 351 pruebas web (51 archivos)
y formato. Pasaron los 20 casos CSP con Chromium en escritorio y móvil,
incluidos Despacho, Viajes y el cambio de tramo del detalle. Se usó el
binario local de esta rama en 4180 con Clerk y API simulados, sin acceso a
bases de datos. Se regeneró el grafo con las mismas limitaciones de SQL.
La 11 sigue en curso. Falta la validación general con la 10, además de los
ensayos autorizados de producción.

A las 12:08 empezó la integración de Mis viajes desde `45bb95d`.
El marco de sesión conserva los proveedores de Clerk, la consulta de fase y
la guarda que retira el portal al cambiar de cuenta. La 11 sigue en curso.

A las 12:09 la integración de Mis viajes pasó compilación, tipos, lint,
formato y las 405 pruebas de Vitest en 55 archivos. R24 retira el detalle
del viaje que ya no aparece en la copia del cliente y se conserva el
aislamiento de empresa y fase al cambiar de cuenta. Pasaron los 20 casos
de CSP en el puerto 4180 con el binario de esta rama y datos sintéticos.
En el portal se verificaron la selección de viaje, el cambio de tramo y el
aviso de lectura en móvil y escritorio. Coordinación valida el conjunto,
actualiza el grafo y mantiene pendientes los ensayos reales autorizados.

A las 12:11 el usuario reservó infraestructura, servicios externos y GPS para el final. Se aprobó R30 para que la aplicación funcione en local con la API, las bases de ensayo y dos perfiles. Quedan pendientes las verificaciones reales, separadas del flujo local.

A las 12:18 quedó lista la versión local `2df1a78`. Se confirmó el cambio de rol en la misma sesión, la retirada tras 403, el cambio desde Mi cuenta y el aviso si se bloquea el almacenamiento. Pasaron 373 pruebas de Rust, 415 web, la comprobación de R7 con el índice de Vite, 20 pruebas de CSP, las 5 del emisor y las dos rondas locales de arranque, navegación y retirada. Continúan la revisión independiente y la última comprobación de Docker.

Revisión independiente aprobada para la entrega local. Pasaron 160 casos en Chromium con red estable y la repetición del ensayo de sincronización. Graphify actualizó el grafo de código. Su extractor opcional de SQL no estaba disponible. La migración sí se ejecutó y probó en PostgreSQL. El despliegue queda registrado en `progress/produccion-pendiente.md`. Sigue la escritura de monitoreo en pruebas (13).


## 2026-12-16 · migracion-escritura-monitoreo (13)
Inicio 12:32 CDMX en rama propia. Trabajar primero las protecciones de escritura, permisos, versiones, auditoría y los flujos de viaje, después integrar las pantallas. Solo datos sintéticos. El servidor de lectura permanece aislado.
12:39 CDMX · Integración de las rutas, historial y permisos. Herdr a cargo de formularios, bitácora, RLS y programación. Codex en paralelo con las transiciones, las pruebas HTTP y el detalle. Se prepara una segunda instancia desechable para operar con datos sintéticos en 5175.
12:45 CDMX · En 5175 se verificaron escrituras reales sobre la copia sintética en Chromium, incluida nota, los seis campos GPS, recarga y privacidad de clientes. 20 de 20 pruebas HTTP de escritura y las 96 de biblioteca, permisos, eventos, aislamiento y contrato en verde en este punto. En integración incidencias, papelera y solicitudes.
13:05 CDMX · Comprobados nota, GPS, solicitud del editor aplicada por administración y restauración de tramo. En la repetición se investiga la cola de incidencias. La tabla ficticia de dos pruebas del importador se renombró al coincidir con la nueva bitácora. En revisión las 15 operaciones OpenAPI y la repetibilidad del GPS de PHP.

13:09 CDMX · Las 91 pruebas focalizadas de API, importación y contrato pasaron. Se verificó repetidamente la cola contra 5175. En revisión las pantallas con teclado en cuatro tamaños, los reintentos, la pérdida de escritura y los cambios simultáneos en solicitudes. Los recorridos del detalle y portal pasaron a los cuatro anchos.

13:19 CDMX · Primer init completo verde con 486 pruebas Rust y 571 de la web. El ensayo PHP reprodujo las 22 fotografías. Pasaron los cuatro recorridos locales y la repetición del selector de viaje en las cuatro anchuras tras corregir el foco. Se cierra la revisión de avisos de faltantes antes de la comprobación independiente.

13:20 CDMX · Versión funcional 41cfd4c con corrección de cierre aa9ee02. Se comparte la interpretación del GPS entre el formulario y los avisos al cerrar. Pruebas de ambos componentes 30/30, selector desde Incidencias 4/4. Trazabilidad disponible para los 44 requisitos. En curso la segunda comprobación del implementer y revisión independiente.

13:25 CDMX · El recorrido adicional de LB-0701 pasó con 11 eventos. Corregido el conteo de tramos importados y acotada la excepción de Gitleaks a la huella exacta del PHP. El escaneo de ocho commits, controles negativos, tipos y formato pasaron. Las 208 pruebas de navegador pasaron y se repitieron las 52 afectadas por la presentación. Tras el aviso de formato en .gitleaks.toml, se programó otra ejecución integral en cuanto la revisión libere la base de pruebas.

13:30 CDMX · Revisor independiente aprobó la 13 local, 486 Rust y 581 Vitest. Cinco de las seis pruebas opcionales se ejecutaron por separado y pasaron, incluidas las cuatro grabaciones PHP. Clerk real permanece aplazado. Se vuelve a verificar la suite ordinaria con los puertos de las grabaciones libres y Chromium con la red estable.

Cierre local aprobado por el revisor independiente. Ambos `./init.sh` pasaron con 486 pruebas Rust y 581 web. Los 208 casos de navegador pasaron. En una repetición con cambios de red de Docker, dos recorridos móviles recibieron `ERR_NETWORK_CHANGED` y pasaron al repetirse de forma aislada. En la ejecución final con la red estable pasaron los 208 casos en 2.4 minutos. [Pruebas](impl_migracion-escritura-monitoreo.md) y [revisión](review_migracion-escritura-monitoreo.md). Sigue Administración (14).


## 2026-12-16 · migracion-administracion (14)

Inicio 13:50 CDMX en su propio worktree. API, base y trámites del operador con subagentes de Claude; las tres pantallas con agentes de herdr.

La primera verificación completa falló en tres pruebas de la web: el paquete principal pasaba de 500 000 bytes, la lista del menú no incluía el destino nuevo y una espera de un segundo no alcanzaba con la máquina ocupada. Una ruta que exporta algo más que `Route` no se divide: las vistas pasaron a `web/src/lib/ui/admin/`.

El ensayo de unión con la 24 mostró que la `0012` ocultaba a `monitorista` los eventos administrativos, contra la decisión N5 de `pantalla-bitacora`. Se quitó ese filtro.

Verificación final: 575 pruebas de Rust y 647 de la web, dos veces (quien integra y el revisor), y 240 casos de navegador. El revisor rompió el código a propósito en 28 puntos y las pruebas detectaron 27. [Entrega](impl_migracion-administracion.md) y [revisión](review_migracion-administracion.md). Quedan dos detalles menores por corregir (O1 y O2 de la revisión). Clerk real se prueba en la 17.


## 2026-12-16 · pantalla-bitacora (24)

Base, API y web en su propio worktree; consultas e índices con subagentes de Claude, la pantalla con agentes de herdr.

Hicieron falta cinco revisiones. La primera encontró que el filtro de fecha no usaba su índice con RLS. Las siguientes, textos que mostraban JSON, identificadores o códigos internos, y un arreglo que ocultaba lo que escribe una persona. La regla que quedó: lo que escribe una persona se muestra tal cual y solo los códigos conocidos llevan etiqueta.

Cada evento muestra a quién o a qué afecta (`entidad_nombre`), nunca el correo. Admin y monitorista ven lo mismo (N5).

Verificación final: 591 pruebas de Rust y 697 de la web por el revisor, y 264 casos de navegador. [Entrega](impl_pantalla-bitacora.md) y [revisión](review_pantalla-bitacora.md). Quedan cuatro detalles menores (M8, M9, M10 y M13).


## 2026-12-16 · migracion-notificaciones (12)

API y detector por una parte, campana por otra, en su propio worktree.

La base y la API pasaron la primera revisión sin bloqueos; la campana necesitó cuatro. Varios arreglos seguidos tapaban un caso y abrían otro (B7 a B9) hasta que se quitó la causa: el error de una marca vive en un solo estado y lo visible se calcula de él.

El margen del detector pasó de 500 a 10 000 ids, porque un alta de cientos de viajes que confirmaba tarde perdía avisos.

Verificación final sobre la unión con la 14 y la 24: 616 pruebas de Rust, 749 de la web y 280 casos de navegador. [Entrega](impl_migracion-notificaciones.md) y [revisión](review_migracion-notificaciones.md). Quedan tres detalles menores (N16 a N18), que resuelve la 23. Sin comprobar: el aviso de escritorio en un navegador real y la web con Clerk real.


## 2026-12-16 · enlace-publico-seguimiento (19)

Enlace con sesión, vista pública en la API, diálogo y página pública por cuatro partes, en su propio worktree.

La primera revisión encontró dos bloqueos: un token que no era UTF-8 no daba el 404 único ni contaba para el límite de peticiones, y el token viajaba en el `Referer` de los recursos de la página. La segunda repitió cada reproducción y aprobó.

El servidor calcula el tramo en curso y lo manda junto con el permiso del mapa, porque sin horarios la página no puede deducirlo. La vista pública nunca dice «Sin GPS»: quien recibe el enlace no puede hacer nada con ese dato.

Verificación final: 684 pruebas de Rust, 800 de la web y 375 casos de navegador. [Entrega](impl_enlace-publico-seguimiento.md) y [revisión](review_enlace-publico-seguimiento.md). Quedan seis detalles menores (A a F de la revisión), que resuelve la 20, junto con el mapa y la ETA.
# Sesión activa — supervisión leader (automatización cada 10 min)

feature: 15 portal / 16 importar / 20 mapa / 23 mensajes (paralelo, worktrees propios)
inicio: 2026-12-17 (relevo de Claude por límite de cuota; leader en OpenCode)
plan:
  - Cerrar 15, 16, 20, 23 con revisión independiente aprobada y fusionar a main local en orden 0015 → 0017 → 0018 → 0021/0022
  - Seguir con la 18 motor-reglas; 17 y 21 NO se implementan sin el humano
estado: in_progress (las 4 en sus worktrees; main sigue 17/24 done)

## Corrida 2026-12-17 ~12:17 (automatización)
- Revisado: herdr w5, 3 init.sh vivos (mapa-20 63 min, mensajes-23 48 min, importar-16 32 min, todos en cargo test por contención de CPU).
- oc3 (15): web del hallazgo L en verde (59 pruebas); suites API del portal siguen en segundo plano; commitea al terminar. Sin commit todavía.
- Sin veredictos nuevos asentados (20: solo código aprobado; 23: CAMBIOS de la vuelta anterior, re-revisión en curso).
- Nada despachado esta corrida: no cabe otro init.sh y cada agente tiene su turno en vuelo. Reserva: agy (re-revisión 15), sq2.
- No asignado: tracker-sq1 (bloqueado, encargo obsoleto de la 19).
- Nota: apareció .pnpm-store/ sin trackear en la raíz de main; revisar en limpieza posterior.

## Corrida 2026-12-17 ~12:27 (automatización)
- 15 commiteada: cf36453 (guardas hallazgo 4, R48) y d58d6d1 (hallazgo L, R53/R62). Despachada re-revisión paso 3 focalizada a tracker-agy (sin init completo: hay 2 vivos).
- 20: agy2 asentó veredicto final CAMBIOS — init.sh cayó solo en convivencia_escritura.rs::r12 por POST /gps/ingesta (401 esperado, sin excepción en la prueba). Despachada corrección de la prueba a tracker-oc3; notas menores quedan.
- Vivos: init 23 (58 min) e init 16 (42 min) en cargo test. oc2/agy2 reanudan solos al terminar su shell.
- Reserva: sq2. Bloqueado intacto: sq1.

## Corrida 2026-12-17 ~12:37 (automatización)
- 20: oc3 commiteó el arreglo de convivencia (109878f). Despachada verificación focal a agy2 (suite convivencia_escritura en tracker_dev_20); init completo repetido irá cuando haya slot.
- 23: el init de re-revisión murió a los 3600 s por timeout de la herramienta (sin fallas); oc2 lo relanzó con margen mayor, corriendo.
- 16: el init de oc4 cayó por crash del PostgreSQL 5433 (UnexpectedEof al crear bases, en recuperación); oc4 espera y repite. Ojo: saturación bajo load alto.
- 15: agy con Vitest verde (1064); sus suites portal siguen en fondo. Avisado: si hay mismatch de checksum en tracker_rev15, recrearla como hizo oc3 con tracker_dev_15 y repetir antes del veredicto paso 3.
- Sin inits nuevos lanzados por el leader: 2 vivos (23, 16).

## Corrida 2026-12-17 ~12:47 (automatización)
- 15: agy asentó Re-revisión Paso 3 APROBADO sobre d58d6d1 (focalizadas: 140 portal_* + 1064 Vitest en verde). Falta ./init.sh completo en d58d6d1 (prioridad 1 de slot, agy, tracker_rev15:5435, E2E 4183) antes de fusionar.
- 20: agy2 actualizó veredicto a PENDIENTE DE init completo (bloqueante corregido en 109878f, focal verificada). Init repetido tras el de la 15.
- Vivos: init 23 relanzado (18 min, oc2 espera su shell) e init 16 repetido tras crash PG 5433 (6 min, oc4 trabajando).
- Orden de fusiones a main (estricto por migraciones): 15 → 16 → 23 → 20, aunque se aprueben en otro orden. Nada despachado esta corrida: sin slot de init.

## Corrida 2026-12-17 ~12:57 (automatización)
- 23 APROBADA: oc2 asentó Veredicto final APROBADO (review_mensajes-viaje.md:142) tras init completo en verde sobre 731b67d. Su fusión espera el orden (después de 15 y 16).
- Vivo solo el init de la 16 (299135, ~10 min, tercer intento de oc4 tras crash PG 5433). Sin slot libre: el init completo de la 15 (agy) sigue primero en cola, luego el de la 20 (agy2).
- Reserva: oc3, sq2, oc2. Nada despachado esta corrida por la regla de un init a la vez.

## Corrida 2026-12-17 ~13:07 (automatización)
- Sin cambios mayores: el init de la 16 (oc4, tercer intento) sigue en cargo test (~20 min, sano tras el crash del PG 5433; load bajó a ~5). Sin review de la 16 todavía.
- Cola intacta: al liberarse el slot → init completo de la 15 con agy (tracker_rev15:5435, E2E 4183, sobre d58d6d1); después init de la 20 con agy2; fusiones en orden 15 → 16 → 23 → 20.
- Nada despachado esta corrida.

## Corrida 2026-12-17 ~13:17 (automatización)
- 16 APROBADA: oc4 asentó Veredicto APROBADO tras init completo (review_migracion-importar-informes.md). Su init ya no corre; sin inits vivos.
- Despachado a tracker-agy: ./init.sh completo de cierre sobre d58d6d1 (tracker_rev15:5435, E2E 4183, JOBS=4). Al aprobar, fusionar 15 a main local primero (orden estricto), luego 16, 23 y el init de la 20 con agy2 en el siguiente slot.
- Reserva: oc3, sq2, oc2, agy2 (20 pendiente de slot).

## Corrida 2026-12-17 ~13:27 (automatización)
- Init de cierre de la 15 corriendo (418253, ~10 min, solo vivo). Veredicto paso 3 completo aún no asentado.
- Al aprobar: fusionar 15 → init harness-only en main → feature_list/STATUS (18/24) → grafo → borrar portal-15/api/target; luego 16 y 23 en orden; init de la 20 con agy2 en el slot siguiente.
- Nada despachado esta corrida.

## Corrida 2026-12-17 ~13:47 (automatización)
- El primer init de cierre de la 15 murió por mismatch de checksum (la 0015 cambió). agy quedó blocked en su diálogo de permiso para DROP/CREATE de tracker_rev15 en tracker-pruebas-15: el leader aprobó "Yes, run command" una sola vez (base de prueba por feature, permitido; sin tocar contenedores).
- agy recreó la base y relanzó ./init.sh completo sobre d58d6d1 (5435, E2E 4183); sigue corriendo, único init vivo. Veredicto paso 3 completo al terminar.
- Nada más despachado: sin slot de init hasta que cierre la 15.

## Corrida 2026-12-17 ~14:47 (automatización) — CIERRE DE LA 15
- La 15 quedó fusionada a main local (merge ca08037, solo chocó progress/current.md, resuelto con la bitácora del leader), harness-only en verde, feature_list en done y STATUS en 18/24 (commits 65dc187 grafo + 3a7e3ac docs). Borrado portal-15/api/target.
- Previsualizaciones: portal→main sin conflictos; importar sobre portal trae 28 conflictos de base vieja (se resuelven al fusionar de verdad con base correcta); mensajes y mapa sobre main, sin conflictos.
- 20: su init repetido cayó en entorno_dev::r8 porque tracker_dev_20 no tenía la 0022. Despachado a agy2: sqlx migrate run de la 22 en esa base + init completo repetido.
- Sigue: fusionar 16 (con resolución de conflictos) y 23 en orden; init de la 20 corriendo con agy2.

## Corrida 2026-12-17 ~14:57 (automatización)
- Main en a5abae6 (bitácora commiteada), 18/24. La 20: agy2 aplicó la 0022 a tracker_dev_20 y repite el init completo (único vivo).
- Despachada a oc4 la unión de prueba de la 16 en worktree integracion-16 (rama integracion/importar-16 desde main): resolver conflictos conservando portal (cf36453/d58) e importar, regenerar contrato/routeTree y focalizadas, sin init completo. Al entregar limpia, el leader la fusiona a main y marca la 16 done; después la 23.

## Corrida 2026-12-17 ~15:07 (automatización)
- La 20 volvió a caer en el init repetido por infraestructura: entorno_dev r8_compose (contenedor db unhealthy). Diagnóstico: al DB tracker (5433) le faltaba la migración 0015 aplicada (15/16; su fila quedó success=false). Sin recrear contenedores: la 0015 ya estaba aplicada en objetos y su fila quedó success=true con checksum correcto (verificado: 16/16, ninguna faltante, tracker-db-1 healthy estable).
- Despachado a agy2: repetir ./init.sh completo de la 20 (único init, con la 0022 ya aplicada en tracker_dev_20).

## Corrida 2026-12-17 ~15:17 (automatización)
- 20: agy2 relanzó el init (task-198, fuera de sandbox); mientras corre vio 5 fallos de esquema_paridad por definiciones de esquema (probable lista de tablas nativas sin gps_equipos) y los investiga. Si confirma, va corrección en la rama mapa (theo: esquema_paridad/indices) antes de aprobar.
- 16: oc4 corre las focalizadas de la unión en integracion-16 (importar + portal + esquema + entorno, en tracker_dev_16_integracion). Merge aún sin commitear en esa rama.
- Nada despachado esta corrida: ambos agentes en curso correcto.

## Corrida 2026-12-17 ~15:27 (automatización) — CIERRE DE LA 16
- La 16 quedó fusionada a main local desde la unión de prueba integracion-16 (merge 462f82c de oc4, conflictos resueltos conservando cf36453/d58): merge 7b758c2 sin conflictos en main, harness-only en verde, feature_list en done y STATUS en 19/24 (commit 6d78b88, grafo regenerado). Borrados importar-16/api/target, integracion-16/api/target y la caché target-16-oc4-paridad.
- La 20 sumó un tercer tropiezo de entorno: ya con 0022 aplicada y db healthy, su init cayó en esquema_paridad (5 failed) por no excluir gps_equipos y ubicaciones como nativas. Veredicto CAMBIOS de agy2 asentado.
- Despachada la corrección a oc3 (listas de esquema_paridad/indices en mapa-20 + suites en verde + commit R2). Tras su commit, agy2 repetirá el init completo en el siguiente slot.
- Sigue: fusionar la 23 (ya aprobada; su rama trae la 15, entra después de la 16 ya en main) y cerrar la 20.
- oc4 sigue con la unión de prueba de la 16 en integracion-16.

## Corrida 2026-12-17 ~14:07 (automatización)
- El init relanzado de la 15 volvió a morir por checksum: la recreación previa con psql no registró migraciones en _sqlx_migrations. agy quedó blocked otra vez pidiendo DROP/CREATE tracker_rev15 + sqlx migrate run; el leader aprobó una vez (opción 1).
- agy recrea con sqlx y relanza el init completo de cierre sobre d58d6d1. Único init en curso; veredicto paso 3 completo al terminar para fusionar la 15.
- Disco: 145 GB libres (68%); los targets se regeneraron con los inits (se borran al cerrar cada feature).

## Corrida 2026-12-17 ~14:17 (automatización)
- Init de cierre de la 15 corriendo (~8 min, único vivo, tercer intento ya con sqlx migrate correcto). Veredicto paso 3 completo aún sin asentar.
- Nada despachado: sin slot de init hasta que cierre la 15.

## Corrida 2026-12-17 ~14:27 (interactiva, a petición del humano)
- El humano no veía agentes trabajando en herdr: solo agy tenía tarea en fondo (su estado herdr queda idle/done aunque la tarea corre). Se relaja a máx. 2 init completos en paralelo.
- Despachado: agy2 → init completo repetido de la 20 (tracker_dev_20:5437, E2E 4188); oc2 y sq2 → previsualización de fusiones con git merge-tree (solo lectura, sin compilar).
- 15: el init completo de agy terminó en verde (8m34s); Playwright E2E 4183 sigue en su panel. Al cerrar Playwright, agy asienta el Paso 3 completo y sigue la fusión en orden.

## Corrida 2026-12-17 ~15:37 (automatización)
- Fusión de la 23 en curso: 9 conflictos resueltos por unión (módulos db/domain/comun, README 0017+0018, bitacora.ts/test con ambas etiquetas, auth_rls con conteo bitacora_eventos=10 y tablas de mensajes+importar); openapi/tipos regenerados con pnpm generar:api. Focalizadas (auth_rls, mensajes_avisos, mensajes_campana, bitacora.test) corriendo en segundo plano; el commit de merge va al pasar.
- 20: agy2 repite el init completo sobre aedcca0 (esquema_paridad ya corregido por oc3); sigue en cargo test.

## Corrida 2026-12-17 ~15:47 (automatización) — CIERRE DE LA 23
- Focalizadas de la fusión en verde: auth_rls 16, mensajes_avisos 13, mensajes_campana 15. bitacora.test.ts no cargaba por un cierre faltante en la unión (it de importar sin su }); corregido e inserto: 29/29 en verde.
- Merge de la 23 commiteado (b118df5) tras resolver los 9 conflictos por unión y regenerar openapi/tipos. Cierre: feature_list done, STATUS 20/24 (bcd71db), grafo regenerado, borrados mensajes-23/api/target y la caché ~/.cache/tracker-copias/mensajes-23. Disco: 272 GB libres (39% usado).
- 20: tercer init de agy2 corriendo (~17 min, suites de integración pasando); veredicto final al terminar. Después sigue la 18.

## Corrida 2026-12-17 ~15:57 (automatización)
- 20: tercer init de agy2 sigue en cargo test (~18 min, único vivo). Veredicto final pendiente de esa corrida; al aprobar, fusión de la 20 a main (resolverá contra el portal ya corregido en main) y arranque de la 18.
- Nada despachado esta corrida.

## Corrida 2026-12-17 ~15:57 (automatización) — salud del compose
- La 20 cayó por cuarta vez, otra vez entorno_dev r8_compose: tracker-db-1 regresó a unhealthy porque el repo creció a 18 migraciones (0017+0018) y la imagen solo trae 16 en /migraciones, mientras la base tracker tenía 16 aplicadas. Arreglo sin recrear contenedores: db/migrations copiado a /migraciones en el contenedor, 0017 y 0018 aplicadas a la base tracker con su registro sqlx (checksum SHA-384). Resultado: 18/18 y tracker-db-1 healthy estable. Lección: el healthcheck migraciones-al-dia exige resincronizar imagen o base al agregar migraciones; rebuild de la imagen queda para la 21.
- Despachado: agy2 repite el init completo de la 20 (4.º intento, causas de entorno resueltas); oc2 previsualiza la fusión de la 20 sobre main; oc3 prepara la verificación de bloqueos de la 18 en todo-union (solo lectura).

## Corrida 2026-12-17 ~16:07 (interactiva: acelerar)
- A petición del humano: máximo paralelismo. Despachado: oc2 unión de prueba 20 en integracion-20 (resolver ~25 conflictos contra main actual conservando portal/0017/0018 y todo el mapa; regenerar contrato; focalizadas); oc4 arranque de la 18 en feat/motor-reglas (migración 0019 + dominio/casos, encargos 1-2); sq2 plan web/SSE de la 18 en todo-union (solo documento). oc3 sigue con bloqueos 18; agy2 con el init repetido de la 20 (4.º intento, único init completo vivo: los demás solo focalizadas).
- sq1 sigue bloqueado (herdr rechaza prompts): se deja fuera.

## Corrida 2026-12-17 ~15:47
- 20: el init de agy2 cayó en calidad.rs::ci_cargo_deny (espera la llamada registrada "cargo deny --manifest-path api/Cargo.toml"). Verificado por el leader en shell normal dentro de mapa-20: la prueba pasa (1 passed). Era el PATH del sandbox de agy, no el código. agy2 repite el init con entorno normal explícito (bash -lc, PATH completo, which cargo/pnpm primero).
- oc2: unión de prueba 20 en integracion-20 en curso (merge a medio resolver en el árbol). oc4: implementación 18 en motor-18 (0019 ya creada, en curso). oc3 y sq2 terminaron su preparación de la 18 (bloqueos-resueltos.md y web-sse-plan.md en todo-union).

## Corrida 2026-12-17 ~15:57 (automatización)
- 20: quinto intento de init con agy2 corriendo (~7 min, entorno normal ya corregido; calidad pasa en shell normal verificado por el leader). Veredicto al terminar.
- oc2: unión integracion-20 a medio resolver (merge en curso). oc4: motor-18 en curso (0019 creada, domain/reglas en desarrollo). oc3/sq2 libres tras su preparación 18.
- Nada despachado esta corrida.

## Corrida 2026-12-17 ~16:07 (automatización)
- oc2 commiteó la unión de prueba de la 20 en integracion-20 (b507993, limpia): mapa 0021/0022 sobre main con portal/0017/0018 conservados. Su init completo va cuando agy2 cierre el suyo en mapa-20 (sigue corriendo, ~17 min, quinto intento con entorno corregido).
- oc4: motor-18 con 3 commits (0019, dominio de las 4 reglas, fix FK de alertas/acciones) y casos/db/reglas en desarrollo.
- Nada despachado: la fusión de la 20 espera aprobación con init en verde (primero en mapa-20 por agy2, luego init completo sobre integracion-20 con oc2).

## Corrida 2026-12-17 ~16:17 (automatización)
- 20: quinto init de agy2 sigue corriendo (~27 min, único vivo; primeras fases ya verdes con el entorno corregido). Veredicto al terminar; si aprueba, init completo sobre integracion-20 con oc2 y fusión a main.
- oc4: motor-18 suma commits (job de evaluación cada minuto con dedupe/auto-resolución; rutas y main en cableado).
- Nada despachado esta corrida.

## Corrida 2026-12-17 ~16:27 (automatización)
- 20: quinto init sigue en cargo test (~37 min). Veredicto pendiente al cierre; sin slot para el init de integracion-20 aún.
- oc4: motor-18 cableando rutas/main/openapi tras los commits de migración, dominio y job.
- Nada despachado esta corrida.

## Corrida 2026-12-17 ~16:13 (interactiva)
- La 20 quedó APROBADA: quinto init de agy2 en verde (salida 0 en 39m31s, Vitest 1133/1133). Veredicto final APROBADO asentado en review-20.md (quedan 2 notas menores).
- Despachado a oc2: init completo sobre integracion-20 (b507993) con base tracker_dev_20_integracion nueva en 5437 (20 migraciones), E2E 4189. Al pasar: el leader fusiona integracion-20 a main y cierra la 20 (21/24).
- oc4 quedó idle tras su turno en motor-18 (revisar su cierre en la siguiente corrida).

## Corrida 2026-12-17 ~16:20 (interactiva: acelerar)
- A petición del humano: máximo paralelismo. Despachado: oc4 web de la 18 en motor-18 (encargos 3-4 + web-sse-plan); oc3 revisión independiente de la API de la 18 ya commiteada (solo lectura + focalizadas reglas_*/entorno_dev, veredicto en review-motor-api.md); agy2 auditoría de la unión b507993 (solo lectura); sq2 actualización documental para la 17 en todo-union; agy plan de revisión final de la 18 (review-plan.md). oc2 sigue con el init completo sobre integracion-20.

## Corrida 2026-12-17 ~16:27 (automatización)
- Unión 20: auditoría de agy2 SIN HALLAZGOS BLOQUEANTES (b507993 conserva cf36453/d58, 0017, 0018 y trae completo el mapa; auth_rls cuenta bitacora_eventos=11 con las cuatro features). Init completo sobre integracion-20 sigue corriendo con oc2.
- 18: oc3 corre focalizadas reglas_* en segundo plano para su veredicto de API; oc4 trabaja web/rutas en motor-18. Sq2 (documento 17) y agy (review-plan 18) terminaron su preparación.
- Nada despachado esta corrida.

## Corrida 2026-12-17 ~16:37 (automatización)
- Unión 20: init completo de oc2 sigue corriendo (~14 min). Al pasar: fusión integracion-20 a main y cierre de la 20 (21/24).
- 18: oc3 espera sus focalizadas reglas_* en segundo plano para el veredicto de API; oc4 sumó commit 4f3af40 (la acción expone su viaje) y sigue con la web (estados/filtros/cola).
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización)
- Unión 20: init completo de oc2 sigue corriendo. 18: oc3 espera sus focalizadas reglas_* (compilando en segundo plano bajo contención) para el veredicto de API; oc4 sigue con la web (PanelReglas y tipos en curso).
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización)
- Unión 20: init completo de oc2 sigue corriendo (~34 min). Al pasar: fusión a main y cierre de la 20.
- 18: oc4 continúa la web (PanelReglas/tipos regenerados); oc3 en cierre de su veredicto de API tras focalizadas.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización)
- 18: oc3 asentó Veredicto APROBADA la parte API (review-motor-api.md, con observaciones menores; rutas/SSE/en_riesgo son parte 2). oc4 commiteó panel del motor + diálogo de propuesta (b58e22e) y fix de edición de regla (8e23584); sigue con notificaciones/SSE en web.
- Unión 20: init completo de oc2 sigue corriendo (~44 min). Al pasar: fusión integracion-20 a main y cierre de la 20.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2, a petición del humano)
- Nueva automatización "Leader tracker w5 — hasta 24/24" (aut_28640558) reemplaza a la anterior: mismo cadence 10 min, ahora corre hasta cerrar todo lo ejecutable localmente (20 → 18 → 17 local → 21 local). Permite recrear db/legacy-db SIN -v solo si un healthcheck lo exige; máx. 2 init completos vivos. Los pasos de producción (ventana de corte real, PHP apagado, MariaDB archivada, Clerk/GPS/datos reales) quedan como checklist del humano en STATUS/produccion-pendiente; no se marcan done criterios que exigen producción.

## Corrida 2026-12-17 (interactiva: alcance final)
- El humano confirmó: la automatización termina todo lo ejecutable (casi todo); su parte queda reducida a los pasos de producción/datos al final. Despachado a sq2 preparar progress/pendiente-humano-final.md (checklist exacta Clerk/GPS/ventana/Hostinger/Dokploy desde security.md, stack §6.2/§6.6, produccion-pendiente y STATUS).
- En vuelo: init completo de integracion-20 con oc2 (~52 min); oc4 con la web/SSE de la 18.

## Corrida 2026-12-17 (automatización v2 #1)
- Unión 20: el primer init de oc2 murió por timeout de herramienta (~60 min, sin veredicto); oc2 lo relanzó con margen mayor y sigue corriendo. Al pasar: fusión a main y cierre 21/24.
- sq2 terminó progress/pendiente-humano-final.md en todo-union (checklist exacta post-cierre). oc4 sigue con la web/SSE de la 18.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #2)
- Unión 20: dos corridas previas de oc2 pasaron todas las pruebas (cargo 1173, Vitest 1283) y cayeron solo en el paso de formato sobre los mod.rs/README resueltos; ya corregidos y relanzada la corrida completa (único init vivo). Ojo al fusionar: verificar que los fixes de formato queden commiteados en integracion-20 antes del merge.
- 18: oc4 sigue con la web (notificaciones/SSE) sin commits nuevos desde 8e23584.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #3)
- Unión 20: tercera corrida de init corriendo (~12 min). Los fixes de formato están sin commitear en integracion-20; se le dejó a oc2 la instrucción de commitearlos con el informe al terminar (requisito antes de fusionar).
- 18: oc4 commiteó la web SSE (7dabc05) y sigue con pruebas web; el review-motor-api.md de oc3 sigue sin commitear en motor-18 (entrará con el cierre).

## Corrida 2026-12-17 (automatización v2 #4)
- Unión 20: tercera corrida de init sigue (~22 min). Formato+informe se commitean al cerrar (instrucción dada a oc2).
- 18: web terminada y commiteada por oc4 (bc09cf1). Despachada la revisión final independiente a tracker-agy: init completo en motor-18 (segundo init en paralelo, dentro del límite de 2) y veredicto en progress/review_motor-reglas.md que deja commiteado.
- Nada más despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #5)
- Unión 20: init de oc2 sigue (~32 min, único formato ya corregido en árbol sin commitear). Motor 18: init de revisión final de agy en curso (~9 min, segundo en paralelo). Al pasar ambos: fusión de la 20 primero, cierre 21/24; luego 18 (22/24).
- Nada despachado esta corrida (límite de 2 inits alcanzado).

## Corrida 2026-12-17 (automatización v2 #6)
- Unión 20: init sigue (~42 min). Motor 18: init de revisión final de agy sigue (~19 min). Ambos agentes esperan su shell en segundo plano.
- Nada despachado (2 inits vivos = límite).

## Corrida 2026-12-17 (automatización v2 #7)
- Unión 20: init sigue (~52 min, bajo contención con el init del motor). Motor 18: init de revisión sigue (~29 min). Ambos agentes esperan su shell.
- Nada despachado (2 inits vivos).

## Corrida 2026-12-17 (automatización v2 #8)
- Motor 18: el init de revisión de agy cayó en convivencia_escritura::r12 — PATCH /acciones/1 da 422 antes de la revisión de fase (debe ser 503 solo_lectura). agy documenta la evidencia completa (Vitest/Playwright en curso). Despachada la corrección a oc4: fase antes de validar en todas las escrituras del motor + focalizadas.
- Unión 20: init de oc2 sigue (~62 min, ya pasó el timeout de herramienta anterior sin morir).

## Corrida 2026-12-17 (automatización v2 #9)
- 18: oc4 commiteó la corrección (ec68e2e, fase antes de validar, R25) y el veredicto CAMBIOS de agy quedó asentado (ff95f6e). Despachada a agy la repetición del init completo de revisión (segundo init en paralelo).
- Unión 20: init de oc2 sigue (~72 min, único formato ya corregido en árbol sin commitear; se commitea con el informe al cerrar).

## Corrida 2026-12-17 (automatización v2 #10)
- Unión 20: init sigue (~82 min, contención con el init del motor). Motor 18: init repetido de agy en curso (~10 min).
- Nada despachado (2 inits vivos).

## Corrida 2026-12-17 (automatización v2 #11)
- Unión 20: init sigue (~92 min, contención con el init del motor). Motor 18: init repetido de agy sigue (~20 min).
- Nada despachado (2 inits vivos).

## Corrida 2026-12-17 (automatización v2 #12) — CIERRE DE LA 20
- La unión integracion-20 cerró su init en verde (informe de oc2) y la auditoría de agy2 fue sin hallazgos bloqueantes. Fusionada a main (c44632c, sin conflictos): feature_list done, STATUS 21/24 (1a37eb7), grafo regenerado, borrados mapa-20/api/target, integracion-20/api/target y la caché mapa-20-integracion. Disco 45% usado.
- 18: agy asentó CAMBIOS en su segunda revisión (bc09cf1): falta la Parte 2 de API (rutas/casos definitivos, en_riesgo, SSE real, R19), 3 fallos en DialogoAvisoOperador.test, trazabilidad y formato del README. Despachada la implementación completa a oc4 con esos hallazgos.

## Corrida 2026-12-17 (automatización v2 #13)
- 18: oc4 implementa la Parte 2 (commits de esquema nativo sin FK/ci_ai; casos/reglas y db en curso).
- Preparación 17 en paralelo (solo docs): sq2 inventario de equivalencia endpoint por endpoint en todo-union; oc2 plan del ensayo local de corte. La implementación de la 17 arranca cuando la 18 cierre.

## Corrida 2026-12-17 (automatización v2 #14)
- 18: oc4 sigue en la Parte 2 (casos/reglas, db, R19 en curso; sin commits nuevos desde 19:09).
- 17 prep: sq2 terminó inventario-equivalencia.md y oc2 ensayo-plan.md en todo-union. Despachado a agy2 el inventario prep de la 21 (skills temporales, referencias legacy/importador, checklist §6.6).

## Corrida 2026-12-17 (automatización v2 #15)
- 18: oc4 commiteó la Parte 2 completa (casos eac388d, rutas/en_riesgo/SSE/R19 9033bb9, trazabilidad+arquitectura 3ff911d). Despachada a agy la tercera revisión final con init completo en motor-18; al aprobar, fusión y cierre 22/24.
- agy2 terminó prep-inventario.md de la 21 en todo-union.

## Corrida 2026-12-17 (automatización v2 #16)
- 18: tercer init de revisión de agy en curso (~10 min, único vivo) sobre la Parte 2 ya commiteada. Al aprobar: fusión a main y cierre 22/24; si sale CAMBIOS, correcciones a oc4.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #17)
- 18: tercer init de revisión de agy sigue (~20 min). Al aprobar: fusión a main y cierre 22/24; si sale CAMBIOS, correcciones a oc4.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #18)
- 18: tercer init de revisión de agy sigue (~30 min). Veredicto al terminar.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #19)
- 18: el tercer init de agy murió/terminó sin veredicto nuevo y lo relanzó (nuevo PID, ~4 min). oc4 trabaja sobre eventos.rs en el mismo worktree (turnos cortos coordinados vía commits previos).
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #20)
- 18: init relanzado de agy en curso (~14 min); oc4 con ajuste sin commitear en routes/eventos.rs. Veredicto al cerrar; si trae CAMBIOS menores, correcciones cortas y repetición.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #21)
- 18: init relanzado de agy sigue (~24 min); oc4 con ajustes sin commitear en eventos.rs y reglas_sse.rs. Veredicto al cerrar; cualquier resto va como corrección corta y repetición final.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #22)
- 18: oc4 commiteó fixes SSE (703d4d5 respuesta sin expect/supresión tras descartar/conteos acotados, bc1d5de style). El init de agy sigue sobre la corrida anterior; su veredicto puede venir ya superado por estos fixes — si sale CAMBIOS por código anterior, agy repetirá focalizada de lo corregido sin init completo nuevo si basta.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #23)
- 18: la tercera sección del review de agy cita bc09cf1 con evidencia idéntica a la segunda corrida, pese a correr sobre HEAD posterior (Parte 2 commiteada en 9033bb9/eac388d, fix de fase ec68e2e, formato b35382d). Se le pidió rehacer la sección con la salida real de su corrida + focalizadas de confirmación (convivencia_escritura, DialogoAvisoOperador, format --check) sobre bc1d5de.

## Corrida 2026-12-17 (automatización v2 #24)
- 18: tercera corrida de agy asentada con evidencia real (551da14): todo resuelto (Parte 2, convivencia, esquema, DialogoAviso 11/11, Vitest 1231/1231, formato) EXCEPTO el contrato OpenAPI/TS sin regenerar tras 9033bb9 (importaciones_paridad r41 + lectura_openapi r27). Despachada la regeneración + verificación focal + traceability status a oc4; tras su commit, agy repetirá el init completo.

## Corrida 2026-12-17 (automatización v2 #25)
- 18: oc4 regeneró el contrato (f30f2a4) y cerró la trazabilidad en approved (3a592ba). Despachada a agy la cuarta corrida de revisión final con init completo; al aprobar, el leader fusiona feat/motor-reglas a main y cierra la 18 (22/24).

## Corrida 2026-12-17 (automatización v2 #26)
- 18: cuarta corrida de revisión de agy en curso (~10 min, único init vivo) sobre 3a592ba con el contrato ya regenerado. Veredicto al terminar.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #27)
- 18: la cuarta corrida de agy terminó su ./init.sh completo EN VERDE sobre 3a592ba (salida 0 en 16m01s; importaciones_paridad 3/3, lectura_openapi 8/8, reglas_* 28/28, Vitest 1231/1231). Playwright completo (616) en curso en su panel; al cerrar asienta veredicto (se espera APROBADO) y sigue la fusión a main (22/24).
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #28)
- 18: init completo ya en verde (reportado por agy); Playwright completo (616) sigue corriendo en su panel. Al cerrar: veredicto final en review_motor-reglas.md, commit de solo ese archivo, y el leader fusiona feat/motor-reglas a main (esperar conflictos menores en feature_list/STATUS/openapi; regenerar contrato tras fusionar).
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #29)
- 18: la cuarta sección de agy repite evidencia vieja de bc09cf1 pese a que su init sobre 3a592ba terminó en verde (16m01s, salida 0) y el leader verificó focalizadas en verde (convivencia 2/2, contrato 3/3+8/8, DialogoAviso 11/11, formato OK). Despachado a oc3: Playwright completo (616) en motor-18 + reescribir la sección con evidencia real y veredicto correcto, commiteando solo el review.

## Corrida 2026-12-17 (automatización v2 #30)
- 18: oc3 corre el Playwright completo (616) en motor-18 para cerrar la cuarta corrida con evidencia real; veredicto corregido al terminar. Si aprueba, el leader fusiona feat/motor-reglas y cierra la 18 (22/24).
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #31)
- 18: oc3 reescribió la cuarta corrida con evidencia real: init completo en verde (agy) y focalizadas verdes, PERO Playwright completo falló en 21 pruebas heredadas (inicio/despacho/viajes specs esperan la UI previa al PanelReglas R20 y al KPI/filtro En riesgo R16). Único bloqueante: actualizar esas expectativas + documentar en impl_motor-reglas.md. Despachado a oc4; tras su commit, oc3 verificará Playwright completo y asentará veredicto final.

## Corrida 2026-12-17 (automatización v2 #32)
- 18: oc4 actualizó inicio/despacho/viajes specs e impl_motor-reglas.md (sin commitear) y corre el Playwright completo de verificación. Al commitear en verde: oc3 repetirá Playwright focalizado/completo y asentará veredicto final para fusionar.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #33)
- 18: oc4 commiteó los specs e2e actualizados (1e60207) con Playwright completo 544 passed, 0 failed. Despachada a oc3 la verificación final independiente (repetir Playwright completo) y el veredicto final en review_motor-reglas.md (+ commitear review-motor-api.md). Al aprobar: fusión a main y cierre 22/24.

## Corrida 2026-12-17 (automatización v2 #34)
- 18: oc3 repite el Playwright completo como verificación independiente (en curso); al cerrar asienta el veredicto final y commitea review + review-motor-api. Si aprueba: fusión a main y cierre 22/24 en la siguiente corrida.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #36) — CIERRE DE LA 18
- La 18 quedó fusionada a main (merge 09b7ed9 de oc4 con los 24 conflictos resueltos conservando mapa+motor, contrato regenerado y focalizadas en verde sobre tracker_dev_20_integracion con la 0019 aplicada). Cierre: feature_list done, STATUS 22/24 (4563732), grafo regenerado, borrados motor-18/api/target y la caché target-motor18. Disco 36% usado.
- Despachada a oc4 la implementación local de la 17 en feat/migracion-corte (worktree corte-17): ensayo sintético completo, reversa probada, decisiones Sheets/Make y retiros por endpoint, traceability al día. Revisor independiente después (oc3).

## Corrida 2026-12-17 (automatización v2 #37)
- 17: oc4 creó feat/migracion-corte desde main (4563732) y ya commiteó la migración 0020 (captura de ventana, plazos, cotejo y conciliación), la captura 0023 tras 0021/0022 y el reporte del importador con ambas sumas. Sigue con ensayo/reversa/decisiones.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #38)
- 17: oc4 commiteó ensayo local completo con conteos (a27318d), reversa CLI completa (2044665) y decisiones Sheets/Make + retiros + trazabilidad (0f98bab). Despachada la revisión independiente a oc3 (espera cierre limpio de oc4, init completo propio, veredicto en progress/review_migracion-corte.md).

## Corrida 2026-12-17 (automatización v2 #39)
- 17: oc4 cerró su entrega (19ecca3 style/clippy). oc3 corre el init completo de revisión en corte-17; veredicto al terminar. Al aprobar: fusión local, criterio done honesto (producción queda en checklist) y arranque de la 21.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #40)
- 17: init de revisión de oc3 sigue (~13 min). Veredicto al cerrar.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #41)
- 17: init de revisión de oc3 sigue (~23 min). Veredicto al cerrar.
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #42)
- 17: el init de revisión de oc3 murió sin veredicto y lo relanzó (nuevo PID, corriendo). Se espera su cierre para veredicto y fusión local.
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #43)
- 17: init relanzado de oc3 sigue corriendo (~13 min). Veredicto al cerrar.
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #44)
- 17: el init de revisión de oc3 va en su tercer intento (los dos anteriores murieron sin veredicto, patrón de timeout de herramienta; el actual lleva ~9 min).
- Nada despachado esta corrida.

## Corrida 2026-12-17 (automatización v2 #45)
- 17: oc3 asentó CAMBIOS con un solo bloqueante de formato (rustfmt en domain/corte.rs:222,234,244); todo lo demás verde en su init (cargo test completo, Vitest 1301/1301, criterios locales cumplidos según su tabla; producción queda checklist). Despachado el arreglo de formato a oc4; tras su commit, oc3 repetirá el init completo.

## Corrida 2026-12-17 (automatización v2 #46)
- 17: oc4 commiteó el formato (9c4ad65). Despachada a oc3 la segunda corrida completa (init + Playwright + auditoría, etapas que no alcanzó la primera) y veredicto final en review_migracion-corte.md.

## Corrida 2026-12-17 (automatización v2 #47)
- 17: segunda corrida de revisión de oc3 en curso (~10 min, único init vivo) sobre 9c4ad65. Veredicto final al cerrar.
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #48)
- 17: segunda corrida de oc3 sigue (~20 min). Veredicto final al cerrar; si aprueba, fusión local y criterio done honesto (producción en checklist).
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #49)
- 17: segunda corrida de oc3 sigue (~30 min). Veredicto final al cerrar.
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #50)
- 17: el segundo intento de init de oc3 también murió sin veredicto (~30 min, patrón timeout); va en el tercer intento. Se le indicó lanzar desacoplado con nohup+log y monitorear por sondeo para que ningún timeout de herramienta lo mate.

## Corrida 2026-12-18 (automatización v2 #51)
- 17: el init desacoplado de oc3 (run3, log en ~/.cache/tracker-copias/corte17-init-run3.log) terminó en verde exit 0. Playwright completo en curso también desacoplado (corte17-playwright.log). Al cerrar: veredicto segunda corrida en review_migracion-corte.md; si APROBADO (criterios locales), fusión local y done honesto (producción en checklist).
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #52)
- 17: Playwright completo de oc3 en curso (~528/616 pasando, sin fallos hasta ahí). Al cerrar: reescribe la segunda corrida con veredicto final; si APROBADO, el leader fusiona feat/migracion-corte a main con el criterio done honesto (producción en checklist).
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #53) — CIERRE DE LA 17
- 17 fusionada a main (7958824, sin conflictos), cerrada 23/24 (f6d2908 + a79a535 STATUS corregido y harness en verde): alcance local aprobado (ensayo sintético, reversa, decisiones Sheets/Make, retiros); producción en checklist (precedente de la 11). Disco 37% usado.
- Despachada a oc4 la implementación local de la 21 en feat/migracion-limpieza (retirar sync/importador, legacy/ fuera, skills con skills-lock, stack-check/paridad/métricas/mapas; PHP/MariaDB producción intactos).

## Corrida 2026-12-18 (automatización v2 #54)
- 21: oc4 creó feat/migracion-limpieza desde main (a79a535) y commiteó el escenario de paridad directo en PostgreSQL (acd8f1e, R5); sigue con retiros de sync/importador/legacy y skills.
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #55)
- 21: oc4 commiteó remedición §6.3 + ensayo de respaldo MariaDB (c99f944), retiro de refrescar/importar/clerk heredado/reversa (bbb4a7c, cableado d4ce7cd) y migración 0024 que retira las tablas del importador (ecbdde4). Sigue en curso.
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #56)
- 21: oc4 adapta las suites al retiro del importador/sync (accesos, auth, calidad, clerk) con borrados en curso; legacy/ aún presente en limpieza-21 (retiro posterior en su orden).
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #57)
- 21: oc4 sigue adaptando suites a los retiros (sin commits nuevos desde ecbdde4); legacy/ aún presente en limpieza-21.
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #58)
- 21: oc4 commiteó la adaptación de pruebas sin importador (1e025ac) y reescribe tracker-local/init.config sin MariaDB legacy (compose de ensayo/fixtures/línea base eliminados del árbol en curso).
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #59)
- 21: oc4 commiteó el retiro de mysql/compose legacy/scripts de convivencia (b905fc1), docs sin referencias vivas (7677e01) y el retiro de submódulos legacy + .gitmodules tras etiqueta pre-limpieza-legacy (e088b29). Sigue adaptando pruebas (choque de id de siembra en auth_rls/convivencia_fase).
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #60)
- 21: oc4 cerró su entrega local (trazabilidad e informe 40cdfe7, grafo 8c037d5, clippy cbce721, fix volumes 486538e); pendiente solo producción según su informe. Despachada la revisión independiente a oc3 (init completo en tracker_dev_21, criterios §6.6 locales; skills a verificar contra prep-inventario).

## Corrida 2026-12-18 (automatización v2 #61)
- 21: init de revisión de oc3 corriendo (~7 min, único vivo) sobre 486538e. Veredicto al cerrar; al aprobar, el leader fusiona feat/migracion-limpieza y cierra la feature con criterio honesto (producción en checklist).
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #62)
- 21: init de revisión de oc3 sigue (~17 min). Veredicto al cerrar.
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #63)
- 21: oc3 preparó tracker_dev_21 con la 0024, quitó el resto vacío de legacy/ y lanzó el init desacoplado; verifica en ligero R3/R4/R7/R8 mientras corre.
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #64)
- 21: oc3 asentó CAMBIOS con un solo bloqueante (auth_usuario r13: INSERT duplicado contra la siembra del fixture escenario_postgres.sql, 23505 vinculos_clerk_pkey), todo lo demás verde/focalizado. Despachado a oc4 el arreglo idempotente ON CONFLICT DO NOTHING en ese INSERT (sin tocar el fixture) + suite en verde; tras su commit, oc3 repetirá el init completo.

## Corrida 2026-12-18 (automatización v2 #65)
- 21: oc4 commiteó el arreglo idempotente de r13 (fa74df8). Despachada a oc3 la segunda corrida completa de revisión (init desacoplado + Playwright + auditoría) y veredicto final en review_migracion-limpieza.md. Al aprobar: fusión a main y cierre honesto de la 21 (24/24 con producción en checklist).

## Corrida 2026-12-18 (automatización v2 #66)
- 21: segunda corrida de oc3 en CAMBIOS por un nuevo bloqueante acotado: convivencia_estado::r20 sigue manipulando importador_corridas, tabla retirada por la 0024 (42P01); el comportamiento actual ya lo cubre convivencia_fase. Despachada la adaptación a oc4 (conservar aserciones de método/sesión/rol/no-store, quitar manipulación y expectativas de atrasada/desconocida); tras su commit, oc3 repetirá el init completo.

## Corrida 2026-12-18 (automatización v2 #67)
- 21: oc4 commiteó la adaptación de convivencia_estado (e8636bc). Despachada a oc3 la tercera corrida completa de revisión (init desacoplado + Playwright + auditoría) y veredicto final en review_migracion-limpieza.md. Al aprobar: fusión a main y cierre honesto de la 21 (24/24 local; producción en checklist).

## Corrida 2026-12-18 (automatización v2 #68)
- 21: segunda corrida de oc3 en CAMBIOS por un fallo real nuevo y acotado: convivencia_rol_api::r25... exige 42501 en todas las tablas pero capacidad_escritura sí es legible por el rol limitado por diseño (rol-api.sql:60). Despachada a oc4 la exclusión de esa tabla en la sonda de comprobar_permisos + suite en verde; tras su commit, oc3 repetirá el init completo (tercera corrida).

## Corrida 2026-12-18 (automatización v2 #69)
- 21: oc4 commiteó la exclusión de capacidad_escritura en la sonda (1c6b7e0). Despachada a oc3 la tercera corrida completa de revisión (init desacoplado + Playwright + auditoría) y veredicto final en review_migracion-limpieza.md. Al aprobar: fusión a main y cierre honesto de la 21 (24/24 local; producción en checklist).

## Corrida 2026-12-18 (automatización v2 #70)
- 21: tercera corrida de oc3 en curso (~10 min, único init vivo) sobre 1c6b7e0. Veredicto final al cerrar.
- Nada despachado esta corrida.

## Corrida 2026-12-18 (automatización v2 #71)
- 21: init de la tercera corrida de oc3 ya terminó (sin proceso init vivo); Playwright completo en curso (~5 min). Veredicto final al cerrar.
- Nada despachado esta corrida.

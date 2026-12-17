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

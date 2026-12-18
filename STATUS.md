# tracker — Status

**Última actualización**: 2026-12-18
**Features completadas**: 24/24 (`feature_list.json`)
**Siguiente entrega local** — ninguna en código: el repo quedó completo en local (24/24); la producción queda en la checklist del humano (`progress/pendiente-humano-final.md`). [Continuar con Claude Code](#continuar-con-claude-code)
**En producción**: no

---

## Qué es este proyecto

Una sola app para el centro de monitoreo y los clientes de TRACKER MEXICO GPS
que reemplaza a la Bitácora y al Planificador de Flotas (PHP). El cliente
captura lo programado y monitoreo registra lo real, sobre el mismo viaje, con
seguimiento en vivo y acciones propuestas por reglas.

---

## Cómo arrancar

```bash
./init.sh --harness-only         # estado del harness
```

Los comandos de la app (`docker compose -f compose.dev.yml up -d db`,
`cargo run`, `pnpm dev`) existen a partir de `migracion-preparacion`
(ver `AGENTS.md` §9.4).

---

## Estado actual

- Monorepo creado con los dos repos viejos como
  submódulos y el harness SDD aplicado (`AlexisSM377/harness-ssd-template` @ `fc0e258`).
  Remoto desde el 2026-12-15: `TrackerMex/sistema-viajes-monitoreo` (público; ver el riesgo
  aceptado en `docs/security.md`).
- `docs/product.md` y `docs/visual-direction.md` aprobados; `docs/stack.md`
  aprobado y en `migrating` (aprobación dada en el chat el 2026-12-11).
- 24 features en `feature_list.json` (23 y 24 nuevas el 2026-12-15); `migracion-preparacion` **done** (2026-12-11),
  `migracion-importador`, `migracion-inventario-legacy` y `migracion-esquema-produccion`
  **done** (2026-12-14); `migracion-auth-roles` **done** (2026-12-15).
- Sistema de diseño (6) aprobado el 2026-12-16. Hay 43 requisitos verificados,
  una muestra en `/muestra.html` durante el desarrollo y capturas en
  `progress/sistema-de-diseno/`.
- Lectura de viajes (5) aprobada el 2026-12-16. Siete consultas de lectura,
  aislamiento por cliente, contrato OpenAPI y cliente web tipado. La paridad
  cubre 52 casos del PHP. El p95 local del listado fue 35.49 ms y el de
  detalle 2.99 ms sobre 73 154 viajes sintéticos.
- Inicio (7) aprobado el 2026-12-16. La pantalla de monitoreo reúne indicadores,
  un viaje destacado, búsqueda y cronograma. Los 21 requisitos tienen trazabilidad
  y hay 25 capturas en `progress/pantalla-inicio/`.
- Despacho y Viajes (8) aprobados el 2026-12-16. La cola, el resumen y el
  listado de monitoreo se consultan en modo de lectura. Hay ocho capturas
  en `progress/pantalla-despacho/` y trazabilidad de los 15 requisitos.
- Pantalla de detalle (9) aprobada el 2026-12-16. La consulta muestra incidencias y horarios por tramo.
  Las capturas están en `progress/pantalla-detalle-viaje/`.
- Mis viajes (10) aprobada el 2026-12-16. El portal reúne filtros por fecha, selección de viaje, horarios e incidencias en modo lectura.
  Las capturas están en `progress/pantalla-mis-viajes/`.
- Convivencia en lectura (11) aprobada para uso local. Ejecuta `bash scripts/tracker-local` y abre [Tracker](http://127.0.0.1:5174/). El selector de perfiles es exclusivo de este entorno. [Guía y evidencia](progress/impl_migracion-convivencia-lectura.md).
- Escritura de monitoreo (13) aprobada para uso local. En [Monitoreo local](http://127.0.0.1:5175/) se prueban cuatro perfiles con la API real sobre datos sintéticos. [Pruebas y capturas](progress/impl_migracion-escritura-monitoreo.md) y [revisión independiente](progress/review_migracion-escritura-monitoreo.md).
- Administración (14) aprobada para uso local: usuarios, clientes, asignaciones, bajas y trámites del operador. [Entrega](progress/impl_migracion-administracion.md) y [revisión](progress/review_migracion-administracion.md).
- Bitácora (24) aprobada para uso local: todos los eventos en una tabla con filtros en la URL. [Entrega](progress/impl_pantalla-bitacora.md) y [revisión](progress/review_pantalla-bitacora.md).
- Notificaciones (12) aprobada para uso local: la campana avisa a monitoreo de los viajes que capturan los clientes. [Entrega](progress/impl_migracion-notificaciones.md) y [revisión](progress/review_migracion-notificaciones.md).
- Enlace público de seguimiento (19) aprobado para uso local: una persona con permiso comparte un viaje sin pedir cuenta, elige qué se ve y lo puede apagar. [Entrega](progress/impl_enlace-publico-seguimiento.md) y [revisión](progress/review_enlace-publico-seguimiento.md).
- Portal del cliente (15) aprobada y fusionada a `main` local el 2026-12-17: el cliente_editor captura viajes y tramos programados con las guardas SQL del hallazgo 4, y la numeración real de tramos al corregir. [Revisión](progress/review_migracion-portal-cliente.md).
- Importar e informes (16) aprobada y fusionada a `main` local el 2026-12-17: importación de la programación desde Excel con errores por fila, informes guardados con PDF/CSV y KPIs. [Revisión](progress/review_migracion-importar-informes.md).
- Mensajes por viaje (23) aprobada y fusionada a `main` local el 2026-12-17: conversación monitoreo↔cliente con campana y marcas por último mensaje visto, y aviso al operador por WhatsApp con enlace `wa.me`. [Revisión](progress/review_mensajes-viaje.md).
- Mapa en vivo (20) aprobada y fusionada a `main` local el 2026-12-17: seguimiento en vivo con MapLibre, receptor GPS por equipo confirmado e ingesta de posiciones; el enlace público muestra el mapa siguiendo el tramo en curso. [Revisión](progress/mapa-en-vivo/review-20.md).
- Motor de reglas (18) aprobada y fusionada a `main` local el 2026-12-17: reglas con umbral editable, alertas y acciones propuestas que una persona aprueba, edita o descarta, job por minuto, canal SSE y aviso al cliente por la conversación del viaje. [Revisión](progress/review_motor-reglas.md).
- Corte de migración (17) aprobada y fusionada a `main` local el 2026-12-18 en su alcance local: ensayo completo con datos sintéticos y conteos verificados, reversa probada, decisiones de Sheets/Make y retiros por endpoint asentados; la ventana productiva queda en la checklist del humano. [Revisión](progress/review_migracion-corte.md).
- Limpieza final (21) aprobada y fusionada a `main` local el 2026-12-18 en su alcance local: sin sincronización ni importador, `legacy/` retirado del árbol (etiqueta `pre-limpieza-legacy`), skills verificadas con `skills-lock` (0 bajas requeridas), `stack-check` y paridad en verde y métricas remedidas; el apagado del PHP y el archivo de la MariaDB de producción quedan en la checklist del humano. [Revisión](progress/review_migracion-limpieza.md).
- El despliegue y las pruebas con datos reales de R27 y R28 permanecen en el [control de lanzamiento](progress/produccion-pendiente.md) y en la checklist final.
- Inventario del PHP en `docs/api-legacy.md`: 84 endpoints (45 Bitácora, 39
  Planificador) con su feature de destino y marcas de seguridad; 190 fotografías
  de 35 lecturas para las pruebas de paridad (`api/tests/fixtures/paridad/`).
- Base de producción: `u558294948_bitacora_dev`, MariaDB 12.3.4 (confirmado el
  2026-12-14). Con la feature 22 (migración `0003`, estructura de producción versionada
  sin datos, exclusiones y huérfanas omitidas), el importador la copia completa con
  código 0: 29/29 huellas, ~1 s y 28 MiB (prueba aislada y desechable). `legacy-db`
  de desarrollo corre `mariadb:12.3.4`.
- Autenticación con Clerk plan Pro (feature 4): la API verifica el token con JWKS,
  roles `admin`/`monitorista`/`cliente_editor`/`cliente_lector` en PostgreSQL, doble
  factor obligatorio para monitoreo, RLS de lectura en las 26 tablas, revisión de cuentas
  legacy (`tracker-api accesos`) e importación/sincronización con Clerk (`tracker-api
  clerk`). Login y rutas protegidas en la web. Falta la prueba real con Clerk.
- Diagramas Mermaid en `docs/maps/`: casos de uso, flujo y estados del viaje,
  login y migración.
- Importador `tracker-api importar completo|incremental`: copia MariaDB → PostgreSQL
  en una transacción, con huellas por tabla, reversión total si algo no cuadra,
  reporte sin datos personales y registro en `importador_corridas`. Con el volumen
  sintético (73 154 viajes): completo ~22 s, incremental sin cambios ~10.5 s.
- Línea base del PHP medida (`docs/stack.md` §6.3): listado del día p95 122 ms,
  detalle p95 4 ms; memoria en reposo 24.5 MiB (Bitácora) y 17.7 MiB (Planificador).
- La integración se verificó con las seis migraciones hasta `0006_convivencia.sql`, 373 pruebas Rust y 415 web. Pasó por separado la comprobación del índice de Vite. Quedan fuera la prueba de Clerk real y cuatro de regrabación de PHP.
- Diseño (decisiones del humano del 2026-12-15): se adoptó el **prototipo nuevo** hecho con
  ChatGPT (`docs/referencia/`, con capturas de cada pantalla) por su estructura, con los
  valores de color vigentes; **shadcn/ui** como base de los componentes (skill `shadcn`
  instalada con parche: `.claude/stack-profile.md`); avatares con iniciales, imagen del
  tractocamión y logo «TrackerMex» del prototipo. La spec de `sistema-de-diseno` se revisó
  para construir sobre shadcn/ui.
- Decisiones del 2026-12-11: web en React + Vite + TanStack (en vez de
  SvelteKit); PostgreSQL + PostGIS (en vez de la MariaDB compartida);
  convivencia de solo lectura y un corte único de escrituras.

Decisiones de negocio del prototipo nuevo (respuestas del humano del 2026-12-15, ya en
`docs/product.md` §4, §6 y §9 y en `feature_list.json`):
- Monitoreo no crea viajes (la importación desde Excel sigue siendo de `admin`).
- El `cliente_editor` comparte enlaces públicos de sus viajes (función nueva en `enlace-publico-seguimiento`); `cliente_lector` no.
- Mensajes: conversación por viaje monitoreo ↔ cliente en la app y aviso al operador por WhatsApp con enlace (feature nueva `mensajes-viaje`).
- Página Bitácora para monitoreo, con notas que no se editan ni se borran (feature nueva `pantalla-bitacora`; notas en `migracion-escritura-monitoreo`).
- Se valida el empalme por operador y el orden entre tramos; un viaje puede abarcar varios días.
- Fuera por ahora: carretera, distancia y ventana de entrega; desvío sugerido; WhatsApp Business API o SMS.
- Incidencias con estado: abierta, en seguimiento, resuelta; lo cambia monitoreo (`migracion-escritura-monitoreo`).
- `cliente_lector` lee y escribe mensajes; es su única escritura (`mensajes-viaje`).

Pendientes fuera de este repo:
- **Clerk:** crear la aplicación (plan Pro) con la «Configuración de Clerk» de `docs/security.md`, poner las variables en el entorno local (la clave secreta nunca en el chat ni en el repo) y correr `bash scripts/clerk-prueba-real` con un usuario. Confirmar que los 27 correos de producción son buzones reales. Revisar a mano foco y teclado en `/entrar`, `/sin-acceso` y `/doble-factor`.
- **Revisión de cuentas:** con `tracker-api accesos lista --pendientes`, asignar su rol nuevo a los `admin`, `editor` y `lector` sin clientes.
- PHP 8.2 deja de recibir parches de seguridad el 31-12-2026. Subir los legacy a 8.2.36 y planear 8.3/8.4.
- Las 7 fallas del PHP de producción (`docs/security.md` §«Fallas encontradas en el PHP de producción») las resuelve tracker por diseño: roles en el servidor, filtro por cliente, RLS y pruebas. `legacy/` no se toca. Mientras el PHP siga en producción hasta el corte, parchear en el PHP la escalada a admin del Planificador (la más grave) es decisión del equipo.
- El volcado de `~/Descargas` es una copia de la base real (con datos personales): se usa como referencia fuera del repo; en el repo solo está su estructura (`db/dev/produccion/estructura.sql`).
- Cerrar el CORS `*` de la Bitácora.
- Confirmar que `api/test.php` del Planificador ya no está expuesto en producción (el arreglo está en `dev`, no en `main`).
- Pedir al proveedor GPS acceso a las posiciones.
- gitleaks encontró una clave con forma de API key de Google (la misma, 9 veces) en la documentación de `legacy/bitacora` (`PRODUCCION.md`, `SETUP_RAPIDO.md`, `AGENTS.md`, …). Verificar en Google Cloud si es real y está restringida por referrer; si no, rotarla en TrackerMex/Bitacora. Revisar también los ejemplos de `X-API-Key` en la documentación del Planificador.

---

## Última sesión

**2026-12-18** — Limpieza (21) fusionada a `main` local tras la aprobación (init completo y Playwright en verde; criterios §6.6 cumplidos en local). El repo queda completo en local (24/24); la ventana productiva, el apagado del PHP y el archivo de la MariaDB quedan en la checklist del humano (`progress/pendiente-humano-final.md`).

**2026-12-18** — Corte (17) fusionada a `main` local tras la aprobación (init completo y Playwright en verde; ensayo sintético, reversa y decisiones verificados en local). La ventana productiva queda en la checklist del humano; sigue la 21 en local.

**2026-12-17** — Motor de reglas (18) fusionada a `main` local tras la aprobación con evidencia real (init completo en verde, contrato regenerado, Playwright completo 544/0 y specs heredados actualizados). Siguen la 17 y la 21 en local.

**2026-12-17** — Mapa en vivo (20) fusionada a `main` local desde la unión de prueba (init completo en verde sobre la unión y auditoría sin hallazgos bloqueantes). La 18 sigue en implementación: su Parte 2 de API (rutas/casos definitivos, `en_riesgo`, SSE real) quedó pendiente según la revisión de agy; después la 17 y la 21 en local.

**2026-12-17** — Mensajes por viaje (23) fusionada a `main` local: 9 conflictos resueltos por unión (módulos, auth_rls con bitácora_eventos=10, bitácora web), OpenAPI regenerado y focalizadas en verde. La 20 repite su init completo ya corregido `esquema_paridad`; después la 18.

**2026-12-17** — Importar e informes (16) fusionada a `main` local desde la unión de prueba `integracion-16` (conflictos resueltos conservando las correcciones del portal). La 23 sigue aprobada esperando su turno; la 20 corrige `esquema_paridad` (tablas nativas `gps_equipos`/`ubicaciones`) y repetirá su init completo.

**2026-12-17** — Portal del cliente (15) fusionado a `main` local tras la aprobación del paso 3 (init completo y Playwright en verde sobre `d58d6d1`). La 16 y la 23 ya están aprobadas en sus ramas; la 20 espera repetir su init completo con la migración 0022 aplicada en su base. Siguen las fusiones 16 → 23 → 20 y después la 18.

**2026-12-16** — Se cerraron la Bitácora (24), Notificaciones (12) y el enlace público (19). La versión unida pasó 684 pruebas de Rust, 800 de la web y 375 de navegador. El portal del cliente (15) espera su segunda revisión. La 23 y la 16 terminan su API, y arranca la 20.

### Continuar con Claude Code

**Punto de reanudación, 2026-12-16 23:20.** Ramas en `.claude/worktrees/`; nada se ha subido a GitHub.

- **15** (`portal-15`): correcciones de la revisión guardadas (API 768 pruebas, web 989). Falta la trazabilidad de lo nuevo, traer `main` y la segunda revisión. La 0015 cambió: hay que recrear las bases que tenían la anterior.
- **23** (`mensajes-23`): web completa; la API se integra según `progress/mensajes-viaje/encargo-1-reparto.md`.
- **16** (`importar-16`): migración 0017 y contrato publicados. La importación sigue `contrato-listo.md`, los informes `encargo-2c.md` y la web `encargo-3c.md`, en `progress/migracion-importar-informes/`.
- **20 y 18**: encargos listos en `todo-union`, `progress/mapa-en-vivo/` y `progress/motor-reglas/`. La 20 resuelve además los seis detalles menores de la revisión de la 19.
- Pendiente aparte: `POST /despachos/{id}/solicitudes-edicion` (13) responde mal ante un decimal reservado, como el hallazgo 9 de la 15; visto en el código, sin probar.

Abre la raíz de Tracker en `main`. Los commits siguen en este equipo, sin publicar. La prioridad del usuario es que todo funcione **en local con datos sintéticos**. El dominio, Dokploy, Clerk real, el proveedor GPS, los datos reales y el corte quedan para el final.

1. Sigue el arranque de [AGENTS.md](AGENTS.md) y ejecuta `./init.sh --harness-only`.
2. Mira los worktrees con `git worktree list`. Cada feature en curso tiene el suyo, su rama y su `progress/current.md`: 15 en `feat/migracion-portal-cliente`, 16 en `feat/migracion-importar-informes`, 20 en `feat/mapa-en-vivo` y 23 en `feat/mensajes-viaje`. Las ramas `integracion/*` prueban la unión antes de entrar a `main`.
3. Después van la 20, la 18 y la 17, y al final la 21. Cada carpeta `progress/<feature>/` trae `reparto.md`, los encargos y las decisiones ya tomadas.
4. Los agentes de herdr se ven con `herdr agent list`, en el espacio `w5`.

| Servicio de usuario | Uso | Directorio de arranque |
|---|---|---|
| `tracker-local.service` | [Lectura, dos perfiles](http://127.0.0.1:5174/) | Raíz de `main` |
| `tracker-monitoreo.service` | [Escritura, cuatro perfiles](http://127.0.0.1:5175/) | `.claude/worktrees/monitoreo-13` |

Conserva el worktree de la 13 mientras sirva la web de 5175; detener esa instancia elimina su copia temporal. Ejecuta [las grabaciones PHP](docs/verification.md#paridad-con-php) por separado de `./init.sh` y Playwright.

### Entrega anterior a Administración

**2026-12-16** — Escritura de monitoreo (13): registros reales, GPS manual, notas, estados, reaperturas, incidencias, solicitudes y papelera sobre la copia de prueba. 44 requisitos trazados, 486 pruebas de Rust, 581 de Vitest y 208 de Playwright.

### Entrega anterior de convivencia

**2026-12-16** — Se aprobó la convivencia local con los cinco destinos de lectura, actualización de permisos por copia y dos perfiles de prueba. Pasaron 160 casos de Chromium, 20 de CSP y el ensayo de sincronización sintético. [Revisión](progress/review_migracion-convivencia-lectura.md). La siguiente implementación es la escritura de monitoreo en un entorno de pruebas.

### Entrega anterior a la convivencia

**2026-12-16** — Se integró Mis viajes para clientes y se corrigió la persistencia de datos al cambiar de cuenta. Pasaron 327 pruebas Rust, 373 web y 152 de Chromium con cuatro anchos de pantalla.
Ver `progress/impl_pantalla-mis-viajes.md` y `progress/review_pantalla-mis-viajes.md`.

### Entrega anterior a Mis viajes

**2026-12-16** — El equipo integró el detalle en `/viajes/$viajeId` y corrigió la proyección de incidencias y la numeración de tramos. Pasaron 327 pruebas de Rust, 320 de Vitest y los 20 casos de Chromium de esta pantalla.
Ver `progress/impl_pantalla-detalle-viaje.md` y `progress/review_pantalla-detalle-viaje.md`.

### Entrega anterior a Pantalla de detalle

**2026-12-16** — Despacho y Viajes integrados. El equipo y el revisor
confirmaron la compilación y las pruebas. Chromium pasó los 116 casos
de las tres pantallas. Ver `progress/impl_pantalla-despacho.md` y
`progress/review_pantalla-despacho.md`. El detalle del viaje corresponde
a la siguiente entrega. Los datos reales y el PHP siguen sin cambios.

### Inicio

**2026-12-16** — Inicio de monitoreo integrado. El equipo y el revisor ejecutaron
`./init.sh` en verde. Pasaron 28 casos de Playwright a cuatro anchuras.
Ver `progress/impl_pantalla-inicio.md` y `progress/review_pantalla-inicio.md`.
El PHP sigue siendo responsable de las escrituras en producción.

### Sesiones anteriores

**2026-12-16** — Lectura de viajes y sistema de diseño integrados en `main`.
Revisión independiente aprobada en `progress/review_migracion-lectura-viajes.md`.
Se verificaron las pruebas del listado con seis fallos controlados.
Siguen Inicio y convivencia. Las escrituras permanecen en PHP hasta el corte.

**2026-12-16** — Relevo de Claude a Codex y cierre de sistema de diseño.
Se verificaron la navegación por teclado, el menú móvil, el contraste y el
comportamiento de textos largos. Pasaron dos ejecuciones completas de `./init.sh`
con 256 pruebas Rust y 192 web. Evidencia en `progress/review_sistema-de-diseno.md`.

**2026-12-15 (noche)** — Prototipo nuevo y shadcn/ui. El humano trajo un prototipo
mejorado con ChatGPT: reemplaza a los `.dc.html` y capturas del video en `docs/referencia/`
(18 capturas generadas con `scripts/capturas-prototipo`). El explorer lo comparó con lo
vigente (`progress/explorer_prototipo-nuevo.md`): se toma la estructura y se conservan
los valores de los tokens; el prototipo no cumple contraste, 44×44 ni estados con texto en
varios puntos y sugiere 8 decisiones de negocio (arriba). El humano pidió shadcn/ui: va en
`docs/stack.md` §5 y la skill quedó instalada con parche (Socket `fail` y Snyk `warn` por
correr `npx shadcn@latest` al cargarse). `docs/visual-direction.md`, `docs/DISENO.md` y la
spec de `sistema-de-diseno` se reescribieron. Siguiente: implementar 5 y 6 en paralelo.

**2026-12-15 (tarde)** — Specs en paralelo y publicación. El humano decidió hasta 2
features en paralelo y la aprobación delegada de specs técnicas (AGENTS.md §3 y §4).
Cuatro specs aprobadas: 5 y 6 (spec_author de Claude), 12 (Antigravity) y 14 (Codex), las
dos últimas con agentes manejados por herdr y revisadas por el leader. Decisión común:
una sola capacidad de escritura nativa en la base, apagada hasta el corte
(`docs/stack.md` §6.2). El repo se subió a `TrackerMex/sistema-viajes-monitoreo`
(público, riesgo aceptado por el humano) para seguir en otro equipo. Siguiente:
implementar 5 y 6 en paralelo.

**Para seguir en otro equipo:** `git clone --recurse-submodules
git@github.com:TrackerMex/sistema-viajes-monitoreo.git`, luego `bash scripts/setup-tools`
(instala lo que falte), `docker compose -f compose.dev.yml up -d --wait db` y
`./init.sh`. Las variables locales salen de `.env.example`; las claves de Clerk se ponen
a mano y nunca se suben.

**2026-12-15** — `migracion-auth-roles` cerrada. Spec aprobada con Clerk Pro, doble
factor obligatorio para monitoreo, sesión de 12 h, solo `lector` con clientes se
convierte solo y una cuenta por monitorista. El implementer entregó R1–R35 (256 pruebas
de Rust y 41 de la web); el reviewer rechazó la primera entrega por formato (líneas
largas en la 0004, títulos fuera de la dirección visual, dos textos de security.md) y
aprobó la segunda; 15 mutaciones de seguridad detectadas. R23 de la feature 3,
verificado en otro día sin diferencias. Siguiente: spec de `migracion-lectura-viajes`.

**2026-12-14 (noche)** — `migracion-esquema-produccion` cerrada. El implementer
entregó R1–R15 con TDD estricto; el reviewer rechazó la primera entrega (faltaba la
prueba de huérfanas CASCADE a varios niveles) y aprobó la segunda. Corrida real
contra el volcado de producción, aislada y desechable: código 0 en completo y en dos
incrementales, 29/29 huellas, huérfana omitida, 16 fechas observadas. Riesgo
aceptado de R10 en `docs/security.md`. Siguiente: spec de `migracion-auth-roles`.

**2026-12-14 (tarde)** — `migracion-inventario-legacy` cerrada. Spec aprobada por
el humano con las recomendaciones; el implementer inventarió 84 endpoints y grabó
190 fotografías; el reviewer rechazó la primera entrega (falsos positivos de
gitleaks que bloqueaban el CI) y aprobó la segunda. El humano decidió no esperar
al otro día para R23: se corre el 2026-12-15 como verificación posterior.
También: autenticación con Clerk; el volcado que mandó el humano es el de
producción (MariaDB 12.3.4) y el importador lo copió completo en una prueba
desechable; 4 fallas Altas más del PHP en `docs/security.md`; diagramas Mermaid
en `docs/maps/`; spec de `migracion-esquema-produccion` (id 22) aprobada.
Siguiente: implementar `migracion-esquema-produccion`.

**2026-12-14** — `migracion-importador` cerrada. Spec aprobada por el humano con
las 4 recomendaciones; el implementer entregó R1–R25 y la línea base del PHP;
el reviewer rechazó la primera entrega (`setval` no se deshacía con el rollback
en R18; R13 en incremental daba código 1) y aprobó la segunda. Decisiones del
humano: desviación de TDD aceptada; `tracker.importando` como riesgo aceptado
hasta `migracion-auth-roles`; despachos y unidades siguen en recarga completa.
Antes, el 2026-12-13: 12 skills instaladas, dependabot, cargo-deny, gitleaks y
zizmor en el CI; archify pospuesto. Siguiente: spec de `migracion-inventario-legacy`.
Pendiente del humano: correr `db/dev/volumen/conteos-produccion.sql` en producción
(solo agregados) y, más adelante, el importador contra producción hacia un
PostgreSQL local.

**2026-12-11** — `migracion-preparacion` cerrada. El humano aprobó en el chat
producto, stack, dirección visual y la spec; el explorer inventarió 12
tablas y columnas del Planificador que faltaban en `01_schema.sql`; el
implementer entregó R1–R14 con TDD; el reviewer rechazó la primera entrega
(auditoría de `legacy/` en CI, `GET /api/v2/salud` sin registrar) y aprobó la
segunda. Decisiones: auditoría de `legacy/` avisa sin bloquear; latencia y
memoria del PHP se miden en `migracion-importador`. Skills: 12 aprobadas.
Siguiente: `spec_author` para `migracion-importador`; el humano pasará el
volcado de estructura de producción.

**2026-12-11** — Arranque. Se analizaron los dos repos y el kit, se creó el
monorepo, se aplicó el harness, se instaló Rust 1.100.1 (rustup de Debian), se
llenaron los documentos del harness con el kit (ajustados a React y
PostgreSQL), se armó `feature_list.json` y la spec de `migracion-preparacion`.
Resultado: `./init.sh --harness-only` en verde con los avisos esperados.
Siguiente: que un humano revise y marque las aprobaciones; después,
`harness-stack-skills` y la implementación de `migracion-preparacion`.

---

## Stack

Migración de PHP 8.2 + MariaDB 12.3 a Rust (Axum 0.8, SQLx 0.9) + React 19
(Vite 8, TanStack Router y Query) + PostgreSQL 18 con PostGIS 3.7, desplegado
en Dokploy. Detalle y versiones en `docs/stack.md` (estado: `migrating`).

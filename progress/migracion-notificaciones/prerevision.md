# Prerevisión de la 12 · migracion-notificaciones

Worktree `.claude/worktrees/notificaciones-12`, 2026-12-16. Solo lectura: no cambié
código, pruebas ni specs.

Alcance: `git diff main...HEAD` (commits `fdf17c5` de la API y `05d8117` de la web,
más `f81a251` y `570a849` de preparación) y los cambios sin commit de `tasks.md` y
`traceability.md`, contra `specs/migracion-notificaciones/{requirements,design}.md`,
`docs/security.md`, `docs/visual-direction.md` y `CHECKPOINTS.md`.

## R1–R16

| Req | Veredicto | Prueba que lo cubre y fallaría al romperlo |
|---|---|---|
| R1 | Cumple. Inicializa la referencia en `COALESCE(MAX(viajes.id), 0)` conservando la importada (`ON CONFLICT DO NOTHING`), aplica margen de 500, excluye eliminados, clientes inactivos y creadores de monitoreo, agrupa por cliente/creador/día local de Ciudad de México, recorta `registrado_at` con `LEAST(created_at, ahora)`, hace upsert sumando totales y `LEAST`/`GREATEST`, y vincula en la misma transacción. | `notificaciones_planificaciones.rs::r1_referencia_y_lotes_por_cliente_creador_y_dia_local` (referencia inicial, día local en 05:59Z/06:00Z, filtros, agrupación) y `notificaciones_planificaciones.rs::r1_r2_tope_margen_y_sin_doble_conteo` (2 000 por pasada, margen y anti-join). Sí fallarían. |
| R2 | Cumple. `pg_try_advisory_xact_lock` exclusivo por pasada, sin esperar: la segunda devuelve 0. El anti-join con la PK de `notificacion_viajes` impide recontar. | `notificaciones_planificaciones.rs::r2_pasada_simultanea_se_omite_sin_esperar` (con timeout de 2 s: sin el bloqueo esperaría o duplicaría) y `notificaciones_planificaciones.rs::r1_r2_tope_margen_y_sin_doble_conteo`. |
| R3 | Cumple. Cada pasada es una transacción: si falla, revierte lote y vínculos y el ciclo continúa con traza. El GET no escribe. | `notificaciones_planificaciones.rs::r3_get_repetido_no_inicializa_ni_detecta`, `notificaciones_planificaciones.rs::r3_error_revierte_el_lote_y_la_siguiente_pasada_reintenta`, `notificaciones_planificaciones.rs::r3_pool_cerrado_traza_y_el_ciclo_puede_continuar`. |
| R4 | Cumple: ventana de 14 días, orden `registrado_at DESC, id DESC`, 30 filas, `no_leidas` de toda la ventana (función de ventana antes del `LIMIT`), `creador` nombre/correo/nulo recortado, fechas CDMX y `solo_lectura` desde `capacidad_escritura` (si falla, `true`). | `notificaciones_planificaciones.rs::r4_ventana_orden_limite_y_contador_completo`, `notificaciones_planificaciones.rs::r4_creador_con_nombre_correo_o_nulo`, `notificaciones_planificaciones.rs::r4_r5_r6_r7_contrato_del_listado_y_las_marcas` (esquema OpenAPI). |
| R5 | Cumple: upsert con el total del lote y `leida_at = ahora`, 200 con listado; id inexistente no inserta; `id` faltante o `<= 0` da 400. | `notificaciones_planificaciones.rs::r5_id_inexistente_y_actualizacion`, `routes/notificaciones.rs::pruebas::r5_r6_r7_cuerpo_estricto_y_marcas_independientes`. |
| R6 | Cumple: descarta no enteros y no positivos, toma los primeros 100 y deduplica por pertenencia; lista sin positivos da 400. | `notificaciones_planificaciones.rs::r6_primeros_cien_positivos_y_duplicados`, `casos/notificaciones/marcar_lectura.rs::pruebas::r5_r6_r7_una_seleccion_invalida_nunca_marca_todas`. |
| R7 | Cumple: marca toda la ventana de 14 días y del tipo, no solo las 30 listadas; responde `no_leidas = 0`. | `notificaciones_planificaciones.rs::r7_todas_incluye_fuera_de_pagina_y_respeta_ventana_y_tipo`. |
| R8 | Cumple: si el total crece tras una lectura, `viajes_nuevos > 0`, `leida = false` y vuelve a contar para ese usuario sin tocar a otros. | `notificaciones_planificaciones.rs::r8_reapertura_y_lecturas_independientes`, `notificaciones_planificaciones.rs::r4_r8_diferencia_sin_negativos_ni_desbordamiento`. |
| R9 | Cumple: en convivencia no corre el detector, el GET dice `solo_lectura: true`, los tres POST dan 503 con el mensaje exacto de R9 sin escribir, y la fase ilegible se trata como apagada con traza. | `notificaciones_planificaciones.rs::r9_convivencia_o_fase_desconocida_bloquean_antes_del_cuerpo` (también llama al caso directamente, con la fase cambiada tras el extractor). |
| R10 | Cumple: 401 sin token, 403 `sin_permiso` a los dos roles cliente (en ambas fases, sin escribir), 403 `doble_factor_requerido`; la autenticación prevalece sobre la fase. | `notificaciones_planificaciones.rs::r10_sesion_rol_y_segundo_factor_antes_de_fase`, `notificaciones_planificaciones.rs::r10_sin_jwks_prevalece_el_error_de_autenticacion`. |
| R11 | Cumple: `tracker_app` recibe SELECT/INSERT/UPDATE solo en `notificacion_lecturas`, con políticas RLS por usuario propio de monitoreo; cliente u otro `usuario_id` fallan con `42501`; `tracker_servicio` solo puede ejecutar la pasada. | `notificaciones_planificaciones.rs::r11_rls_solo_monitoreo_y_solo_la_lectura_propia`, `notificaciones_planificaciones.rs::r11_servicio_solo_puede_ejecutar_la_pasada`, y `auth_rls.rs` (matriz de privilegios y políticas). |
| R12 | Cumple: las cuatro fotografías coinciden (estados y cuerpo mapeado), documentando el cambio de contrato de error. | `notificaciones_paridad.rs::r12_cuatro_fotos_de_planificaciones`. |
| R13 | Cumple: campana con badge `99+`, `aria-label` exacto, 44 × 44, solo en `_monitoreo`; un rol cliente no la ve ni consulta (la guarda del layout corta antes de montar el marco). | `CampanaNotificaciones.test.tsx::R13: muestra aria-label con el conteo, 99+ si supera 99, y oculta el badge en 0`, `CampanaNotificaciones.test.tsx::R13 (corr 3): en MarcoApp la campana comparte fila con el aviso y no se encoge`, `web/e2e/notificaciones.spec.ts::R13: con rol cliente no muestra campana ni consulta notificaciones`, `misViajes.test.tsx::R24 R29 una copia con cambio de rol retira monitoreo antes de volver a pedir viajes`. |
| R14 | Cumple el comportamiento: panel con estados cargando/vacío/error/solo lectura, chip «N nuevos», «Sin leer», `Marcar todas` deshabilitado con 0 o solo lectura, confirmación accesible, `min-w-0` y foco. Cobertura con un hueco (ver hallazgos). | `CampanaNotificaciones.test.tsx::R14: muestra cargando con aria-busy…`, `…::R14: en vacío…`, `…::R14: en solo_lectura…`, `…::R14: «Marcar todas» actualiza el badge a 0…`, `…::R14/R16: Escape y clic fuera…`, `web/e2e/notificaciones.spec.ts::R13/R14: abre el panel sin desbordar ni quedar bajo la barra, pasa axe y guarda capturas 1440/390`. |
| R15 | Cumple: post-corte marca, cierra y navega a `/despacho?cliente_id&desde&hasta`; en solo lectura navega sin marcar. `cliente_id` lo traduce la cola de Despacho a `clientes`. | `CampanaNotificaciones.test.tsx::R15: en post-corte…`, `…::R15: en solo_lectura…`, `web/e2e/notificaciones.spec.ts::R15: en post-corte…`, `…::R15: en solo_lectura…`. |
| R16 | Cumple: sondeo de 30 s, pausa con pestaña oculta salvo permiso concedido, refresco al foco, toast solo cuando crece `viajes_nuevos` y aviso de escritorio si está oculta con permiso; una respuesta vieja no pisa una marca. | `notificaciones.test.tsx::R16: la primera carga no dispara…`, `…::R16: sondea cada 30 s…`, `…::R16: con pestaña oculta y sin permiso concedido, el sondeo se pausa`, `…::R16 (corr 1): cancela un sondeo lento previo…`, `…::R16 (corr 6): al cambiar de cuenta en la misma pestaña…`. |

## Hallazgos comprobados

| Archivo:línea | Qué falla | Cómo se reproduce | Gravedad |
|---|---|---|---|
| `web/src/lib/ui/CampanaNotificaciones.test.tsx:214-244` | La prueba «R14: si falla la consulta o el marcado muestra error con «Reintentar» y conserva lotes» nunca hace fallar la consulta: el primer `GET` (al montar) consume `fallar = false` y no hay otro `GET` antes de las aserciones. Solo cubre el fallo de `marcar-todas`; si se quitara el `Aviso` de error de consulta del componente, seguiría verde. | Leer el manejador: `if (fallar) { fallar = false; return respuesta(...) }`; la consulta se lanza una vez al montar (`enabled: true`, `retry: false`) y la prueba no avanza temporizadores ni reintenta el GET. El nombre de la prueba promete más de lo que comprueba. | menor (cobertura de R14) |

## Observaciones (no las conté como fallas)

- **Ubicación de la campana.** `web/src/lib/ui/MarcoApp.tsx:190-196` la dibuja en una fila propia
  dentro de `<main>`, encima del contenido. `docs/visual-direction.md:207` (§4) la lista entre las
  herramientas del encabezado de página, a la derecha del título, y el prototipo la pinta en
  `header .tools` (`docs/referencia/prototipo/web/panel.js:28`). La spec R13 dice «barra
  superior (`MarcoDeUsuario`)» y el design apunta a `MarcoApp.tsx`, así que la decisión está
  respaldada por la spec; la diferencia es de placement visual (C11) y el reviewer decide.
- **Excepción de axe en el e2e.** `web/e2e/notificaciones.spec.ts:55-58` desactiva
  `label-content-name-mismatch` para toda la página con la nota de que es preexistente en
  `MenuCuenta`/`FilaKpis`; el panel (`[role="dialog"]`) corre axe completo sin violaciones
  (línea 52). Es herencia de `sistema-de-diseno`, no una regresión de esta feature. Lo mismo filtra
  `web/e2e/inicio.spec.ts:206-208`, que solo conserva `color-contrast`.
- **Viaje de un cliente inactivo.** Reproducido en `tracker_dev_12` (transacción con `ROLLBACK`):
  un viaje de un cliente inactivo se omite; cuando la referencia avanza 500 ids por otros viajes
  ya notificados, el viaje nunca se vuelve a evaluar aunque el cliente se reactive
  (`tracker_detectar_planificaciones` devolvió 0 tras reactivarlo). Se deduce de la fórmula de
  R1 (`id > max(baseline, max(notificacion_viajes) - 500)`), así que es una limitación del
  requisito, no una desviación del código.
- **Agrupación en SQL.** El design §3 planeaba `agrupar_candidatos` en
  `domain/notificaciones.rs`; la agrupación vive en `db/migrations/0014_notificaciones.sql:54-74`
  para que el servicio no pueda elegir viajes (lo explica `informe-api.md`). El dominio Rust
  conserva `calcular_viajes_nuevos`, `primeros_ids` y `creador`. Es una decisión razonable de
  seguridad, pero cambia el plan del design.
- **`creador` nulo muestra «Planificador»** (`web/src/lib/ui/CampanaNotificaciones.tsx:262`).
  R14 dice «creador (si existe)»; el rótulo extra no rompe nada, pero atribuye al planificador
  viajes que pueden venir de una importación.
- **Historial de commits (C4).** Los dos commits de la feature traen pruebas e implementación
  juntas (R1–R12 en `fdf17c5`, R13–R16 en `05d8117`); el patrón test-primero no se puede
  comprobar desde el historial. `tasks.md` y `traceability.md` están completos y sin filas
  pendientes (cambios sin commit).

## Sospechas sin confirmar

Ninguna más allá de lo anterior: cada afirmación de la tabla y de las observaciones la
contrasté con el código, las pruebas o la base.

## Lo que no pude verificar

- `./init.sh` completo: `progress/impl_migracion-notificaciones.md` lo deja «pendiente de anotar».
  Corrí las suites afectadas (abajo), no el arnés entero.
- La equivalencia visual con `docs/referencia/capturas/`: las capturas se regeneran en el e2e,
  pero la comparación fina es juicio del reviewer.
- La medición de la prueba inestable de `misViajes.test.tsx` que reporta otro encargo: mi corrida
  completa pasó (602/602).

## Comprobado con

- `cargo test --test notificaciones_planificaciones --test notificaciones_paridad` → 19 + 1 pasan
  (`DATABASE_URL` de `tracker_dev_12`, `CARGO_TARGET_DIR=api/target/revision`, `CARGO_BUILD_JOBS=4`).
- `cargo test --test auth_rls` → 16 pasan; `cargo test --test lectura_openapi` → 5 pasan;
  `cargo test --lib` → 61 pasan.
- `cargo clippy --all-targets -- -D warnings` y `cargo fmt --check` → limpios.
- `pnpm test` en `web/` → 71 archivos, 602 pruebas pasan.
- `pnpm typecheck` y `pnpm lint` → limpios.
- `E2E_PUERTO=4179 pnpm test:e2e` → 224 pasan (8.0 min) en 1440, 1024, 768 y 390.
- `bash scripts/format --check` sobre los diez archivos web del diff → «OK formato al día».
- Sondas SQL manuales en `tracker_dev_12` con `ROLLBACK`: tope de 2 000, margen de 500 y
  viaje de cliente inactivo.

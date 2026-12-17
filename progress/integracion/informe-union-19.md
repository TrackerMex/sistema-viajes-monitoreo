# Informe de la unión 19 (enlace-publico-seguimiento) con 24 (pantalla-bitacora) y 12 (migracion-notificaciones)

Worktree `enlace-union`, rama `integracion/enlace`. Sin commit, sin push y sin cancelar la unión: el commit de la unión lo hace el leader. Ningún archivo quedó en conflicto (`git diff --name-only --diff-filter=U` vacío) y no hay marcas `<<<<<<<`/`>>>>>>>` en el árbol.

## Cómo se resolvió cada archivo en conflicto

- `api/src/main.rs`: se conserva el `serve` con `into_make_service_with_connect_info` de la 19 (la ruta pública necesita la IP del cliente para su límite) y se suma el `detector.abort()` de la 12 tras el `await`, junto al `vigia.abort()` que ya había.
- `api/tests/auth_rls.rs`: la lista de tablas con política `UPDATE` para `tracker_app` conserva las dos entradas en conflicto, `"enlaces"` (19) y `"notificacion_lecturas"` (12); el resto de listas ya venía auto-unido con ambas tablas.
- `db/migrations/README.md`: quedan las tres secciones nuevas en orden de migración — `0013_bitacora_global.sql` y `0014_notificaciones.sql` (24/12) y después `0016_enlaces.sql` (19) — sin perder ninguna.
- `docs/api-v2.md`: quedan las dos secciones nuevas, «Enlace público de un viaje» (19) y «Planificaciones registradas por clientes» (12), sin perder ninguna.
- `progress/current.md`: queda la versión de la 19, como pide la regla 7 del encargo.

## Lo que git unió solo (revisado, sin cambios)

- `api/src/routes/mod.rs`: `/api/v2/bitacora` entra en el grupo de lectura (solo GET, 405 a lo demás, `no-store`) y `notificaciones::rutas()` se suma al router con sesión conservando su `method_not_allowed_fallback` (405); `seguimiento_publico::rutas()` sigue fuera de la sesión, con su límite por IP y sus cabeceras intactos. En `api/src/main.rs` el orden de capas no cambió (`web::montar` → `alertas::proteger` → `cabeceras::aplicar`); solo se sumó el `tokio::spawn` del detector de la 12.
- Sin ayudantes duplicados: en `api/src/db/eventos.rs` las funciones nuevas de la 24 (`pagina_global`, `plan_pagina_global`, `facetas`, `construir_pagina_global`) no pisan nombres de la 19, y clippy compila todo sin avisos.
- El detalle del viaje conserva «Registrar incidencia» y «Compartir seguimiento» (ambos presentes en `web/src/routes/_monitoreo/viajes.$viajeId.tsx`).
- La campana de notificaciones solo se monta para el grupo de monitoreo (`web/src/lib/auth/marco.tsx`, `grupo === "monitoreo"`); la ruta pública arranca sin Clerk con la rama `SinClerk` de la 19 intacta y `VistaPublica` no carga la campana ni consulta notificaciones.
- `openapi.json`, `tipos.ts` y `routeTree.gen.ts` no se unieron a mano: se regeneraron con `generar:api` y la construcción de la web, y el resultado es idéntico a lo auto-unido (sin diff pendiente en esos archivos).

## `bitacora_eventos`: restricciones 0012/0013/0014/0016

Conviven sin pisarse, revisado en el SQL: la 0013 solo agrega índices; la 0014 no toca `bitacora_eventos`; las restricciones de la 0012 (`ck_bitacora_eventos_administracion`, entidades `cliente`/`usuario`) y de la 0016 (`ck_bitacora_eventos_enlace`, entidad `enlace`) están acotadas por entidad y son disjuntas. Buscando en las pruebas del otro lado (`bitacora_global`, `auth_rls`, `monitoreo_eventos`, `administracion_base`), ningún `INSERT` usa la entidad `enlace` fuera de las pruebas de la 19, así que **no hizo falta corregir ninguna prueba ajena**.

## Pantalla Bitácora con eventos del enlace (regla 4)

En `web/src/lib/dominio/bitacora.ts` (el formato compartido de la pantalla de la 24):

- Etiquetas de acción: `enlace_creado` → «Enlace creado», `enlace_actualizado` → «Enlace actualizado», `enlace_revocado` → «Enlace revocado».
- Etiquetas de campo: `mostrar_mapa` → «Mapa de la ruta», `mostrar_horarios` → «Horarios programados y reales», `mostrar_operador` → «Nombre del operador», `vence_el` → «Vencimiento» (con su fecha formateada, sin códigos con guion bajo).
- `token`, `token_hash` y `url` quedan fuera del formato (junto a los ids internos): aunque un detalle los trajera, la pantalla no los muestra. La API ya no los guarda en el evento (la restricción de la 0016 solo admite permisos y vencimiento en `antes`/`despues`).

Prueba nueva, roja primero: `web/src/lib/dominio/bitacora.test.ts::union-19/R12: los eventos del enlace se leen con etiquetas del dominio y sin token ni URL` (falló antes del cambio y pasa después).

## Pruebas cambiadas y por qué

- `web/src/lib/dominio/bitacora.test.ts`: prueba nueva `union-19/R12…` citada arriba (etiquetas del enlace y ausencia de token/URL en lo mostrado). Ninguna prueba existente se modificó: las de la 19 y las de la 24/12 venían auto-unidas y pasan tal cual.
- `progress/pantalla-bitacora/informe-medicion.md`: solo se quitaron los espacios al final de las líneas pegadas de los `EXPLAIN` (trailing whitespace que traía la rama entrante), para que `git diff --cached --check` quedara limpio; sin cambio de contenido.

## Resultados reales (con números)

- `pnpm --dir web install --frozen-lockfile --offline`: termina («Done»), sin tocar el lockfile. (En este worktree también se inicializaron los submódulos `legacy/` desde la caché local: sin eso, `cargo clippy --all-targets` no compila las pruebas que incluyen el seed SQL; no forma parte del diff de la unión.)
- `CARGO_BUILD_JOBS=3 cargo clippy --all-targets -- -D warnings`: sin avisos (compila la API y todas las pruebas). `cargo fmt --check`: limpio (exit 0).
- `CARGO_BUILD_JOBS=3 pnpm --dir web generar:api`: contrato regenerado idéntico a lo auto-unido. `pnpm --dir web build`: OK; el chunk principal `index` pesa 489,15 kB (bajo el límite de 500 000 bytes, que además verifica la prueba `src/salida-del-build.test.ts` dentro de la suite).
- `pnpm --dir web typecheck`: sin errores. `pnpm --dir web lint`: sin avisos.
- `pnpm --dir web test`: **86 archivos, 783 pruebas, todas pasan** (incluida `salida-del-build` y la nueva `union-19/R12` de la bitácora).
- `bash scripts/format --check`: «OK formato al día» (530 archivos oxfmt, 228 rustfmt, 2 shfmt; el aviso de Dockerfile/SQL es el habitual, se formatean a mano).
- `git diff --check` y `git diff --cached --check`: limpios. Sin marcas de conflicto en el árbol.

## Lo que quedó sin comprobar

- `cargo test`, `./init.sh` y Playwright **no se corrieron**, como pide el encargo (las bases están ocupadas): las pruebas de integración contra PostgreSQL (RLS de `auth_rls`, paridad, bitácora global, enlaces y límite público) y los e2e quedan para el revisor.
- Las migraciones 0012/0013/0014/0016 no se aplicaron contra una base en esta sesión (no se creó ni se tocó ningún contenedor): su convivencia se verificó leyendo el SQL y compilando con SQLx en modo offline, no ejecutándolas.
- El comportamiento en vivo de la ruta pública (límite por IP y cabeceras) y de la campana en monitoreo se verificó por inspección del código auto-unido y por la suite web, no contra un servidor levantado.

# review: enlace-publico-seguimiento

# Segunda revisión

Fecha: 2026-12-16 23:02 CST
Versión revisada: `bd8dae4`, con la 14, la 24 y la 12 cerradas (`main` es ancestro)
Veredicto: **APROBADO**

Los dos hallazgos que bloqueaban (1 y 2) y el medio (3) están corregidos: repetí cada reproducción y ya no ocurre. `./init.sh` y Playwright completos pasan. Quedan seis puntos bajos (A a F) que no bloquean.

## Los hallazgos de la primera revisión, repetidos

| # | Resultado en `bd8dae4` |
|---|---|
| 1 | Corregido. `%FF`, `%C0%AF` y `%zz` dan el 404 único; de 300 seguidas, 120 dan 404 y 180 dan 429 |
| 2 | Corregido. En Chromium contra el servidor completo, ninguna de las 18 peticiones de la página lleva el token en el `Referer`, con 200, 404, 429 y 503 |
| 3 | Corregido. Con 404 o 409, al guardar o desactivar, dice «Ese enlace ya no está activo.», vuelve a consultar y retira la URL y «Copiar enlace» |
| 4 | Corregido. De 2 a 6 Enter, Enter sostenido y triple clic: ningún `DELETE` (ver A) |
| 5 | Corregido. Tras «Reintentar», el foco queda en el encabezado del viaje |
| 6 | Corregido. Pasada la espera anunciada, la petición entra (probado en cuatro instantes) |
| 7 | Límite aceptado en R4. Se comporta como dice: 404 con la unidad inactiva, y el enlace vuelve a abrir al reactivarla |
| 8 | Corregido; su prueba falla si el hook vuelve a su lugar anterior |
| 9 | Corregido. Sin el permiso, la página no habla del mapa |
| 10 | Corregido. A 390 px se leen programado, real y diferencia, sin desborde |
| 11 | Corregido. Las dos pruebas fallan ahora al romper el código |
| 14 | Corregido. «Sin cambio (vence el 23/12/2027 12:07)» |
| 15 | Corregido. El conteo tiene prueba; el aviso en la traza, que no muestra los valores, solo lo leí |
| 16 | Corregido (leído): «Compartir ETA» volvió al patrón prohibido |

También quedaron resueltos el 12 (encabezado según `tramo_en_curso`), el 13 («En curso» en vez de «Sin GPS») y el 17 (documentos en `approved`, casillas marcadas).

## Lo nuevo, buscando cómo abusarlo

- **Respuesta pública.** Con las cuatro combinaciones de permisos que probé solo se agregan `mostrar_mapa` y `tramo_en_curso`. El estado de cada tramo no sale. Un tramo cancelado de un viaje vivo no aparece ni cuenta como tramo en curso. Sin ids, placas, teléfonos ni cliente.
- **Cabeceras de `/s/*` y `/api/v2/s/*`.** `no-referrer` y `noindex, nofollow` con 200, 404, 405, 429 y 503, también con `HEAD`, barra final o parámetros.
- **Las demás rutas conservan las suyas.** Inicio, Mis viajes, `/assets/*`, `salud`, `fase`, `viajes`, `openapi.json` y rutas desconocidas siguen con `strict-origin-when-cross-origin` y sin `X-Robots-Tag`; `/assets/*` conserva su caché.
- **Sin cruces con la 12 y la 24.** La página pública solo pide `/api/v2/s/<token>`: ni avisos ni fase, sin `Authorization` ni cookie. La Bitácora muestra los eventos del enlace con su etiqueta.

## Hallazgos nuevos (todos bajos, ninguno bloquea)

- **A. Enter sostenido abre muchas pestañas (R12, R15).** `DialogoCompartir.tsx`: al cancelar la confirmación, el foco cae en «Vista previa». Un tercer Enter abre una pestaña, y mantener la tecla 1.5 s abrió 30 en Chromium automatizado; un navegador normal puede frenar parte. No desactiva nada. Corrección: devolver el foco a «Desactivar enlace» al cancelar.
- **B. El foco se pierde al guardar (R15).** Tras «Guardar cambios», salga bien o con 404/409, queda en `<body>`. `docs/visual-direction.md` pide «cargando sin perder el foco».
- **C. Dos huecos de prueba en la API (R7).** Si `mostrar_mapa` saliera siempre en `true`, desde la función SQL o desde Rust, ninguna prueba fallaría: conviene afirmar su valor con el permiso apagado antes de la 20, que pondrá el mapa detrás de él. Además, la lista cerrada de claves de `enlaces_publico.rs` junta los nombres de todos los niveles, así que un `estado` por tramo pasa inadvertido ahí, aunque `enlaces_acceso.rs` diga que esa lista lo prueba; solo lo detecta la comparación del contrato (`lectura_openapi.rs::r27_el_contrato_de_la_web_esta_al_dia`). El código actual está bien en los dos casos.
- **D. La tabla pública puede dejar de abrir en el tramo en curso sin que falle una prueba (R10).** Quitar `viaje.tramo_en_curso` de `VistaPublica.tsx` (propiedad `tramo`) deja todo en verde. El código está bien.
- **E. El encabezado enfocado usa el contorno del navegador** (1 px negro) y no el de 2 px en `acento` (R15).
- **F. Las páginas de 404, 429 y 503 no tienen encabezado de nivel 1.** axe lo marca como buena práctica (`page-has-heading-one`) al revisar la página completa; las pruebas solo revisan `main`.

`traceability.md` declara dos faltantes: una prueba propia del `DELETE` con unidad inactiva (límite aceptado en R4) y el mapa con ETA, que llega con la 20. Los acepto.

## Las pruebas, rompiendo los arreglos

33 cambios en una copia, cada uno revertido: 30 detectados y 3 que sobreviven (C y D). Sin cambios, las pruebas usadas pasan.

| Arreglo | Cambios | Detectados |
|---|---|---|
| Token no UTF-8: límite y 404 único (R8, R9) | 2 | 2 |
| `no-referrer` y `noindex`, en la API, el HTML y las demás rutas (R9) | 6 | 6 |
| `Retry-After`, aviso de proxies y `search_path` (R8, R9) | 3 | 3 |
| `mostrar_mapa` y `tramo_en_curso` en la respuesta (R7) | 5 | 3 |
| Doble Enter (R12, R15), también en navegador | 1 | 1 |
| URL exacta al copiar (R12) | 2 | 2 |
| Enlace que ya no está activo, foco, hora y hook (R11, R15, R16) | 7 | 7 |
| Vista pública: mapa, tramo, estado, foco y celular (R7, R10, R15) | 7 | 6 |

## Verificación completa

- `./init.sh` con `tracker_rev19` y `CARGO_BUILD_JOBS=4`: salida 0. API 684 pasan, 0 fallan, 6 ignoradas; web 800 pasan en 86 archivos. Build, lint, formato, tipos, secretos y auditoría en verde. Queda el aviso de que el grafo del código está desactualizado.
- Playwright completo con `E2E_PUERTO=4180`: salida 0. 375 pasan y 5 se omiten a propósito (capturas y versión apilada, que solo se miden en su ancho).
- Trazabilidad: las 132 pruebas citadas existen, cada requisito tiene al menos una que lo nombra, los hashes están en la rama y no hay filas pendientes.
- C2 a C11: sin puntos abiertos que bloqueen. Los dos de C8 que fallaban (token no UTF-8 y `no-referrer`) quedan cumplidos.

## Para el leader

- Playwright reescribió 17 capturas versionadas (`progress/enlace-publico-seguimiento/enlace-dialogo-1440.png`, 12 de `migracion-administracion`, 2 de `migracion-notificaciones` y 2 de `pantalla-bitacora`). No las restauré porque mi encargo no permite `checkout`: descártalas antes de confirmar cambios.
- `progress/current.md` todavía dice `implementer: en curso` y `reviewer: pendiente`.
- La copia usó su propio `node_modules`; el del worktree no se tocó. Copia, scripts y `api/target/rev19` borrados.

---

# Primera revisión (paso 1)

Fecha: 2026-12-16 21:10 CST
Versión revisada: `f295256` (base `eb0d435`), rama `feat/enlace-publico-seguimiento`
Veredicto del paso 1 (código): **CAMBIOS**
Paso 2 (`./init.sh` y Playwright completos sobre la unión con la 24 y la 12): pendiente, no ejecutado.

Bloquean los hallazgos 1 y 2. El 3 es medio y conviene que entre en la misma corrección. Los demás son bajos.

No encontré fuga de datos del viaje, forma de abrir un enlace vencido, revocado o en papelera, forma de saltar el límite con `X-Forwarded-For`, cruce entre clientes ni escritura de columnas reales. Los hallazgos H1 a H6 de `cruce-1.md` no se repiten.

## Hallazgos comprobados ejecutando

### 1. BLOQUEA — Un token que no es UTF-8 no da el 404 único y no cuenta para el límite (R8, R9)

- Dónde: `api/src/routes/seguimiento_publico.rs:169-175`, parámetro `Path(token): Path<String>` de `ver`.
- Reproducir: `GET /api/v2/s/%FF` responde **400 `text/plain`** «Invalid URL: Invalid UTF-8 in `token`». Repetida 300 veces desde la misma IP da 300 respuestas 400 y ningún 429.
- Por qué: Axum rechaza el parámetro antes de entrar al cuerpo de `ver`, que es donde están el límite y la comprobación de formato.
- Alcance real: no llega a la base ni revela nada del viaje. Bloquea porque incumple R8 («el mismo cuerpo en todos los casos») y R9 tal como están escritos, no por un daño directo.
- Corrección: recibir `Result<Path<String>, PathRejection>`, registrar primero en el límite y tratar el rechazo como formato inválido (`EnlaceNoDisponible`). Añadir `%FF` a `r8_los_cuatro_casos_dan_el_mismo_404` y al caso de las 121 peticiones.

### 2. BLOQUEA — El token sale en el `Referer` de los recursos, y el `no-referrer` documentado no existe en el servidor completo (R9, `docs/security.md`)

- Dónde: `api/src/routes/cabeceras.rs:47,58` (la capa global usa `overriding`) pisa el valor de `api/src/routes/seguimiento_publico.rs:145-148`. El HTML de `/s/<token>` lo sirve `api/src/routes/web.rs` con la misma capa.
- Reproducir: con el servidor completo y `web/dist`, `/api/v2/s/<token>` y `/s/<token>` responden `Referrer-Policy: strict-origin-when-cross-origin`. En Chromium, el CSS, el JS principal y unos 15 archivos de `/assets/*` se piden con `Referer: …/s/<TOKEN>`. El `<meta name="referrer">` de `VistaPublica.tsx:149` llega tarde: lo pone React cuando esos archivos ya se pidieron.
- Alcance real: el `Referer` solo va al mismo dominio; no vi peticiones a otros. El riesgo está en los registros del proxy o de una CDN que guarden esa cabecera. `docs/despliegue.md:198-205` dice que basta excluir `/s/` y `/api/v2/s/`, y no basta: el token queda en las líneas de `/assets/*`. `docs/security.md:49` afirma `no-referrer` «en todas sus respuestas», y en producción es falso.
- La prueba no lo ve: `api/tests/enlaces_publico.rs:281` solo pide que la cabecera exista, sobre el router sin la capa global. Cambiar `no-referrer` por `unsafe-url` deja las 139 pruebas en verde.
- Corrección: capa global con `if_not_present` para esa cabecera, servir el HTML de `/s/*` con `no-referrer` (y, de paso, `X-Robots-Tag: noindex`), probar el valor exacto sobre el servidor completo en la API y en el HTML, y ajustar la guía de despliegue.

### 3. MEDIO — Si otra persona ya desactivó el enlace, el diálogo sigue ofreciendo la URL muerta (R16)

- Dónde: `web/src/lib/api/enlaces.ts:122-180` (`procesar`): solo invalida la consulta cuando sale bien.
- Reproducir (navegador, con API simulada que devuelve el 404 real): abrir el diálogo con un enlace activo, revocarlo desde otra sesión y pulsar «Desactivar enlace» o «Guardar cambios». Sale «No encontramos ese viaje.», el campo conserva la URL y «Copiar enlace» sigue habilitado.
- Efecto: el mensaje habla del viaje, que sí existe, y la persona puede repartir un enlace que no abre.
- La prueba simula «No encontramos ese enlace.» (`DialogoCompartir.test.tsx:63,478`), un texto que la API nunca manda.
- Corrección: invalidar también tras 404 y 409, dar un mensaje propio («Ese enlace ya no está activo.») y usar en la prueba el texto real.

### 4. BAJO — Pulsar Enter dos veces desactiva el enlace (R12, R15)

- Dónde: `web/src/lib/ui/DialogoCompartir.tsx:303-350`.
- Reproducir: foco en «Desactivar enlace» y Enter dos veces: queda revocado, a 1440 y a 390 px. Tras la primera pulsación el foco ya está en el botón destructivo de la confirmación. El doble clic no lo provoca.
- Corrección: llevar el foco a «Cancelar» o al texto de la confirmación al mostrarla (un `key` distinto evita que React reutilice el botón).

### 5. BAJO — El foco se pierde al reintentar en la vista pública (R15)

- Dónde: `web/src/lib/ui/VistaPublica.tsx:118-124`.
- Reproducir: con error de red, Enter en «Reintentar»; al cargar, el foco queda en `<body>`.
- Corrección: llevar el foco al encabezado del viaje cuando el reintento sale bien.

### 6. BAJO — `Retry-After` queda hasta un segundo corto (R9)

- Dónde: `api/src/limite.rs:282` (`as_secs().max(1)`); las líneas 236 y 251 ya redondean hacia arriba.
- Reproducir: denegada con 59 s; tras esperar 59 s vuelve a negar con 1 s. La web habilita «Reintentar» justo entonces y falla otra vez.
- Corrección: usar `segundos_hasta` también ahí.

### 7. BAJO — Con la unidad o el cliente inactivo no se puede desactivar el enlace (R4)

- Reproducir: desactivar la unidad del viaje. `DELETE` de monitoreo da 404; al reactivar la unidad, el mismo enlace vuelve a abrir con 200. Mientras está inactiva el enlace no abre, así que no hay fuga.
- Corrección: permitir el `DELETE` aunque la unidad o el cliente estén inactivos, o anotarlo como límite aceptado.

### 8. BAJO — Hook después de un `return` condicional

- Dónde: `web/src/lib/ui/DialogoCompartir.tsx:97-99` (`useAhora()` va tras `if (!puedeCompartir) return null`).
- Reproducir: montar con `puedeCompartir={false}` y pasar a `true`: «Rendered more hooks than during the previous render». Ninguna pantalla actual cambia ese valor en caliente.
- Corrección: subir el hook.

### 9. BAJO — Con el permiso de mapa apagado la página sigue hablando del mapa (R10)

- Dónde: `web/src/lib/ui/VistaPublica.tsx:207`.
- Reproducir: enlace con `mostrar_mapa: false`: sale «El mapa en vivo todavía no está disponible.». `design.md` pide no dibujar la sección sin el permiso.
- La respuesta pública no trae `mostrar_mapa`, así que la 20 tendrá que cambiar función, contrato y migración, aunque `design.md` dice que no.
- Corrección: devolver `mostrar_mapa` ahora, o anotarlo en la spec de la 20.

### 10. BAJO — A 390 px no se ven «Real» ni «Diferencia» (R10, R17)

- Reproducir: abrir la vista pública a 390 px: de la tabla se ven «Hito» y «Programado»; las otras dos exigen desplazar dentro de la tarjeta, sin ninguna señal. `docs/DISENO.md:83` acepta el desplazamiento, pero aquí lo oculto es justo lo que busca el destinatario.
- Corrección: dar una pista visual o apilar las columnas en celular.

### 11. BAJO — Pruebas que no protegen lo que dicen

- «Copiar enlace» con la ruta relativa en vez de la URL completa deja en verde las 42 unitarias y las 23 de navegador (1440). `DialogoCompartir.test.tsx:216` usa `stringContaining("/s/…")`. Conviene exigir la URL exacta con su dominio.
- Quitar `pg_temp` del final de `search_path` en `tracker_enlace_publico` deja todo en verde. El código actual está bien; falta una aserción que lo fije.

## Hallazgos solo leídos (todos bajos)

12. `VistaPublica.tsx:39-44`: sin permiso de horarios todos los tramos se infieren pendientes, y el encabezado muestra siempre el tramo 1 aunque el viaje vaya en el 2 (R10).
13. Un viaje en curso sin retraso muestra «Sin GPS» a alguien sin cuenta (lo vi también en navegador). Hay una prueba que lo fija, así que es una decisión de producto: para quien recibe la carga puede parecer una falla.
14. «Sin cambio (vence el dd/mm/aaaa)» no dice la hora, y un enlace de 24 h la necesita (R11).
15. `API_PROXIES_DE_CONFIANZA` mal escrita se ignora sin aviso (`limite.rs:88`). Con un error de dedo, todos los visitantes comparten un límite. Conviene un aviso al arrancar.
16. `web/src/lib/ui/detalleViaje.test.tsx` quitó «Compartir» entero del patrón prohibido, y podría colarse «Compartir ETA». El e2e sí lo conserva.
17. Documentos: `design.md`, `tasks.md` y `traceability.md` siguen en `status: draft`; las 57 casillas de `tasks.md` están sin marcar; queda un comentario viejo en `DialogoCompartir.test.tsx:3` («hasta que la parte 1 publique…»).

## Las pruebas, rompiendo el código

Copia fuera del worktree: 46 cambios, 41 detectados y 5 que sobreviven. Cada uno se revirtió. API: 139 pruebas en verde sin cambios (`--lib`, las cinco `enlaces_*` y `auth_rls`). Web: 42 unitarias y 23 de navegador a 1440 en verde sin cambios.

| Requisito | Cambios | Detectados | Sobreviven |
|---|---|---|---|
| R1, R3, R4 (reintentos, simultaneidad, vigencia, fase) | 6 | 5 | quitar la guarda de fase de la ruta `DELETE`: equivalente, el caso de uso la vuelve a comprobar |
| R3, R5, R11 a R16 (diálogo y pantallas) | 10 | 9 | copiar la ruta relativa (hallazgo 11) |
| R6 (roles, RLS, huella) | 6 | 4 | filtro de cliente en `ver_enlaces`: equivalente, `viajes` ya está bajo RLS; `search_path` (hallazgo 11) |
| R7 (lista cerrada y permisos) | 4 | 4 | — |
| R8 (404 único) | 4 | 4 | — |
| R9 y R10 (límite, proxies, cabeceras, tramo en curso) | 10 | 9 | `no-referrer` (hallazgo 2) |
| R18 (sin sesión ni Clerk) | 4 | 4 | — |
| R19 (papelera) | 2 | 2 | — |

Otras comprobaciones ejecutadas:

- 8 rondas de 6 altas a la vez, 9 operaciones mezcladas y 4 reintentos con la misma clave: siempre queda un enlace activo, los reintentos devuelven el mismo cuerpo y ningún token reemplazado abre.
- Con los permisos apagados, la respuesta real solo trae folio, económico, estado, retraso y las rutas por tramo: sin ids, placas, teléfonos ni cliente.
- La petición a la API pública sale sin `Authorization`, cookie ni `Referer`; no hay peticiones a otros dominios ni datos en `localStorage` o `sessionStorage`; axe sin violaciones.
- Todas las pruebas y commits citados en `traceability.md` existen, y cada requisito tiene al menos una prueba que lo nombra.
- `web/e2e/detalle-viaje.spec.ts`: el cambio es legítimo. R14 pone el botón ahí; la prueba ahora exige que se vea y conserva la prohibición de «Compartir ETA» y el resto de la lista.

## Checklist C2 — Estado coherente
- [x] Solo 1 feature in_progress (la 19)
- [x] progress/current.md actualizado

## Checklist C3 — Arquitectura
- [x] `domain/enlaces.rs` sin SQL ni HTTP
- [x] Contratos puros en domain
- [x] Casos de uso en `casos/`, consultas en `db/`
- [x] Sin regla de negocio en rutas ni consultas

## Checklist C4 — TDD
- [x] Cada R tiene al menos una prueba que lo nombra
- [ ] Historial test-primero: los commits traen prueba y código juntos (`5d9dafb`, `7ca7aad`, `7186929`), así que no se puede confirmar. No bloquea.

## Checklist C5 — Trazabilidad
- [x] Sin filas «pendiente». R10 declara que faltan mapa y ETA, que llegan con la 20
- [x] Formato de commits. `5d9dafb` y `9ee4b82` llevan otro coautor, ya declarado

## Checklist C6 — Spec aprobada
- [x] requirements.md `approved` con la casilla marcada

## Checklist C7 — Sin código huérfano
- [x] N/A — no reemplaza nada existente

## Checklist C8 — Seguridad
- [x] audit-deps sin hallazgos en cargo ni pnpm. `composer` no está instalado: `legacy/` sin auditar, ajeno a esta feature
- [x] Sin secretos en el diff
- [ ] Entradas externas validadas: falta el token no UTF-8 (hallazgo 1)
- [x] Operaciones con autorización y prueba de acceso denegado
- [ ] Controles activos: `no-referrer` queda pisado (hallazgo 2)

## Checklist C9 — Stack y dependencias
- [x] N/A — manifiestos y lockfiles sin cambios; stack-check sin avisos

## Checklist C10 — Formato del código
- [x] `scripts/format --check` sobre los archivos de la feature: OK formato al día
- [x] Sin formateo masivo ajeno

## Checklist C11 — Producto y diseño propios
- [x] Sin colores sueltos ni valores arbitrarios en las líneas añadidas
- [x] Vocabulario de `docs/product.md` («Compartir seguimiento»)
- [ ] Estados y foco: hallazgos 3, 4, 5 y 9

## Para saber

- Durante la revisión, `pnpm exec` en mi copia reescribió por error los enlaces de `node_modules` de este worktree, porque la copia los compartía. Los repuse con `pnpm install --frozen-lockfile --offline` y comprobé que no queda ninguno apuntando a la copia y que `tsc --noEmit` pasa. No cambió ningún archivo versionado.
- La copia, los scripts y `api/target/rev19` se borraron al terminar.

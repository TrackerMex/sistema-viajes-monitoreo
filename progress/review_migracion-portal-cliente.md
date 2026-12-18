# review: migracion-portal-cliente

## Re-revisión (Paso 3)

Fecha: 2026-12-17
Versión revisada: `d58d6d1` (`cf36453` + `d58d6d1`), rama `feat/migracion-portal-cliente` (worktree `portal-15`)
**Veredicto: APROBADO**

### Contraste contra `hallazgo4-plan.md` y el Paso 2

- **`cf36453` (Hallazgo 4 / R48 — guardas SQL en `db/migrations/0015_portal_cliente.sql` y `api/tests/portal_cliente_permisos.rs`)**:
  - Implementa las cuatro guardas propuestas en `progress/migracion-portal-cliente/hallazgo4-plan.md` §3: `cambio_del_portal` exige `activo` en `unidades` (impide bajas por SQL directo manteniendo reactivación), `evento_portal` exige `d.eliminado_at IS NULL AND d.folio = v.folio` en `'despacho'` y `viaje_id IS NULL AND folio IS NULL AND tramo_numero IS NULL` en `'unidad'`, `'operador'`, `'contacto'` y `'ruta'`, y `tracker_prog_insertar_viaje` / `tracker_prog_actualizar_folio` validan folio no vacío (`23514`) ni duplicado por cliente (`23505`).
  - Cubierto por las 3 pruebas nuevas en `portal_cliente_permisos.rs`: `r48_editor_no_puede_dar_de_baja_una_unidad_por_sql`, `r48_evento_portal_rechaza_despacho_de_otro_folio_y_viaje_en_catalogos` y `r48_funciones_prog_rechazan_folio_vacio_o_duplicado`.
- **`d58d6d1` (Hallazgo L / R53, R62 — `FormularioViaje.tsx`, `ResumenViaje.tsx`, `FormularioViaje.test.tsx`)**:
  - Resuelve el hallazgo L señalado en el Paso 2 y la Tercera revisión: `FormularioViaje.tsx` calcula `numerosVisibles` con el `tramo_numero` real en modos `corregir` y `agregar-tramo` y lo pasa a `TarjetaTramo` (`numero`) y a `ResumenViaje` (`numeros`).
  - Cubierto por la prueba nueva en `FormularioViaje.test.tsx` con tramos `1, 3, 4` verificando encabezados y resumen sin mostrar `Tramo 2`.

### Pruebas focalizadas y cierre completo sobre `d58d6d1`

- Rust focalizado (`cargo test --manifest-path api/Cargo.toml --test 'portal_cliente_*'`): **140 passed, 0 failed** en 10m50s (`portal_cliente_aislamiento`: 4, `portal_cliente_catalogos`: 21, `portal_cliente_cobertura`: 12, `portal_cliente_concurrencia`: 15, `portal_cliente_contrato`: 1, `portal_cliente_lecturas`: 7, `portal_cliente_paridad`: 27, `portal_cliente_permisos`: 14, `portal_cliente_programar`: 17, `portal_cliente_tramos`: 22).
- Web Vitest (`pnpm --dir web test`): **97 archivos, 1064 passed, 0 failed** en 63.13s (incluye `FormularioViaje.test.tsx` con la prueba de `TarjetaTramo` y `ResumenViaje` para tramos `1, 3, 4`).
- Base `tracker_rev15` (`127.0.0.1:5435`) recreada desde cero y migrada con `sqlx migrate run` (`0001`–`0016`) tras la actualización de `0015_portal_cliente.sql` en `cf36453` (`entorno_dev`: 7/7 ok).
- `./init.sh` completo de cierre (`DATABASE_URL="postgres://tracker:tracker@127.0.0.1:5435/tracker_rev15" CARGO_BUILD_JOBS=4 ./init.sh`): código de salida `0` en 8m34s (`cargo build`, `vite build`, todas las suites de `cargo test` y Vitest 97/97 · 1064 tests en 490 s, `clippy`, `oxlint --deny-warnings` 0 warnings/0 errors en 305 archivos, `oxfmt`/`rustfmt`/`shfmt`, `tsc --noEmit` y `cargo audit` con 0 vulnerabilidades en 309 crates).
- Playwright completo (`E2E_PUERTO=4183 pnpm --dir web test:e2e`): código de salida `0` en 8m54s (**443 passed, 53 skipped** por ancho de pantalla en los 4 proyectos, `0 failed`). Capturas restauradas después con `git restore`.

## Verificación independiente (Paso 2)

Fecha: 2026-12-17
Versión revisada: `1dfa716`, rama `feat/migracion-portal-cliente` (worktree `portal-15`)
Base de prueba: `postgres://tracker:tracker@127.0.0.1:5435/tracker_rev15` · Playwright: `E2E_PUERTO=4183`
**Veredicto: CAMBIOS**

### Evidencia ejecutada sobre `1dfa716`

- `./init.sh` completo: código de salida `0` (44m40s):
  - `cargo build` + `vite build`: verde.
  - `cargo test`: todas las suites pasaron (`0 failed`). En particular `portal_cliente_*` (137/137): `portal_cliente_aislamiento` (4), `portal_cliente_catalogos` (21), `portal_cliente_cobertura` (12), `portal_cliente_concurrencia` (15), `portal_cliente_contrato` (1), `portal_cliente_lecturas` (7), `portal_cliente_paridad` (27), `portal_cliente_permisos` (11), `portal_cliente_programar` (17), `portal_cliente_tramos` (22).
  - Vitest (`pnpm --dir web test`): `97 passed (97)`, `1063 passed (1063)`.
  - Lint / Formato / Typecheck / Auditoría: `clippy`, `oxlint --deny-warnings` (0 warnings, 0 errors en 305 archivos), `oxfmt` (595), `rustfmt` (263), `shfmt` (2), `tsc --noEmit` y `cargo audit` (309 crates, 0 vulnerabilidades) en verde.
- Playwright completo (`E2E_PUERTO=4183 pnpm --dir web test:e2e`): código de salida `0` (8m57s), `443 passed`, `53 skipped` (saltos condicionales por ancho de pantalla en los 4 proyectos), `0 failed`. Capturas actualizadas restauradas después con `git restore`.
- `specs/migracion-portal-cliente/traceability.md`: completo de `R1` a `R67`, sin filas pendientes.

### Reproducción de hallazgos 1 a 8 (Paso 1) y hallazgo L (Tercera revisión)

- **1–3, 6–7 (Web — `Planificar viaje`)**: verificados como corregidos en `1dfa716` con las pruebas verdes de `web/src/routes/_cliente/-planificar/captura.test.tsx`, `refrescarCaptura.test.ts` y `FormularioViaje.tsx` (fecha de inicio mueve horarios y avisa discrepancias; recarga conserva captura y muestra conflictos/errores con «Reintentar» sin borrar ni afirmar catálogos vacíos; aviso de envío recibe foco y queda a la vista; cambiar de modo «Corregir» a «Planificar viaje» limpia el formulario).
- **4 (`pg_temp` / `search_path`)**: corregido en `db/migrations/0015_portal_cliente.sql` (`SET search_path = pg_catalog, public, pg_temp`) y verificado por `portal_cliente_permisos.rs::r48_la_api_no_puede_crear_tablas_temporales` y `r48_toda_funcion_con_permisos_ajenos_busca_al_final_en_pg_temp`.
- **5 (`Corregir folio pisa despacho`)**: corregido y verificado por `portal_cliente_tramos.rs::r7_r25_el_despacho_conserva_lo_que_la_peticion_no_cambia`.
- **8 (`Protecciones R25 y R47`)**: corregido y verificado por `portal_cliente_aislamiento.rs::r47_sin_filtro_no_programa_viajes_de_otro_cliente` y `portal_cliente_tramos.rs`.
- **Hallazgo L (Tercera revisión — Medio · R53, R62) — SIGUE ABIERTO**: en `web/src/routes/_cliente/-planificar/FormularioViaje.tsx:1213` se sigue pasando `numero={indice + 1}` a `TarjetaTramo` (y en `web/src/routes/_cliente/-planificar/ResumenViaje.tsx:65` se muestra `Tramo {indice + 1}:`), de modo que si un viaje trae tramos `1, 3, 4` tras borrar un tramo en monitoreo, la pantalla de corregir los etiqueta como `1, 2, 3` en lugar de su `tramo_numero` real.

## Tercera revisión

Fecha: 2026-12-17
Versión revisada: `1dfa716`, rama `feat/migracion-portal-cliente` (solo `git diff e1d0865..1dfa716`)
**Veredicto: CAMBIOS** (1 hallazgo medio que hay que corregir antes de cerrar, 3 bajos)

A–K están corregidos y `./init.sh` y Playwright completos pasan. Queda una parte del
error de R62: el cambio ya llega al tramo correcto, pero la pantalla lo llama con otro
número que el resto del producto.

### Lo que hay que corregir

**L. Medio · R53, R62 · `FormularioViaje.tsx` L1213, `ResumenViaje.tsx` L65, `captura.ts`
L132, `web/src/lib/dominio/programacion.ts` L307.** Con tramos 1, 3 y 4, «Planificar
viaje» los llama 1, 2 y 3.

- **Qué pasa:** la tarjeta, el resumen y los avisos usan el lugar en la lista
  (`indice + 1`), no `tramo_numero`. El tramo Celaya → Silao es «Tramo 3» en «Mis
  viajes» y «Tramo 2» al corregirlo. Quien quiere corregir el «Tramo 3» que vio en «Mis
  viajes», o que le dijo monitoreo, abre la tarjeta «Tramo 3», que es el tramo 4.
- **También:** el error de la API «Revisa «tramos[4].salida_carga»…» sale dentro de la
  tarjeta «Tramo 3», y el tramo que se agrega se titula «Tramo 4» y se guarda como 5.
- **Se alcanza de verdad:** en la API real, monitoreo mandó el tramo 2 a la papelera
  (200), el `cliente_editor` recibió 1, 3 y 4, corrigió el 4 (200) y agregó uno (201, con
  número 5).
- **No es una regresión ni manda el dato a otro tramo:** la numeración ya era así en
  `e1d0865` y no la vi en la segunda revisión. Cada tarjeta enseña su propio origen y
  destino, así que la persona puede notarlo. Lo pido antes de cerrar porque lleva a
  corregir el horario del tramo equivocado sin ningún aviso.
- **Corrección sugerida:** titular con el `tramo_numero` guardado, también en el resumen,
  los choques, lo perdido y los mensajes de orden; para el tramo nuevo, el último más 1.
  Con una prueba de tramos 1, 3 y 4 que mire los títulos.

### Bajos, no bloquean

**M. R9, R58 · `FormularioViaje.tsx` L931.** El choque se da por visto si el foco está en
los avisos, aunque sea otro choque. Si la persona acaba de «Volver a cargar» (el foco
queda ahí) y otra versión llega por detrás con un choque nuevo, un solo «Guardar
correcciones» pisa el valor ajeno. Reproducido en Vitest, no en el navegador. Es raro: el
viaje no se vuelve a pedir al regresar a la ventana, solo con un cambio de fase o un 409
de solo lectura. Corrección sugerida: recordar qué choques se vieron, no solo dónde
estaba el foco.

**N. Prueba · R58 · `captura.ts`.** Marcar como choque lo que solo cambió la persona en un
tramo no rompe ninguna prueba, aunque un título dice cubrir que cambie un solo lado.

**O. Prueba · R62 · `envio.ts`, `cuerpoCorregir`.** Quitar el `sort` de los tramos guardados
tampoco rompe ninguna. Hoy no afecta: la API siempre los manda por `tramo_numero`.

### Estado de A–K y de R62

| # | Estado | Cómo se comprobó |
|---|---|---|
| A Campos de monitoreo en las altas | Corregido | 650 peticiones (13 campos, 5 cuerpos, 10 rutas del portal): 650 responden 403 y la base no cambia |
| B Trazabilidad | Corregido | 67 filas sin huecos; las pruebas citadas existen y los 31 commits están en la rama |
| C Cambio en los dos lados | Corregido, queda M | Dice el valor nuevo; el primer «Guardar correcciones» lleva al aviso y el segundo guarda; si el dato cambia otra vez, vuelve a detener |
| D 404 al perder un cliente | Corregido | Solo cuenta el cliente de la petición |
| E Guardar sin cambios | Corregido | No hay petición y lo dice |
| F, G, H, I | Corregidos | Pruebas propias, que fallan al deshacer cada arreglo |
| J Catálogos en el celular | Corregido | Capturas a 390, 768, 1024 y 1440: todos los datos y las acciones se leen completos |
| K Palabras y teléfonos partidos | Corregido | Teléfonos y económicos enteros; solo se parten los correos largos |
| R62 Tramo equivocado (`357a3d1`) | Corregido el dato, queda L | Ver abajo |

**R62, lo que llega a la API.** En la ruta real con una API falsa: con 1, 3 y 4, también
desordenados, cada tarjeta manda su id. Si otra persona quita el 3, restaura el 2 en medio
o cambia los tramos de lugar, el cambio sigue a su id; si el tramo ya no está, se nombra
como perdido y no se envía. El error de la API cae en la tarjeta correcta. Contra la API
real, el `PATCH` al tramo 4 cambió ese tramo y su despacho, y ningún otro.

### Roturas a propósito

En una copia con su propio `node_modules` y su propia compilación. Sin roturas, todo verde.

| Parte | Detectadas | Detalle |
|---|---|---|
| A: altas sin buscar campos reservados, o buscándolos después de leer el JSON | 2 de 2 | `portal_cliente_permisos`, `portal_cliente_programar` |
| D: cuenta cualquier cliente, nunca 404, sin anotar el cliente, siempre 404 | 4 de 4 | `portal_cliente_concurrencia` |
| `e8430be`: sin cada bloqueo, soltándolo antes de ir a Clerk, sin volver a leer la ficha | 6 de 6 | `clerk_operador`: `r17_el_tramite_conserva…` y `r8_si_la_ficha_cambia…` |
| Web (C, E, F, G, H, I, K y R62), Vitest | 20 de 22 | Las otras dos son N y O |
| J y K, Playwright | 6 de 6 | `portal-catalogos.spec.ts` |

Las pruebas de `e8430be` siguen fallando si se quita lo que cuidan.

### Comprobaciones

Con `DATABASE_URL` a `tracker_rev15` en 5435 (apliqué la migración 0016 que faltaba),
`CARGO_BUILD_JOBS=4` y `E2E_PUERTO=4183`.

| Comando | Resultado |
|---|---|
| `./init.sh`, primera corrida | **Salida 101.** 519 pasan y 2 fallan en `lectura_paridad`: `Lock wait timeout exceeded` al cargar el SQL en MariaDB, con otras corridas en la máquina. Se detuvo ahí |
| `cargo test --test lectura_paridad`, sola | 3 pasan en 13.6 s: falló por tiempo, no es un defecto |
| `pnpm test:e2e` completo | Salida 0: 443 pasan, 53 omitidas, 0 fallan (12.2 min) |
| `./init.sh`, segunda corrida completa | **Salida 0.** Cargo: 838 pasan, 0 fallan, 6 ignoradas. Vitest: 1063 pasan. Lint, formato, tipos y auditoría sin errores |
| `bash scripts/stack-check` | Sin avisos |
| Colores o tamaños sueltos en las líneas nuevas de `web/src` | Ninguno |

Playwright corrió entre las dos corridas de `./init.sh`, nunca a la vez que ellas; sí a la
vez que mis roturas de la API en la copia. Reescribió 21 capturas versionadas, que devolví
a su versión.

### Checkpoints que cambian

- **C4:** pasa. Las dos pruebas de R4 que fallaban están en verde. Quedan N y O.
- **C5:** pasa. Sin filas pendientes ni commits en blanco.
- **C8:** pasa. La regla de oro responde 403 en las rutas de escritura del portal y el
  aislamiento se conserva; auditoría limpia.
- **C9:** sin cambios. El diff no toca manifiestos ni lockfiles.
- **C10:** pasa.
- **C11:** pendiente por L: el mismo tramo tiene dos números según la pantalla.

## Segunda revisión

Fecha: 2026-12-17
Versión revisada: `e1d0865`, rama `feat/migracion-portal-cliente` (con la 14, la 24, la 12 y la 19 unidas)
**Veredicto: CAMBIOS** (1 hallazgo bloquea, 1 de trazabilidad, 1 medio, 6 bajos)

Las correcciones resuelven lo que se reportó, pero la unión con la 19 deshizo una
parte del hallazgo 9 y por eso `./init.sh` termina en rojo. Es una línea: con ella,
en mi copia, las dos pruebas que fallan pasan y no se rompe nada más.

### Lo que hay que corregir

**A. Bloquea · R4 · `api/src/routes/envio.rs`, `impl FromRequest for EnvioDeAlta`.**
Un campo de monitoreo en un alta responde 400 en vez de 403.

- **Causa:** en el conflicto de la unión `25e59ab` se tomó el lado de la 19
  (`leer_json(&contenido(req).await?, admite_vacio)?`) y se perdió la búsqueda de
  campos reservados que `57f68e0` había puesto en `cuerpo(...)`. `git show
  --remerge-diff 25e59ab` lo muestra; en `api/`, `web/src` y `db/` es lo único que
  la unión perdió.
- **Alcance:** falla con cualquier campo reservado, no solo con decimales, en
  `POST /viajes`, `/unidades`, `/operadores`, `/contactos` y
  `/rutas-frecuentes/ocultar`. Los `PATCH` y `POST /viajes/{id}/tramos` responden 403.
- **No es una fuga:** la petición se rechaza igual y la base no cambia (40
  peticiones, misma foto antes y después). Lo que falla es la respuesta que pide R4.
- **Reproducción:** `cargo test --test portal_cliente_permisos --test
  portal_cliente_programar`. Fallan
  `r4_r5_un_campo_de_monitoreo_es_403_aunque_el_cuerpo_no_se_pueda_leer` y
  `r4_un_campo_de_monitoreo_es_403_antes_que_cualquier_400`.
- **Corrección:** `let cuerpo = cuerpo(req, admite_vacio).await?;`. Probada en la
  copia: 230 pruebas de `portal_cliente_*`, `enlaces_*` y `administracion*` pasan.

**B. Trazabilidad · `specs/migracion-portal-cliente/traceability.md`.** Diez filas
(R1, R3–R7, R25, R27, R47 y R48) tienen `________` en lugar del commit de
«correcciones de la revisión en la API y la base». Es `57f68e0`.

### Estado de los hallazgos anteriores

| # | Estado | Cómo se comprobó |
|---|---|---|
| 1 Fecha de inicio | Corregido | Sonda en la ruta real: con inicio el 18, los cuatro horarios salen el 18; lo cambiado a mano no se mueve y se avisa |
| 2 Captura borrada | Corregido | Recarga con otra versión, recarga fallida y 503: la captura sigue y se envía la versión nueva |
| 3 Aviso fuera de vista | Corregido | Playwright a 1440 y 390: visible, sin nada encima y con foco. Falla al quitar el foco |
| 4 Tablas temporales | Corregido | Ver «Abuso de lo nuevo» |
| 5 Despacho pisado | Corregido | Cambiar solo el folio conserva cita, andén e instrucciones propios del despacho; el evento solo dice el folio |
| 6 Catálogos fallidos | Corregido | Dice que no cargaron y ofrece «Reintentar» |
| 7 Formulario anterior | Corregido | De «Corregir» a «Planificar viaje» empieza limpio |
| 8 Protecciones sin prueba | Corregido | Las dos roturas que antes pasaban ahora fallan |
| 9 403 antes que 400 | **Reapareció** | Corregido en `57f68e0`, deshecho en `25e59ab`: hallazgo A |
| 10 500 al perder el acceso | Corregido | Seis formas de perderlo, en dos momentos de la petición: 403 o 404, nunca 500 |
| 17 Observaciones | Corregido | Errores por tramo, viajes terminados, tope de 20 s, «Recargar datos», documentos |

### Hallazgos nuevos que no bloquean

**C. Medio · R9, R58 · `FormularioViaje.tsx` L862–871.** Al recargar con una versión
nueva, si otra persona cambió **el mismo campo**, se conserva lo capturado sin decir
que había otro valor. Tras un 409 al menos hay un aviso general. Si el viaje se
refresca por detrás, sin 409, no hay ninguno: «Guardar correcciones» manda la versión
nueva y pisa el cambio ajeno. Así, el control de versión de R9 no protege ese campo.
Corrección sugerida: en `refrescarCaptura`, nombrar en un `Aviso` los campos que
cambiaron en los dos lados.

**D. Bajo · R6 · `api/src/casos/catalogos/mod.rs` L65.** `del_editor` exige conservar
**todos** los clientes, no el de la petición. Con dos clientes, un 409 legítimo en uno
mientras se retira el otro responde 404 «No encontramos ese cliente.». No escribe ni
revela nada, pero el mensaje confunde. Bastaría con mirar el cliente de la petición.

**E. Bajo · R62 · `FormularioViaje.tsx`.** «Guardar correcciones» sin haber cambiado
nada manda `PATCH {}` y la API responde 400 «Revisa «cuerpo»: usa un objeto JSON no
vacío sin claves repetidas.», un texto técnico para el cliente. Mejor no enviarlo.

**F. Bajo · R60 · `FormularioViaje.tsx` L1230–1250.** «Cerrar sesión» con cambios sin
enviar no pregunta, porque `/entrar` está en `SALIDAS_DE_LA_SESION`. La excepción hace
falta cuando la aplicación expulsa a la persona, no cuando ella elige salir.

**G. Bajo · R50, R58.** Tras perder el permiso se lee «Lo que capturaste sigue aquí»,
pero elegir «Planificar viaje» en el riel quita el formulario sin preguntar.

**H. Bajo · R58 · `FormularioViaje.tsx` L913.** Si al recargar el viaje ya no existe,
dice «No encontramos ese viaje. […] revisa tu conexión y vuelve a intentarlo.».
Reintentar no puede funcionar.

**I. Bajo · R66 · `DialogoOperador.tsx`.** La recarga tras un 409 funciona (la probé
con una sonda), pero ninguna prueba la cuida: quitarla, o seguir con la versión vieja,
deja todo en verde. Unidad y contacto sí tienen prueba.

### Abuso de lo nuevo

- **Tablas temporales:** `tracker_app` y `tracker_servicio` reciben `42501` al crear
  tablas, vistas, secuencias, tipos o funciones temporales, y no pueden crear nada en
  `public` ni cambiar las funciones. Con el permiso devuelto a propósito, las guardas
  siguen dando el rol y los clientes verdaderos.
- **Perder el acceso a media petición:** cambio a lector, monitorista o admin, 403
  `sin_permiso`; sin el cliente o con el cliente inactivo, 404; cuenta inactiva, 403
  `sin_acceso`, o 404 del viaje si ocurre antes de leerlo. Si pierde un cliente ajeno
  al viaje, la corrección se guarda, como debe.
- **`cambian` en `tracker_prog_actualizar_despacho`:** admite nulo, vacío, nombres
  repetidos y columnas de monitoreo sin error, pero no las escribe: la función no las
  nombra y su rol dueño no tiene permiso sobre ellas. Una salida de patio nula da
  `23502`.
- **Recarga que conserva la captura:** si entretanto agregaron otro tramo, el nuevo
  queda después, marca el error de orden y no envía. Lo único que encontré es C.

### Roturas a propósito

En una copia fuera del worktree con su propio `node_modules`, y con el arreglo de A
aplicado para partir de verde: 45 roturas (16 en la API y la base, 29 en la web). Las
pruebas notaron 43. Las dos que pasan son las de I. El aviso del navegador al recargar
la página solo lo nota Playwright, y es suficiente.

### El límite aceptado se sostiene

Es más fuerte de lo que dice la entrega. `importar` y `refrescar` pasan por
`tomar_para_comando` (`api/src/db/comando.rs`), que los rechaza con la escritura
encendida y comparte bloqueo con el cambio de fase. Con el portal abierto,
`ultimo_refresco` no puede cambiar. Queda una ventana: una pestaña que capturó en solo
lectura y que se entera a la vez de la última copia y de la apertura. Es una sola vez,
en el corte, y no pierde nada enviado. Conviene corregir la frase «No ocurre en la
práctica» con ese caso.

### Comprobaciones

| Qué | Resultado |
|---|---|
| `./init.sh` completo | **Falla (101)** en `cargo test`, por A |
| `cargo test --no-fail-fast` | 835 pasan, **2 fallan** (las de A), 6 ignoradas |
| Clippy, tipos, lint, formato, auditoría | Sin errores |
| Vitest | 1045 pasan (96 archivos) |
| Playwright completo (`E2E_PUERTO=4178`) | 425 pasan, 43 omitidas por ancho, 0 fallan |
| Trazabilidad | 67 filas; las 423 pruebas citadas existen; los commits citados están en la rama; falta B |

Playwright reescribió 21 capturas versionadas; las devolví con `git restore`. El grafo
de mapas está desactualizado (solo avisa).

**Para aprobar:** A y B, y `./init.sh` en verde. C–I pueden ir aquí o quedar
registrados para después; recomiendo C antes del corte.

### Entorno, fuera del código

Los enlaces de `web/node_modules` de este worktree pasan por
`/tmp/opencode/portal15-mut/web/node_modules`. Si se limpia `/tmp`, la web deja de
resolver módulos. Se arregla con `pnpm install` en `web/`. No lo toqué.

---

## Paso 1 (primera revisión)

Fecha: 2026-12-16
Versión revisada: `e235366`, rama `feat/migracion-portal-cliente` (base `570a849`)
**Veredicto del paso 1: CAMBIOS** (2 hallazgos bloquean, 6 medios, 9 bajos)

Alcance del paso 1: código de esta rama. `./init.sh` completo, Playwright completo y
la unión con la 14, la 24 y la 12 son del paso 2 y **no se han corrido**.

Las pruebas y sondas corrieron en una copia del commit fuera del worktree, contra
el PostgreSQL de `localhost:5435`. En el worktree solo se escribió este archivo.

## Resumen

La API resiste lo que más importaba. Por HTTP no encontré forma de que un
`cliente_editor` escriba lo real ni toque datos de otro cliente; la idempotencia,
los bloqueos, la fase y los cruces de medianoche tienen pruebas que fallan al
romper el código. Los dos bloqueos están en la pantalla «Planificar viaje»: programa
viajes en un día distinto del elegido y borra lo capturado.

| # | Gravedad | Requisito | Hallazgo |
|---|---|---|---|
| 1 | **Bloquea** | R53, R56, R57 | La «Fecha de inicio» no mueve las fechas de los horarios: el viaje se envía para hoy |
| 2 | **Bloquea** | R58, R9, R59, R62 | «Volver a cargar», una recarga fallida o un 503 borran lo capturado |
| 3 | Medio | R58 | El aviso del envío fallido queda fuera de la pantalla y sin foco |
| 4 | Medio | R48 | Con SQL como `tracker_app`, una tabla temporal engaña a las guardas de rol y cliente |
| 5 | Medio | R7, R25 | Corregir solo el folio pisa otros datos del despacho y el evento no lo dice |
| 6 | Medio | R52 | Si fallan los catálogos, dice «Este cliente no tiene unidades activas.» |
| 7 | Medio | R51, R60 | De «Corregir» a «Planificar viaje» por el riel se conserva el viaje anterior |
| 8 | Medio | R25, R47 | Dos protecciones sin prueba que las cuide: la cita del despacho y la política de alta |
| 9–17 | Bajo | varios | Ver abajo |

## Hallazgos que bloquean

### 1. La «Fecha de inicio» no mueve las fechas de los horarios (R53, R56, R57)

- **Dónde:** `web/src/routes/_cliente/-planificar/FormularioViaje.tsx:106` (el
  formulario nace con `tramoVacio(hoy)`, o sea con las cuatro fechas puestas) y
  `:408-425` (`alCambiarFechaInicio` solo propone si la fecha de salida de patio está
  vacía, y nunca lo está). `ResumenViaje.tsx:62-76` muestra solo horas.
- **Reproducción (ejecutada, con la ruta real):** hoy es 2026-12-16. Abrir
  `/planificar`, poner «Fecha de inicio» 18/12/2026, llenar folio, unidad, origen y
  destino, capturar solo las cuatro horas y elegir «Enviar a monitoreo». El `POST` sale
  con los cuatro horarios del **2026-12-16**, sin error. El resumen dice «Fecha de inicio
  18/12/2026» y horas sin fecha.
- **Por qué bloquea:** monitoreo recibe el viaje para otro día y nadie ve el aviso. R53
  pide que la fecha de cada horario se proponga con la fecha de inicio.
- **Por qué no lo vio la prueba:** la de R53 vacía las fechas a mano antes de cambiar la
  de inicio; lo dice su comentario (`FormularioViaje.test.tsx:1388`).
- **Corrección sugerida:** al cambiar la fecha de inicio, mover las fechas propuestas que
  la persona no haya tocado; avisar si la fecha de inicio no coincide con la primera
  salida; mostrar la fecha junto a las horas en el resumen. Probarlo sin vaciar campos.

### 2. Se pierde lo capturado al recargar el viaje o con un 503 (R58, R9, R59, R62)

R58 pide «conservar lo capturado» ante un error del envío. Hay tres caminos que lo borran,
los tres reproducidos:

- **2a.** En «Agregar tramo», un 409 `conflicto` ofrece «Volver a cargar». Al pulsarlo, el
  tramo nuevo (origen, horarios, instrucciones) queda vacío sin preguntar. Basta que
  monitoreo registre un real mientras el cliente captura.
  `FormularioViaje.tsx:740-760` (`form.reset(nuevos)`).
- **2b.** Si esa recarga falla por la red, `planificar.tsx:118` desmonta el formulario
  aunque ya había datos. «Reintentar» trae el viaje, pero la captura ya no existe.
- **2c.** Con un 503 `solo_lectura`, si el viaje cambió entretanto,
  `alResponderSoloLectura` (`planificar.tsx:147`) vuelve a pedir el viaje, llega otra
  versión y se borran la captura **y el aviso**, sin que la persona pulse nada.
- **Corrección sugerida:** al cambiar la versión, conservar el tramo nuevo (agregar) o los
  campos tocados (corregir) y refrescar solo lo demás; no desmontar si la consulta ya
  tiene `data`; no recargar el viaje por un 503. Una prueba por camino.
- `progress/migracion-portal-cliente/revision-web.md` dio por bueno el reinicio, pero solo
  consideró «Corregir».

## Hallazgos medios

### 3. El aviso del envío fallido no se ve (R58)

- **Dónde:** `FormularioViaje.tsx:819-829`, al principio de un formulario muy alto; el botón
  está al final.
- **Reproducción (Chromium):** enviar con la red caída. El aviso con «Reintentar» queda en
  y = −460 px a 1440×900 y en y = −1466 px a 390×844, y el foco cae en `BODY`.
- **Nota:** las pruebas de R58 solo comprueban que el texto exista.
- **Corrección:** poner el aviso junto al botón, o llevarle el foco y el desplazamiento.

### 4. Una tabla temporal engaña a las guardas (R48)

- **Dónde:** `db/migrations/0004_auth_roles.sql:197,205,219,240,248`. Las cinco funciones de
  las que depende la 0015 tienen `search_path = pg_catalog, public`, sin `pg_temp` al
  final, así que PostgreSQL busca primero en las tablas temporales. Nadie revoca `TEMP`.
- **Reproducción (SQL como `tracker_app`, sesión de un `cliente_lector`):** crear
  `accesos_efectivos` y `usuario_clientes` temporales y dar `SELECT` a `PUBLIC`.
  `tracker_rol_actual()` pasa a `cliente_editor` y los clientes a `[1,2]`; funcionan
  `tracker_prog_insertar_viaje` y `tracker_prog_actualizar_folio` sobre el cliente 1, y
  el `INSERT` en sus `unidades`. Con un `admin` falso, `UPDATE viaje_tramos SET
  salida_patio_real` cambia una fila.
- **Alcance real:** exige SQL arbitrario como `tracker_app`; ninguna ruta lo permite. Quien
  lo tuviera también podría cambiar `tracker.usuario_id` (comprobado). Es código de la
  feature 4, pero R48 promete que la base lo impide «aunque la API tuviera un error». Las
  funciones propias de la 0015 sí llevan `pg_temp` al final.
- **Corrección:** en la 0015, `ALTER FUNCTION … SET search_path = pg_catalog, public,
  pg_temp` para esas cinco y para `tracker_origen_visible` (`0005_lectura_viajes.sql:52`);
  revisar `tracker_huella_papelera` (`0010_papelera.sql:26`), y revocar `TEMP` a `PUBLIC`.
  Agregar la prueba. Corregir `design.md:263`, que describe el valor sin `pg_temp`.

### 5. Corregir solo el folio pisa el despacho sin decirlo (R7, R25)

- **Dónde:** `db/migrations/0015_portal_cliente.sql:270-282` escribe todas las columnas del
  despacho con los datos del tramo; `api/src/casos/viajes/corregir_programacion.rs:380-398`
  calcula el evento comparando el tramo, no el despacho.
- **Reproducción:** con un despacho que difería de su tramo (lugar de carga «Andén 4»,
  instrucciones «Llamar antes», cita 15 min después), `PATCH {"folio":"F-2"}` da 200. El
  despacho queda sin lugar ni instrucciones y con la cita del tramo. El evento
  `despacho_corregido` y `planificador_campos_editados` solo nombran `folio`.
- **Corrección:** escribir en el despacho solo los campos que cambian, o leer el despacho
  antes y registrar su antes y después reales.

### 6. Un fallo de red se presenta como catálogo vacío (R52)

- **Dónde:** `DatosGenerales.tsx:51-52,136,162`; `FormularioViaje.tsx:858` pasa
  `cargandoCatalogos` en falso también cuando la consulta falla.
- **Reproducción:** con `GET /unidades` en 500, dice «Este cliente no tiene unidades
  activas.» y enlaza a «Unidades», sin «Reintentar». Igual con operadores.
- **Corrección:** distinguir el error y ofrecer «Reintentar».

### 7. El formulario conserva el viaje anterior al cambiar de modo (R51, R60)

- **Dónde:** `planificar.tsx:138` (sin `key`) y `FormularioViaje.tsx:1010,1046`
  (`permitirRef` queda en verdadero).
- **Reproducción:** en `/planificar?viaje=201&modo=corregir`, elegir «Planificar viaje» en
  el riel. La dirección pasa a `/planificar`, pero siguen el folio TN-48340 y sus tramos,
  ahora en modo crear. Si había cambios y se eligió «Salir sin enviar», también se
  conservan, y la siguiente salida con cambios **ya no pregunta**.
- **Corrección:** `key` con modo e id del viaje.

### 8. Dos protecciones sin prueba que las cuide (R25, R47)

Al romper el código, las pruebas siguieron en verde y el efecto se confirmó con una sonda:

- **R25:** quitar `cita_carga` de `tracker_prog_actualizar_despacho` deja 21/21 en
  `portal_cliente_tramos`. El despacho conserva la cita vieja (09:00 contra 09:30 del
  tramo). La prueba compara el evento, no las columnas del despacho.
- **R47:** quitar el filtro de cliente de la política de alta de los catálogos deja 11/11.
  Sin ese filtro, un editor del cliente 2 inserta unidades y operadores del cliente 1. La
  prueba no lo nota porque su `INSERT … RETURNING` falla por la política de lectura.
- **Corrección:** comparar las cuatro columnas de horario del despacho con las del tramo, e
  intentar el alta ajena sin `RETURNING`.

## Hallazgos bajos

Los 9 a 16 se reprodujeron; el 17 agrupa lo que solo leí.

9. **R4/R5. Un decimal en un campo reservado da 400 en vez de 403.**
   `{"vacio_real":12.5}`, `{"gps_latitud":19.43}` o `{"estado":1.5}` responden «no puede
   ser un número decimal»; una clave reservada repetida también da 400. R4 dice que el 403
   prevalece. No se escribe nada. `api/src/routes/envio.rs:253-283`.
10. **R1/R6. 500 si cambian el rol a media petición.** Si la persona pasa a
    `cliente_lector` mientras su petición espera un bloqueo, responde 500 `error_interno`.
    Revierte todo. Al quitarle el cliente o desactivar la cuenta da 404 limpio. Convertir
    el `42501` en 403. `api/src/error.rs:322`.
11. **R58. En «crear», «Volver a cargar» pide `GET /api/v2/viajes/undefined`** y no
    refresca unidades ni operadores. `planificar.tsx:146`.
12. **R58. El error de empalme no se quita al cambiar de unidad.** Tras «El operador Juan
    Pérez ya tiene…», elegir otra unidad cambia el operador a Ana Torres y el error de Juan
    Pérez sigue en el campo. `FormularioViaje.tsx:461`. Además, ninguna prueba web cuida
    que ese 409 caiga en «Operador»: al forzarlo a «Unidad» pasaron las 272.
13. **R56. Si falla `GET /empalmes`, «Comprobando disponibilidad…» no termina.** Seguía
    igual tras 9.5 s. Con respuesta normal funciona. `FormularioViaje.tsx:329`.
14. **R63, C11. La lista de rutas tiene una falla seria de axe («list»).**
    `<ul aria-label="Rutas guardadas">` contiene `<p>` (`BuscadorRutaFrecuente.tsx:98-102,149`)
    y los resultados no se anuncian. El e2e corre axe con la lista cerrada.
15. **R63. Al quitar un tramo, el foco cae en `BODY`.** Llevarlo al tramo anterior o a
    «Agregar tramo».
16. **R60. El navegador frena al recargar o cerrar aunque no haya cambios.** `useBlocker`
    activa `beforeunload` siempre. `FormularioViaje.tsx:1013`.
17. **Solo por lectura:**
    - al quitar un tramo intermedio, los errores y los campos tocados quedan en el número
      equivocado (`FormularioViaje.tsx:114,117,908`, `key={indice}`);
    - Mis viajes ofrece «Agregar tramo» en viajes terminados (`mis-viajes.tsx:166`) y la API
      lo rechaza después de capturar;
    - el envío de Planificar no tiene tope de tiempo, y el de catálogos sí (20 s);
    - en los diálogos de catálogo, «Recargar datos» tras un 409 descarta lo escrito;
    - `viaje_corregido` no está en la lista de eventos de `design.md` §5;
    - `traceability.md` y `design.md` siguen en `status: draft`.

## Qué comprobé ejecutando

**Pruebas de la feature, en la copia:**

| Archivo | Resultado |
|---|---|
| `portal_cliente_aislamiento` | 4/4 |
| `portal_cliente_catalogos` | 21/21 |
| `portal_cliente_cobertura` | 12/12 |
| `portal_cliente_concurrencia` | 12/12 |
| `portal_cliente_contrato` | 1/1 |
| `portal_cliente_lecturas` | 7/7 |
| `portal_cliente_paridad` | 27/27 |
| `portal_cliente_permisos` | 7/7 |
| `portal_cliente_programar` | 17/17 |
| `portal_cliente_tramos` | 21/21 |
| Vitest: portal, `lib/api`, `lib/dominio` y Mis viajes | 272/272 |
| Playwright: solo las dos pruebas de R60 a 1440 px | 2/2 |

**Código roto a propósito: 27 cambios (16 en la API y la 0015, 11 en la web).**

| Resultado | Cambios |
|---|---|
| Su prueba falla, como debe (22) | API: R2 fase en la transacción, R4 campo `gps_*`, R4/R48 permiso sobre `salida_patio_real`, R8 huella del recibo, R9 versión, R10 bloqueos, R14 enlace de tramos, R16 fecha pasada, R17 operador, R19 folio, R26 ventana, R26/R43 día en UTC. Web: R50 lector, R53 fecha propuesta, R57 foco, R57/R58 clave repetida, R59 botón, R60 preguntar al salir (solo Playwright; Vitest no lo nota), R61 duplicar, R62 ventana, R62 cuerpo mínimo, R66 reintento |
| Pasa en verde: prueba insuficiente (3) | R25 cita del despacho y R47 política de alta (hallazgo 8); R58 empalme del operador (hallazgo 12) |
| Pasa en verde: queda otra barrera (2) | R48 sin la guarda de `tracker_prog_exigir`, porque las políticas RLS también exigen al editor; R47 sin el filtro explícito en unidades, porque RLS lo cubre. Ninguna prueba cuida esa primera barrera |

**Intentos que la API y la base rechazaron bien:**

- Papelera, viaje ajeno e inexistente dan el mismo 404, con el mismo cuerpo.
- Por SQL directo, el editor no puede poner un operador ajeno, cambiar `cliente_id`,
  insertar en otro cliente, borrar, leer `usuarios`, cambiar la fase, borrar recibos ni
  registrar `estado_cambiado`. `salida_patio_real` cambia 0 filas.
- `tracker_prog_*` sobre otro cliente, o una unidad ajena o dada de baja, da `42501`.
- Nota: por SQL directo el editor sí puede dar de baja una unidad de su cliente
  (`UPDATE unidades SET activo = false`). Ninguna ruta lo ofrece.

**Solo por lectura:** los textos de las pantallas, el diseño a 390 px (salvo la posición del
aviso del hallazgo 3) y los diálogos de Unidades y Contactos.

## Checklist C2 — Estado coherente
- [x] Solo 1 feature `in_progress` (la 15)
- [x] `progress/current.md` actualizado

## Checklist C3 — Arquitectura
- [x] `domain` sin imports de SQLx, Axum ni Tokio
- [x] Los casos no usan Axum ni escriben SQL; el SQL está en `db/`
- [x] Las rutas no consultan la base por su cuenta

## Checklist C4 — TDD
- [x] Cada R<n> tiene al menos una prueba citada (67 filas, 0 citas inexistentes)
- [ ] Las pruebas protegen lo que dicen: fallan R53 (hallazgo 1), R25 y R47 (hallazgo 8)
- [ ] 68 citas llevan en el nombre otro R-id, no el de su fila (p. ej. R7, R17, R65–R67)
- [ ] Prueba primero en el historial: no se puede comprobar, porque pruebas y código van
      en los mismos commits. Las casillas de `tasks.md` siguen sin marcar

## Checklist C5 — Trazabilidad
- [x] Sin filas «pendiente»; los 20 commits citados están en la rama
- [x] Commits con formato y R-ids

## Checklist C6 — Spec aprobada
- [x] `requirements.md` con `status: approved` y casilla marcada (aprobación delegada)

## Checklist C7 — Sin código huérfano
- [x] N/A: no reemplaza código de la app nueva

## Checklist C8 — Seguridad
- [x] `audit-deps`: 0 hallazgos en Cargo y pnpm. Los dos `composer.lock` de `legacy/` no
      se auditaron porque falta `composer`
- [x] Sin secretos en el diff
- [x] Entradas nuevas validadas y anotadas en `docs/security.md`
- [x] Autorización y pruebas de acceso denegado en las operaciones nuevas
- [ ] Guardas de la base: hallazgo 4

## Checklist C9 — Stack y dependencias
- [x] `@tanstack/react-form` 1.33.6 y `zod` 4.6.7, previstas en `AGENTS.md` §9.2, con
      versión exacta y lockfile
- [x] `stack-check` sin avisos

## Checklist C10 — Formato del código
- [x] `scripts/format --check`: formato al día. El SQL no tiene formateador; la 0015 se lee bien

## Checklist C11 — Producto y diseño propios
- [x] Sin colores sueltos ni valores fuera de los tokens en las líneas añadidas
- [x] Estados con ícono y texto; textos en español de México
- [ ] Estados de la spec: hallazgos 3, 6 y 13
- [ ] Accesibilidad: hallazgos 3, 14 y 15

## Pendiente para el paso 2
- `./init.sh` y Playwright completos sobre la unión.
- Repetir las reproducciones de los hallazgos 1 a 8 sobre la versión corregida.
- Que la 0015 no choque con las migraciones y permisos de la 14, la 24 y la 12.

## Output de ./init.sh

No se corrió: es del paso 2.

# Revisión cruzada del reparto de importar e informes (16)

Alcance: `reparto.md`, `encargo-comun.md`, `encargo-1.md` … `encargo-4.md` y
`dudas.md` contra `specs/migracion-importar-informes/{requirements,design,tasks}.md`.
Citas comprobadas con `git show` en `main` y en las ramas
`feat/migracion-administracion` (14), `feat/migracion-notificaciones` (12),
`feat/migracion-portal-cliente` (15) y `feat/pantalla-bitacora` (24); los
submódulos `legacy/` no están inicializados en este worktree, así que las
rutas del PHP se dan por buenas solo donde la spec las cita con línea (ver
punto 3). No se cambió el reparto: cada hallazgo trae el texto de reemplazo.

## Hallazgos

### 1. La descarga de diagnósticos en CSV no tiene dueño (punto 2: archivo necesario que no está en ninguna parte)

- Dónde: `reparto.md:7-8` y `encargo-1.md:7,38`. La ruta
  `GET /api/v2/importaciones/lotes/{id}/errores.csv` exige implementación en
  `api/src/routes/importaciones.rs` (archivo de la parte 1), pero ningún
  encargo la pide: el de la parte 1 llega hasta R16 sin nombrar ese endpoint, y
  el de la parte 2 la prueba en R27 (`encargo-2.md:31`) sin tener el archivo
  en su lista.
- Spec: «el administrador descarga los diagnósticos de un lote propio»
  (requirements.md:58, R27) y la tabla de huecos la asigna a las rutas que
  agrega esta feature (design.md:51).
- Reemplazo — en `encargo-1.md`, tras la viñeta de R14, agregar:
  «**R27 (solo diagnósticos)** `importaciones_archivo.rs::r27_csv_de_diagnósticos_del_lote`:
  la ruta `GET /api/v2/importaciones/lotes/{id}/errores.csv` (suya, en
  `routes/importaciones.rs`) devuelve el CSV del lote propio con las seis
  columnas de R27 en orden de la vista previa, y 404 si el lote es ajeno o no
  existe; la exclusión de valores personales se prueba aquí y en la parte 2
  de punta a punta.»
- Y en `reparto.md:7`, tras «confirmación», agregar «y descarga CSV de
  diagnósticos (R27, solo esa ruta)».

### 2. El contrato «publicado» por la parte 1 no incluye `vista_informe` ni `facetas.clientes`, y la parte 2 no tiene asignados ni el contrato ni `db/viajes.rs` (puntos 1 y 2)

- Dónde: `reparto.md:7-8,16-17` y `encargo-2.md:13,43`. La parte 1 publica el
  contrato «completo» con `informes.rs` provisional, pero `vista_informe` y
  `facetas.clientes` nacen en la parte 2 sobre `GET /viajes`
  (`api/src/routes/viajes.rs`), así que los tipos generados que la parte 3
  activa tras `contrato-listo.md` no los traen. Además, la lista de archivos
  de la parte 2 no incluye `api/src/db/viajes.rs` ni `api/src/casos/viajes/**`
  que el design sí prevé (`design.md:144-145`), ni la regeneración de
  `openapi.json`/`tipos.ts` tras su cambio de contrato (su encargo dice en
  `encargo-2.md:43` «solo registrás lo tuyo si falta», contra la declaración
  de archivos únicos de `reparto.md:21`).
- Spec: «La 16 extiende `GET /viajes` de monitoreo con `vista_informe=kpis` o
  `ejecutivo`. Añade `informe` con referencia temporal, versión, conteos,
  tipos y detalle paginado» (design.md:49).
- Reemplazo — en `reparto.md:16`, sustituir el punto de orden 1 por:
  «1. **La parte 1 publica primero** la migración `0017` entera, las variantes
  de `AppError` y el contrato de las rutas de importación **y** de informes
  (con `routes/informes.rs` provisional), y escribe `contrato-listo.md` **v1**.
  La parte 2, tras su merge, publica `contrato-listo.md` **v2** al agregar
  `vista_informe` y `facetas.clientes` a `GET /viajes` (regenera
  `openapi.json`/`tipos.ts` en ese momento y los commitea por nombre); la
  parte 3 cambia sus tipos locales por los generados al llegar la versión que
  cubra sus pantallas.»
- Y en la fila de la parte 2 (`reparto.md:8`), agregar a sus archivos:
  «`api/src/db/viajes.rs` y `api/src/casos/viajes/` solo si la vista exige
  tocarlos, `web/src/lib/api/{openapi.json,tipos.ts}` (regenerados al publicar
  la v2)». En `encargo-2.md:43`, la primera viñeta debe decir:
  «La migración `0017` es de la parte 1 y no se toca. `routes/mod.rs` y
  `routes/openapi.rs` los dejó registrados la parte 1: solo agregás lo tuyo
  tras su merge, y regenerás el contrato generado al cerrar tu cambio.»

### 3. `api/.sqlx/` no está en ninguna parte (punto 2)

- Dónde: `reparto.md:7-8` (partes 1 y 2 agregan consultas SQLx y ninguna lista
  `api/.sqlx/`).
- Spec: el design la incluye en «Infraestructura» (design.md:145) y el repo
  la exige tras cambiar consultas (`AGENTS.md` §9.4: «después de cambiar
  consultas; commitea .sqlx/»; `docs/conventions.md:21,204`).
- Reemplazo — en `reparto.md`, fila de la parte 1, tras
  `api/tests/auth_rls.rs`, agregar «`api/.sqlx/` (regenerado con
  `cargo sqlx prepare` tras las consultas nuevas; la parte 2 lo regenera tras
  las suyas)». Sin esto, el CI con `SQLX_OFFLINE=true` dejaría de compilar.

### 4. La parte 2 cita dos piezas que no necesita y una que le haría daño (punto 3)

- Dónde: `encargo-2.md:14-15`. «`GET /admin/clientes` de la 14 … para
  opciones de cliente» es una ruta solo-admin de Administración: un
  `monitorista` en KPIs/Informes no puede llamarla (403), y para la
  identificación de clientes en los filtros la propia spec manda otra vía.
  `GET /unidades` ampliado de la 15 (`operador_id`, `version`) tampoco hace
  falta para R17–R28: basta `facetas.unidades`, que ya existe en `main`
  (`api/src/routes/viajes.rs:362`, verificado).
- Spec: «Para monitoreo la 16 agrega `facetas.clientes` de la selección sin
  filtro de cliente a `viajes`» (design.md:48) y «Elegir unidad por
  `facetas.unidades` o `GET /api/v2/unidades?cliente=…`» (design.md:44).
- Reemplazo — sustituir las dos viñetas de `encargo-2.md:14-15` por:
  «- `facetas.unidades` ya existe en `main`
  (`api/src/routes/viajes.rs:362-363`); tu `facetas.clientes` y `vista_informe`
  se agregan ahí sin cambiar la respuesta normal sin el parámetro. No uses
  `GET /admin/clientes` de la 14 para opciones: es ruta solo-admin y un
  monitorista no puede llamarla; las opciones salen de tus propias facetas.»

### 5. La parte 3 cita como base la `Tabla` de viajes, que no sirve para sus tablas (puntos 2 y 3)

- Dónde: `encargo-3.md:13` lista `Tabla` entre los componentes base reutilizables.
  En `main`, `web/src/lib/ui/Tabla.tsx:11-15` es la tabla **de viajes**
  (`PropsDeTabla { viajes }`, sobre `shadcn/table`): no acepta filas de
  correspondencias, vista previa ni informes, y ningún archivo de la parte 3
  cubre esa tabla genérica.
- Spec: las pantallas muestran «Tabla de correspondencias y vista previa con
  fila física…» y tablas de informes (design.md:128-129), y «Toda pantalla
  importa desde `web/src/lib/ui/`» sin uso directo de shadcn (design.md:126).
- Reemplazo — en `encargo-3.md:13`, retirar `Tabla` de la lista y agregar:
  «La `Tabla` de la 8 es la de viajes (`web/src/lib/ui/Tabla.tsx:11-15`): no
  la reusás. Tus tablas (correspondencias, vista previa, informes) se
  construyen con las primitivas de `shadcn/table` que ya viven en
  `web/src/lib/ui/shadcn/table.tsx`, envueltas en un componente propio de
  esta feature en `web/src/lib/ui/` (archivo tuyo, con su prueba).» Y en
  `reparto.md:9`, agregar ese archivo (nombre a fijar por la parte 3) a la
  lista de la parte 3.

### 6. Cuatro frases de la parte 3 sin prueba asignada (punto 1)

- Dónde: `encargo-3.md:19-29`. Ninguna prueba propuesta cubre estas frases;
  todas seguirían en verde si se rompen:
  - R28 en web: «tratarlo como texto en la web» (requirements.md:59). El test
    de R28 vive solo en la parte 2 (PDF/CSV). Falta: título/celda con marcado
    renderizado como texto en Importar/Informes.
  - R30: «gráficas de cumplimiento e incidencias y equivalente textual en
    KPIs» y R39: «La gráfica ofrece los mismos valores en texto sin depender
    del color» (requirements.md:64,73). Ningún test de la parte 3 nombra
    gráficas ni equivalente textual.
  - R35: «o «Informe guardado en Informes.» con acceso a la copia»
    (requirements.md:69). El test de R35 solo cubre la importación.
  - R38: el estado «Sin fecha de validación» (requirements.md:72) no aparece
    en el test de R38, que solo nombra «Sin validación GPS» y antigüedad.
- Reemplazo — agregar a `encargo-3.md`:
  «- **R28/R30/R35/R38 (web)** `InformesPeriodo.test.tsx::r38_textos_de_la_spec`:
  un título con marcado se muestra como texto (sin nodos inyectados); las
  gráficas de KPIs exhiben el equivalente textual con los mismos valores sin
  depender del color; guardar un informe anuncia «Informe guardado en
  Informes.» con acceso a la copia; el estado «Sin fecha de validación» se
  muestra cuando no hay fecha, distinto de «Sin validación GPS». Si se rompe
  una frase, su subcaso es el que cae.»

### 7. R19 no tiene aserción sobre la validación GPS que sí exige (punto 1)

- Dónde: `encargo-2.md:23`. El test propuesto cubre selección por salida de
  patio y selección vacía, pero no el campo «validación GPS» del detalle que
  R19 manda devolver (`requirements.md:47`: «…descarga programada y real,
  vacío, regreso, **validación GPS** e incidencias agrupadas por tipo»), ni
  los estados que el clasificador debe producir (design.md:92 lista
  «Validado», «Validación parcial», «No aplica», «Pendiente de validación» y
  faltantes, desde `getInformeGps`).
- Reemplazo — en `encargo-2.md:23`, tras «selección vacía → ceros y lista
  vacía», agregar: «; el campo de validación GPS clasifica cada tramo en
  «Validado», «Validación parcial», «No aplica» o «Pendiente de validación»
  según `getInformeGps` (tu clasificador puro), y un tramo sin fecha de
  validación no se presenta como validado. Si el clasificador se infiere de
  la mera existencia de `gps_timestamp`, el caso «con fecha pero sin validar»
  lo delata.»

### 8. Dos frases de contrato sin caso de prueba: reintento tras retiro (R6) y tope de copia con 413 (R22) (puntos 1 y 4)

- Dónde: `encargo-1.md:30` y `encargo-2.md:26`.
- Spec: «Un reintento idéntico autorizado recupera el recibo antes de evaluar
  obsolescencia, incluso después del retiro» (design.md:39, sobre R6) — ningún
  test propuesto repite un envío confirmado después de retirar el recurso.
  Y: «Si supera los límites de copia de [[design]] devuelve 413 sin
  sobrescribir nada» (requirements.md:53; topes en design.md:103: 10 000
  tramos y 16 MiB) — el test de R22 no incluye el caso 413.
- Reemplazo — en `encargo-1.md:30`, agregar al final de la viñeta de R6:
  «; repetir un envío ya confirmado **después de retirar** el recurso
  (plantilla desactivada o informe retirado) devuelve el resultado previo,
  no un 404/409 nuevo — si el recibo se evalúa después de la obsolescencia,
  este caso es el que cae.»
  Y en `encargo-2.md:26`, agregar: «; una selección sobre el tope de copia
  (10 000 tramos o 16 MiB, design §8) responde 413 y la copia previa queda
  intacta — si el tope se aplica después de escribir, el test encuentra la
  copia sobrescrita.»

### 9. Los diagnósticos persistidos pueden guardar valores personales sin que ninguna prueba lo note (punto 5)

- Dónde: `encargo-1.md:38` (R14). La prueba afirma que los diagnósticos
  persisten en la tabla auxiliar, pero no qué contienen. La spec prohíbe
  copiar la fila completa al registro de errores (design.md:76) y que el CSV
  de diagnósticos vuelque valores personales (requirements.md:58, R27); un
  teléfono, un nombre de operador o el nombre original del archivo guardados
  en el campo de mensaje de un diagnóstico llegarían tal cual a ese CSV y a
  cualquiera con acceso a la tabla.
- Reemplazo — en `encargo-1.md:38`, tras «persiste diagnósticos en la tabla
  auxiliar», agregar: «cuyas filas no contienen el nombre original del
  archivo, la fila cruda ni valores de columnas personales (teléfono,
  operador): la prueba lee la tabla auxiliar tras validar un libro con esos
  datos y afirma su ausencia antes de aprobar el CSV de la parte 2.»

### 10. Las pruebas de R1 y R2 de la parte 1 no demuestran el orden que enuncian (punto 4)

- Dónde: `encargo-1.md:25-26`. R1 exige sesión «antes de consultar recursos o
  leer el archivo» y R2, «sin procesar el archivo»; los tests descritos solo
  afirman códigos 401/403. Un handler que leyera el multipart antes de
  autenticar y aun así respondiera 401 pasaría la prueba y violaría R1/R2
  (y quemaría el presupuesto de saturación de R9 con peticiones sin sesión).
- Spec: «exigir la sesión … antes de consultar recursos o leer el archivo»
  (requirements.md:23) y «sin procesar el archivo ni revelar clientes,
  plantillas o lotes» (requirements.md:24).
- Reemplazo — en `encargo-1.md:25`, sustituir el final por: «…→ 401/403
  **antes de leer el archivo**: la misma petición sin token pero con un
  multipart inválido o sobre el tope responde 401 (no 415/413/422), lo que
  solo pasa si la sesión corre antes que el extractor de archivo.»
  Y en `:26`, tras «403 sin gasto de multipart», agregar: «— la petición de
  prueba lleva un cuerpo sobre el tope: si el archivo se procesara primero
  respondería 413, no 403.»

### 11. La novena acción, `sheet_descargar`, no tiene caso en la parte 4 (punto 1)

- Dónde: `encargo-4.md:20-22`. R40 manda cubrir «las nueve acciones del
  inventario» (requirements.md:77), pero las pruebas propuestas nombran 20
  fotos y cuatro escrituras nuevas; ninguna verifica el retiro de
  `sheet_descargar` ni la «ausencia de acceso externo» que el contrato exige.
- Spec: «Retirar la descarga de Sheets. Sustituirla por XLSX local del admin,
  sin ruta ni tráfico saliente» (design.md:29).
- Reemplazo — agregar a `encargo-4.md` tras la viñeta de R41:
  «- **R40 (retiro)** `informes_paridad.rs::r40_sheet_descargar_no_existe`:
  ninguna ruta v2 descarga desde Sheets/URL y cargar valores XLSX locales no
  genera peticiones salientes (tráfico registrado por el escenario de prueba
  en cero). Si quedara una ruta de descarga externa, este caso es el que cae.»

### 12. Menores: los códigos nuevos no tienen dueño de documentación, y la trampa del `Retry-After` no está en el encargo 1 (puntos 2 y 3)

- Dónde: `reparto.md:10` asigna a la parte 4 `api-v2.md`, `security.md` y
  `stack.md`, pero `limite_excedido` (413), `archivo_invalido` (422) y la
  variante `Limite` (429) viven en `AppError` (`encargo-1.md:33` los prueba en
  R9) y el registro de códigos del repo es `docs/conventions.md` («Manejo de
  errores»), que ninguna parte lista. Además, `encargo-1.md` no advierte que
  crear `Limite` exige emitir `Retry-After`: verificado en la comprobación de
  la 19 (`progress/preparacion/19-y-18.md`, choque 2) que `AppError` no tiene
  variante 429 ni forma de agregar cabeceras; un `Limite` sin header pasaría
  como 429 mudo si la prueba no lo afirmara (sí lo afirma `encargo-1.md:33`,
  pero la trampa no está escrita).
- Reemplazo — en `reparto.md:10`, agregar `docs/conventions.md` a los archivos
  de la parte 4 («los códigos nuevos de `AppError`»); y en `encargo-1.md`,
  sección «Trampas», agregar: «- La variante `Limite` (429) que cites o crees
  debe emitir `Retry-After`: `AppError::into_response` no agrega cabeceras a
  las variantes existentes, así que la variante nueva lleva su header o la
  ruta lo pone ella; el test de R9 lo afirma con el valor presente.»

## Puntos comprobados y correctos (una línea)

- **Punto 1 (cobertura):** los 41 R-ids están asignados (1–16 parte 1, 17–28
  parte 2, 29–39 parte 3, 40–41 parte 4), salvo las frases concretas de los
  hallazgos 6, 7, 8 y 11.
- **Punto 2 (archivos):** sin solapes declarados fuera de las secuencias
  explícitas (`Cargo.toml` 1→2, `informes.rs` provisional→2, tipos 1→3) y con
  `routes/viajes.rs` solo de la parte 2; faltan los dos archivos de los
  hallazgos 1 y 3, y falta precisar el de la tabla de la parte 3 (hallazgo 5).
- **Punto 3 (citas):** verificados hoy — `EnvioDeAlta` en la rama 14
  (`api/src/routes/envio.rs:24-44`, «del editor» no: de administración);
  `registrar_en_catalogo`/`EventoDeCatalogo` en la rama 15
  (`api/src/db/eventos.rs:128,138`, con la política `evento_portal` solo
  `cliente_editor` en `0015_portal_cliente.sql:419-425`, tal como dice
  `dudas.md:7`); `tracker_prog_*` en `0015_portal_cliente.sql:115-313`;
  `detectar_planificaciones` y `tracker_detectar_planificaciones` en la rama
  12 (`0014_notificaciones.sql:26`); `EscrituraDeNotificaciones` ya está en
  `main` (`api/src/routes/escritura.rs:15`), así que citarla «de la 12» es
  histórico pero no falso; las 20 fotos están en
  `api/tests/fixtures/paridad/bitacora/src/{importaciones/importar_viajes,informe}`
  (4+4+6+6); `facetas.unidades` existe en `main`
  (`api/src/routes/viajes.rs:362`); `@tanstack/react-form` 1.33.6 y `zod` 4.6.7
  están en la rama 15 y **no** en `main` (ni `@tanstack/react-table` en
  ninguna de las dos; en `main` tampoco hay `multilinea` en `Campo.tsx`).
  No verificable aquí: las rutas del PHP citadas en `encargo-4.md:15` y
  `getInformeGps` (`encargo-2.md:37`), porque `legacy/` está sin inicializar
  en este worktree; la spec las cita con línea (design.md:62,92), así que se
  aceptan como cita de la spec, no como comprobación propia.
- **Punto 4 (pruebas que muerden):** en general cada prueba propuesta cae si
  su requisito se rompe (R3/R5/R15/R22/R25 y las de la parte 3 son buenas);
  los huecos están en los hallazgos 6, 7, 8, 10 y 11.
- **Punto 5 (exposición):** la matriz de R21 (proyección de cliente sin
  autor/teléfonos/notas/JSON), la exclusión de históricos para cliente y
  monitorista, el evento sin teléfono de R6 y «sin valores personales» en el
  CSV de R27 están pedidos con prueba; falta cerrar la tabla de diagnósticos
  en origen (hallazgo 9) y la ruta CSV sin dueño (hallazgo 1). Ningún encargo
  pide exponer un dato de otro cliente: R4/R21/R24 van en la dirección
  correcta y sus pruebas lo afirman.
- **`dudas.md`:** las 10 dudas con recomendación y las decisiones del leader
  al pie son coherentes con el código verificado arriba; la única precisión a
  sumar es la del hallazgo 12 (la variante `Limite` necesita emitir el header,
  no basta con crearla).

## Aplicado

2026-12-16, según `../preparacion/encargo-aplicar.md`. Cada hallazgo se comprobó contra la spec y el código antes de aplicarlo; el 3 no aplica en la 16 por instrucción expresa del encargo.

- **H1 (CSV de diagnósticos sin dueño): aplicado** — `reparto.md` (parte 1: ruta CSV de R27 solo esa ruta; parte 2: R27 completo salvo esa ruta) y `encargo-1.md` (viñeta R27 solo diagnósticos tras R14, con `r27_csv_de_diagnósticos_del_lote` y 404 de lote ajeno; `encargo-2.md` aclara que la ruta es de la 1 y su prueba es de punta a punta).
- **H2 (contrato v2 de `vista_informe`/`facetas.clientes`): aplicado** — `reparto.md` corrige el punto 1 del orden (v1 de la parte 1, v2 de la parte 2 que regenera y commitea el contrato) y la fila de la parte 2 suma `db/viajes.rs`/`casos/viajes/` solo si la vista lo exige y los tipos regenerados; `encargo-2.md` («Qué no tocar») dice ahora que solo agrega lo suyo tras el merge de la 1 y regenera el contrato al cerrar.
- **H3 (`api/.sqlx/`): no aplicado** — por instrucción del encargo de aplicar: este repo no versiona `api/.sqlx/` porque no usa las macros verificadas de SQLx. No se agregó a ningún archivo.
- **H4 (piezas que la parte 2 no necesita): aplicado** — `encargo-2.md` ya no cita `GET /admin/clientes` de la 14 ni `GET /unidades` ampliado de la 15 como piezas a reusar; cita `facetas.unidades` de `main` (`api/src/routes/viajes.rs:605`, verificado en este árbol) y prohíbe usar la ruta solo-admin para opciones de monitorista.
- **H5 (`Tabla` de viajes para las tablas de la parte 3): aplicado** — `encargo-3.md` retira `Tabla` de los componentes reusables y nombra el componente propio `TablaDeInforme.tsx` sobre las primitivas de `shadcn/table`, con su prueba; `reparto.md` lo suma a los archivos de la parte 3.
- **H6 (frases de la parte 3 sin prueba): aplicado** — `encargo-3.md` suma `InformesPeriodo.test.tsx::r38_textos_de_la_spec` cubriendo R28 en web (texto literal), R30/R39 (equivalente textual de gráficas), R35 («Informe guardado en Informes.» con acceso) y R38 («Sin fecha de validación» distinto de «Sin validación GPS»).
- **H7 (validación GPS en R19): aplicado** — `encargo-2.md` suma la clasificación por tramo según `getInformeGps` (Validado, Validación parcial, No aplica, Pendiente de validación) y el caso «con fecha pero sin validar» que delata inferirla de `gps_timestamp`.
- **H8 (reintento tras retiro y tope 413): aplicado** — `encargo-1.md` (R6: repetir un envío confirmado tras retirar devuelve el resultado previo) y `encargo-2.md` (R22: sobre el tope de copia responde 413 y la copia previa queda intacta).
- **H9 (diagnósticos sin valores personales): aplicado** — `encargo-1.md` (R14: las filas de diagnóstico no contienen nombre original, fila cruda ni teléfono/operador, y la prueba lo afirma leyendo la tabla auxiliar).
- **H10 (R1/R2 demuestran el orden): aplicado** — `encargo-1.md` (R1: multipart inválido o sobre el tope sin token responde 401, no 415/413/422; R2: cuerpo sobre el tope responde 403, no 413).
- **H11 (`sheet_descargar` sin caso): aplicado** — `encargo-4.md` suma `informes_paridad.rs::r40_sheet_descargar_no_existe` (sin ruta de descarga externa y cero tráfico saliente al cargar XLSX local).
- **H12 (códigos sin dueño de documentación y trampa del `Retry-After`): aplicado** — `reparto.md` suma `docs/conventions.md` a la parte 4 para los códigos nuevos de `AppError`, y `encargo-1.md` suma la viñeta de trampas de que la variante `Limite` debe emitir `Retry-After` porque `into_response` no agrega cabeceras.

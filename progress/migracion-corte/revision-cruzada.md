# Revisión cruzada del reparto de migracion-corte (17)

Revisado contra la spec ya enmendada (`specs/migracion-corte/requirements.md`,
`design.md`, `tasks.md`), `reparto.md`, `encargo-comun.md`, `encargo-1.md` a
`encargo-4.md` y `dudas.md` con las decisiones del leader. Cada cita de otra
rama se comprobó con `git show <rama>:<ruta>` o en el árbol de `main` de este
worktree. No se cambió el reparto.

## Hallazgos

### H1 · `auth_rls.rs` se da por parte de la parte 1 sin estar en su lista de archivos (punto 2)

- **Dónde:** `encargo-1.md:30` (trampa: «`tracker_app` no debe tener lectura ni
  escritura sobre el registro de captura (`auth_rls.rs`)») contra
  `reparto.md:9`, cuya lista de la parte 1 no incluye `api/tests/auth_rls.rs`.
  Si la prueba de la RLS del registro vive ahí, la parte 1 tendría que editar
  un archivo no asignado; si vive en `corte_captura.rs`, la trampa cita el
  archivo equivocado.
- **Reemplazo:** en `reparto.md:9`, agregar `api/tests/auth_rls.rs` a los
  archivos de la parte 1, tras `api/tests/corte_{captura,reversa}.rs`.

### H2 · La prueba de R14 no cubre la suspensión de cambios de acceso ni la conciliación en Clerk al drenar (punto 1)

- **Dónde:** `encargo-2.md:16`.
- **Spec:** R14 exige «suspender cambios de acceso durante la transición» y
  «Al interrumpir el refresco se comprueban las transacciones confirmadas y
  los resultados por usuario en Clerk. Una respuesta incierta impide congelar
  hasta conciliarla» (requirements.md:42). La prueba propuesta afirma
  drenaje, `SIGTERM` en <5 s con salida 0 y bloqueo libre, pero nada de
  accesos suspendidos ni de resultados por usuario conciliados: una
  implementación que drena sin conciliar en Clerk pasaría en verde.
- **Reemplazo:** agregar a la viñeta de R14: «; con cambios de acceso
  intentados durante la transición rechazados sin efecto, y con una respuesta
  incierta de Clerk al interrumpir el refresco la congelación no se da por
  hecha hasta conciliar ese usuario».

### H3 · R20 no pide probar el registro de cambios ni que roles/clientes nunca salgan hacia Clerk (puntos 1 y 5)

- **Dónde:** `encargo-2.md:20`.
- **Spec:** R20 exige «Registra altas, bajas, reactivaciones, cambios de
  correo y contraseña y comprueba la correspondencia de vínculos **sin
  enviar roles ni clientes a Clerk**» (requirements.md:48). La prueba
  propuesta cubre la segunda pasada sin cambios y los códigos 1/4/5, pero no
  el registro por categoría ni la prohibición de salida: un `sincronizar`
  que mandara el rol efectivo o los clientes a Clerk no caería en ningún
  caso listado.
- **Reemplazo:** agregar a la viñeta de R20: «; el parte registra altas,
  bajas, reactivaciones y cambios de correo y contraseña conciliados uno a
  uno, y ninguna llamada saliente lleva roles ni clientes (afirmado sobre el
  doble de Clerk, no solo por inspección)».

### H4 · R22 omite activar R28 cuando la indisponibilidad impide entrar en la ventana de vuelta (punto 1)

- **Dónde:** `encargo-2.md:22`.
- **Spec:** «Durante la ventana de vuelta, una indisponibilidad que impida
  entrar activa los criterios de R28» (requirements.md:50). La prueba
  descrita cubre conservar el resultado por usuario, no reintentar y no
  omitir el segundo factor, pero no enlaza la señal con la contingencia de
  R28 (parte 1).
- **Reemplazo:** agregar a la viñeta de R22: «; y con la capacidad ya
  encendida, una indisponibilidad de Clerk que impide iniciar sesión deja
  constancia como señal de contingencia de R28 (sin reabrir admisión)».

### H5 · Nadie prueba «en todas las réplicas» (R23) ni «en cada réplica» sin duplicar tareas (R26) (puntos 1 y 4)

- **Dónde:** `encargo-2.md:23,26`.
- **Spec:** R23 cubre las escrituras «en todas las réplicas» (requirements.md:54)
  y R26 manda comprobar la apertura «en cada réplica» y que las tareas «no
  los dupliquen» (requirements.md:57). Las pruebas propuestas son de una sola
  instancia (rechazo 503, `42501`, `GET /fase` por rol): un despliegue de dos
  réplicas donde la segunda conserva la fase vieja en caché pasaría en verde.
- **Reemplazo:** agregar a la viñeta de R23: «con dos instancias contra la
  misma base: al apagar la capacidad, la segunda también rechaza 503 antes
  del cuerpo». Y a la de R26: «con dos instancias: tras `tracker_cambiar_fase`
  ambas responden la fase nueva sin aviso de convivencia, y una pasada del
  detector lanzada en ambas no duplica la planificación».

### H6 · R27 pide un registro por minuto con siete contenidos y la prueba solo mira plazos (punto 1)

- **Dónde:** `encargo-4.md:27`.
- **Spec:** «registrar cada minuto salud, acceso, aislamiento, estado de los
  dos escritores, tareas, errores y capacidad de recuperación»
  (requirements.md:58). El caso propuesto afirma los topes T+30/T+40/A+60 y
  telemetría faltante, pero un registro que omitiera, por ejemplo, el estado
  de los escritores seguiría en verde.
- **Reemplazo:** agregar a la viñeta de R27: «; y el registro de cada minuto
  contiene salud, acceso, aislamiento, estado de ambos escritores, tareas,
  errores y capacidad de recuperación —la prueba lee tres minutos del acta
  simulada y afirma los siete contenidos en cada uno—».

### H7 · Los pre-chequeos de R9 y R13 no tienen aserción (punto 1)

- **Dónde:** `encargo-4.md:20,24`.
- **Spec:** R9 exige «misma versión, estructura y volumen representativos»
  y «datos sintéticos o copia autorizada protegida» antes de las corridas
  (requirements.md:34); R13 exige verificar «ambiente, identidad del destino,
  versión, autorización de despliegue y paso precedente» al iniciar cada
  operación (requirements.md:38). Las pruebas propuestas afirman solo el
  destino productivo que se detiene (R9) y la ejecución única/reanudación
  (R13): un arranque contra una versión o estructura distinta no caería.
- **Reemplazo:** en R9, agregar: «; y el arranque con versión o estructura
  distinta de la ensayada, o con datos no sintéticos ni copia autorizada, se
  detiene antes de la primera corrida». En R13, agregar: «; y un arranque con
  ambiente, identidad de destino, versión o autorización distintos de los
  registrados, o sin paso precedente comprobado, se detiene sin efectos».

### H8 · La prueba de R15 no dice contra qué corre ni afirma cero efectos (puntos 4 y 1)

- **Dónde:** `encargo-4.md:25`. El caso se nombra en
  `api/tests/corte_ventana.rs` (prueba Rust de la API), pero R15 es una
  barrera sobre los **dos PHP**: sin un arnés HTTP contra ambos PHP en el
  ensayo, la prueba solo puede afirmar constantes o el lado nuevo, y seguiría
  en verde con una ruta PHP escribiendo. Tampoco afirma las dos frases
  observables de R15: «cero cambios de datos y esquema» y la consulta
  restringida «con fecha de congelación visible»
  (requirements.md:43; design.md:188).
- **Reemplazo:** sustituir la viñeta de R15 por: «**R15**
  (`scripts/ensayo-corte` + `corte_ventana.rs::r15_barrera_php_congelado_y_acceso_restringido`):
  la matriz de métodos/roles/selectores del inventario (47 escrituras, 2
  lecturas con escritura, variantes `_method`, DDL y consola) se ejecuta
  contra ambos PHP del ensayo congelado y afirma cero cambios de datos y de
  esquema (conteos y sumas antes/después) y cero efectos externos; la
  consulta interna autorizada muestra la fecha de congelación y ningún
  cliente lee el origen. Si una vía escribe, el conteo lo delata.»

### H9 · La cita de `buscar_por_external_id` apunta al archivo que la usa, no al que la define (punto 3, menor)

- **Dónde:** `encargo-2.md:31` cita `api/src/casos/clerk/reconciliar.rs`
  (`buscar_por_external_id`). Verificado en la rama 14: el método se define en
  `api/src/clerk/backend.rs:156` (`pub async fn buscar_por_external_id`); el
  caso de reconciliar lo **usa** (`clerk.buscar_por_external_id`). Quien busque
  la firma para reusarla la encontrará en el backend, no en el caso.
- **Reemplazo:** «Reusa `api/src/cli/{clerk,accesos,refrescar}.rs`,
  `api/src/casos/clerk/reconciliar.rs` y `buscar_por_external_id`
  (`feat/migracion-administracion:api/src/clerk/backend.rs:156`)».

### H10 · El ensayo necesita los dos PHP y ningún archivo de despliegue del ensayo está asignado (punto 2)

- **Dónde:** `reparto.md:12` y `encargo-4.md:13`. El ensayo corre `sobre
  compose.ensayo.yml`, pero ese archivo en `main` solo trae `postgres`,
  `mariadb`, `servidor`, `jwks` y `refresco`: no hay servicios PHP. Las
  corridas de design §4 (matriz contra ambos PHP congelados, vuelta con
  tráfico) necesitan los servicios `bitacora` y `planificador` de
  `compose.linea-base.yml:49,57`, y ninguna parte tiene asignado ni
  `compose.ensayo.yml` ni esa composición.
- **Reemplazo:** en `reparto.md:12`, agregar a los archivos de la parte 4:
  «`compose.ensayo.yml` (solo si el ensayo exige servicios PHP nuevos; si se
  reutilizan los de `compose.linea-base.yml`, declararlo en el encargo)». Y
  en `encargo-4.md:13`, sustituir «sobre `compose.ensayo.yml`» por «sobre
  `compose.ensayo.yml` compuesto con los servicios PHP que falten (de
  `compose.linea-base.yml` o agregados por esta parte a `compose.ensayo.yml`,
  archivo asignado en el reparto)».

### H11 · Menores: dos frases sin caso —respaldo versionado (R37) y portado por cierre de lectura (R2)— (puntos 1 y 5)

- **Dónde:** `encargo-4.md:29` (R37) y `encargo-3.md:20` (R2).
- **Spec:** «Ningún respaldo o paquete de producción se versiona»
  (requirements.md:74) — la prueba de R37 afirma el acta sin secretos, pero
  no que ningún archivo de respaldo entre al repo. Y R2: «Cerrar el acceso
  PHP a una lectura con equivalente verificado se registra como portado»
  (requirements.md:24) — la prueba de R2 no incluye ese registro.
- **Reemplazo:** en R37, agregar «; y ningún archivo de respaldo o paquete
  (fuera de las copias sintéticas de prueba) entra en el árbol versionado».
  En R2, agregar «; y una lectura cuyo acceso PHP se cierra tras verificar su
  equivalente queda registrada como portada en la matriz, no como pendiente».

## Lo que está bien

- **Cobertura de R-ids (punto 1), salvo los hallazgos 2–8 y 11:** R1–R7 en la
  parte 3, R8–R13/R15/R16/R27/R36/R37 en la 4, R14/R17–R26 en la 2 y R28–R35 en
  la 1; ninguna frase de R3, R5, R6, R10–R12, R17–R19, R24–R26, R28–R35 ni R36
  quedó fuera ni cambiada de sentido.
- **Archivos sin solape (punto 2), salvo H1 y H10:** migración y registro
  solo en la 1; `importador/{reporte,verificacion}.rs`, `cli/`, `main.rs` y
  `compose.produccion.yml` solo en la 2; `docs/corte/matriz-…` solo en la 3;
  telemetría, `scripts/ensayo-corte`, acta/procedimiento y `docs/security.md`
  solo en la 4; ningún archivo de la 17 comparte parte, y la 17 no crea rutas
  HTTP nuevas (design.md:250), así que no falta registro en `routes/mod.rs`.
- **Citas verificadas (punto 3), salvo H9:** `tracker_cambiar_fase`
  (`db/migrations/0006_convivencia.sql:36`), `CLAVE_FASE` y
  `confirmar_escritura` (`api/src/db/fase.rs:12,58`), `db::comando::tomar_para_comando`
  (`api/src/db/comando.rs:43`, no en `db::fase`, como advierte el encargo 2),
  sumas de 60 bits en `verificacion.rs:258-271` con `reporte.rs:56-66` guardando
  solo el booleano, `catalogo::TABLAS` con 29 tablas y `EXCLUSIONES` en
  `catalogo.rs:89-106`, `refresco` con `CLERK_SECRET_KEY` y
  `restart: unless-stopped` en `compose.produccion.yml:47-62`, la línea base
  de `docs/stack.md:104,204-208` (122/4 ms, corridas 22,0/21,6 s, `@sentry/react`
  11.27.0), `useFase()` en `MarcoDeSesion` (`web/src/lib/auth/marco.tsx:32`),
  `ck_bitacora_eventos_administracion` en la rama 14
  (`0012_administracion.sql:99,619-625`), `planificacion_baseline_viaje_id` en
  la rama 12 (`0014_notificaciones.sql:45,52`), las 35 entradas de
  `casos.json` y las carpetas de fotografías de importaciones/informes, y los
  scripts `ensayo-convivencia`, `prueba-convivencia` y `clerk-prueba-real` en
  `main`. Las rutas del PHP citadas por la spec no se pudieron abrir aquí
  (`legacy/` sin inicializar), igual que en la revisión de la 16.
- **Seguridad (punto 5), salvo H3:** R37 cierra qué sale a Sentry (solo
  versión, plantilla de ruta y código) y qué no entra al acta ni al repo, R18
  guarda las sumas «sin valores de filas», R22 conserva el resultado por
  usuario sin omitir el segundo factor, y `dudas.md` manda el servicio de
  operador bajo perfil puntual con el rol dueño, nunca demonio permanente.
- **`dudas.md`:** las recomendaciones 1–3 y las decisiones del leader son
  coherentes con el código verificado (compose sin `CLERK_SECRET_KEY` fuera
  de `refresco`, `@sentry/react` fijada en el stack y ausente del
  `package.json`); sin contradicciones nuevas con la spec.

## Aplicado

- **H1:** Aplicado en `reparto.md` (se añade `api/tests/auth_rls.rs` a los archivos de la parte 1).
- **H2:** Aplicado en `encargo-2.md` (la prueba de `R14` cubre rechazo de cambios de acceso durante la transición y conciliación de usuario ante respuesta incierta de Clerk).
- **H3:** Aplicado en `encargo-2.md` (la prueba de `R20` exige el registro por categoría y verifica sobre el doble de Clerk que no salen roles ni clientes).
- **H4:** Aplicado en `encargo-2.md` (la prueba de `R22` enlaza la indisponibilidad con la señal de contingencia de `R28` cuando la capacidad está encendida).
- **H5:** Aplicado en `encargo-2.md` (`R23` y `R26` se prueban con dos instancias contra la misma base, sin aviso de convivencia ni duplicado del detector).
- **H6:** Aplicado en `encargo-4.md` (`R27` verifica tres minutos del acta simulada afirmando los siete contenidos por minuto).
- **H7:** Aplicado en `encargo-4.md` (`R9` y `R13` afirman detención ante versión/estructura/datos/autorización/paso precedente inválidos).
- **H8:** Aplicado en `encargo-4.md` (`R15` se ejecuta vía `scripts/ensayo-corte` + `corte_ventana.rs` contra ambos PHP congelados, afirmando cero cambios, fecha visible y aislamiento de clientes).
- **H9:** Aplicado en `encargo-2.md` (cita corregida a `feat/migracion-administracion:api/src/clerk/backend.rs:156` para `buscar_por_external_id`).
- **H10:** Aplicado en `reparto.md` y `encargo-4.md` (se asigna `compose.ensayo.yml` compuesto con los servicios PHP de `compose.linea-base.yml` a la parte 4).
- **H11:** Aplicado en `encargo-3.md` (`R2`: lectura PHP cerrada tras verificar equivalente queda como portada) y `encargo-4.md` (`R37`: ningún archivo de respaldo/paquete entra en el árbol versionado).

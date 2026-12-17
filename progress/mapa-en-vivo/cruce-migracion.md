# Revisión cruzada de la migración del mapa (20) — solo lectura

Fecha: 2026-12-17. Worktree `mapa-20`. No se editó código ni hubo commit.
Alcance: R1–R6 de `specs/mapa-en-vivo/requirements.md`, `design.md` y
`contrato-previo.md` contra `db/migrations/0021_mapa_en_vivo.sql`,
`api/src/domain/eta.rs`, `api/src/domain/mapa.rs` (su consumidor) y lo de
ubicaciones (`casos/mapa/ubicaciones.rs`, `db/ubicaciones.rs`,
`routes/ubicaciones.rs`, `tests/mapa_ubicaciones.rs` y
`tests/mapa_ingesta.rs`).

**Método.** Leí completos la migración, `eta.rs`, `mapa.rs`, los tres archivos
de ubicaciones y las dos pruebas. Ejecuté SQL en una base propia
`tracker_dev_20_rev` (contenedor de 127.0.0.1:5437, migraciones de este
worktree aplicadas en orden, semilla sintética de dos clientes), con
`SET LOCAL ROLE tracker_app` y el GUC `tracker.usuario_id` como lo hace
`transaccion_de_usuario`, y como `tracker_servicio` donde aplica. La base se
borró al terminar. **Lo ejecutado va marcado «Ejecutado»; lo que sale de
leer el código va marcado «Leído»** y no se ejecutó la consulta.

**Estado del árbol al revisar.** La migración y las pruebas de R1 están
commiteadas; el receptor de ingesta (`routes/gps.rs`, siempre
`GpsNoAutorizado`), `domain/gps.rs` (2 líneas), `domain/mapa.rs` y los casos
`seguimiento_vivo`/`viaje_mapa` (todo `Err(AppError::Interno)`) son trabajo
en curso sin commitear de otro agente. Donde un hallazgo depende de ese
trabajo futuro, lo digo.

## Hallazgos

### 1. Media — Latitud/longitud fuera de rango se coercen en silencio en vez de rechazarse

- **Dónde:** `db/migrations/0021_mapa_en_vivo.sql:202-205` (el `INSERT` de
  `tracker_registrar_posicion` convierte con
  `ST_SetSRID(ST_MakePoint(p_lng, p_lat), 4326)::geography` y ninguna
  comprobación previa); igual en cualquier inserción directa a
  `ubicaciones.punto` (la columna de `:37` no frena la coerción).
- **Qué dice la spec:** R2 exige validar latitud `-90..90` y longitud
  `-180..180` y rechazar lo inválido; el contrato previo §5 espera 400.
- **Cómo se reproduce (Ejecutado):**
  `tracker_registrar_posicion('B-202', ts, 91, -101.6, 50, 90)` responde
  `guardada` con NOTICE «Coordinate values were coerced…» y la fila queda
  con lat **89**; `lat=-91` queda en **-89**; `lng=181` queda en **-179** y
  `lng=-181` en **179**. PostGIS refleja las coordenadas al castear a
  `geography`: el reporte corrupto se guarda como otro punto válido.
- **Por qué importa:** hoy el único punto de guardado real es esta función
  (el receptor HTTP es un stub, `routes/gps.rs:65-67`). Si el receptor que
  se está escribiendo delega el rango a la base «porque la columna es
  geography», los reportes fuera de rango entran torcidos sin error. El
  caso de ubicaciones sí valida el rango antes (`casos/mapa/ubicaciones.rs:68-80`),
  así que el hueco es de la ingesta.

### 2. Media — Un `ts` futuro (o antiquísimo) se acepta y el futuro secuestra la «última posición»

- **Dónde:** `0021:202-205` no acota `p_ts`; `0021:264-269` (el lateral de
  `tracker_enlace_mapa`) toma `ORDER BY g.ts DESC LIMIT 1` sin cota
  `ts <= now()`; `api/src/domain/mapa.rs:51-52` convierte la antigüedad
  negativa a 0 (`.max(0.0)`), con lo que una posición futura cuenta como
  vigente para ETA y «detenido».
- **Qué dice la spec:** el contrato previo §5 pide rechazar «`ts` futura
  > 5 min o > 30 días de antigüedad» en la ingesta; R2 pide «instante
  válido». Nada de eso existe aún en la capa que guarda.
- **Cómo se reproduce (Ejecutado):** guardé un reporte con
  `now() + 30 days` para la unidad de un viaje con enlace activo: la
  función lo aceptó y `tracker_enlace_mapa` lo devolvió como GPS actual
  (lat 22.5, `ts` de 2027-01-16). También se aceptó uno de hace 100 días,
  que nace ya purgable. Un GPS con el reloj corrido secuestra la «última
  posición» de su unidad hasta que el tiempo real alcanza su `ts`, y de
  paso la ETA se calcula desde un punto que aún no existe.

### 3. Media — «Última posición de 200 unidades» con `DISTINCT ON` escanea el millón completo

- **Dónde:** `0021:82` (índice único `(unidad_id, ts DESC)`) y `:85`
  (`idx_posiciones_gps_ultima (unidad_id, cliente_id, ts DESC)`).
- **Cómo se reproduce (Ejecutado, base propia):** 1 000 018 posiciones
  sintéticas (200 unidades × 5 000). Como `tracker_app` (monitorista):
  - `SELECT DISTINCT ON (unidad_id) … WHERE unidad_id BETWEEN 1001 AND 1200 ORDER BY unidad_id, ts DESC`
    → `Index Scan using uq_posiciones_gps_unidad_ts`, **rows=1 000 000**,
    655–933 ms y ~21 000 buffers leídos, para quedarse con 200 filas.
  - La alternativa por unidad (`CROSS JOIN LATERAL … ORDER BY ts DESC LIMIT 1`)
    → 200 búsquedas de índice, **78 ms**.
  - Última de **una** unidad con su `cliente_id` y el trayecto de 2 h de esa
    unidad → `idx_posiciones_gps_ultima`, 5 ms y 0.3 ms: esas formas andan.
  - La purga por antigüedad ordena con `Sort` sobre el índice único
    (`0021:217-221`): el índice `(ts)` de `:86` existe pero el planner no lo
    prefirió para `ORDER BY ts LIMIT lote`.
- **Por qué importa:** con retención de 90 días y 200 unidades reportando
  cada minuto la tabla tenderá a ~26 millones de filas; la forma
  `DISTINCT ON` es la que se escribe por inercia para `seguimiento-vivo`
  (R5: «última posición»), que aún no tiene consulta (`casos/mapa/` es stub
  y no existe `db/posiciones_gps.rs`). **Supuesto:** que el caso use
  `DISTINCT ON`; la recomendación es lateral por unidad (o la consulta que
  fije `cliente_id` por unidad, que sí usa el índice de `:85`). El índice
  GIST de `punto` (`:87`) no lo usa ninguna consulta prevista y se paga en
  cada inserción (Leído).

### 4. Baja — El identificador vacío casa con una unidad cuyos `equipos` están vacíos

- **Dónde:** `0021:194-195`: el token de `equipos` vacío hace
  `lower(btrim('')) = lower('')`.
- **Cómo se reproduce (Ejecutado):** con una unidad activa de `equipos=''`,
  `tracker_registrar_posicion('', …)` respondió `guardada` y la insertó.
  Con el identificador recortado por el receptor no pasaría; la función por
  sí sola no exige identificador no vacío.

### 5. Baja — El identificador entrante no se recorta; los tokens guardados sí

- **Dónde:** `0021:193-195`. El económico se compara con collation `ci_ai`
  (mayúsculas y acentos no importan) pero sin `btrim`; en la rama de equipos
  se recorta el token guardado, no lo que llega.
- **Cómo se reproduce (Ejecutado):** `' EQ-1 '` y `'B-202 '` →
  `sin_unidad`; `'eq-1'` y `'tn-101'` sí casan (este último cae en
  `ambigua`, correcto). Un proveedor que mande el económico con un espacio
  pierde todos sus reportes en silencio (la función no guarda nada y
  devuelve un texto que el receptor tendrá que mapear a error).

### 6. Baja — Al reasignar una unidad, el cliente anterior conserva su historial y el nuevo empieza en blanco

- **Dónde:** `0021:66` (`cliente_id` es el de la unidad al recibir el
  reporte, decisión comentada en `:78-79`) y la política `:104-106`
  (lee por ese `cliente_id` histórico).
- **Cómo se reproduce (Ejecutado):** reasigné la unidad 101 del cliente A
  al B. El lector de A siguió contando 5 posiciones (las viejas, con
  `cliente_id=1`); el lector de B solo vio la nueva (1). Es coherente con
  el comentario de la migración («si la unidad cambia de cliente, su
  historial no»), pero conviene que quede como decisión consciente: el
  cliente anterior puede reconstruir el trayecto de la unidad mientras fue
  suya, y monitoreo ve todo. R1 solo pide leer «posiciones_gps de sus
  `usuario_clientes`», y por el `cliente_id` guardado se cumple al pie de
  la letra.

### 7. Media-baja — Las funciones de la migración no tienen pruebas de comportamiento (punto 6 del encargo)

- **Dónde:** `api/tests/mapa_ingesta.rs` (274 líneas, solo R1). Su cabecera
  promete «el receptor de posiciones y la purga» (`:1-2`), pero:
  - `tracker_registrar_posicion`, `tracker_purgar_posiciones` y
    `tracker_enlace_mapa` solo aparecen en la prueba de permisos
    (`:177-179`, esperan 42501 como `tracker_app`). Esas aserciones pasan
    aunque la lógica de las funciones esté vacía o rota.
  - `tracker_lugares_de_tramos`, `tracker_tramo_en_curso` y
    `tracker_ventana_del_viaje` no se llaman en ninguna prueba.
  - Sin cobertura ejecutada: ambigua/sin_unidad/repetida, coerción de
    coordenadas, `ts` futuro, la matriz de visibilidad del mapa del enlace
    (`mostrar_mapa`, vencido, no en curso, posición fuera de la ventana) y
    el borde de 90 días de la purga. Todo eso lo verifiqué a mano contra
    `tracker_dev_20_rev` en esta revisión; nada lo fija para el futuro.
  - La prueba de índices (`:85-97`) no exige
    `idx_posiciones_gps_ultima`: borrar ese índice no tumba ninguna prueba.

### 8. Baja — `domain/mapa.rs::Medidas::calcular` no tiene pruebas, y una aserción de ETA es débil

- **Dónde:** `api/src/domain/mapa.rs:47-73` no tiene módulo de pruebas
  (el archivo termina en `:150` sin `mod tests`). Lo que solo vive ahí:
  la antigüedad con `.max(0.0).floor()` (`:51-52`; el `floor` convierte
  1800.9 s en 1800, dentro del umbral, y lo negativo en «ahora»), la regla
  `es_del_viaje` (`:53-58`, posición vieja pero posterior al inicio del
  viaje sí alimenta km/avance aunque la ETA sea `null`) y
  `detenido.unwrap_or(false)` (`:68`).
- **Leído:** en `eta.rs:136` la prueba del borde de velocidad afirma solo
  `eta > AHORA + 3600`. Con la sinuosidad rota (factor 1.0) el valor sería
  48 km/10.1 km/h = 17 108 s, que también cumple `> 3600`: la prueba pasa
  con el factor roto. El caso exacto debería afirmar
  `AHORA + round(60/10.1*3600) = AHORA + 21386`.
- `calcular_eta` sí tiene los bordes de 2 km/h, 10 km/h, 30 min, total cero,
  restante mayor que total (avance 0) y no finitos (`eta.rs:99-237`), y los
  corrí en verde. Los números cuadran a mano: 80 000 m × 1.25 = 100 km a
  50 km/h = 7200 s; 48 000 m × 1.25 = 60 km entre 60 km/h (operativa, con
  v ≤ 10) = 3600 s; avance 1 − 80/200 = 60 %. El redondeo de km a un
  decimal (`eta.rs:53`) no tiene caso con medio: 1000 m → 1.25 km → 1.3
  (mitad hacia arriba, `f64::round`); queda sin fijar por prueba.

### 9. Baja — Un viaje en curso cuyo único tramo está cancelado se queda sin tramo (y sin mapa de enlace)

- **Dónde:** `0021:116-129` (`tracker_tramo_en_curso` excluye cancelados
  salvo viaje cancelado) y su uso en `0021:259`.
- **Cómo se reproduce (Ejecutado):** viaje `en_curso` con un solo tramo
  `cancelado` → `tracker_tramo_en_curso` devuelve `NULL`. En
  `tracker_enlace_mapa` el `JOIN viaje_tramos t ON t.id = <NULL>` no da
  fila: el enlace público no trae mapa aunque el viaje siga en curso y
  `mostrar_mapa` esté activo. **Leído:** puede ser la regla heredada de Mis
  viajes, pero su efecto aquí es que un tramo cancelado a media ruta deja
  el viaje sin ETA hasta que exista otro tramo.

### 10. Baja — La función de ingesta distingue `ambigua` de `sin_unidad` (oráculo de existencia)

- **Dónde:** `0021:196-200` devuelve textos distintos según haya cero,
  una o varias unidades para el identificador.
- **Leído:** quien tenga el secreto de ingesta podrá enumerar económicos
  válidos probando identificadores. Si el receptor mapea ambos casos al
  mismo 400 genérico (como sugiere su documentación en `routes/gps.rs:54-55`),
  el riesgo desaparece; conviene no publicar la distinción.

## Comprobado sin hallazgo (ejecutado)

- **Aislamiento RLS (como `tracker_app`):** un lector de A solo contó
  posiciones de A (2 de 18 en la semilla) y 0 ubicaciones; el de B, solo
  las suyas; monitoreo, todo. `tracker_lugares_de_tramos` devolvió solo el
  tramo propio a cada lector, ambos a monitoreo y **ninguno sin sesión
  configurada o con el GUC vacío** (0 filas también en posiciones y
  ubicaciones): el rol perdido a media petición no deja pasar la función
  `SECURITY DEFINER`, porque la comprobación usa la sesión de la base.
- **Escrituras con sesión cerradas:** como `tracker_app` ni monitoreo puede
  insertar/borrar posiciones, insertar ubicaciones ni tocar
  `texto_normalizado` (permiso denegado), y no puede ejecutar
  `tracker_registrar_posicion`, `tracker_purgar_posiciones` ni
  `tracker_enlace_mapa`; `tracker_servicio` no puede ejecutar
  `tracker_lugares_de_tramos`. La purga y el registro sí funcionan como
  `tracker_servicio` (borró 1 fila de 100 días con lote 1).
- **Funciones (metadatos en `pg_proc`):** las siete de la 0021 traen
  `search_path = pg_catalog, public, pg_temp` (pg_temp al final; en
  `tracker_enlace_mapa` el `TimeZone` va después, sin alterar el orden);
  `SECURITY DEFINER` en `lugares_de_tramos`, `registrar_posicion`,
  `purgar_posiciones` y `enlace_mapa`, e invocador en `normalizar_lugar`,
  `tramo_en_curso` y `ventana_del_viaje`; `EXECUTE` sin `PUBLIC`, solo
  `tracker_app` o `tracker_servicio` según el caso. Nada de SQL dinámico.
- **Datos que sí se frenan:** duplicado exacto `(unidad_id, ts)` →
  `repetida` y conserva la primera posición; velocidad negativa, infinita
  o NaN y rumbo fuera de `0..360` (incluido NaN) → violación de CHECK;
  económico duplicado entre dos clientes activos, o por equipo, →
  `ambigua` sin guardar nada; unidad inactiva o de cliente inactivo →
  `sin_unidad`; el orden de llegada no importa (un `ts` anterior se guarda
  bien). Fuera de orden y repetidas no rompen el índice único.
- **Enlace público:** con `mostrar_mapa=false`, viaje no en curso o token
  inexistente, `tracker_enlace_mapa` no devuelve fila; la posición anterior
  al primer real del viaje no se publica (devuelve la fila con el GPS en
  `NULL` y el resto de campos del mapa). El evento de auditoría de una
  ubicación no lo puede leer un rol cliente (0 filas; monitoreo sí).
- **Ubicaciones (R6, leído + pruebas existentes):** el caso exige monitoreo
  antes de abrir transacción y la RLS lo repite dentro; el rango de
  lat/lng y la etiqueta se validan antes de tocar la base; la actualización
  y su evento van en la misma transacción, y los campos que salen en
  `antes`/`despues` están acotados por el CHECK de `0021:296-306`. En las
  pruebas, el evento solo se afirma por `accion/entidad/entidad_id`, no por
  su contenido.
- **ETA (números a mano contra `eta.rs`):** `km_restantes =
  metros × 1.25 / 1000` redondeado a un decimal; `avance_pct =
  clamp(round((1 − r/t) × 100))` con total cero → `null` y restante mayor
  que el total → 0 (visto también con datos reales de la base: 152 179 m
  restantes contra 146 747 m totales dan avance 0, no negativo); velocidad
  reciente solo si `> 10`, si no 60 km/h operativos; a 0 km restantes la
  ETA es «ahora»; sin posición (antigüedad `None`) todo es `null`.

## Lo que no pude comprobar

- **La revisión no ejecutó las rutas HTTP** (`/seguimiento-vivo`,
  `/viajes/{id}/mapa`, ingesta): sus casos son stubs en el árbol
  (`Err(AppError::Interno)` y el receptor siempre 401), en curso por otro
  agente. Lo de aislamiento y volumen de esas rutas queda contra la SQL de
  la migración y las formas de consulta previsibles, no contra el código
  final.
- **EXPLAIN con datos sintéticos uniformes** (una posición cada 8 minutos,
  sin huecos ni ráfagas): los tiempos de la sección de volumen son de este
  escenario; con clientes inactivos, ubicaciones parciales o años de
  historial el planner puede elegir otros índices. El escaneo completo de
  `DISTINCT ON` no depende del escenario: recorre el índice entero.
- No revisé la parte web (R7–R13 está en `cruce-web.md`, otro encargo) ni
  la retención programada como tarea (no existe aún; solo la función de
  purga, que sí ejecuté).

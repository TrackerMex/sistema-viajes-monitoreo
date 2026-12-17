# Revisión cruzada de la API de informes (16) — solo lectura

Fecha: 2026-12-17. Worktree `importar-16`. No se editó código, no hubo commit y no se corrieron suites completas. Alcance: R17–R28 de `specs/migracion-importar-informes/requirements.md`, `design.md` §§7–9, y lo que dicen `encargo-2d.md` y `encargo-2h.md` (no se repite aquí).

La rama se está moviendo (otros agentes escriben `api/`), así que los números de línea son los de la foto que leí y pueden correrse.

## Cómo lo revisé

Leí completos `domain/informes.rs`, `casos/informes/periodo.rs`, `db/informes_periodo.rs`, `db/informes_guardados.rs`, `casos/informes/guardados.rs`, `casos/informes/archivos.rs`, `routes/informes.rs`, la parte de informes de `routes/viajes.rs`, `pdf.rs` y `0017_importar_informes.sql`, y las pruebas `api/tests/informes_periodo.rs`, `informes_guardados.rs` e `informes_archivos.rs`. Contrasté los cálculos con el JS de `legacy/bitacora/src/index.html` que cita el design (§7). No ejecuté consultas contra la API: la base de este worktree la están usando otros agentes y el encargo prohíbe suites completas. Lo que va como hallazgo salió de leer el camino completo, y lo digo cuando no lo ejecuté.

## Hallazgos

### 1. Media — Un rol cliente recibe el KPI y el informe ejecutivo del periodo

- **Dónde:** `api/src/routes/viajes.rs:837`: el bloque de `vista_informe` no comprueba el rol (solo lo hace el de `formato`, `:689`). El parámetro `categoria` (`:854`) corre por la misma vía.
- **Qué dice la spec:** design §8, tabla de copias y visibilidad: «cliente_editor y cliente_lector: **Sin acceso a estas dos vistas**» (KPI y ejecutivo actuales). R17 dice «WHEN **monitoreo** consulta los KPI…» y R21 reserva a los roles cliente solo las copias guardadas. R30 limita sus pantallas a Informes.
- **Cómo se reproduce:** con un token de `cliente_editor`, `GET /api/v2/viajes?vista_informe=ejecutivo&desde=…&hasta=…` responde 200 con `informe` y `facetas.clientes` (con su alcance, no con datos de otro cliente). No lo ejecuté; lo leí en el código y `api/tests/informes_periodo.rs:255` ya usa `vista_informe` con el editor y espera 200, así que la prueba actual fija el comportamiento contrario al design.
- **Gravedad:** media. Es una desviación de control de acceso, sin fuga entre clientes (el filtro y la RLS se aplican).

### 2. Media-baja — Un `estado` inválido en el cuerpo de guardar/reemplazar informe termina en 500 en vez de 400

- **Dónde:** `api/src/routes/informes.rs:788-794` acepta cualquier texto en `estado`; `casos/informes/guardados.rs:812` lo pasa a `FiltrosDePeriodo`; `db/informes_periodo.rs:121-124` lo liga a `v.estado = $::viajes_estado`. Un texto fuera del enum da SQLSTATE 22P02, y `error.rs:427-441` (`de_la_base`) lo convierte en `error_interno` (500).
- **Qué dice la spec:** R6: «IF se recibe un parámetro … inválido … THEN THE SYSTEM SHALL rechazarlo sin efectos con 400 `datos_invalidos`».
- **Cómo se reproduce:** `POST /api/v2/informes` con `{"estado":"inventado", …}` (el resto del cuerpo válido). Lo mismo por `PUT /informes/{id}`. Leído, no ejecutado.
- **Gravedad:** media-baja. No expone datos; es un 500 por entrada del usuario.

### 3. Baja — El PDF de un informe guardado no lleva la hora de referencia ni el desglose por tipo

- **Dónde:** `api/src/casos/informes/archivos.rs:118-163` (`modelo_de_guardado`) arma solo título, periodo, cliente, siete indicadores y la tabla; `api/src/pdf.rs:523-555` imprime eso. `InformeArchivo` (`pdf.rs:42-50`) no tiene dónde llevar la referencia ni el desglose.
- **Qué dice la spec:** R26 pide el PDF «con título, periodo, filtros, **hora de referencia**, resumen, filas…»; design §9: «Página con título, periodo, filtros expresados en nombres, **referencia CDMX**, indicadores, **desglose**, tabla y página actual de total», y para las copias «mantener [el instante del recálculo] al representar la copia». La `FechaHoraInforme` que llega (`routes/informes.rs:658`) solo se usa como fecha de metadatos del documento (`pdf.rs:509-515`), no se imprime.
- **Cómo se reproduce:** descargar `GET /api/v2/informes/{id}/pdf` y extraer el texto: no aparece la hora de cálculo ni el desglose de incidencias. La prueba `r26_pdf_completo_sin_parciales` no lo afirma, por eso pasa.
- **Gravedad:** baja (campo obligatorio del contrato del archivo, sin fuga).

### 4. Baja — El nombre de los archivos de un informe guardado lleva el id interno

- **Dónde:** `api/src/routes/informes.rs:617` (`informe-{id}.pdf`) y `:716` (`informe-{id}.csv`).
- **Qué dice la spec:** R21: «El identificador técnico para solicitar la copia no aparece como texto ni **en los archivos**»; design §9: «`Content-Disposition: attachment` con nombre construido a partir del tipo y fecha ISO».
- **Cómo se reproduce:** descargar el PDF o el CSV de una copia y mirar `Content-Disposition`: sale `informe-<id>.<ext>`.
- **Gravedad:** baja.

### 5. Baja — La proyección del cliente que se guarda lleva `viaje_id`

- **Dónde:** `api/src/casos/informes/periodo.rs:299-300` (`visible_json`) y `api/src/casos/informes/guardados.rs:421` (`detalle_proyeccion`), así que también lo devuelve `GET /informes/{id}` al cliente.
- **Qué dice la spec:** R21: el cliente recibe la proyección de design §8 «sin identificadores internos»; la lista positiva de §8 no incluye `viaje_id`. El CHECK de `informes_proyeccion` (`0017:148-154`) no lo frena porque filtra nombres de clave, no ids.
- **Cómo se reproduce:** guardar una copia como monitoreo y pedirla con un rol cliente: cada fila trae `viaje_id`. `r21_matriz_de_roles_y_proyeccion_cliente` no lo afirma, así que hoy pasaría igual.
- **Gravedad:** baja. Si el equipo interpreta que `viaje_id` sí puede ir (es de un viaje del propio cliente), documéntelo en §8.
- **Asumo** que `viaje_id` entra en «identificador interno»; el design no lo nombra explícitamente.

### 6. Baja — Caracteres que la fuente no tiene se sustituyen por «?» en vez de fallar

- **Dónde:** `api/src/pdf.rs:203-216` (`sanear`) cambia lo no representable por `?`; la prueba `pdf.rs:749-754` lo fija.
- **Qué dice la spec:** design §9: «Escapar texto también en web, sin `innerHTML`. **Fallar ante contenido no representable sin pérdida.**» R37 pide no perder filas; R28 pide tratar el contenido como texto.
- **Cómo se reproduce:** `sanear(&ayudante, "🚀")` da «?» y el PDF se genera igual.
- **Gravedad:** baja. Es más seguro que fallar, pero es una desviación declarada del design.

### 7. Baja — Funciones puras del periodo que solo usan las pruebas

- **Dónde:** `api/src/domain/informes.rs:118-133` (`cruza_periodo`, `salida_en_periodo`); nadie más las llama (la selección real es SQL en `db/informes_periodo.rs:125-143`).
- **Por qué importa:** las pruebas de `domain/informes.rs` (bordes exactos, medianoche de CDMX) demuestran una lógica que no está conectada a la consulta: si la SQL cambia de `<=` a `<` esos tests no fallarían.
- **Gravedad:** baja (pruebas que pasarían con el código real mal).

### 8. Baja — La semilla de las pruebas de periodo no cubre cancelados, salida nula ni `fecha_fin` nula

- **Dónde:** `api/tests/informes_periodo.rs:19-71` siembra viajes con fecha, sin cancelados y con todos los tramos con `salida_patio`; `r18…` solo afirma `cancelados == 0`.
- **Por qué importa:** si la consulta excluyera viajes cancelados (R17 pide incluirlos), el ejecutivo dejara fuera un tramo sin salida programada (R19 lo pide) o rompiera con `fecha_fin` nula (design §7), ninguna prueba fallaría. Las ramas cancelado y sin salida solo están probadas en la función pura, que no es la que corre (hallazgo 7).
- **Gravedad:** baja.

### 9. Baja — Las opciones de cliente del filtro no incluyen los viajes cancelados que sí cuenta el KPI

- **Dónde:** `api/src/db/informes_periodo.rs:202-205` (`facetas_de_clientes`): con `incluir_cancelados` falso (el valor por omisión de la 5) exige `tv.estado <> 'cancelado'`. La selección del KPI (`:125-143`) no excluye cancelados.
- **Qué dice la spec:** R17 pide aplicar juntos los filtros de la 5 y devolver «opciones de filtro» con el mismo alcance; design §7 incluye cancelados en la selección.
- **Cómo se reproduce:** un cliente cuyos únicos tramos del periodo están cancelados suma en `informe.indicadores` pero no aparece en `facetas.clientes`. Leído, no ejecutado.
- **Gravedad:** baja (inconsistencia de la opción, sin fuga).

### 10. Baja — El 409 de una copia duplicada no referencia la copia existente

- **Dónde:** `uq_informes_control_vigente` (`0017:121-123`) hace fallar el alta repetida con 23505 y `casos/informes/guardados.rs:164-173` (`mapear_sql`) la convierte en el `conflicto` genérico.
- **Qué dice la spec:** R22: «Guardar con igual autor, cliente, periodo y filtros **reemplaza** solo su copia nativa previa tras confirmación de versión»; design §8: «Ante alta concurrente devolver 409 a la segunda petición para la misma clave **con referencia a su copia**».
- **Cómo se reproduce:** guardar dos veces la misma consulta con el mismo autor; la segunda recibe 409 sin el id de la primera.
- **Gravedad:** baja. La sustitución existe por `PUT /informes/{id}`, pero la persona no sabe cuál es.

## Comprobado sin hallazgo

- **R18 (conteos):** `clasificar_tramo` es total y exclusiva (completado → a tiempo/retraso; luego cancelado de tramo o viaje; en curso; pendiente), los cinco conteos suman el total y un real igual al programado no es retraso. La integración lo confirma en `r18_cinco_categorias_suman_el_total`.
- **R19 (selección):** el ejecutivo filtra por fecha local de `salida_patio` con `AT TIME ZONE 'America/Mexico_City'` y excluye las nulas; una selección vacía da ceros y lista vacía.
- **R20 (incidencias):** se cuentan solo `viaje_incidencias` no anuladas de los tramos de la selección, una por id, también resueltas; el desglose se normaliza con alias, «Otro» sin texto libre, «Sin tipo» y el total de tipos coincide con el total. La prueba de humo cubre duplicados, anulada, resuelta y texto libre.
- **Aislamiento:** las políticas de `0017:184-204` acotan `informes_guardados`, `informes_control` e `informes_proyeccion` por rol y cliente activo; la proyección del cliente no lleva autor ni título libre (`resumen_proyeccion`), el intérprete de históricos solo extrae campos reconocidos y nunca notas, instrucciones, operador de monitoreo ni descripción de incidencias (`domain/informes_heredados.rs`), la pertenencia de cada fila se comprueba contra el cliente del informe (`db/informes_guardados.rs:414-434`) y el filtro `q` por autor solo existe en la rama de monitoreo (`:153-160`).
- **Roles y fase:** cada caso vuelve a comprobar el rol dentro de la transacción (`exigir_rol`, `guardados.rs:148-154`) y la fase con `confirmar_escritura` antes de escribir; las funciones de `0017` son `SECURITY DEFINER` con `SET search_path = pg_catalog, public, pg_temp` (pg_temp al final), `PUBLIC` sin `EXECUTE` y permiso solo a `tracker_app` (definer) o `tracker_importacion` (invoker), que es `NOBYPASSRLS`.
- **Errores:** 23505 → 409 y 42501 → 403 en las funciones de informes, con `r22_rol_perdido_a_media_peticion_es_403_no_500`; el retiro distingue 404 de 409 (`guardados.rs`, `retirar`).
- **CSV:** entrecomilla todo, duplica comillas, CRLF y neutraliza fórmulas también en ancho completo (`pdf.rs:56-104`), con lectura de vuelta en pruebas.

## Lo que no pude comprobar

- No ejecuté las consultas ni los endpoints: todo lo de arriba del nivel de la prueba unitaria es lectura del código. Los hallazgos 1, 2, 5, 9 y 10 se confirmarían con una petición HTTP en una base aislada.
- `informe-2.md`, `informe-2g.md` e `informe-2h.md` siguen en curso; sus temas (lista sin leer detalles, acentos, pertenencia y tipos del cliente, descargas del periodo) no se repiten aquí.
- La revisión visual (R29–R39) y la paridad con el PHP (R40) no eran de este encargo.

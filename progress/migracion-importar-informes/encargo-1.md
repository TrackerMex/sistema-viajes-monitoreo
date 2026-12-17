# Encargo: contrato, migración e importación Excel (16, parte 1)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Dudas abiertas: `dudas.md` (la 2 es tuya al empezar; la 5 está resuelta en `sonda-calamine.md`). Puedes hacer commit de tus archivos, en español, con los R-ids y la línea `Co-Authored-By` de este repositorio.

## Qué entregas

- R1 a R6 (transversal de todas las rutas) y R7 a R16 (plantillas, archivo, vista previa y confirmación).
- **Publicas primero**: el contrato completo en OpenAPI de las rutas de importación **y** de informes —estas últimas con manejadores provisionales en `api/src/routes/informes.rs`, que responde lo que fije el contrato hasta que la parte 2 los sustituya—, la migración `0017_importar_informes.sql` entera (`db/migrations/README.md` incluido) y `contrato-listo.md` en esta carpeta. Frenas a las partes 2 y 3.
- La migración lleva: columnas nuevas de plantillas/lotes/informes (versión, autor de edición, retiro, «viajes distintos afectados»), la tabla auxiliar de diagnósticos **fuera** del catálogo del importador, RLS estrecha de importación e informes, las políticas de evento de plantilla, lote e informe (C16-6) y la función restringida de altas del lote validado para admin.

## Piezas que reusás (ruta y rama verificadas)

- `EnvioDeAlta` y `EnvioDeCambio` ya están en `main` (`api/src/routes/envio.rs:24,31`, desde la 14): no se portan. La parte 1 solo agrega `EnvioArchivo` en `api/src/routes/archivo.rs` y no toca `Envio` ni `EnvioDeAlta`.
- Sesión y guardas: `api/src/routes/auth.rs` en `main` (`Usuario`, `UsuarioAdmin`, `UsuarioMonitoreo`, `UsuarioCliente`).
- Fase: `EscrituraNativa` (`api/src/routes/escritura.rs`), `AppError::SoloLectura` y `db::fase::confirmar_escritura` (`api/src/db/fase.rs`) en `main`.
- Recibos: `api/src/db/recibos.rs` y la tabla `recibos_escritura` (`0007`) en `main`. Un recibo sin versión lleva la cadena vacía.
- Horarios puros y bloqueos: `api/src/domain/horarios.rs` y `api/src/db/programacion.rs` en `main` (solo sobre viajes persistidos).
- Las `tracker_prog_*` del editor y el caso de alta con su persistencia interna: `feat/migracion-portal-cliente:db/migrations/0015_portal_cliente.sql` y `api/src/casos/**` de su rama (verificado que existen). Son entradas del editor: **no** son la entrada de Excel; creás la función restringida propia de la 0017.
- Escritor de eventos sin viaje: `registrar_en_catalogo` y `EventoDeCatalogo` en `feat/migracion-portal-cliente:api/src/db/eventos.rs` (verificado). Ojo: su política `evento_portal` solo admite `cliente_editor`, así que sin las políticas nuevas de la 0017 el admin no puede insertar plantillas/lotes/informes.
- `GET /api/v2/admin/clientes` de la 14: `feat/migracion-administracion:api/src/routes/administracion.rs` (verificado). No crees otra ruta de clientes.
- Detector de la 12, solo para la prueba de R16: `tracker_detectar_planificaciones` (`feat/migracion-notificaciones:db/migrations/0014_notificaciones.sql`) y `detectar_planificaciones` (`api/src/casos/notificaciones/detectar_planificaciones.rs` de su rama, verificado).

## Pruebas por R-id (nombre y cómo falla si se rompe)

- **R1** `importaciones_plantillas.rs::r1_sesion_y_segundo_factor_antes_del_archivo`: sin token, sin rol o sin segundo factor → 401/403 **antes de leer el archivo**: la misma petición sin token pero con un multipart inválido o sobre el tope responde 401 (no 415/413/422), lo que solo pasa si la sesión corre antes que el extractor de archivo.
- **R2** `importaciones_plantillas.rs::r2_solo_admin_importa_y_plantilla_del_cliente`: monitorista/cliente → 403 sin gasto de multipart; admin con plantilla o cliente inactivo/ajeno → error sin crear nada —la petición de prueba lleva un cuerpo sobre el tope: si el archivo se procesara primero respondería 413, no 403.
- **R3** `importaciones_confirmacion.rs::r3_fase_apagada_bloquea_antes_del_cuerpo_y_en_la_tx`: fase apagada o ilegible → 503 `solo_lectura` antes del cuerpo y otra vez al confirmar dentro de la tx; si falta la segunda comprobación, el test apaga la fase entre la guarda y el `COMMIT` y ve una escritura aplicada.
- **R4** `importaciones_plantillas.rs::r4_aislamiento_por_alcance_y_rls`: ids ajenos → 404 idéntico a inexistente; con el filtro explícito desactivado y RLS activa, un admin/exportador ajeno no lee filas de otro alcance.
- **R5** `importaciones_confirmacion.rs::r5_evento_por_entidad_y_rollback_total`: si falla el último evento (plantilla, lote, informe, unidad, viaje, tramo, despacho), no queda ni el cambio ni el recibo; un rechazo deja cero eventos.
- **R6** `importaciones_confirmacion.rs::r6_contrato_cabeceras_cuerpos_y_huella`: campo repetido/desconocido, clave no UUID, versión mal formada, 413 `limite_excedido`, 422 `archivo_invalido` y 400 con el campo en el mensaje («Revisa «campo»: …»); misma clave y otra huella → 409 `conflicto` con el mensaje sin «viaje» de la 15; repetir un envío ya confirmado **después de retirar** el recurso (plantilla desactivada o informe retirado) devuelve el resultado previo, no un 404/409 nuevo —si el recibo se evalúa después de la obsolescencia, este caso es el que cae. Si se rompe una validación, el test recibe 201 o un cambio persistido.
- **R7** `importaciones_plantillas.rs::r7_plantillas_activas_y_reactivacion`: lista solo activas del cliente ordenadas; guardar dos veces por cliente+nombre actualiza/reactiva con versión y último autor; otro cliente con igual nombre no se toca.
- **R8** `importaciones_archivo.rs::r8_spike_calamine_fórmulas_y_tipos`: primero la comprobación de fórmulas (duda 5): una celda con fórmula y resultado almacenado se rechaza nombrando hoja, fila y columna —si calamine no distingue— inspeccionando el XML—; además 415 por tipo, 413 por >25 MiB y 422 por protegido/macro/vínculo externo.
- **R9** `importaciones_archivo.rs::r9_límites_de_expansión_y_saturación`: zip bomb, >1024 entradas, >20 hojas, tiempo agotado → 422/413/429 con `Retry-After` según el caso, sin lote creado y sin proceso hijo vivo; si el límite se salta, el test ve un lote `preview` creado.
- **R10** `importaciones_vista_previa.rs::r10_correspondencias_y_filtro_de_fecha`: encabezado ambiguo, columna faltante, doble asignación y destino reservado (`*_real`, `gps_*`, `operador_monitoreo`) se señalan; las filas fuera de fecha y las vacías se cuentan aparte con su número físico.
- **R11** `importaciones_vista_previa.rs::r11_normalización_y_obligatorios`: folio vacío, sin origen u operador no identificable → error por fila aunque haya lugar de carga; ceros iniciales intactos; grupo incompatible del mismo folio con error aunque cambie la unidad.
- **R12** `importaciones_vista_previa.rs::r12_reglas_de_programación_y_empalmes`: incluye los casos compartidos de `domain/horarios.rs` (orden estricto, tramos encadenados con cruce de medianoche, regreso, empalme por unidad y por operador, vecino incompleto por días completos). «Horarios anteriores a hoy» y 20 tramos son reglas del alta de la 15: 20 pasa y 21 da error por fila. Si se rompe una regla, la vista previa devuelve la fila como nueva.
- **R13** `importaciones_vista_previa.rs::r13_duplicados_papelera_y_ampliación`: número repetido aunque difiera la ruta → error en ambas filas; tramo ya en base → «Ya importado»/«En papelera» omitido, sin actualizar ni restaurar; folio de un viaje en papelera no lo restaura.
- **R14** `importaciones_vista_previa.rs::r14_vista_previa_y_diagnósticos`: 0 y 2001 filas → rechazo sin lote; con errores responde 200 y persiste diagnósticos **en la tabla auxiliar** (un `importar completo` de ensayo con capacidad apagada no los borra); conteos disjuntos y orden físico; las filas de diagnóstico **no** contienen el nombre original del archivo, la fila cruda ni valores de columnas personales (teléfono, operador): la prueba lee la tabla auxiliar tras validar un libro con esos datos y afirma su ausencia antes de aprobar el CSV de la parte 2.
- **R27 (solo diagnósticos)** `importaciones_archivo.rs::r27_csv_de_diagnósticos_del_lote`: la ruta `GET /api/v2/importaciones/lotes/{id}/errores.csv` (suya, en `routes/importaciones.rs`) devuelve el CSV del lote propio con las seis columnas de R27 en orden de la vista previa, y 404 si el lote es ajeno o no existe; la exclusión de valores personales se prueba aquí y en la parte 2 de punta a punta.
- **R15** `importaciones_confirmacion.rs::r15_confirmación_revalida_y_no_duplica`: cambiar bytes, mapeo o versión entre la vista previa y la confirmación → 409 sin aplicar; repetir la confirmación exitosa con la misma clave devuelve el resultado previo sin duplicar viajes, usos de ruta ni eventos.
- **R16** `importaciones_confirmacion.rs::r16_alta_atómica_y_detector`: lote mixto aplica todo o nada (viaje, tramos pendientes, un despacho por tramo por la entrada restringida de la 0017, firma sin sumar uso, unidad auxiliar sin reasignar); las altas de admin no aparecen como planificación del cliente ante el detector de la 12; ficha contradictoria → rechazo total y la vista previa anterior permanece.

## Trampas del código que ya explotaron

- `confirmar_escritura` exige READ COMMITTED: nada de «misma instantánea repetible para seleccionar y persistir» (C16-4). Dos fases: repetible para calcular/mostrar; escritura que reconfirma fase, bloquea identidad, recalcula y compara.
- `eventos::registrar` de `main` exige viaje; para plantilla/lote/informe va `registrar_en_catalogo` de la 15 con las políticas nuevas de la 0017.
- El importador vacía `import_lote_errores` en destino: los diagnósticos nativos en esa tabla desaparecerían en el próximo `importar completo` (C16-7).
- El extractor de fase usa el pool de la API; no hay pool de `tracker_servicio` (C16-8).
- La variante `Limite` (429) que cites o crees debe emitir `Retry-After`: `AppError::into_response` no agrega cabeceras a las variantes existentes, así que la variante nueva lleva su header o la ruta lo pone ella; el test de R9 lo afirma con el valor presente.
- `Envio` de `main` exige siempre `If-Match`: las altas van por `EnvioDeAlta` y los archivos por tu `EnvioArchivo`, en ese orden (sesión → rol → `EscrituraNativa` → clave → multipart acotado).
- Todo chequeo de unicidad o empalme (folio repetido, económico de la unidad nueva del lote) corre bajo los bloqueos de `db/programacion.rs` con relectura, y se prueba en simultáneo intercalado, no solo secuencial: sin bloqueo, dos operadores ganan a la vez con el mismo nombre normalizado (hallazgo H1 de la revisión de la 15).
- Los topes del ZIP se comprueban sobre las coordenadas reales **antes** de materializar cualquier rango (una celda en `XFD1048576` es barata; dos en esquinas opuestas piden el rectángulo completo), con las versiones de `zip`/`quick-xml` que ya trae calamine (9.1 y 0.42), no una `zip` 2.x fijada a mano.
- La `0017` pide los permisos de columna exactos de su rol nuevo en la misma migración en que crea las funciones, y se prueba con un admin de verdad (que la función no muera con 500): extender una `tracker_prog_*` ya murió una vez por un `GRANT UPDATE` por columna que faltaba.
- Toda fecha fuera de calendario (día CDMX en año 0 o 10000+, serial de Excel incluido el falso 1900-02-29, formatos `AAAA-MM-DD`/`DD/MM/AAAA` del archivo) es 400/422 con su campo, nunca hueco ni 500.

## Qué no tocar

- Las rutas de la parte 2 más allá de los manejadores provisionales de `informes.rs`; `routes/viajes.rs` es de la parte 2.
- `openapi.json`/`tipos.ts` se regeneran solo al publicar el contrato; después son de la parte 3/integración.
- No crees una segunda ruta de clientes ni una segunda función de altas del editor.

Informe: `informe-1.md`, con la tabla R-id → prueba → commit y `contrato-listo.md` publicado.

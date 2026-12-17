# Contrato listo (16)

2026-12-16. Publicado: `db/migrations/0017_importar_informes.sql` (aplicada en `tracker_dev_16`), las rutas y los tipos de `web/src/lib/api/{openapi.json,tipos.ts}`. Las formas no deberían cambiar; si alguna cambia, se anota al final de este archivo. Al publicarse, las rutas eran provisionales; desde el 2026-12-17 todas las de importación están terminadas (v4, al final).

## Reparto de archivos desde ahora

| Quién | Archivos |
|---|---|
| **Parte 1** (importación y plantillas) | `db/migrations/0017_importar_informes.sql` y su sección del README, `api/src/error.rs`, `api/src/routes/{importaciones,archivo,mod,openapi,respuestas}.rs`, `api/src/domain/importaciones.rs`, `api/src/casos/importaciones/`, `api/src/db/importaciones.rs`, `api/src/excel/`, `api/src/main.rs`, `api/tests/importaciones_*.rs`, `api/tests/auth_rls.rs`, `api/tests/convivencia_rol_api.rs`, `db/produccion/arranque.sql` |
| **Parte 2** (informes completos: periodo, guardar, listar, detalle, reemplazar, retirar, PDF y CSV) | `api/src/routes/informes.rs` (**se te cede con los tipos ya escritos**: cambia los cuerpos de los manejadores), `api/src/domain/informes.rs`, `api/src/casos/informes/`, `api/src/db/informes.rs`, `api/src/pdf.rs`, `api/assets/`, `api/src/routes/viajes.rs`, `api/src/db/viajes.rs`, `api/src/casos/viajes/` de lectura, `api/deny.toml`, `api/tests/informes_*.rs` |
| **Parte 3** (web) | Todo `web/`, salvo `openapi.json` y `tipos.ts`, que se regeneran con `pnpm --dir web generar:api` |
| **Compartidos** | `api/Cargo.toml`, `Cargo.lock`, `api/src/{lib,domain/mod,db/mod,casos/mod}.rs`: cada quien agrega solo sus líneas y hace commit solo de ellas |

Un cambio a la 0017 se le pide a la parte 1: ya está aplicada en la base de desarrollo y `sqlx` compara su huella.

## Importación (`/api/v2/importaciones`, solo `admin` con segundo factor)

| Ruta | Qué lleva | Qué devuelve |
|---|---|---|
| `GET plantillas?cliente=` | — | 200 `ListaDePlantillas` |
| `PUT plantillas` | JSON `PlantillaNueva`, `Idempotency-Key`; `If-Match` solo para cambiar una activa | 201 si se creó o se reactivó, 200 si cambió: `PlantillaDeImportacion` |
| `POST hojas` | multipart `archivo` + `opciones` (`OpcionesDeInspeccion`) | 200 `HojasDelArchivo` |
| `POST vistas-previas` | multipart `archivo` + `opciones` (`OpcionesDeImportacion`), `Idempotency-Key` | 200 `VistaPreviaDeImportacion`, también con errores |
| `POST vistas-previas/{id}/confirmaciones` | **el mismo multipart otra vez**, `Idempotency-Key`, `If-Match` con la versión de la vista previa | 201 `ImportacionConfirmada` |
| `GET lotes/{id}/errores.csv` | — | CSV |

### Lo que la web tiene que cambiar

1. **La confirmación no lleva `{}`**: se reenvían el mismo archivo y las mismas `opciones` (design §3, «El archivo se reenvía en cada paso»). El servidor no guarda el libro. Con otro archivo u otras opciones responde 409.
2. `opciones.mapeo` es `{ destino: encabezado }`, como ya lo manda la web. Si un encabezado se repite en la hoja, se agrega `opciones.columnas: { destino: numero_de_columna }`; sin eso, 400.
3. Se manda `fila_encabezado` tal como la devolvió la inspección. `0` significa «sin encabezados, orden fijo»; antes la web no lo distinguía.
4. Con `plantilla_id` va también `version_plantilla` (la `version` de la plantilla).
5. `ejemplo` de cada hoja es siempre `string[]`, en el orden de `encabezados`. `columnas[].destino` trae la sugerencia del servidor; puede sustituir a la detección local.
6. El `estado` de cada fila es `nueva`, `omitida` o `con_errores`. En `totales` hay además `fuera_de_fecha` y `viajes`.
7. `ImportacionConfirmada` trae `desde` y `hasta` sueltos; no hay `periodo`.
8. `POST hojas` no necesita `Idempotency-Key`; si llega, se ignora.

### Errores nuevos

- 413 `limite_excedido`: el archivo o la selección pasa de un tope. El mensaje dice cuál.
- 422 `archivo_invalido`: dañado, protegido, con macros, vínculos externos o fórmulas. Con una fórmula, el mensaje nombra hoja y celda.
- 415 `tipo_no_admitido`: no es `.xlsx`.
- 429 `limite` con `Retry-After`: ya hay otro archivo en proceso.

## Informes (`/api/v2/informes`)

Tipos en `routes/informes.rs`: `InformeDePeriodo` (el `informe` de `GET /viajes?vista_informe=`), `ListaDeInformes`, `ResumenDeInforme`, `InformeGuardado` (el resumen más `calculado_en`, `unidad`, `estado`, `tipos_incidencia` y `detalle` paginado), `InformeNuevo` (el mismo cuerpo para `POST` y `PUT`) e `InformeRetirado`.

Diferencias con los tipos locales de la web:

- El detalle va siempre en `detalle: { pagina, limite, total, filas }`, nunca en `filas` sueltas. Es nulo si `detalle_disponible` es falso.
- `origen` es `nativo` o `heredado`; `hora_calculo` y `version_consulta` son los únicos nombres de la hora y la versión.
- `categoria` es `a_tiempo`, `con_retraso`, `en_ruta`, `programados` o `cancelados`, igual que los nombres de `indicadores`.
- `puede_reemplazar` y `puede_retirar` deciden qué botones se ven.
- `DELETE` responde 200 con `{ id, retirado_en }`.

### Base de datos para la parte 2

`tracker_app` no escribe las tablas de informes: lo hace con estas funciones, en la transacción del usuario y después de `confirmar_escritura`.

| Función | Devuelve |
|---|---|
| `tracker_informe_guardar(cliente, titulo, desde, hasta, filtros jsonb, version, calculado, totales jsonb, interno text, visible jsonb)` | `(id, creado_en)`. 23505 en `uq_informes_control_vigente` si el autor ya tiene esa copia: es el 409 |
| `tracker_informe_reemplazar(informe, version_esperada, titulo, version_nueva, calculado, totales, interno, visible)` | `false` si no es suya, está retirada o cambió de versión |
| `tracker_informe_retirar(informe, version_esperada)` | `false` si no la puede retirar o cambió de versión. Sirve también para un heredado |
| `tracker_informe_version_heredada(g)` sobre `informes_guardados g` | La versión de un informe sin fila en `informes_control` |

- `totales`: `total_tramos`, `a_tiempo`, `con_retraso`, `en_ruta`, `programados`, `cancelados`, `total_incidencias`. Los cinco conteos tienen que sumar el total.
- `filtros`: objeto canónico (`{}` sin filtros). Omite los nulos: `{"unidad": null}` y `{}` serían dos copias distintas.
- **Lectura de monitoreo**: `informes_guardados LEFT JOIN informes_control`. La RLS ya oculta los retirados y limita a monitorista a lo suyo. Nativo es `informes_control.nativo`.
- **Lectura de cliente**: solo `informes_proyeccion`. No ve ninguna fila de las otras dos tablas.
- `visible` se rechaza (23514) si en cualquier nivel trae una clave con `telefono`, `correo`, `contacto`, `nota`, `instruccion`, `operador`, `autor`, `descripcion` o `titulo`.
- 42501 sale si se perdió el rol, se apagó la fase o el cliente quedó inactivo: hay que traducirlo a 403, 503 o 404, no dejar que llegue como 500.
- **Eventos**: entidad `informe`, acciones `informe_guardado`, `informe_reemplazado` e `informe_retirado`, con `db::eventos::registrar_en_catalogo`. Campos permitidos en `antes` y `despues`: `version`, `desde`, `hasta`, `filtros`, los siete totales, `heredado` y `retirado`. Sin título. Para retirar, el evento va en la misma transacción, después de la función.

`AppError` nuevos que también sirven a la parte 2: `LimiteExcedido(&'static str)`, `ArchivoInvalido(String)` y `NoEncontradoDe(Recurso::Informe)`. El 429 es el `Limite` que ya existía.

## Cambios posteriores

### v2 (parte 2 en curso, 2026-12-16)

`GET /api/v2/viajes` acepta `vista_informe=kpis|ejecutivo` (obligatorios `desde` y `hasta`), `categoria` (`a_tiempo|con_retraso|en_ruta|programados|cancelados`) y `pagina_detalle`/`limite_detalle`. Con la vista, la respuesta trae `informe` (`InformeDePeriodo`) y `facetas.clientes` (`{cliente_id, nombre, viajes}`); sin ella, la respuesta normal no cambia. `openapi.json` y `tipos.ts` ya están regenerados con estas formas. La pieza común es `casos::informes::periodo::calcular_periodo` (firma publicada por la parte 2; la usan la vista, guardar/reemplazar y las descargas).

### v3 (cierre de la parte 2G, 2026-12-17)

- `FilaDeInforme.viaje_id` es opcional: trae el id real para monitoreo y
  es nulo para los roles de cliente, cuya proyección ya no guarda ese
  identificador interno (cruce 5). La proyección suma
  `tipos_incidencia` (`[{tipo, cantidad}]`, solo tipo normalizado).
- El 409 de copia duplicada al guardar (`conflicto`) lleva además
  `error.informe_id` y `error.version` con la copia vigente del autor;
  el resto de errores no los trae (cruce 10).
- La 0017 suma `unidad_id` y `economicos` a `informes_control` e
  `informes_proyeccion` (los escriben `tracker_informe_guardar` y
  `tracker_informe_reemplazar`, que reciben la unidad como último
  parámetro) para filtrar y paginar la lista en SQL sin leer el detalle.
  **La base `tracker_dev_16` hay que recrearla** tras este cambio; la
  vuelta corrió contra `tracker_dev_16g`.
- `openapi.json` y `tipos.ts` regenerados con estas formas
  (`pnpm --dir web generar:api`).

### v4 (cierre de la parte 1, 2026-12-17)

- Las rutas de importación están completas. Las formas no cambiaron.
- `PUT plantillas` exige `If-Match` entre comillas, como las demás rutas. Sin
  comillas responde 400 (antes lo aceptaba). La web ya las manda.
- Los 404 y 409 de plantillas dicen «plantilla» o «cliente», no «viaje».
- Confirmar con una `Idempotency-Key` ya usada en otra vista previa responde
  409, aunque el libro y las opciones sean iguales.
- Quien pierde el rol o queda desactivado a media petición recibe 403.

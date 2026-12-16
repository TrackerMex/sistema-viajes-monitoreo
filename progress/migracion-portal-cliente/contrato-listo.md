# Contrato de la 15 listo

Publicado por la parte A. Manda `web/src/lib/api/openapi.json` (y `tipos.ts`, ya regenerado). Todas las rutas responden ya con su caso de uso: los catálogos (parte B) y la programación de viajes (parte A).

Los nombres que ya usan las pantallas quedan **todos confirmados**, sin cambios: `descarga_programada`, `regreso_origen_programado`, el tramo suelto en `POST /viajes/{id}/tramos`, `{ folio?, tramos: [{ id, …solo lo que cambia }] }` en `PATCH /viajes/{id}`, los parámetros de las lecturas, y `dia_captura` y `version` en el detalle.

## Rutas (prefijo `/api/v2`)

Escrituras, solo `cliente_editor`, todas con `Idempotency-Key` (UUID) y sin parámetros de URL:

- `POST /viajes` → 201 `{ viaje }` y `Location`. Cuerpo `ViajeNuevo`. 409 `empalme`, `folio_repetido`, `conflicto`.
- `POST /viajes/{id}/tramos` + `If-Match` → 201 `{ viaje }`. Cuerpo `TramoNuevo`. 409 `conflicto`, `estado_no_permite`, `empalme`, `folio_repetido`.
- `PATCH /viajes/{id}` + `If-Match` → 200 `{ viaje }`. Cuerpo `CorreccionDeViaje`. 409 `conflicto`, `estado_no_permite`, `sin_despacho`, `fuera_de_ventana`, `empalme`, `folio_repetido`.
- `POST /rutas-frecuentes/ocultar` → 204. Cuerpo `RutaPorOcultar`. 409 `conflicto`.
- `POST /operadores` → 201 `{ operador }`. Cuerpo `OperadorNuevo`. 409 `operador_repetido`, `conflicto`.
- `PATCH /operadores/{id}` + `If-Match` → 200 `{ operador }`. Cuerpo `CambioDeOperador`. 409 `conflicto`, `operador_repetido`.
- `DELETE /operadores/{id}` + `If-Match`, sin cuerpo → 204. 409 `conflicto`, `operador_asignado`.
- `POST /unidades` → 201 `{ unidad }`. Cuerpo `UnidadNueva`. 409 `unidad_repetida`, `conflicto`.
- `PATCH /unidades/{id}` + `If-Match` → 200 `{ unidad }`. Cuerpo `CambioDeUnidad` (`operador_id` nulo lo quita). 409 `conflicto`, `unidad_repetida`, `empalme`, `operador_requerido`.
- `POST /contactos` → 201 `{ contacto }`. Cuerpo `ContactoNuevo`. 409 `conflicto`.
- `PATCH /contactos/{id}` + `If-Match` → 200 `{ contacto }`. Cuerpo `CambioDeContacto` (una lista sustituye a la guardada). 409 `conflicto`.
- `DELETE /contactos/{id}` + `If-Match`, sin cuerpo → 204. 409 `conflicto`.

Lecturas, con `Cache-Control: no-store`:

- `GET /viajes/{id}`: cada tramo trae `dia_captura` (fecha o nulo; no sale en el listado). `version` sale también para `cliente_editor`, no para `cliente_lector`. `eventos` sigue solo para monitoreo.
- `GET /empalmes?unidad&inicio&fin[&operador][&excluir_viaje]` → `{ empalmes }`. 404 si la unidad o el operador no es visible.
- `GET /rutas-frecuentes?cliente[&q][&limite]` → `{ rutas, total }`.
- `GET /operadores?cliente` → `{ operadores, total }`.
- `GET /unidades?cliente` → cada unidad agrega `operador_id` (nulo) y `version`.
- `GET /contactos[?cliente]` → `{ contactos }`.
- `GET /numeros-emergencia` → `{ numeros }`. Solo monitoreo; 403 `sin_permiso` a los roles cliente.

Errores comunes de las escrituras: 400 `datos_invalidos`, 401 `sin_sesion`, 403 `sin_permiso` (también por un campo de monitoreo en el cuerpo), 404 `no_encontrado` con el texto de cada recurso, 413, 415, 500 y 503 `solo_lectura`.

## Para las pantallas (C y D)

- `If-Match` va entre comillas dobles: `"<version>"`. La `version` del contrato viene **sin** comillas.
- En los 400, el campo va como en el contrato: `tramos[2].cita_carga` es la cita del tramo 2, con los tramos contados desde 1. En `POST /viajes/{id}/tramos` no lleva prefijo (`cita_carga`). En `PATCH /viajes/{id}` el número es **siempre** el del tramo en el viaje, también cuando el formato de un dato es incorrecto. Solo si el `id` falta, está mal escrito o no es de ese viaje, el número es su posición en la lista enviada (no hay otro).
- Los horarios exigen segundos y zona: `2026-12-17T08:40:00-06:00`.

## Para los catálogos (B)

- **Envío:** `routes/envio.rs` tiene `EnvioDeAlta` (`clave`, `cuerpo`), `Envio` (`clave`, `version`, `cuerpo`) para los `PATCH`, y `EnvioDeBaja` (`clave`, `version`) para los `DELETE`.
- **Campos:** `routes/captura.rs` lee el cuerpo con errores que nombran el campo: `Objeto::raiz(&cuerpo, &[campos conocidos])` (da el 403 de R4 y el 400 de campo desconocido), `.texto("nombre", HASTA_150)`, `.id("operador_id")`, `.valor("telefonos")` y `.error("campo", "regla")`. `None` es «no vino»; `Some(None)`, nulo o vacío. `texto(valor, limite)` sirve para los elementos de una lista.
- **Guarda:** `UsuarioEditor` en `routes/auth.rs`.
- **Errores** (`error.rs`): `NoEncontradoDe(Recurso::Unidad | Operador | Contacto | Cliente)`, `OperadorRepetido`, `OperadorAsignado(economico)`, `OperadorRequerido`, `UnidadRepetida`, `Empalme(Box<Empalmado>)`. `ConflictoDelPortal` es el `conflicto` de R9; a los errores de `db/recibos.rs` se les pasa `.para_portal()`.
- **Migración `0015`:** `INSERT`/`UPDATE` por columna y políticas del editor en `unidades`, `operadores` y `directorio_monitoreo` (sin `activo` al insertar: nacen activos), política `evento_portal` con `viaje_id`, `folio` y `tramo_numero` nulos para `unidad`, `operador`, `contacto` y `ruta`, y `tracker_prog_ocultar_ruta(cliente, origen, lugar_carga, destino)`, que devuelve `(id, accion, antes, despues)` si cambió algo y cero filas si ya estaba oculta o no tiene firma. Las secuencias no necesitan permiso: los `id` son de identidad. `numeros_emergencia_estado` conserva su permiso de lectura de 0004: el 403 de los roles cliente lo da la guarda.
- **Ya publicadas en `f3f0296`:** `db::programacion::{empalmes, bloquear_texto, comprobar_operador_de_unidad, …}`. La reasignación de operador la arma B con `empalmes`.
- **Para la paridad de viajes (R45):** `POST /viajes`, `POST /viajes/{id}/tramos` y `PATCH /viajes/{id}` ya están completas; se pueden comparar con `crear`, `agregar_tramo` y `editar` de las fotografías.
- **Tuyo en el contrato:** `routes/unidades.rs` devuelve `operador_id` nulo y `version` vacía hasta R36; por eso falla hoy `lectura_recursos::r14_unidades_activas…`, cuya expectativa cambia con R36.

## Casos compartidos

`api/tests/fixtures/programacion/casos.json` (commit `71b870f`), con su formato explicado dentro del archivo.

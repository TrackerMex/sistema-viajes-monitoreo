# Prerrevisión de la programación de viajes del portal (15, commit `0d6dbb3`)

Método: lectura del código commiteado en `0d6dbb3` (código; el commit
posterior `3c70957` solo agrega docs) contra la spec
(`specs/migracion-portal-cliente/requirements.md`, R1–R27, R47 y R48), y
ejecución en una copia temporal (`git archive 0d6dbb3` en `/tmp/opencode`,
más los SQL del legado que el archivo no trae), con
`DATABASE_URL=postgres://tracker:tracker@localhost:5435/tracker` y
`CARGO_BUILD_JOBS=4`. La copia y las pruebas-sonda se borraron al terminar.
Suites corridas en la copia, todas en verde: `portal_cliente_programar`
12/12, `portal_cliente_tramos` 7/7, `portal_cliente_concurrencia` 13/13,
`portal_cliente_permisos` 17/17, `portal_cliente_aislamiento` 4/4 y
`portal_cliente_lecturas` 7/7. Cuatro sondas temporales por HTTP reprodutieron
el hallazgo de abajo (quedaron en rojo, como se esperaba de una sonda).

## Hallazgo reproducido

### H1 · Los horarios cuyo día en Ciudad de México cae en el año 0 o en el 10000+ no dan 400: rompen R16, R11/R22 o se guardan mal (R5, R11, R16, R22, R23, R27) — baja

- **Dónde:** `api/src/domain/fechas.rs:35` (`Fecha::desde_texto` rechaza el
  año 0 y solo admite años de 4 dígitos), `api/src/domain/horarios.rs:282-286`
  (`fecha_local_cdmx` devuelve `None` si el día CDMX no es un `Fecha`),
  `api/src/domain/programacion.rs:140-142` (el chequeo de R16 hace
  `.and_then(fecha_local_cdmx)` + `is_some_and(...)`: con `None` no hay falla),
  `api/src/casos/viajes/programar_viaje.rs:119`
  (`fechas_del_viaje(...).ok_or(AppError::Interno)` → 500) y
  `api/src/casos/viajes/programacion.rs:207-216` (`Eventos::fechas` trata
  `None` como «conserva las fechas» y no recalcula).
- **Spec:** R16 manda 400 `datos_invalidos` si un horario nuevo o cambiado
  cae en un día anterior a hoy; R11 manda guardar (201) el viaje que pasa
  R12–R19; R22 manda dejar en `fecha_fin` la fecha del último horario; R6
  reserva el 500 para fallos de la base.
- **Pasos (reproducidos).** Con el editor de Bajío y el reloj de la base de
  pruebas (2026-12-16), `programar`/`corregir`/`agregar` con horarios
  textualmente válidos (RFC 3339, `instante_valido` los acepta) cuyo día en
  CDMX es el 0000-12-31 (`0001-01-01T01:00:00+14:00` en adelante) o el
  10000-01-01 (`9999-12-31T20:00:00-15:00` en adelante):

  | Petición | Esperado (spec) | Obtenido |
  |---|---|---|
  | `POST /viajes` antiguo (año 0) | 400 R16 «no puede ser de un día anterior a hoy» | **500 `error_interno`** |
  | `POST /viajes` lejano (año 10000) | 201 (R11: pasa R12–R19) | **500 `error_interno`** |
  | `PATCH /viajes/{id}` cambiar los 4 horarios al año 0 | 400 R16/R27 | **200, y los guarda**: el viaje conserva `fecha_inicio/fecha_fin` de 2026 pero sus tramos quedan en el año 0 |
  | `POST /viajes/{id}/tramos` lejano (año 10000) | 201 con `fecha_fin` recalculada (R22/R23) | **201, pero `fecha_fin` sigue 2026-12-16** aunque `ultima_descarga` es del año 10000 |

  El 500 de `programar` ocurre antes de insertar (las fechas se calculan en
  `programar_viaje.rs:119`, antes de `insertar_viaje`), así que allí no hay
  escritura; en `corregir` y `agregar` el dato **sí queda guardado**, con las
  fechas del viaje inconsistentes con sus horarios (R22).
- **Gravedad:** baja. Exige horarios exóticos (desfases `+14:00`/`-15:00`
  que cruzan el borde del año 0001/9999 en hora de CDMX), con un editor
  autenticado y solo sobre sus propios clientes: no toca la regla de oro ni
  el aislamiento. Pero es alcanzable por la API pública, rompe R16 en
  `corregir` (guarda un horario de un día anterior a hoy) y convierte
  peticiones válidas o inválidas en 500 sin causa de base.
- **Arreglo mínimo que cierra el hueco:** tratar el `None` de
  `fecha_local_cdmx` como dato inválido **del campo** en `revisar_tramo`
  (400 con el campo y la regla que corresponda, R5) y no como ausencia, y
  hacer lo mismo donde `fechas_del_viaje` devuelve `None` en
  `programar_viaje.rs` y en `Eventos::fechas` (error de la petición, no
  `Interno` ni «conservar»). Acotar `instante_valido` al día CDMX
  representable tiene el mismo efecto y cubre las tres rutas de una vez.

## Sospecha (no reproducida por HTTP)

- **S1 · Firma de ruta de más de 700 caracteres: se acepta el viaje y la ruta
  nunca entra al catálogo, sin error (R21, R30) — baja.** Por lectura:
  `tracker_prog_registrar_ruta` y `tracker_prog_ocultar_ruta`
  (`0015_portal_cliente.sql:336-338,377`) regresan sin filas si
  `length(firma) > 700` (la columna `firma_ruta` es `varchar(700)` en
  `0001_base.sql:489`), con el comentario de que «el viaje se guarda y la
  ruta no se ofrece». Con los límites del contrato (origen, lugar de carga y
  destino de hasta 255 caracteres) la firma puede llegar a ~767 caracteres.
  R21 dice que el tramo con firma **registra** su ruta y R30 que ocultar
  **crea** la fila inactiva; ninguna de las dos menciona el tope de 700. No
  se reprodujo por HTTP (armar tres lugares casi llenos y comprobar el
  catálogo no aportaba más que la lectura del `RETURN` temprano); el efecto
  neto es el mismo para ocultar (la ruta nunca aparece), pero para registrar
  es una desviación silenciosa de R21.

## Vectores revisados sin hallazgo

- **Regla de oro por la API (R4):** raíz y cada tramo se revisan en
  `captura.rs` (403 `sin_permiso` antes que el 400), con la lista de
  `campo_reservado_a_monitoreo` (`*_real`, `gps_*`, `eliminado_*`,
  `operador_monitoreo`, `estado`, `notas`, `incidencias`,
  `created_by_usuario_id`); las funciones `tracker_prog_*` no reciben
  ninguna columna de monitoreo y `tracker_app` no tiene INSERT/UPDATE
  directo en viajes, tramos, despachos ni rutas (solo EXECUTE sobre las
  funciones y permisos por columna en los catálogos).
- **Regla de oro y roles con SQL directo (R48):** las funciones
  `SECURITY DEFINER` son propiedad de `tracker_programacion` (rol
  `NOLOGIN NOINHERIT NOBYPASSRLS`, sin membresía de `tracker_app`), con
  `search_path = pg_catalog, public, pg_temp` fijo, `REVOKE ... FROM PUBLIC`
  y re-chequeo de rol/cliente/fase en `tracker_prog_exigir` al entrar; la
  suite `portal_cliente_permisos` lo ejercita con las sesiones de cada rol,
  y la lectura concuerda (un `cliente_editor` con la identidad de otro
  usuario exigiría falsificar los GUC de la sesión, que es el mismo modelo
  de confianza de toda la API).
- **Aislamiento (R3, R47):** unidad, operador, viaje y tramo ajenos se
  resuelven con el 404 del recurso igual que si no existieran, con filtro de
  cliente explícito además de la RLS —también mezclando `cliente_id` propio
  con unidad u operador del otro cliente, y con el usuario de dos clientes
  (`portal_cliente_aislamiento` 4/4, y los casos de `programar`).
- **Simultaneidad (R10):** el orden de bloqueos es consistente entre
  programar, agregar, corregir y los escritores de monitoreo (económico,
  unidad, operador, folio, viaje, tramos, despachos), con relectura tras
  bloquear y reintento de la adquisición; la suite de concurrencia (13/13)
  cubre mismo folio, misma unidad, mismo operador en dos unidades,
  intercambiar operadores, corregir/agregar contra un alta y la medianoche
  que pasa mientras se espera. El mismo `Idempotency-Key` con otro cuerpo
  (u otra versión) lo corta el recibo en `reservar` con 409, y repetir el
  envío confirmado se responde antes de comparar la versión (R8/R9).
- **Transacción (R2, R6, R7):** una sola transacción de usuario por caso, con
  `confirmar_escritura` dentro; `agregar_tramo`/`corregir` insertan viaje,
  tramos, despachos, rutas y eventos con las funciones `tracker_prog_*` y
  cualquier falla (evento, clave de despacho) revierte todo —la foto de las
  tablas queda idéntica en las pruebas de rechazo—.
- **Horarios (R12–R17, R22, R24–R27):** orden estricto dentro y entre
  tramos, regreso a origen, cruce de medianoche y viajes de varios días,
  empalme por unidad y por operador (incluido el operador que se asigna,
  R18), la ventana de corrección hasta medianoche de CDMX y la estimación
  por días completos para tramos heredados se comportan como manda la spec
  en las suites corridas, salvo el borde del año 0/10000 de H1.

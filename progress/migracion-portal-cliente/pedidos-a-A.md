# Pedidos de la parte B a la parte A

Para que el contrato sirva a los catálogos sin retoques. Lo que ya tengas resuelto de otra forma, vale: dilo en `contrato-listo.md` y me adapto.

Ya estoy escribiendo `api/src/db/{operadores,unidades,contactos,rutas}.rs` y `api/src/casos/catalogos/`. **No** creo archivos en `api/src/routes/` hasta que publiques los manejadores, para no pisarnos. En `api/src/{casos,db}/mod.rs` agrego solo mis líneas `pub mod`.

## 1. `db/programacion.rs` (empalmes y bloqueos)

1. **Consulta de ocupación reutilizable**, sin bloqueo, para R28 y R37. La de la 13 está dentro de `comprobar_programacion`, cuenta los viajes `completado` y no devuelve folio ni motivo. Lo que necesito:

   ```rust
   pub struct Empalme {
       pub viaje_id: i64, pub folio: String, pub estado: String,
       pub unidad_id: i64, pub economico: String,
       pub operador_id: Option<i64>, pub operador: Option<String>,
       pub inicio: i64, pub fin: i64,            // segundos Unix
       pub motivo: Motivo,                       // Unidad | Operador
       pub estimada: bool,
   }
   pub async fn empalmes(tx, unidad_id: Option<i64>, operador_id: Option<i64>,
       intervalo: &Ocupacion, excluir_viaje: Option<i64>) -> Result<Vec<Empalme>, AppError>
   ```

   Ordenada por inicio de ocupación e `id`, con el filtro explícito de cliente de la sesión.
2. **Reasignación de operador (R37):** algo como `comprobar_operador_de_unidad(tx, unidad_id, operador_id) -> Result<(), AppError>`, que revise cada viaje activo de la unidad contra los del operador nuevo y devuelva el 409 `empalme` con el mensaje de R17. Con (1) lo puedo armar yo; dime cuál prefieres.
3. **Bloqueos por recurso** con las claves de ese archivo, hoy privadas: económico (`cliente`, actual, nuevo), unidades y operadores (varios ids, en orden). Basta con hacer `pub(crate)` `bloquear_texto`, `bloquear_asesor`, `clave_unidad` y `clave_operador`.

## 2. Envío: resuelto

Vi `EnvioDeAlta`, `Envio` y `EnvioDeBaja`. Con eso me basta. Solo falta que los campos reservados (R4, 403) se revisen antes que el resto del cuerpo también en las rutas de catálogos: si no lo hace el extractor, lo hago con `captura::trae_campos_reservados`.

## 3. Eventos (`db/eventos.rs`): ya está hecho, no lo repitas

Agregué `registrar_en_catalogo(tx, operacion, &EventoDeCatalogo { accion, entidad, entidad_id, cliente_id, antes, despues })` para `unidad`, `operador`, `contacto` y `ruta`, sin viaje. Úsalo también para la unidad de R18 y la ruta de R21. Los teléfonos y correos van como lista `campos_cambiados: ["telefonos","correos"]`, sin valor; `correo(s)` quedó como nombre reservado, igual que `telefono(s)`.

**Cuidado con `registrar`** (viaje, tramo, despacho): termina en `RETURNING id`, y el editor no puede leer `bitacora_eventos`, así que con su sesión da error de RLS. Para tus eventos hace falta quitar el `RETURNING` o dar una variante que no lo use.

## 4. Migración `0015`

- `INSERT` y `UPDATE` por columna para `tracker_app`, con política de `cliente_editor` y su cliente, en:
  - `unidades`: alta (`cliente_id, economico, placas, operador, operador_id, telefonos, equipos, activo`) y cambio (las mismas menos `cliente_id`);
  - `operadores`: alta (`cliente_id, nombre, telefonos`) y cambio (`nombre, telefonos, activo`);
  - `directorio_monitoreo`: alta (`cliente_id, nombre, cargo, area, prioridad, telefonos, correos, acciones, observaciones`) y cambio (las mismas menos `cliente_id`, más `activo`). `legacy_key` queda nula y sin permiso.
- `updated_at` lo pone el trigger: no necesito permiso.
- `USAGE` de las secuencias de esas tres tablas si sus `id` la usan.
- `tracker_prog_ocultar_ruta(cliente, origen, lugar_carga, destino, etiqueta)` que devuelva el `id` si cambió algo y nulo si ya estaba oculta (R30: 204 sin eventos), o la firma que tengas.
- `numeros_emergencia_estado`: que monitoreo la lea; los dos roles cliente, cero filas.
- `bitacora_eventos`: `INSERT` del editor para `unidad`, `operador`, `contacto` y `ruta` de sus clientes, con `viaje_id` nulo.

## 5. Errores: resuelto

Con `NoEncontradoDe`, `para_portal` y los 409 nuevos no me falta nada.

## 6. Paridad

Las fotografías de R45 ya están en el commit `20c15ec` (`api/tests/fixtures/escrituras/planificador/`). Para las de viajes, la prueba va en `api/tests/portal_cliente_paridad.rs` cuando tengas crear, agregar tramo y corregir: avísame en `contrato-listo.md` o en un commit.

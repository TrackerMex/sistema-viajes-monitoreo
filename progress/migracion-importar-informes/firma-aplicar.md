# Firma de `aplicar` (16, tracker-oc3) — para la confirmación (R15)

Archivo: `api/src/casos/importaciones/aplicar.rs`. La implementación vive
en `api/src/db/importaciones_alta.rs` (SQL y funciones `tracker_imp_*` de
la 0017); el caso solo orquesta y no abre ni confirma la transacción.

```rust
pub struct TotalesDeAplicacion {
    pub viajes_creados: i64,
    pub viajes_afectados: i64,   // creados y ampliados
    pub tramos_creados: i64,
    /// El lote importado que creó `tracker_imp_cerrar_lote` (no es el de
    /// la vista previa, que queda consumido por `vista_id`).
    pub lote_importado: i64,
    /// Primera y última fecha de los viajes afectados.
    pub desde: Fecha,
    pub hasta: Fecha,
}

pub async fn aplicar(
    tx: &mut TransaccionDeUsuario,
    usuario: &Usuario,
    lote_id: i64,               // el lote de la vista previa (estado preview)
    revision: &Revision,        // la misma que validó la vista previa
) -> Result<TotalesDeAplicacion, AppError>
```

Qué hace, en orden, dentro de la transacción que pasa quien llama:

1. Exige `admin` y confirma la escritura nativa (`fase::confirmar_escritura`
   → 503 `solo_lectura` si está apagada). La base reexige rol admin,
   cliente activo y fase en cada función `tracker_imp_*` (42501 → 403).
2. Crea las unidades auxiliares de `revision.unidades`
   (`tracker_imp_crear_unidad`) y resuelve `UnidadDelViaje::PorCrear` a su id.
   De una unidad existente exige que su `operador_id` sea el del viaje;
   si no, 400 sin tocar nada (la ficha la decidió la `Revision`).
3. Por cada `ViajePorImportar`: alta con `tracker_imp_insertar_viaje`
   (notas «Importado desde Excel», autor de la sesión) o ampliación de
   fechas con `tracker_imp_actualizar_fechas`. Evento `viaje_creado` solo
   al crearlo; al ampliarlo, `viaje_corregido` si cambian sus fechas.
4. Por cada tramo nuevo: `tracker_imp_insertar_tramo` (solo columnas
   programadas, queda `pendiente`), su despacho con
   `tracker_imp_insertar_despacho` (sin aviso de planificación), la firma
   de ruta con `tracker_imp_registrar_ruta` (sin sumar usos) y los eventos
   `tramo_creado`, `despacho_creado`, `unidad_creada`, `ruta_agregada`/
   `ruta_cambiada` cuando la función devuelve cambio.
5. Cierra con `tracker_imp_cerrar_lote(lote, creados, afectados, tramos)`
   y el evento `lote_importado` sobre el lote nuevo.

Errores: 403 `sin_permiso` (rol perdido a media transacción), 503
`solo_lectura` (fase apagada), 409 `conflicto` (choque de unicidad, p. ej.
la vista ya consumida), 404 si el lote no es una vista previa de este
admin. Cualquier error deja la transacción para que quien llama la
revierta: no hay aplicación parcial.

La confirmación (R15, del otro agente) abre la transacción de escritura,
revalida, llama `aplicar` con la misma `Revision` y confirma; con los
totales arma `ImportacionConfirmada` (`lote_id` = `lote_importado`).

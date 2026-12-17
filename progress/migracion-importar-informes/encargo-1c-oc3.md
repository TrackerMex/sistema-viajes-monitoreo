# Encargo: aplicar el lote y diagnósticos en CSV (16, tracker-oc3)

Otro agente lleva la lectura del XLSX, la vista previa (R14) y la revalidación al confirmar (R15). Tú haces las dos piezas que dependen solo de lo que ya tiene commit.

1. **Aplicar el lote (R16).** En archivos propios, `api/src/db/importaciones_alta.rs` y `api/src/casos/importaciones/aplicar.rs`: una función que recibe la transacción abierta, la persona, el id del lote y la `Revision` del dominio (`api/src/domain/importaciones/revision.rs`), y devuelve los totales de viajes creados, viajes afectados y tramos creados. Cumple R16 entero: unidades auxiliares, viaje nuevo con «Importado desde Excel» y su autor, tramos pendientes, un despacho por tramo con la función restringida de la 0017, firma de ruta sin sumar usos, sin aviso de planificación del cliente, sin reales ni GPS, y los eventos en la misma transacción. No abras ni confirmes la transacción: eso es de la confirmación.
2. **CSV de diagnósticos (R27).** La ruta de descarga del lote, hoy provisional: solo admin y solo lotes propios, mismo orden de la vista, UTF-8, escape y fórmulas neutralizadas con las utilidades que ya usa el CSV de informes, sin valores personales.

Pruebas en `api/tests/importaciones_alta.rs` y `api/tests/importaciones_diagnosticos.rs`, rojas primero y con su R-id. Incluye: choque con otra alta a media transacción, rol perdido (403), fase apagada (503), unidad existente con ficha incompatible y que ningún real cambie. Seis mutaciones.

En los `mod.rs` y en `routes/importaciones.rs` cambia solo tus líneas y relee antes. Base propia `tracker_dev_16_oc3` en `127.0.0.1:5433`, `CARGO_TARGET_DIR=api/target/oc3`, `CARGO_BUILD_JOBS=3`. Sin commit. Informe: `informe-1c.md` y `listo-1c.md`. En cuanto la firma de la función esté firme, escríbela en `firma-aplicar.md`.

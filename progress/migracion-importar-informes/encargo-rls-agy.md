# Encargo: aislamiento directo y rollback (16, tracker-agy)

Archivo nuevo: `api/tests/importaciones_rls.rs`. Patrón: `api/tests/informes_huecos.rs` (recién guardado) y las ayudas de `tests/comun/`.

1. **R4, RLS sola.** Como `tracker_app`, con `SELECT` directo y sin filtro explícito: plantillas, lotes, filas o diagnósticos, recibos, informes, sus copias y su control, de otro cliente y de otro autor, con cada rol. Un admin, un monitorista, un `cliente_editor` y un `cliente_lector`. También `INSERT`, `UPDATE` y `DELETE` directos que la app no debe poder hacer.
2. **R5, rollback.** Si falla el evento de auditoría, no queda la plantilla, ni la copia del informe, ni el retiro, ni el recibo. Provoca el fallo como ya lo hace `r16_aplicar_choque_a_media_transaccion_revierte_todo`, sin código de producción para la prueba.
3. Cinco mutaciones en copia (políticas y `GRANT` de la 0017, una por tabla). Cada una debe hacer caer una prueba; si sobrevive porque hay otra barrera igual, dilo.

Si algo se puede leer o escribir y no debería, es un defecto de seguridad: **detente en ese punto y descríbelo primero**, sin cambiar la 0017.

Base: `tracker_dev_16_agy` en 5433. sqlx nombra las bases temporales por la ruta de la prueba: dos corridas de la misma prueba en el mismo servidor se destruyen entre sí. Corre solo tu archivo, nunca `cargo test` completo. Copias y compilación en `/home/pakotako/.cache/tracker-copias/`. Sin commit. Informe: `informe-rls.md` y `listo-rls.md`.

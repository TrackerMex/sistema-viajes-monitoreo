Listo RLS y rollback (`api/tests/importaciones_rls.rs`, feature 16, `tracker-agy`):
- Verificado aislamiento directo como `tracker_app` (sin `WHERE`) con dos `admin`, `monitorista`, `cliente_editor` y `cliente_lector` sobre plantillas, lotes, diagnósticos, informes, control y proyección, además de escrituras directas prohibidas (`DELETE`/`INSERT`/`UPDATE`).
- Verificado rollback completo al fallar `bitacora_eventos` (trigger de prueba sin tocar producción) en plantilla, copia de informe, retiro y aplicación de recibo.
- `cargo test --test importaciones_rls`: **3/3 pasaron** contra `tracker_dev_16_agy`; 5/5 mutaciones de políticas de la `0017_importar_informes.sql` muertas en copia temporal.

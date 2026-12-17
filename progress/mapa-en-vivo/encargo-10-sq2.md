# Encargo: huecos de prueba de la API del mapa (20, tracker-sq2)

Tus correcciones del receptor ya tienen commit. Cierra lo que halló `cobertura.md`. No toques `api/src/domain/mapa.rs`, `api/src/casos/mapa/seguimiento_vivo.rs`, `viaje_mapa.rs` ni el mapa del enlace: los escribe otro agente.

1. **Lector JSON.** Quita tu copia de `routes/gps.rs`: haz `pub(super)` el `leer_json` de `routes/envio.rs` y úsalo. En `envio.rs` cambia solo esa palabra. Las pruebas del receptor no cambian.
2. **R2 y R3 en convivencia.** Con la fase de escritura apagada de forma explícita, el receptor guarda y la purga borra.
3. **R3 sin bloquear lecturas.** Con una transacción de purga abierta sobre un lote, otra conexión como `tracker_app` lee la última posición y el receptor guarda otra, sin esperar (límite de tiempo corto en la sesión, no `sleep`).
4. **R6, contenido del evento.** Además de la acción, afirma `antes` y `despues` en alta, cambio y una petición que no cambia nada; y que la persona queda por nombre, nunca por correo.
5. **R3, dos pasadas a la vez**: dos tareas reales en paralelo borran cada fila una sola vez y la suma de los totales coincide.

Una mutación por punto, revertida. `cargo fmt --check`, `clippy --all-targets -- -D warnings` y las suites `mapa_*`. Completa las filas de R2, R3 y R6 en `traceability.md` y `cobertura.md`. Sin commit. Informe: `informe-10.md` y `listo-10.md`.

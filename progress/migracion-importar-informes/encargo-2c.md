# Reparto de los informes entre dos personas (16, parte 2)

Requisitos, casos y trampas: `encargo-2.md`. Formas, funciones SQL y errores: `contrato-listo.md`. Reglas: `encargo-comun.md`. No cambian.

| Quién | Requisitos | Archivos propios |
|---|---|---|
| P (tracker-oc3) | R17–R20 y R26–R28 | `routes/viajes.rs`, `casos/viajes/` de lectura, `db/viajes.rs`, `casos/informes/{mod,periodo,archivos}.rs`, `db/informes_periodo.rs`, `domain/informes.rs`, `pdf.rs`, `assets/`, `tests/informes_periodo.rs`, `tests/informes_archivos.rs` |
| G (tracker-oc2) | R21–R25 | `casos/informes/guardados.rs`, `db/informes_guardados.rs`, `domain/informes_heredados.rs` (leer las copias del PHP), `tests/informes_guardados.rs` |

- `routes/informes.rs` es de los dos: G llena los manejadores de lista, detalle, guardar, reemplazar y retirar; P, los de PDF y CSV. Cada quien edita solo sus funciones y relee el archivo antes de tocarlo. En `mod.rs` y `lib.rs`, solo tu línea.
- **Pieza común, P la publica primero:** en `casos/informes/periodo.rs`, una función que recibe la transacción de la persona, los filtros y la hora de cálculo, y devuelve el informe completo sin paginar (indicadores, incidencias, filas y versión). La usan la vista, el PDF, el CSV y guardar. P deja la firma compilando, aunque sin terminar, antes de seguir; G empieza por la lista, el detalle, las copias heredadas, los permisos y el retiro, que no la necesitan.
- Guardar y reemplazar: comprobar sesión y rol, fase, recibo, recalcular con la pieza común, comparar la versión que vio la persona (409 si cambió) y escribir con las funciones SQL. Evento en la misma transacción.
- Compila aparte: P con `CARGO_TARGET_DIR="$PWD/api/target/periodo"`, G con `CARGO_TARGET_DIR="$PWD/api/target/guardados"`, desde la raíz del worktree. Si el código a medias de otra persona no compila, espera un minuto y repite; no lo arregles.
- PostgreSQL: `DATABASE_URL=postgres://tracker:tracker@127.0.0.1:5433/tracker_dev_16`. Corre solo tus archivos de pruebas.
- Prueba roja primero, con su R-id en el nombre. Incluye siempre: cliente ajeno, rol perdido a media petición (403, no 500), fase apagada (503 antes que el 400 del cuerpo) y SQL directo como `tracker_app`.
- Al terminar, rompe tu código en cinco puntos y comprueba que alguna prueba lo nota. `cargo clippy --all-targets -- -D warnings` y `bash scripts/format`.
- Sin commit. Informes: P en `informe-2.md`, G en `informe-2g.md`, con la tabla R-id → prueba.

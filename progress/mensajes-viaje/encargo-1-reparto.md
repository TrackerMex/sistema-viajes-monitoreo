# Reparto de la API de la 23 entre tres personas

Reglas: `encargo-comun.md`; requisitos, casos y trampas: `encargo-1.md`; contrato: `contrato-listo.md` (no cambia). Rutas, tipos y migración 0018 ya existen y son de A.

| Quién | Requisitos | Archivos propios |
|---|---|---|
| A (subagente) | R1–R4, R9 | `casos/mensajes/{mod,listar_mensajes,enviar_mensaje}.rs`, `db/mensajes.rs`, `routes/mensajes.rs`, migración 0018, `tests/mensajes_viaje.rs`, `tests/auth_rls.rs` |
| B (tracker-oc2) | R7, R8 | `casos/mensajes/notificaciones_mensajes.rs`, `db/mensajes_lecturas.rs` (nuevo), `tests/mensajes_campana.rs` (nuevo) |
| C (tracker-agy) | R5, R6 | `casos/mensajes/avisar_operador.rs`, `db/avisos_operador.rs` (nuevo), `domain/mensajes.rs`, `tests/mensajes_avisos.rs` (nuevo) |

- En `db/mod.rs` cada quien agrega solo su línea. `exigir_rol` y `exigir_viaje` de `casos/mensajes/mod.rs` ya existen: úsalas, no las copies. Si necesitas cambiar algo de A, escríbelo en tu informe y no lo toques.
- Cada quien compila aparte para no bloquear a los demás: B con `CARGO_TARGET_DIR="$PWD/api/target/campana"`, C con `CARGO_TARGET_DIR="$PWD/api/target/avisos"` (desde la raíz del worktree). Si el código a medias de otra persona no compila, espera un minuto y repite; no lo arregles.
- PostgreSQL: `DATABASE_URL=postgres://tracker:tracker@127.0.0.1:5434/tracker_dev_23`. Corre solo tu archivo de pruebas (`cargo test --test …`).
- Prueba roja primero, con su R-id en el nombre. Los casos mínimos son los de tu requisito en `encargo-1.md`; incluye siempre: cliente ajeno, papelera, rol perdido a media petición (403, no 500), capacidad apagada (503 antes que el 400 del cuerpo) y SQL directo como `tracker_app`.
- Al terminar, rompe tu código en cinco puntos y comprueba que alguna prueba lo nota. `cargo clippy --all-targets -- -D warnings` y `bash scripts/format`.
- Sin commit (B y C). Informes: `informe-1b.md` y `informe-1c.md`, con la tabla R-id → prueba.

Notas de B: la campana se consulta cada 30 s; comprueba con `EXPLAIN` como `tracker_app` que usa los índices parciales de la 0018 con volumen. Marcar nunca retrocede `ultimo_mensaje_id`, tampoco con dos marcas a la vez. Marcar todas afecta solo lo que esa persona podía ver al pedirlo.

Notas de C: el teléfono no sale en ninguna respuesta salvo dentro de `wa_me_url`, ni en la huella del recibo, ni en eventos, errores o trazas. Prueba el texto con acentos, emoji, `&`, `#`, `%`, `+` y saltos de línea en la URL.

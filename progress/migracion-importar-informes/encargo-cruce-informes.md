# Encargo: revisión cruzada de la API de informes (16) — solo lectura

Worktree `importar-16`. No edites código, no hagas commit y no corras suites completas: otros agentes están trabajando aquí. Busca defectos reales, no estilo.

Lee `specs/migracion-importar-informes/requirements.md` (R17–R28) y `design.md` §§7–9, y compáralos con `api/src/domain/informes.rs`, `api/src/casos/informes/periodo.rs`, `api/src/db/informes_periodo.rs`, `api/src/pdf.rs`, `api/src/routes/informes.rs`, `api/src/routes/viajes.rs` y la migración `db/migrations/0017_importar_informes.sql`. Contrasta los cálculos con el JavaScript y el PHP de `legacy/` que cita el design.

Mira sobre todo:

1. Conteos: ¿cada tramo cae en una sola categoría?, ¿cuentan igual la pantalla, el PDF y el CSV?, ¿qué pasa en los bordes del periodo y con viajes cancelados, en papelera o sin horarios?
2. Aislamiento: ¿algún camino devuelve datos de otro cliente, o autor, título libre, operador, teléfono, notas o texto libre de incidencias?
3. Roles y fase: permisos comprobados otra vez dentro de la transacción, `search_path` con `pg_temp` al final, funciones `SECURITY DEFINER` con `EXECUTE` solo para quien toca.
4. Errores: casos que terminen en 500 cuando la spec pide 400, 403, 404, 409, 413, 422, 429 o 503.
5. Pruebas que pasarían aunque el código estuviera mal.

`encargo-2d.md` y `encargo-2h.md` ya están en curso: no repitas lo que dicen.

Entrega `cruce-informes.md` en esta carpeta: por hallazgo, gravedad, archivo y línea, cómo se reproduce y qué dice la spec. Si algo lo supones sin haberlo comprobado, dilo.

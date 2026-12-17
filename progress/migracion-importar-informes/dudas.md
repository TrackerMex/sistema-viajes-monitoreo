# Dudas del reparto de la 16

Cada duda trae mi recomendación. Ninguna bloquea el reparto; la 1 y la 2 son las que deben parar y avisar si su comprobación sale al revés.

1. **`printpdf` sigue sin versión decidida.** El diseño (§9) propone `printpdf` 0.8.2 «a verificar por el leader» y `docs/stack.md:168` lo deja «por definir en migracion-importar-informes». No está en `api/Cargo.toml` ni en el lockfile (comprobado en `main`). **Recomendación:** la primera tarea de la parte 2 verifica versión estable, licencia, compatibilidad con el Rust fijado y una composición de prueba con la fuente local; si algo falla, para, lo escribe en su informe y no incorpora otra dependencia sin decisión. La parte 4 registra la decisión en `docs/stack.md`.

2. **El escritor de eventos sin viaje existe en la rama 15, pero su política no admite al admin.** En `feat/migracion-portal-cliente`, `api/src/db/eventos.rs` trae `registrar_en_catalogo` y `EventoDeCatalogo` (sin viaje), y su SQL admite al actor si es monitoreo o cliente asignado; pero la política `evento_portal` de `0015_portal_cliente.sql` exige `tracker_rol_actual() = 'cliente_editor'`, así que un admin no puede insertar con ella. **Recomendación:** la migración `0017` agrega las políticas de plantilla, lote e informe para admin en la misma migración (ya es la decisión C16-6); si al empezar la parte 1 la 15 aún no está mergeada, incorpora `registrar_en_catalogo`/`EventoDeCatalogo` desde su rama con `git show`, sin tocar lo demás de `eventos.rs` de `main`.

3. **`EnvioDeAlta` no está en `main`.** Hoy `api/src/routes/envio.rs` solo trae `Envio` (clave + `If-Match`), usado por `incidencias.rs`, `monitoreo.rs`, `papelera.rs` y `solicitudes.rs`. La versión de la 14 (`feat/migracion-administracion:api/src/routes/envio.rs`) trae además `EnvioDeAlta` y `EnvioDeCambio` con los ayudantes `clave/version/unica/exigir_json/leer_json`. **Recomendación:** la parte 1 porta solo lo que falta (`EnvioDeAlta` y sus ayudantes) sin cambiar el comportamiento de `Envio`, y lo demuestra con las pruebas existentes de esas rutas en verde; no copia el archivo entero a ciegas.

4. **La variante `Limite` (429) es de la 19 y no existe en `main`.** En este árbol `AppError` no tiene variante 429 con `Retry-After`. La enmienda C16-1 dice citarla de la 19 y crearla solo si al empezar no existe. **Recomendación:** la parte 1 lo comprueba al empezar; si la 19 ya la mergeó, la reutiliza, y si no, crea la variante mínima en `error.rs` (suya para esta feature) y lo deja escrito en `contrato-listo.md` para que la 19 la adopte.

5. **Calamine y las fórmulas están sin comprobar.** Nadie verificó si `calamine` 0.40.0 distingue una celda con fórmula de su valor calculado (tasks R8/R9 ya traen la comprobación previa). **Recomendación:** ejecutar esa comprobación como primera tarea de la parte 1, antes de fijar el rechazo; si no distingue, el rechazo se hace inspeccionando el XML del ZIP, como ya prevé el diseño §4.

6. **La 15 aún no está mergeada y dos piezas suyas se dan por hechas:** las funciones `tracker_prog_*` (están en `0015_portal_cliente.sql` de su rama, verificado) y `GET /api/v2/unidades` con `operador_id` y `version` (el contrato ya los declara; en su rama el cálculo vive en `api/src/casos/unidades/listar_unidades.rs` y `api/src/db/unidades.rs`). **Recomendación:** la parte 1 verifica al empezar que ambas piezas están en su base; si falta alguna, reutiliza la persistencia interna de la 15 como biblioteca solo después de su merge y no duplica las funciones en la 0017.

7. **TanStack Form, Zod y Table no están en `main`, pero sí en la rama 15.** Verificado: `web/package.json` de `main` no los trae; el de `feat/migracion-portal-cliente` trae `@tanstack/react-form` 1.33.6 y `zod` 4.6.7, las versiones de `docs/stack.md` §5. Igual con la variante multilínea de `Campo.tsx`: está en la rama 15, no en `main`. **Recomendación:** la parte 3 comprueba al empezar; si ya vienen mergeados, no agrega nada, y si faltan, agrega solo lo que exijan sus pantallas con las versiones del stack, por pnpm.

8. **El clasificador GPS de informes no existe en Rust.** La lógica vive en el JS legado (`legacy/bitacora/src/index.html`, `getInformeGps`); la 13 solo guarda los pares `ok/pending/na`. **Recomendación:** la parte 2 lo crea como función pura de dominio desde el PHP, con casos de paridad de la parte 4; no es contradicción de la spec, es una pieza que la spec da por reusable y no lo es.

9. **El detector de la 12 para la prueba de R16.** Existe en su rama (`tracker_detectar_planificaciones` y `detectar_planificaciones` en `api/src/casos/notificaciones/`), pero si la 12 no está mergeada al empezar la 16, su migración `0014` tampoco está en la base. **Recomendación:** la prueba de exclusión de altas de admin contra el detector se escribe en la parte 1 y se corre tras el merge de la 12 (el orden de API pone 12 antes que 16); mientras tanto no se inventa un detector propio.

10. **Numeración de migraciones.** Se asume `0017` para la 16 y `0018` para la 23 según las enmiendas, con `0015` (portal) y `0016` (enlace público) antes. Si el orden de merge cambia, se renombra al integrar; la parte 1 es la única que crea la 0017.

Sin más contradicciones encontradas entre la spec (ya enmendada) y el código: el resto de comprobaciones quedó en `../preparacion/16-y-23.md`.

## Decisiones del leader (2026-12-16)

- **1 y 5:** las dos comprobaciones son la primera tarea de su parte. Si `printpdf` falla, la parte 2 para solo el PDF, lo avisa y sigue con los informes y el CSV.
- **3, 6, 7 y 9:** la 16 parte de `main` con la 14, la 12 y la 15 ya unidas, así que esas piezas están. No se copia nada de otra rama; si algo falta, se avisa.
- **4:** la 19 y la 16 pueden ir a la vez. La variante `Limite` la crea quien llegue primero a `main` y la otra la adopta al integrar.
- **2, 8 y 10:** se sigue la recomendación.
- **5, resuelta (2026-12-16):** `calamine` 0.40.0 distingue las fórmulas normales, compartidas y matriciales, pero no la tabla de datos ni la columna calculada de una tabla de Excel. Tampoco avisa de protección, macros ni vínculos externos. La parte 1 sigue `sonda-calamine.md`:
  - el rechazo de R9 se hace inspeccionando el XML del libro en orden (`<f>` de cualquier tipo y `calculatedColumnFormula` de `xl/tables/`);
  - protección, macros, vínculos y la firma de un libro cifrado se revisan antes de entregar nada a `calamine`;
  - los valores se leen en flujo (`worksheet_cells_reader`), no con rangos completos, y un error de una hoja se propaga;
  - `zip` y `quick-xml` van en las versiones que ya trae `calamine` (9.1 y 0.42); una `zip` 2.x trae seis avisos de seguridad.
  - Falta probar con un libro cifrado de verdad: en este equipo no se pudo generar.
- **1, resuelta (2026-12-16):** el PDF se genera con `krilla` 0.8.2 y `skrifa` 0.42.1, no con `printpdf`. `printpdf` 0.13.2 funciona, pero trae una dependencia MPL-2.0 que `api/deny.toml` no admite. Se acepta BSD-2-Clause, licencia permisiva. Detalle y código en `sonda-pdf.md`.

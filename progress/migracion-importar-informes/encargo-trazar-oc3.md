# Encargo: trazabilidad, tareas e informe de la 16 (tracker-oc3)

Como en la 20: cada fila se comprueba leyendo la prueba y su commit.

1. `specs/migracion-importar-informes/traceability.md`, R1–R41: pruebas reales y el hash del commit que las trajo. `cobertura-web.md` ya lista las de R29–R41 y `cobertura-api.md` (en curso) las de R1–R28; úsalos, pero comprueba que cada prueba exista con ese nombre. R14 y R15 quedan «pendiente» hasta que tengan commit.
2. `tasks.md`: marca solo lo que tenga evidencia. Donde no conste que la prueba fue roja antes del código, dilo en la tarea.
3. Borrador de `progress/impl_migracion-importar-informes.md`: qué se entregó por parte, decisiones, cambios fuera de la feature (plaza común, diálogo aparte, `concordancia.ts`, fuentes y dependencias nuevas), seguridad del lector y lo que no se probó. Español llano, sin relleno. Deja huecos marcados para R14, R15 y las corridas finales.
4. **Una corrección a tu informe 3h.** Dice que en `informes-390.png` ya no sale la columna aplastada, pero esa captura era la vieja: seguía con la tabla aplastada y «En curso» en verde. La restauré. Se regenera con el Playwright completo que corre tracker-oc; cuando exista, ábrela y confirma de verdad. Antes de afirmar algo de una captura, mira su hora.
5. **Un defecto que vi en `informes-error-red-1440.png`:** con el error en pantalla también dice «No hay tramos para estos filtros.» Eso es falso: no se pudo consultar. Escribe la prueba roja en `web/src/lib/ui/InformesPeriodoError.test.tsx` (con error no se muestra el vacío; si había datos de antes, siguen visibles) y **no** edites `InformesPeriodo.tsx`, que lo tiene tracker-oc.

Sin commit. Informe: `informe-trazar.md` y `listo-trazar.md`.

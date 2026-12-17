# Encargo: paridad de la importación (16, tracker-oc2)

`api/tests/importaciones_paridad.rs` sigue roja en la línea 455: la vista previa del libro de paridad responde 400, «mapeo.operador: falta asignarle una columna». Eres quien mejor conoce la confirmación, así que te toca cerrarla. El agente de la vista previa sigue con R10–R14: **no edites** `analisis.rs`, `vista_previa.rs`, `resultado.rs`, `db/importaciones.rs` ni `domain/importaciones/`.

1. Lee qué hace el PHP con ese libro (`legacy/`, solo lectura), la fotografía grabada y R10/R11 de la spec. Di cuál de estos casos es: la prueba manda un mapeo incompleto, la API exige algo que la spec no pide, o es una diferencia que la spec decidió a propósito.
2. Si es la prueba, corrígela **sin aflojar lo que compara**. Si es una diferencia decidida, que la prueba la nombre con su R-id y compare todo lo demás. Si es la API, no la toques: descríbelo con el renglón exacto en tu informe.
3. Que la prueba llegue hasta la confirmación y compare también lo que queda en la base: viajes, tramos, unidades y lote.
4. Una lista corta en el informe: cada diferencia con el PHP, si está en la spec y qué gana o pierde quien lo usa.

Ninguna fotografía se regraba ni se edita. Sin Docker. Copias en `/home/pakotako/.cache/tracker-copias/`. Sin commit. Informe: `informe-paridad.md` y `listo-paridad.md`.

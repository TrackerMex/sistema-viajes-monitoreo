# Informe de trazabilidad (tracker-oc3, encargo-trazar)

## Qué se hizo

1. **Trazabilidad R1–R41** (`specs/migracion-importar-informes/traceability.md`):
   cada fila cita pruebas reales (verifiqué con un guion que los 56
   nombres citados existen en el árbol) y el commit que las trajo
   (`git log -S` cuando la fila lo amerita; los hashes de los docs
   `66a7722`/`44bf799` que mencionaban nombres sin crearlos quedaron
   fuera). R14 y R15 quedaron **pendiente**: `importaciones_confirmar.rs`
   existe sin commit y la vista previa de R14 aún no tiene el suyo.
2. **Tareas** (`tasks.md`): marcadas solo las casillas con evidencia
   (prueba presente en el árbol y suite verde corrida en esta o en su
   vuelta). Donde el historial no muestra que la prueba fue roja antes
   del código, la casilla (1) lo dice en su renglón. Sin marcar: R3(1)
   (falta la alternancia de fase como aserción), R14 y R15 completas.
3. **Borrador de implementación**: `progress/impl_migracion-importar-informes.md`
   quedó creado (no existía), con huecos marcados para R14, R15, la
   corrida final y el defecto del punto 5.
4. **Corrección a mi informe 3h.** La afirmación «en 390 ya no aparece
   la columna aplastada» estaba hecha sobre la captura vieja commiteada
   (`b2ece9b`, 02:26), anterior a las tarjetas. La captura vigente en
   HEAD era esa misma (mtime 04:05:38 = hora del commit que la
   restauró). Regeneré `informes-390.png` corriendo el e2e existente a
   390 px (04:13) y la abrí: la primera regeneración mostró las tarjetas
   **sin los valores** (el `min-width` de la tabla empujaba el contenido
   fuera del viewport: las etiquetas sí, los valores no); corregido
   quitando los anchos mínimos bajo `md`, la captura nueva (04:13)
   muestra folio y económico de título con cada valor a la derecha y
   «En curso» en negro. Agregué la corrección al final de `informe-3h.md`.
   Al hacerlo descubrí que el DOM duplicado (tarjetas + tabla) rompía
   consultas estrictas del e2e existente, así que la implementación
   final es una sola tabla transformada por CSS bajo `md` (etiqueta por
   `data-etiqueta` + utilidad `celda-con-etiqueta` en `tokens.css`),
   sin duplicar contenido.
5. **Defecto nuevo, con prueba roja** (`InformesPeriodoError.test.tsx`,
   sin tocar `InformesPeriodo.tsx`): si la consulta del periodo falla
   sin datos previos, la pantalla muestra el aviso de error **y** «No
   hay tramos para estos filtros.», como si no hubiera datos, cuando en
   realidad no se pudo consultar (visto en `informes-error-red-1440.png`
   de la vuelta 3h). La prueba `r34_error_sin_datos_no_muestra_el_vacio`
   queda roja; su hermana con datos previos pasa (los datos se
   conservan). La corrección es de quien tiene el archivo en esta vuelta.

## Verificación de esta vuelta

- `pnpm --dir web test`: 1048 pasan, 4 fallas esperadas (los defectos
  conocidos de `InformesPeriodoHuecos.test.tsx`, en rojo deliberado
  desde `5fc19d7`) y **1 falla nueva**: la prueba roja del punto 5. El
  resto de la suite (103 archivos) en verde, incluido
  `valores-sueltos` tras mover el `::before` a `tokens.css`.
- `typecheck` y `lint` limpios; `build` en verde.
- E2E: `importar-estados.spec.ts` 12/12 en 1440/390 (vuelta 3h) y el
  test de informes a 390 de `importar-informes.spec.ts` en verde con la
  captura regenerada. No se corrió Playwright completo en esta vuelta:
  la corrida de tracker-oc sigue en los otros worktrees y no se quiso
  pisar sus capturas (ninguna PNG fuera de esta carpeta cambió).

## Pendiente que no es de esta parte

- R14 y R15 (otro agente): hasta su commit, la trazabilidad y las
  tareas quedan con esos huecos marcados.
- La corrección del vacío con error (punto 5) y la corrida final
  completa de la feature.

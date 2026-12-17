# Revisión cruzada — `migracion-importar-informes` (16: web, informes y PDF)

Revisión realizada en el worktree `importar-16` sin modificar código fuente. Las reproducciones y las 12 mutaciones se ejecutaron en una copia temporal aislada con su propio `node_modules` (`pnpm install --frozen-lockfile --offline`) y su propio `--target-dir`.

---

## 1. Qué se ejecutó vs. qué solo se leyó

### Ejecutado en el worktree (solo lectura)
- `pnpm --dir web exec vitest run src/lib/ui/TablaDeInforme.test.tsx src/lib/ui/ImportarExcel.test.tsx src/lib/ui/InformesPeriodo.test.tsx`: **3 archivos, 21 pruebas pasadas**.
- `cargo test --manifest-path api/Cargo.toml --lib informes` y `--lib pdf::`: **6 + 2 = 8 pruebas pasadas**.
- `E2E_PUERTO=4183 pnpm --dir web test:e2e e2e/importar-informes.spec.ts`: **24 pasadas, 0 fallidas**.
- Revisión visual de capturas en `progress/migracion-importar-informes/` (`importar-1440.png`, `importar-390.png`, `informes-1440.png`, `mis-informes-390.png`).

### Ejecutado en copia temporal aislada
- Suite `reproduccion_16.test.tsx` (3 casos): **3/3 confirmaron los fallos descritos en H1, H2 y H4**.
- 12 mutaciones (6 web y 6 Rust) contra las pruebas existentes (§4).

### Solo leído (no ejecutado con prueba dedicada)
- Comportamiento de `partir_lineas` en `api/src/pdf.rs:218-265` con palabra larga tras otra palabra en la misma celda, y prueba de carga de PDF de 2 000 filas (tiempo, memoria y extracción de texto).
- Selección de otro archivo distinto con el mismo nombre en navegador real (`Campo.tsx:96-98` usa `<Input type="file">` sin limpiar `value`).

---

## 2. Hallazgos comprobados

### H1. Cambiar de `Hoja` en `ImportarExcel` no invalida la vista previa ni recalcula el mapeo
- **Gravedad:** `bloquea`
- **Archivo y línea:** `web/src/lib/ui/ImportarExcel.tsx:471-477`
- **Cómo se reproduce (ejecutado):**
  1. Subir un archivo con `Hoja1` y `Hoja2`, pulsar «Validar archivo» sobre `Hoja1` (`Vista previa` aparece con `lote_id`).
  2. Cambiar el selector «Hoja» a `Hoja2`.
  3. `setHoja(evento.currentTarget.value)` no llama `invalidarPrevia()` ni reasigna el mapeo: la vista previa de `Hoja1` sigue visible y «Confirmar importación» queda habilitado para confirmar el lote de `Hoja1`.
- **Arreglo sugerido:** en el `onChange` de «Hoja», llamar a `invalidarPrevia()` y actualizar el mapeo automático con los encabezados de la nueva hoja (si está en mapeo manual).

### H2. Respuestas tardías de `inspeccionarArchivo` o `crearVistaPrevia` reviven una vista previa anulada
- **Gravedad:** `bloquea`
- **Archivo y línea:** `web/src/lib/ui/ImportarExcel.tsx:176-197` y `243-247`
- **Cómo se reproduce (ejecutado):**
  1. Subir un archivo y pulsar «Validar archivo» para el Cliente 1 (`crearVistaPrevia` queda pendiente).
  2. Cambiar a Cliente 2 antes de que responda (`invalidarPrevia()` borra archivo, hojas y `previa`).
  3. Cuando resuelve la petición vieja de Cliente 1, `setPrevia(resultado)` vuelve a mostrar «Vista previa» con el lote del Cliente 1 bajo el Cliente 2 seleccionado.
- **Arreglo sugerido:** llevar un contador de secuencia (`secuenciaRef`) o `AbortController` tanto en `alElegirArchivo` como en `validar`, descartando respuestas si cambiaron cliente, archivo o opciones.

### H3. Confirmar importación en `ImportarExcel`: sin reintento idempotente, sin error visible en el diálogo y sin bloqueo ante doble clic
- **Gravedad:** `bloquea`
- **Archivo y línea:** `web/src/lib/ui/ImportarExcel.tsx:289-315` y `720-753`
- **Cómo se reproduce (leído y verificado en código):**
  1. `confirmar()` (`:289`) no comprueba `if (guardando) return;` y genera `nuevaClave()` en cada llamada (`:297`), sin guardar `pendiente` si falla con red/`5xx`.
  2. Si falla, `setFallo(error.message)` pinta el `Aviso` en el formulario detrás del `<Dialogo>`, no dentro del diálogo (`:720-753`), y cerrar el diálogo a medio envío (`setConfirmando(false)`) no aborta la petición ni evita que al terminar muestre «Importación aplicada».
- **Arreglo sugerido:** guardar la `Idempotency-Key` de confirmación en un `ref` mientras el resultado sea incierto, mostrar `{fallo}` y reintento dentro del `<Dialogo>`, impedir doble envío y bloquear el cierre o desacoplar la respuesta si se cerró.

### H4. `InformesPeriodo`: cambiar filtros o periodo tras consultar permite guardar/descargar datos desalineados
- **Gravedad:** `bloquea`
- **Archivo y línea:** `web/src/lib/ui/InformesPeriodo.tsx:148-150`, `210-258`, `313-317` y `373-414`
- **Cómo se reproduce (ejecutado):**
  1. Consultar `2026-12-01` a `2026-12-07` (se muestra `Total (5)` con `version_consulta = "ver-dic-1-7"`).
  2. Cambiar «Desde» a `2026-12-08` sin pulsar «Consultar» y pulsar «Guardar informe»: se envía `desde: "2026-12-08"` junto con `version_consulta: "ver-dic-1-7"`. Lo mismo ocurre con «Descargar PDF/CSV» (descarga el periodo nuevo mientras la pantalla sigue mostrando el anterior).
  3. Además, `seleccionarCategoria` (`:313-317`) cambia `categoria` en estado antes de llamar a `consultar()`, pero si `enVuelo.current` está activo (`:149`), `consultar` sale sin hacer petición, dejando el botón de filtro activo sobre filas de otro filtro.
- **Arreglo sugerido:** invalidar `informe` (o marcarlo como desactualizado bloqueando Guardar/Descargar) al cambiar `desde`, `hasta`, `clienteId` o `estadoFiltro`, y usar `secuencia` en lugar de `if (enVuelo.current) return` al cambiar de categoría/página.

### H5. `api/src/pdf.rs`: `partir_lineas` no parte una palabra más ancha que la columna si va después de otra palabra
- **Gravedad:** `medio`
- **Archivo y línea:** `api/src/pdf.rs:254-258`
- **Cómo se observa (leído):** cuando `actual` ya tiene texto y llega una `palabra` con `ancho_palabra > ancho_max_mm`, entra en el `else` (`:254`), emite `actual` y ejecuta `actual.push_str(palabra)` sin partir `palabra` carácter a carácter (esa lógica solo está en el bloque `if actual.is_empty()` de `:239-249`). Una celda con `"Ruta LLLLL..."` desbordaría el ancho de columna.
- **Arreglo sugerido:** extraer la lógica de partición de una palabra larga para aplicarla también cuando `actual` se vacía al saltar de línea.

### H6. Hallazgos de uso real (500 filas) y capturas frente a `docs/visual-direction.md`
- **Gravedad:** `medio`
- **Archivo y línea / capturas:** `importar-1440.png`, `importar-390.png`, `informes-1440.png`, `mis-informes-390.png`; `web/src/lib/ui/ImportarExcel.tsx:461-470`, `678-684` y `web/src/lib/ui/TablaDeInforme.tsx:30`
- **Qué se observa:**
  1. **Texto en inglés en el control de archivo (`importar-1440.png`, `importar-390.png`):** el `<input type="file">` nativo muestra `Choose File programacion.xlsx` en inglés (y al reelegir otro archivo con el mismo nombre no dispara `onChange` si no se limpia `value`).
  2. **Encabezado roto en mitad de palabra (`informes-1440.png`):** la columna «Económico» se parte en `Económic` / `o` por `wrap-anywhere` + `min-w-24`.
  3. **Periodo cortado en 390 px (`mis-informes-390.png`):** la columna `Periodo` queda partida y cortada en `2026-12-0` en el borde del desplazamiento horizontal y las acciones (`Ver copia`, `PDF`, `CSV`) quedan ocultas fuera de pantalla.
  4. **Ergonomía con 500 filas (`ImportarExcel.tsx:678-684`):** si hay 500 filas con errores, se renderizan los 500 `<li>` de golpe debajo de las 10 filas de correspondencias obligatorias; conviene paginar o limitar diagnósticos visibles en pantalla (ya existe «Descargar diagnósticos»).
- **Arreglo sugerido:** usar un disparador español («Elegir archivo XLSX») asociado al `<input type="file">` oculto limpiando `e.currentTarget.value = ""` al elegir; evitar `wrap-anywhere` en encabezados cortos de `TablaDeInforme`; en 390 px de «Mis informes», presentar cada informe guardado en tarjeta o apilar acciones; paginar diagnósticos en `ImportarExcel`.

---

## 3. Verificaciones sin hallazgos bloqueantes

- **Cálculo de informes y CSV (`api/src/domain/informes.rs` y `api/src/pdf.rs:56-104`):** `clasificar_tramo` no divide entre cero, excluye `en_curso` de `ConRetraso`, `cruza_periodo` y `salida_en_periodo` incluyen ambos extremos (`<=` / `>=`), y `neutralizar_formula` cubre `=`, `+`, `-`, `@`, variantes fullwidth, BOM, espacios y `\t`/`\r`/`\n` antes de entrecomillar con comillas duplicadas y CRLF.
- **Permisos en web (`ImportarExcel.tsx:328-337`, `InformesPeriodo.tsx:118-119,295-304,503`):** Importar bloquea cualquier rol distinto de `admin`; el cliente en `mis-informes` solo lista sus guardados y oculta guardar/consultar periodo.

---

## 4. Punto 10 — Mutaciones sobre la copia temporal (6 web + 6 Rust)

| # | Mutación | Resultado | Qué prueba falló / nota |
|---|---|---|---|
| W1 | `ImportarExcel.tsx`: quitar `invalidarPrevia()` al cambiar `modoFiltro` | **NO DETECTADA** | Pasan 21/21; ninguna prueba cambia el filtro de fecha tras validar |
| W2 | `ImportarExcel.tsx`: quitar `bloqueado` en el `disabled` de «Confirmar importación» | **NO DETECTADA** | Pasan 21/21; `r31_solo_lectura_bloquea_envíos` no verifica ese botón en vista previa |
| W3 | `ImportarExcel.tsx`: quitar `cancelarConfirmacionRef.current?.focus()` al abrir diálogo | **NO DETECTADA** | Pasan 21/21; no hay aserción de foco inicial en «Cancelar» en `ImportarExcel.test.tsx` |
| W4 | `InformesPeriodo.tsx`: quitar `if (secuencia.current !== miSecuencia) return;` | **NO DETECTADA** | Pasan 21/21; no hay prueba unitaria de respuestas desordenadas en `InformesPeriodo.test.tsx` |
| W5 | `InformesPeriodo.tsx`: quitar `categoria !== null` del `disabled` de «Guardar informe» | Detectada | `InformesPeriodo.test.tsx` (`r30_vistas_por_rol_y_guardar_desde_total`) |
| W6 | `TablaDeInforme.tsx`: quitar `scope="col"` de `TableHead` | Detectada | `TablaDeInforme.test.tsx` (`R37: encabezados con scope...`) |
| R1 | `informes.rs`: en `clasificar_tramo`, marcar `en_curso` tardío como `ConRetraso` | Detectada | `domain::informes::pruebas::r18_los_cinco_conteos_suman_el_total_y_el_tardio_en_curso_no_es_con_retraso` |
| R2 | `informes.rs`: en `cruza_periodo`, cambiar `<=`/`>=` por `<`/`>` (pierde extremos) | **NO DETECTADA** | Pasan 6/6; la prueba actual no comprueba el caso límite exacto `inicio == hasta` / `fin == desde` |
| R3 | `informes.rs`: en `salida_en_periodo`, aceptar `salida_patio = None` | Detectada | `domain::informes::pruebas::r17_r19_los_periodos_cruzan_y_acotan_por_salida` |
| R4 | `pdf.rs`: en `neutralizar_formula`, quitar detección de `\t`, `\r`, `\n` iniciales | Detectada | `pdf::pruebas::r27_csv_entrecomilla_crlf_y_neutraliza_formulas` |
| R5 | `pdf.rs`: en `entrecomillar`, no duplicar `"` internas | Detectada | `pdf::pruebas::r27_csv_entrecomilla_crlf_y_neutraliza_formulas` |
| R6 | `pdf.rs`: en `sanear`, dejar caracteres fuera de la fuente sin sustituir por `?` | **NO DETECTADA** | Pasan 2/2; no hay prueba unitaria con caracteres fuera de Inter 4.1 (p. ej. emoji o CJK) |

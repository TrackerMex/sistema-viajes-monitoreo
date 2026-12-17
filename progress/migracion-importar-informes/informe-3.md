# Informe — Web de importar, KPIs e informes (16, parte 3)

Encargo: `encargo-3.md` (R29–R39). Sin commit. La parte 1 (API) sigue en curso en este mismo
worktree por otra persona: al cerrar esta sesión aún no existe
`progress/migracion-importar-informes/contrato-listo.md`, así que las pantallas usan tipos
locales que copian el contrato del design §2/§7/§8 (ver «Lo que falta»).

## Qué se entregó

- **`Campo` con tipo `archivo`** (`web/src/lib/ui/Campo.tsx`): variante nueva junto a la
  `multilinea` de la 15 (que se reusa tal cual, sin duplicarla), con la misma etiqueta, ayuda,
  error asociado y foco de 44 px del resto de campos.
- **`ImportarExcel`** (`web/src/lib/ui/ImportarExcel.tsx`, solo admin): cliente, archivo XLSX
  (con su ayuda de límites), hoja detectada, correspondencias por destino (con asignación
  automática desde los encabezados y plantilla elegible o mapeo manual), filtro de fecha,
  «Validar archivo» (envío `submit` en `<form>`: Enter guarda), vista previa con totales y
  diagnósticos por fila y campo (filtro todos/errores/avisos y descarga CSV), diálogo de
  confirmación (foco inicial en «Cancelar»; cancelar conserva la vista previa) y aviso de
  éxito con conteos y enlace a Viajes. Cambiar cliente limpia archivo, plantilla y vista
  previa; cambiar cualquier opción invalida la confirmación. Con un envío incierto
  pendiente, los campos quedan bloqueados con «Reintentar» (misma clave) o «Seguir editando».
  Validación de opciones con Zod (`esquemaOpciones`); TanStack Form no se usó porque el flujo
  es por pasos con archivo y no campos de texto libre salvo el nombre de la plantilla.
- **`InformesPeriodo`** (`web/src/lib/ui/InformesPeriodo.tsx`): periodo y filtros visibles,
  indicadores como botones con conteo (equivalente textual de la gráfica, que también dibuja
  barras), filtro por categoría al pulsarlos y «Total» que lo quita; guardar y descargar exigen
  «Total» con aviso que lo dice; gráfica de cumplimiento y de tipos de incidencia; tabla
  paginada; guardados con ver, descargar PDF/CSV y retirar (con confirmación); detalle de la
  copia (histórico sin detalle → «Detalle histórico no disponible.»); proyección de cliente
  (solo guardados, sin autor ni identificadores). Guarda pendiente con contraseña de secuencia:
  una respuesta vieja no pisa la actual y el doble clic no duplica la petición.
- **`TablaDeInforme`** (`web/src/lib/ui/TablaDeInforme.tsx`): tabla propia sobre las primitivas
  de `shadcn/table`, con `scope="col"`, desplazamiento dentro de su contenedor y texto partido
  sin truncar (probada con una palabra de 400 caracteres).
- **Rutas delgadas** (solo exportan `Route`): `web/src/routes/_monitoreo/importar.tsx`,
  `web/src/routes/_monitoreo/kpis.tsx`, `web/src/routes/_monitoreo/informes.tsx` y
  `web/src/routes/_cliente/mis-informes.tsx`, pasando sesión, fase (`useFase`) y clientes.
- **Navegación** (`web/src/lib/navegacion.ts`): «KPIs» e «Informes» para monitoreo, «Importar»
  solo en el grupo de admin y «Mis informes» en el portal de ambos roles cliente.
- **Cliente API local** (`web/src/lib/api/importaciones.ts`): tipos copiados del design §2/§7/§8
  y funciones para las rutas de importación e informes sobre una interfaz estructural
  mínima; las rutas le pasan el `ClienteApi` con sesión con un cast acotado y comentado a esa
  interfaz, a sustituir por el cliente tipado generado cuando la parte 1 publique el contrato.

## R-ids y sus pruebas (`archivo::nombre`)

| R-id | Prueba |
|---|---|
| R29 | `web/src/lib/ui/ImportarExcel.test.tsx::r29_flujo_importar_y_cancelar_confirmación` |
| R30 | `web/src/lib/ui/InformesPeriodo.test.tsx::r30_vistas_por_rol_y_guardar_desde_total` y `::r30_vistas_por_rol_y_guardar_desde_total: el cliente solo ve sus guardados, sin guardar ni identificadores` |
| R31 | `web/src/lib/ui/ImportarExcel.test.tsx::r31_solo_lectura_bloquea_envíos` |
| R32 | `web/src/lib/ui/ImportarExcel.test.tsx::r32_vacíos_con_siguiente_paso` y `::r32_vacíos_con_siguiente_paso: solo duplicados ofrece ver viajes` |
| R33 | `web/src/lib/ui/InformesPeriodo.test.tsx::r33_carga_reserva_espacio_y_no_repite_envíos` |
| R34 | `web/src/lib/ui/ImportarExcel.test.tsx::r34_errores_junto_al_campo_y_reintento` y `::r34_errores_junto_al_campo_y_reintento: red caída deja reintentar con bloqueos y seguir editando` |
| R35 | `web/src/lib/ui/ImportarExcel.test.tsx::r35_éxito_anuncia_conteos_y_refresca` |
| R36 | `web/src/lib/ui/InformesPeriodo.test.tsx::r36_sin_permiso_y_pérdida_de_asignación` y `::r36_sin_permiso_y_pérdida_de_asignación: un 403 al reconsultar borra los resultados` |
| R37 | `web/src/lib/ui/InformesPeriodo.test.tsx::r37_textos_largos_y_móvil`; `web/src/lib/ui/TablaDeInforme.test.tsx::R37: encabezados con scope, celdas partidas y contenedor con desplazamiento propio` |
| R38 | `web/src/lib/ui/InformesPeriodo.test.tsx::r38_antigüedad_del_gps` |
| R39 | `web/e2e/importar-informes.spec.ts::R29/R39: importar valida, confirma y pasa axe con controles de 44 × 44`, `::R30/R39: informes consulta el periodo, filtra por indicador y guarda solo desde Total` y `::R39: con movimiento reducido no hay transiciones en importar e informes` (1440, 1024, 768 y 390 px; foco visible de 2 px en acento medido en la spec del enlace público análoga y aquí vía axe + objetivos; capturas en `importar-1440.png` e `importar-390.png` de esta carpeta) |
| R6 (web) | `web/src/lib/ui/ImportarExcel.test.tsx::r6_errores_de_contrato_junto_al_campo` |
| R28/R30/R35/R38 (web) | `web/src/lib/ui/InformesPeriodo.test.tsx::r38_textos_de_la_spec` |

## Resultados reales

- `pnpm --dir web exec vitest run src/lib/ui/TablaDeInforme.test.tsx
  src/lib/ui/ImportarExcel.test.tsx src/lib/ui/InformesPeriodo.test.tsx` → **18 passed**
  (tras las correcciones de tipos y de las trampas de las revisiones de la 12/14/24).
- `pnpm --dir web exec vitest run src/salida-del-build.test.ts src/lib/ui/Campo.test.tsx` →
  **25 passed** (el presupuesto del paquete principal sigue en verde con las rutas nuevas).
- `pnpm --dir web typecheck` → limpio. `pnpm --dir web lint` → limpio (tras cambiar el
  `role="group"` de los indicadores por un `fieldset` semántico).
- `E2E_PUERTO=4186 pnpm --dir web test:e2e e2e/importar-informes.spec.ts` → **16 passed** en
  los cuatro anchos (1440, 1024, 768, 390), con `page.route` propio sin tocar
  `api-sintetica.ts`. En la primera corrida, el árbol de rutas aún no incluía las rutas nuevas
  (lo regeneró el propio servidor de la segunda); el enlace «Ir al contenido» (1 px, solo
  visible al enfocar) se excluyó de la medición de 44 × 44 como hacen las demás specs.
- `bash scripts/format` sobre todo lo tocado → aplicado. `web/src/routeTree.gen.ts` quedó
  regenerado por la construcción de las pruebas (archivo generado esperado).

## Dudas y lo que falta

- **Contrato de la parte 1:** sin `contrato-listo.md` al cerrar. Queda el cambio mecánico en
  `web/src/lib/api/importaciones.ts`: sustituir los tipos locales por los generados de
  `tipos.ts`, quitar la interfaz estructural y el cast de las cuatro rutas, y ajustar cualquier
  nombre de campo que la parte 1 fije distinto (en especial la forma de `detalle`/`filas` de
  la respuesta de periodo y los campos de totales de un guardado, que hoy se leen con
  respaldo entre nombres alternativos del design).
- **TanStack Form:** no se usó; el formulario de importación se maneja con estado propio y
  validación Zod al validar, porque el flujo es por pasos con archivo reenviado en cada paso.
  Si el reviewer prefiere el patrón de la 15 (TanStack Form en todo), es un refactor acotado a
  `ImportarExcel`.
- La descarga de PDF/CSV de la consulta actual pide `formato=pdf|csv` a `GET /viajes` con la
  misma vista; si la parte 2 lo fija en otra ruta, solo cambia `descargarPeriodo`.
- Sin commit, como manda el encargo. Los archivos de la parte 1 en curso (`api/src/domain/*`
  y demás) no se tocaron.

# Encargo: web del motor (18, parte 3)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Sin commit. Informe: `informe-3.md`, con la tabla R-id → prueba y capturas a 1440 y 390 px de tus estados.

Empiezas con tipos locales que copian las formas de R9–R11 de la spec contra API simulada (Vitest); cuando la parte 1 publique `contrato-listo.md`, cambias a los tipos generados. Tu base ya trae la 12, la 14, la 19 y la 23 fusionadas (orden de `progress/orden-api.md`); si falta alguna pieza de abajo, dilo en tu informe en vez de copiarla.

## Piezas que se reusan (ruta y rama)

- `Dialogo` (`main:web/src/lib/ui/Dialogo.tsx`, de la 7), `Toast`/`Confirmaciones` (`main:web/src/lib/ui/Toast.tsx`, de la 13), `Casilla` (`main:web/src/lib/ui/Casilla.tsx`), `ChipEstado`, `Boton`, `Campo`, `Aviso`, `Tarjeta`, `Esqueleto` y `Vacio` (de la 6 y la 7, en `main:web/src/lib/ui/`).
- `Interruptor` es de la 19: solo lo reusa la parte 4 (admin); en esta parte no lo necesitas. Si tu base no lo trae, no lo crees aquí.
- El panel provisional a reemplazar es `PanelOperativo` («Resumen de hoy») en `main:web/src/routes/_monitoreo/inicio.tsx`, que hoy muestra en convivencia el aviso «Las acciones propuestas llegan con el motor de reglas.» (`main:web/src/lib/ui/PanelOperativo.tsx:37`): ese texto es el que el panel mantiene con `useFase()` en solo lectura. La tabla de viajes de la 8 es `web/src/lib/ui/Tabla.tsx` (solo viajes: no la fuerces para acciones).
- `estadoViaje`/`estadoTramo` viven en `main:web/src/lib/dominio/estados.ts` (firma actual: viaje, tramo, ahora, último reporte, umbral): agregas el parámetro **opcional** `alertasActivas` sin romper a las pantallas 7–9.
- `FilaKpis` (`main:web/src/lib/ui/FilaKpis.tsx`) tiene el arreglo `indicadores` (línea 7): ahí se agrega «En riesgo», que navega a `/despacho?en_riesgo=true` y muestra el `total` de ese mismo filtro con `limite=1`; no amplíes `KpisDeHoy`.
- Hooks de datos: sigue el patrón de `web/src/lib/api/viajes.ts` (cliente tipado + `useQuery`); tus hooks de acciones/resumen van en `web/src/lib/api/reglas.ts`.

## Trampas del código

- «En riesgo» no sale de `con_retraso`: es alerta activa **sin** retraso (R16) y con retraso manda «Con retraso». Mis viajes (cliente) no muestra el indicador: no toques rutas de `_cliente`.
- El diálogo de propuesta no habla de rutas, carretera, kilómetros ni ventanas de entrega (product §9): comparativa y filas clave por `tipo`, nada más. El borrador de `avisar_cliente` tampoco promete ETA.
- Editar valida por `tipo` junto al campo (mensaje 1–2000 solo con datos de ese viaje, GEO destino válido y distinto del actual, severidad válida) y `Casilla` «incluir el detalle» para `avisar_cliente`; al aprobar, el `Idempotency-Key` es una por intento confirmado (reintentar tras error de red reusa la misma clave si el cuerpo no cambió).
- Aprobar/descartar conservan lo capturado ante error y no pierden el foco (R24): el error va junto a donde ocurrió, con «Reintentar» cuando aplica.
- Captura de referencia: `docs/referencia/capturas/03-propuesta-motor-reglas.webp` (diálogo), panel en `01-inicio.webp`, acciones en `02-despacho.webp`. Si chocan con `docs/visual-direction.md`, manda este último.

## Requisitos y su prueba

Escribe primero la prueba roja de cada requisito en Vitest (junto a cada componente); estos son los casos que la demuestran y cómo se nota si el requisito se rompe:

- **R8 (web)** — Mientras `useFase()` reporta solo lectura (convivencia), el panel muestra el aviso informativo «Las acciones propuestas llegan con el motor de reglas.» (el mismo texto que hoy trae `PanelOperativo`), no el `Vacio` de sin pendientes; con la capacidad encendida rige R20. Prueba: `PanelReglas.test.tsx` con `solo_lectura = true` muestra el aviso y sin él no. Si se rompe: el aviso desaparece en convivencia y la suite web sigue en verde.
- **R20** — Con pendientes, el panel (`Tarjeta` acento) muestra titular («Riesgo de entrega» o el de la propuesta), «Por aprobar · N», filas que abren el diálogo y «Revisar propuestas» hacia Despacho, en Inicio, Despacho y el detalle donde lo monta cada pantalla; reemplaza al «Resumen de hoy» provisional sin dejarlo montado a la vez. Sin pendientes muestra el `Vacio` «No hay acciones propuestas.». Si se rompe: conviven los dos paneles o el conteo no coincide con la lista.
- **R21** — El diálogo abre con miga `MOTOR DE REGLAS · <folio>`, título, explicación, datos según `tipo`, el aviso «La decisión quedará guardada en la bitácora.» y «Descartar» (destructivo), «Ver viaje» (borde) y «Aprobar» (negro), más «Editar» (enlace) con los campos del `tipo`; `Esc` cierra y devuelve el foco al disparador; al decidir, `Toast` «Propuesta aprobada · registrada en la bitácora.» (o «descartada»). Si se rompe: aprobar no muestra el Toast, `Esc` no devuelve el foco o editar no valida junto al campo.
- **R16 (web)** — Con `alertasActivas > 0` y sin retraso, el chip de las pantallas 7–9 dice «En riesgo» (tono `riesgo`, `TriangleAlert`); con retraso ya producido sigue diciendo «Con retraso»; el KPI «En riesgo» de Inicio navega a `/despacho?en_riesgo=true` con el mismo total que la lista, y el filtro `en_riesgo` de la cola de Despacho funciona por la URL. Si se rompe: un viaje con retraso se pinta en riesgo o el número del KPI no coincide con la lista.
- **R24 (tu parte)** — Cargando con `Esqueleto` sin saltos; si falla una consulta o un guardado, qué pasó junto a donde ocurrió con «Reintentar», conservando lo capturado en el diálogo y sin perder el foco. Si se rompe: el diálogo se cierra perdiendo el mensaje editado o el error solo va en un Toast.

## No tocar

- `web/src/lib/tiempo-real/` y la campana de la 12 (parte 4), la ruta de admin (parte 4), la API y el contrato, `web/e2e/api-sintetica.ts` compartido (tus respuestas van en tus pruebas y en el e2e de la parte 4).
- Las rutas de `_cliente` y el componente `Tabla` de la 8.

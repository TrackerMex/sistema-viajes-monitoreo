# Encargo: web de importar, KPIs e informes (16, parte 3)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Sin commit. Playwright: `E2E_PUERTO=4186`. Capturas de referencia: no hay captura propia en `docs/referencia/` para estas pantallas; manda `docs/visual-direction.md` y `docs/DISENO.md`.

## Qué entregas

- R29 a R39: pantalla Importar (admin), KPIs e Informes (monitoreo) y Mis informes (cliente), con todos los estados de visual-direction §6.
- Puedes avanzar desde ya con un tipo local que copie el contrato de design §2 y respuestas simuladas en tu propia spec e2e; cuando exista `contrato-listo.md` de la parte 1, cambias el tipo local por los generados y regeneras `tipos.ts` sin editar el contrato a mano.
- Agregas el soporte de archivo a `Campo.tsx` (etiqueta y ayuda). Si la variante multilínea de la 15 ya está en tu base al empezar, la reusás tal cual y no la duplicás.

## Piezas que reusás (ruta y rama verificadas)

- Componentes base en `main`: `MarcoApp`, `EncabezadoPagina`, `Boton`, `EnlaceBoton`, `Campo`, `ChipEstado`, `Tarjeta`, `Aviso`, `Avatar`, `Esqueleto`, `Vacio`, `Filtros`, `Segmentado`, `Dialogo`, `Casilla`, `Toast` — todos en `web/src/lib/ui/` de este árbol; no importes shadcn directo desde una pantalla. La `Tabla` de la 8 es la de viajes (`web/src/lib/ui/Tabla.tsx:11-15`, `PropsDeTabla { viajes }`): no la reusás. Tus tablas (correspondencias, vista previa, informes) se construyen con las primitivas de `shadcn/table` que ya viven en `web/src/lib/ui/shadcn/table.tsx`, envueltas en un componente propio de esta feature en `web/src/lib/ui/` (`TablaDeInforme.tsx`, con su prueba).
- `useFase()` y `GET /api/v2/fase` de la 11: `web/src/lib/api/fase.ts` en `main`.
- La variante multilínea de `Campo` y TanStack Form + Zod: están en la rama 15 (`feat/migracion-portal-cliente:web/src/lib/ui/Campo.tsx` y su `web/package.json` con `@tanstack/react-form` 1.33.6 y `zod` 4.6.7, verificado), pero **no** en `main`. Tu base ya trae la 15 fusionada, así que `@tanstack/react-form` y `zod` ya vienen (verificado en `portal-15:web/package.json`): no agregas dependencias y `@tanstack/react-table` no se usa en esta feature, siempre con pnpm.

## Pruebas por R-id (nombre y cómo falla si se rompe)

- **R29** `ImportarExcel.test.tsx::r29_flujo_importar_y_cancelar_confirmación`: el diálogo identifica cliente, hoja, tramos nuevos y omitidos; cancelar conserva la vista previa sin aplicar; cambiar archivo u opción invalida la confirmación. Si se rompe, el test confirma un lote con opciones ya cambiadas.
- **R30** `InformesPeriodo.test.tsx::r30_vistas_por_rol_y_guardar_desde_total`: cada rol ve solo sus vistas/acciones; guardar y descargar exigen volver a «Total» (sin categoría seleccionada); el cliente no ve identificadores internos. Si se rompe, el monitorista ve los históricos de otro o el cliente ve el botón de guardar.
- **R31** `ImportarExcel.test.tsx::r31_solo_lectura_bloquea_envíos`: con fase desconocida o en solo lectura, los envíos quedan deshabilitados con el aviso común; ante un 503 `solo_lectura` se actualiza el estado sin reintentar solo.
- **R32** `ImportarExcel.test.tsx::r32_vacíos_con_siguiente_paso`: cada vacío muestra su texto y su acción («Selecciona un archivo de Excel.», «No hay plantillas…», duplicados → «No hay tramos nuevos por importar.» con «Ver viajes»).
- **R33** `InformesPeriodo.test.tsx::r33_carga_reserva_espacio_y_no_repite_envíos`: durante una descarga o envío en vuelo, el segundo clic no duplica la petición y el foco no se pierde; una respuesta de la selección anterior no se muestra como si fuera la actual.
- **R34** `ImportarExcel.test.tsx::r34_errores_junto_al_campo_y_reintento`: error de fila «La cita de carga debe ser posterior a la salida de patio» junto a su campo, con «Reintentar» en fallas recuperables. Con un reintento en espera, los campos quedan bloqueados hasta «Reintentar» (misma clave) o «Seguir editando» (descarta y recarga antes de desbloquear), como en la 14/15.
- **R35** `ImportarExcel.test.tsx::r35_éxito_anuncia_conteos_y_refresca`: el toast trae los conteos reales de la importación y el enlace a Viajes filtrado; si falla el refresco posterior, se puede repetir la consulta sin repetir la escritura.
- **R36** `InformesPeriodo.test.tsx::r36_sin_permiso_y_pérdida_de_asignación`: sin permiso se ocultan los controles y se ofrece la salida por rol; al perder la sesión o la asignación se borran resultados y caché de la pantalla.
- **R37** `InformesPeriodo.test.tsx::r37_textos_largos_y_móvil`: títulos y rutas largos se parten sin truncar; a 390 px la tabla se desplaza en su contenedor y la barra inferior no tapa acciones (sin desbordamiento horizontal de página).
- **R38** `InformesPeriodo.test.tsx::r38_antigüedad_del_gps`: «Sin validación GPS» o la antigüedad respecto de la hora de cálculo, nunca como posición en vivo.
- **R39** `e2e/importar-informes.spec.ts` a 1440, 1024, 768 y 390 px: contraste AA con axe (sin desactivar reglas), foco visible de 2 px en `acento`, objetivos de 44 × 44, retorno de foco al cerrar diálogos y movimiento reducido. Capturas a 1440 y 390 como artefacto.
- **R6 (parte web)** `ImportarExcel.test.tsx::r6_errores_de_contrato_junto_al_campo`: cada error 400/409 de la API se muestra junto a su campo o sección, sin perder lo capturado; el botón de envío es `type="submit"` dentro de un `<form>` (Enter guarda) y «Cancelar» siempre funciona, también con la red caída.

- **R28/R30/R35/R38 (web)** `InformesPeriodo.test.tsx::r38_textos_de_la_spec`: un título con marcado se muestra como texto (sin nodos inyectados); las gráficas de KPIs exhiben el equivalente textual con los mismos valores sin depender del color; guardar un informe anuncia «Informe guardado en Informes.» con acceso a la copia; el estado «Sin fecha de validación» se muestra cuando no hay fecha, distinto de «Sin validación GPS». Si se rompe una frase, su subcaso es el que cae.

## Trampas del código que ya explotaron

- Con un envío incierto en espera, editar el campo y pulsar «Reintentar» perdería la edición (hallazgo 4 de la revisión web de la 15): bloqueá los campos mientras haya reintento pendiente y ofrecé las dos salidas.
- `Campo` en `main` no trae multilínea ni archivo: reusar la variante de la 15 solo si ya está en tu base; el soporte de archivo lo agregás vos a `Campo.tsx`, sin crear otro campo paralelo.
- La fase se lee solo de `GET /api/v2/fase` con `useFase()`; ante fallo se asume solo lectura y no se inventa otra consulta de fase.
- La prueba de texto largo incluye una sola palabra sin espacios (título o ruta de ~400 caracteres) y falla si se quitan los `wrap-*` (lección B4 de la revisión de la 24).
- Espera a que la respuesta se procese antes de afirmar que el diálogo conserva lo capturado al fallar; mutar «cerrar al fallar» debe poner la prueba en rojo (lecciones B8 de la 12 y O2 de la 14).
- Corre `src/salida-del-build.test.ts` en tu entrega: el paquete principal tiene presupuesto de 500 000 bytes y no caben exports extra en los archivos de ruta.
- `api-sintetica.ts` lo edita otra feature: instalá tus respuestas con `page.route` en tu propia spec.

## Qué no tocar

- `web/e2e/api-sintetica.ts`, los `mod.rs`/contrato de la API y `docs/` (es de la parte 4).
- No crees un segundo sistema de campos ni vistas de cliente para monitoreo histórico: el cliente solo consulta copias nativas suyas.

Informe: `informe-3.md`, con capturas a 1440 y 390 px y la tabla R-id → prueba.

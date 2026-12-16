# Implementación de pantalla-inicio

16 de diciembre de 2026 · rama `feat/pantalla-inicio` · web de monitoreo.

## Archivos creados

- `web/src/lib/dominio/viajes.ts` y `estados.ts` resuelven tramo en curso, ruta, tiempos, diferencias y estados para las pantallas 7 a 10.
- `web/src/lib/ui/` reúne FilaKpis, TarjetaViajeDestacado, LineaAvance, PanelOperativo, CronogramaOperadores y BuscadorViajes. Dialogo, Vacio y Esqueleto adaptan las primitivas del registro oficial en `shadcn/`. ErrorDeConsulta permite recuperar un bloque.
- `web/public/tracto.webp` es la ilustración aprobada del prototipo, copiada sin cambios. Su botón abre la ficha de la unidad con los datos del viaje.
- `web/src/lib/dominio/viajes.test.ts` y `web/src/lib/ui/inicio.test.tsx` prueban las reglas y la pantalla. `web/playwright.config.ts` y `web/e2e/` prueban el navegador, con respuestas de API y sesión sintéticas.

## Archivos modificados

- `web/src/routes/_monitoreo/inicio.tsx` sustituye la página de paso, aprovecha la sesión del layout y separa tres consultas de TanStack Query. `web/src/lib/auth/guardas.tsx` muestra «Sin permiso» antes de montar la pantalla de otro grupo. Las pruebas de sesión esperan el saludo del usuario.
- `web/src/lib/dominio/fechas.ts` concentra fecha, hora, saludo y antigüedad en CDMX. `web/src/styles/tokens.css`, `web/src/lib/ui/nombres-de-tokens.ts` y [dirección visual](../docs/visual-direction.md) registran el velo modal.
- [Seguridad](../docs/security.md) documenta la búsqueda y el filtro de clientes. [Stack](../docs/stack.md), `web/package.json` y `pnpm-lock.yaml` fijan Playwright y axe. Sin cambios de API, migraciones ni variables de entorno de la aplicación.

## Requisitos cubiertos

La [trazabilidad](../specs/pantalla-inicio/traceability.md) enlaza las pruebas por nombre y el commit de cada uno de los 21 requisitos.

- R1, R2, R7, R8 y R17 en `b7593c9`. Las dos clases de cliente vuelven a Mis viajes sin consultar datos de Inicio. La selección del tramo y la diferencia entre tiempos consideran el orden, la medianoche y los viajes de varios días.
- R2 a R17 y R21 en `dff9fbf`. La página usa el cliente tipado con el token de sesión. Se prueban los cinco filtros, el destacado y su alternativa, la búsqueda, los estados de carga y error, el reintento local y la sesión.
- R3, R5, R6, R12 y R19 en `7ddf692`. Se rechazan filtros repetidos, fuera de rango o con más de 100 IDs, y búsquedas vacías, demasiado largas o con caracteres de control. Si solo hay completados el cronograma se conserva y el destacado dice «No hay viajes activos para destacar.».
- R18 a R20 en `ec4d804`, `480e0c3` y `4dfe7a8`. Playwright verifica estructura, geometría, controles, teclado y contraste en Chromium.

## Decisiones de diseño

Comparé el resultado con [Inicio de escritorio](../docs/referencia/capturas/01-inicio.webp) e [Inicio móvil](../docs/referencia/capturas/16-movil-inicio.webp). El [diseño aprobado](../specs/pantalla-inicio/design.md) explica las diferencias.

- H1 y H2. Hay cinco indicadores. El riesgo depende del motor y las comparativas requieren histórico.
- H3 y H6. La tarjeta muestra la Cita y diferencias de hitos ya registrados. No calcula ETA, velocidad, distancia restante ni detenciones. En el PHP de origen, `legacy/bitacora/src/api/viajes.php` registra `gps_timestamp` al validar manualmente. Ese dato se presenta como validación. El estado de la señal requiere un reporte del proveedor. Se probó el límite de 30 minutos de N40 un segundo antes, en el límite y un segundo después.
- H4 y H5. El resumen lleva conteos y una acción para abrir Despacho. Las causas y propuestas corresponden al motor. El cronograma ocupa todo el ancho hasta que se integre el mapa.
- El cliente captura lo programado. Monitoreo no recibe controles de alta de viajes ni un cambio de rol. La campana, las rutas destino de Despacho y el detalle de viaje corresponden a sus propias entregas.

## Verificación de la entrega

- `pnpm --dir web build` y `pnpm --dir web test` pasaron con 219 pruebas en 39 archivos en la primera entrega. Tras la revisión, las 24 pruebas de Inicio pasaron, incluidas siete nuevas de entradas y vacío parcial. También pasaron `pnpm --dir web typecheck`, `pnpm --dir web lint` y `scripts/format --check`.
- El coordinador ejecutó `./init.sh` sobre la entrega integrada en `4847134`. Pasaron la compilación, 327 pruebas Rust y 226 pruebas web, el lint, el formato, los tipos y la auditoría. Quedaron fuera la prueba con Clerk real y cuatro de regrabación del PHP que requieren su entorno separado.
- Las 28 pruebas de Playwright pasaron en Chromium a 390, 768, 1024 y 1440 px. El último pase incluye el buscador, los objetivos táctiles, la navegación por teclado, el desborde y axe. La [revisión independiente](review_pantalla-inicio.md) repitió la verificación del proyecto.

## Evidencia visual

En Chrome probé las cuatro anchuras, teclado, foco al cerrar la búsqueda y textos extensos. El documento mantuvo el ancho del viewport y los objetivos de Inicio midieron al menos 44 × 44 px. El estado se separó de la barra del cronograma para que los viajes al final del eje mantengan un texto legible en móvil.

| Ancho | Marco e indicadores | Destacado, resumen y cronograma |
|---|---|---|
| 1440 | Riel de 80 px, cinco en fila | 857 y 419 px en paralelo, cronograma de 1296 px |
| 1024 | Riel, cinco en fila | 591 y 285 px en paralelo, cronograma de 896 px |
| 768 | Riel, 3 + 2 | Tarjetas apiladas de 640 px |
| 390 | Barra inferior de 64 px, 3 + 2 | Tarjetas apiladas de 358 px, con margen tras la última barra |

Capturas reproducidas con Chromium y datos sintéticos. La barra móvil es fija. En la captura de página completa aparece a la altura del primer viewport. Al desplazar hasta el final, el último viaje queda arriba de la barra.

| Estado | Escritorio | Celular |
|---|---|---|
| Inicio con retraso y validación manual | [1440 px](pantalla-inicio/inicio-1440.webp) | [390 px](pantalla-inicio/inicio-390.webp) |
| Texto largo y ausencia de validación | [1440 px](pantalla-inicio/largo-1440.webp) | [390 px](pantalla-inicio/largo-390.webp) |
| Resultados de búsqueda | [1440 px](pantalla-inicio/buscar-1440.webp) | [390 px](pantalla-inicio/buscar-390.webp) |
| Búsqueda sin coincidencias | [1440 px](pantalla-inicio/sin-resultados-1440.webp) | [390 px](pantalla-inicio/sin-resultados-390.webp) |
| Ficha de la unidad | [1440 px](pantalla-inicio/unidad-1440.webp) | [390 px](pantalla-inicio/unidad-390.webp) |
| Carga de los cuatro bloques | [1440 px](pantalla-inicio/espera-1440.webp) | [390 px](pantalla-inicio/espera-390.webp) |
| Sin viajes del día | [1440 px](pantalla-inicio/vacio-1440.webp) | [390 px](pantalla-inicio/vacio-390.webp) |
| Solo completados | [1440 px](pantalla-inicio/terminados-1440.webp) | [390 px](pantalla-inicio/terminados-390.webp) |
| Error de consulta y reintento | [1440 px](pantalla-inicio/error-1440.webp) | [390 px](pantalla-inicio/error-390.webp) |
| Permiso denegado en un bloque | [1440 px](pantalla-inicio/permiso-1440.webp) | [390 px](pantalla-inicio/permiso-390.webp) |
| Cliente fuera de su sección | [1440 px](pantalla-inicio/cliente-1440.webp) | [390 px](pantalla-inicio/cliente-390.webp) |
| Sesión vencida con Clerk simulado | [1440 px](pantalla-inicio/sesion-1440.webp) | [390 px](pantalla-inicio/sesion-390.webp) |

## Notas para el reviewer

- [Fin del cronograma en celular](pantalla-inicio/pie-390.png). La distancia entre la tarjeta y la barra es de 20 px al final del desplazamiento.
- Los datos de las capturas son de prueba. Las consultas usan las rutas de lectura de la aplicación y ningún secreto o dato de producción.
- La ruta de Despacho debe conservar `clientes`, `desde`, `hasta` y el filtro del indicador. Dos incidencias pueden corresponder a un solo viaje. El detalle usa `/viajes/<id>`.

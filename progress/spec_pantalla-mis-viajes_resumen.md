# Resumen de spec — `pantalla-mis-viajes`

- **Requisitos escritos:** 17 (`R1`–`R17`) en `specs/pantalla-mis-viajes/requirements.md` (`status: draft`, casilla de aprobación humana sin marcar).

## Dependencias con otras features

- **Ya implementadas / en curso (requeridas para implementar):**
  - `migracion-auth-roles` (`done`): guarda de grupo `cliente`, `MarcoDeUsuario` y sesión (`GET /api/v2/auth/yo`).
  - `migracion-lectura-viajes` (`in_progress`): `GET /api/v2/viajes` (con `tramos`, filtros `desde`, `hasta`, `q`, `pagina`, `limite`), aislamiento por cliente/RLS y cliente tipado `web/src/lib/api/cliente.ts`.
  - `sistema-de-diseno` (`in_progress`): tokens de `tokens.css`, `MarcoApp`, `EncabezadoPagina`, `Boton`, `Campo`, `ChipEstado`, `Tarjeta`, `Aviso`, `Avatar`.
- **Features posteriores que completan acciones/bloques del prototipo (fuera de alcance aquí):**
  - `migracion-portal-cliente` (15): botón y destino «Planificar viaje».
  - `enlace-publico-seguimiento` (19): botón «Compartir con mi equipo» / «Compartir seguimiento».
  - `mapa-en-vivo` (20): mapa del trayecto con posiciones GPS y cálculo de ETA.
  - `mensajes-viaje` (23): botón «Escribir a monitoreo» y campana de avisos.
  - `motor-reglas` (18): estado «En riesgo».

## Huecos de API detectados (documentados en `design.md`)

1. **ETA (`eta`) y porcentaje de avance (`pct`):** no existen en `GET /api/v2/viajes`. Se dejan para `mapa-en-vivo` (20); aquí se muestra la cita programada («Cita HH:MM») y la línea de avance por hitos.
2. **Coordenadas y geometría de ruta:** no existen en `GET /api/v2/viajes`. El mapa del trayecto se pospone a `mapa-en-vivo` (20).
3. **Bandera «En riesgo» (`en_riesgo`):** pertenece a `motor-reglas` (18).
4. **Carretera y distancia del tramo:** excluidos por decisión del humano del 2026-12-15 (`docs/product.md` §9).

## Preguntas para el humano (con recomendación)

1. **Textos de estado que ve el cliente (`R10`):** ¿Confirmas usar los mismos textos de `docs/visual-direction.md` §6 («Programado», «En patio», «En tiempo», «Sin GPS», «Con retraso», «Completado», «Cancelado») o prefieres textos distintos para el portal del cliente? **Recomendación:** usar los mismos textos de `visual-direction.md` §6 para mantener un solo vocabulario entre monitoreo y cliente.
2. **Incidencias en «Mis viajes» (`R11`):** `GET /api/v2/viajes` ya entrega `incidencias` por tramo para roles cliente. ¿El cliente debe verlas en solo lectura (tipo, severidad y fecha) o prefieres ocultarlas en esta pantalla? **Recomendación:** mostrarlas en solo lectura (sin notas internas).
3. **Miga del encabezado con múltiples clientes (`R3`):** cuando un usuario tiene más de un cliente asignado en `usuario_clientes`, ¿qué texto va en la miga sobre «Mis viajes»? **Recomendación:** el nombre del cliente si tiene uno solo, y «PORTAL DEL CLIENTE» si tiene dos o más.

## Revisión 1

- **Reutilización según `progress/pantallas-componentes.md` (7 → 8 → 9 → 10):** se agregaron como dependencias explícitas los componentes y utilidades de `pantalla-inicio` (7: `estados.ts`, `viajes.ts`, `fechas.ts`, `Esqueleto`, `Vacio`, `LineaAvance`, Playwright + axe), `pantalla-despacho` (8: `Filtros`, `Tabla`, lista paginada, `ColaViajes`) y `pantalla-detalle-viaje` (9: `Segmentado`, «Programado vs. real»), quitándolos de «Archivos afectados» y eliminando los componentes de shadcn que ya crean esas features.
- **Detalle dentro de `/mis-viajes`:** se explicitó que el cliente no tiene ruta de detalle aparte; la selección usa `?viaje=<id>` dentro de `/mis-viajes` con el compuesto de 9.
- **Ajuste de `R2` y `R17`:** `R2` permite `?viaje=<id>` en la URL sin mostrar el `id` como texto visible; `R17` precisa que la comparación con las capturas es estructural (regiones, axe AA, sin desbordamiento horizontal, objetivos 44 × 44 y capturas como artefacto C11), no de píxeles.

## Revisión 2

- **Espacio reservado para «Compartir seguimiento» (`R8`, `design.md`):** se reservó el lugar en la tarjeta de resumen del viaje para que `enlace-publico-seguimiento` (19) coloque el botón, igual que en `pantalla-detalle-viaje` (9).
- **Estados GPS y umbral de «Sin GPS» (`R10`):** «Sin GPS» y «En patio» se consumen directamente desde `estados.ts` (`pantalla-inicio`, 7) usando el parámetro de umbral que fija `mapa-en-vivo` (20), sin definir un umbral propio.
- **Tramo activo (`Términos`):** se referenció la definición única de `web/src/lib/dominio/viajes.ts` (`progress/pantallas-componentes.md`).

## Decisiones (2026-12-16)

- **N3, N4 (`docs/product.md` §6) y Técnica (`R3`, `R10`, `R11`):** se cerraron las 3 preguntas: mismos textos de estado que monitoreo, incidencias en solo lectura (tipo, severidad, fecha y estado, sin notas internas), y miga con el nombre del cliente o «PORTAL DEL CLIENTE» si tiene varios. Se eliminaron las marcas `(pregunta N)`.

# Implementación del motor de reglas (18): notas para quien integra

## Cambios a pruebas aprobadas (con su motivo)

- **`migracion-notificaciones` R16 (sondeo → SSE).** La campana de
  planificaciones ya no sondea cada 30 s: la refresca el flujo SSE
  (`useEventos`) y la recarga al (re)conectar o al volver el foco. Sus
  pruebas del gancho (`notificaciones.test.tsx`) ahora disparan el refresco
  con el evento `focus` (el mecanismo que queda) y la prueba del intervalo
  pasó a afirmar que **no** hay sondeo. La sección de mensajes de la 23 no
  se tocó: sigue con su propio sondeo de 30 s.
- **`migracion-lectura-viajes` (5, `GET /api/v2/viajes`).** Esta feature
  agrega el parámetro aditivo `en_riesgo` (parte 2 de la 18, aún sin
  implementar en la API): filtra viajes no cancelados con alerta `activa`
  y sin retraso. La web ya lo manda y lo enlaza desde el KPI «En riesgo»;
  el resto del contrato no cambia.
- **Listas exactas de peticiones** en `despacho.test.tsx`,
  `detalleViaje.test.tsx` e `inicio.test.tsx`: las pantallas ahora también
  piden al motor (acciones pendientes y resumen de alertas) solo cuando la
  fase está encendida; en solo lectura no sale ninguna petición nueva y
  las listas heredadas no cambian. `inicio.test.tsx` además espera el
  panel del motor en vez del «Resumen de hoy» provisional y el sexto KPI
  («En riesgo», en 0 en convivencia).

## Decisiones de esta vuelta (web)

- `EventoMotor` no distingue el tipo de acción aprobada, así que ante un
  evento `accion` se invalidan también el contador de incidencias y la
  campana de mensajes (sobre-invalidar solo recarga esas dos consultas).
- El puente con el mapa (20) no se implementó: `estadoEnVivo.ts` y la rama
  de mapa no están en esta base. Queda para cuando la 20 se fusione: el
  tono `riesgo` ya existe en `ChipEstado`/`estados.ts` y el resumen llega
  por `["alertas-resumen"]` + `["viaje-mapa", id]`.
- La API de la parte 2 aún no implementa las rutas del motor (responden
  `error_interno` tras las guardas): las pruebas web usan API simulada y
  la e2e instala sus respuestas con `page.route`.

## Expectativas e2e heredadas actualizadas (cuarta corrida)

- `inicio.spec.ts`: la región «Resumen de hoy» dejó de existir al montarse
  `PanelReglas` en su lugar (R20) y la fila de KPIs tiene seis botones con
  «En riesgo» (R16, en 0 en convivencia). Se esperan la región
  «Acciones propuestas del motor», el botón «En riesgo: 0» y 6 objetivos.
- `despacho.spec.ts`: el texto provisional de la tarjeta de acciones se
  reemplazó por el aviso del panel en solo lectura (R20) y la cola suma el
  filtro «En riesgo» entre «Con retraso» y «Programados» (R16); por eso la
  página ya puede contener el texto «En riesgo» y salió de la lista de
  textos prohibidos.
- `viajes.spec.ts`: los filtros de la tabla son ocho. El nuevo,
  «En riesgo», manda `en_riesgo=true` y sincroniza URL y `aria-pressed`;
  la API sintética compartida no implementa ese filtro (lo ignora y
  devuelve todos los folios), así que su expectativa de folios es la lista
  completa. El filtrado real se prueba en la API
  (`reglas_rutas.rs::r11_r16_resumen_y_filtro_en_riesgo`).

## Capturas

`web/e2e/motor-reglas.spec.ts` captura el diálogo a 1440 y 390 px en
`progress/motor-reglas/motor-1440.png` y `motor-390.png`. Diferencias con
`03-propuesta-motor-reglas.webp`: manda `docs/visual-direction.md` (tokens
y componentes shadcn del sistema visual); la estructura (miga, título,
comparativa, aviso de bitácora y las tres acciones) es la de la captura.
Sin comparación por píxeles (R23).

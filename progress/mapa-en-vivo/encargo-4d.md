# Encargo: hallazgos de la revisión de la web del mapa (20, tracker-oc)

Origen: `cruce-web.md`. Mismas reglas; prueba roja primero. Ahora eres dueño de **toda** la web de la 20, también de `MapaTracker`, `FichaUnidad`, `TablaUnidades` y `seguimiento.tsx`: tracker-agy pasó a la API.

1. **Ficha que se cierra sola.** Si su unidad sale del filtro o de la respuesta, se anuncia con `aria-live` («TN-101 ya no está en la lista.») y el foco va al encabezado «Unidades». Si el botón que la abrió ya no existe, el foco también va ahí. Nunca a `body`.
2. **Foco al abrir.** Al abrir la ficha con teclado o ratón, el foco va a su título; al cerrar, vuelve al botón.
3. **Leyenda.** Solo los estados que ese mapa puede mostrar. La prop `sinEstadoSinGps` pasa a ser `estados`, la lista de los que aplican: la pública lleva «En tiempo» y «Con retraso»; las de sesión, «En tiempo», «Con retraso», «Detenido» y «Sin GPS». «En riesgo» llega con la 18.
4. **Aviso de ruta.** La vista pública muestra `aviso_ruta` cuando venga y, si hay posición, el mapa con ella. Quita `avance_pct` de la pantalla pública solo si el contrato publicado no lo trae.
5. **Mapa sin puntos.** Con el mapa base vacío se ve un aviso encima: «Ninguna unidad tiene posición ahora.» (en un viaje, «Este viaje todavía no tiene posición.»).
6. **Trabajo repetido.** No reescribas un marcador ni una parada que no cambió. Pruébalo contando llamadas con 200 unidades y dos respuestas iguales.
7. **Pruebas que faltan.** `seguimiento.tsx`: foco, selección, sondeo de 30 s y respuesta fallida. Enlace público: e2e con `mapa`, y que ni la pantalla ni el marcador usen velocidad, rumbo o `detenido` aunque la respuesta los trajera.
8. Cuando exista `contrato-listo.md`, tipos generados en `mapa.ts` y `VistaPublica.tsx`.

9. **Paradas corridas.** En `integracion-mis-viajes-1440.png` la línea termina en medio de la etiqueta: el marcador se centra con el texto incluido. El **círculo** va exactamente en la coordenada y la etiqueta cuelga a un lado. Mídelo en la e2e contra el extremo de la línea.

Cinco mutaciones, con la prueba que las nota. Al final corre **toda** la suite web (`pnpm test`) y todo Playwright con `E2E_PUERTO=4189`. Informe: `informe-4d.md` y, al terminar, `listo-4d.md` con una línea.

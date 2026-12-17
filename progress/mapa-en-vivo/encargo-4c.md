# Encargo: los marcadores en las pantallas integradas (20, parte 4, tracker-oc)

Mismas reglas. La 4b quedó muy bien. Al mirar las capturas salió esto:

1. **No se ven unidades.** En `integracion-{inicio,despacho,detalle,mis-viajes,publico}-*.png` el mapa está vacío aunque la pantalla dice 73 km/h y ETA. Averigua la causa: ¿la captura se toma antes de que cargue el mapa?, ¿la posición simulada es vieja?, ¿no llegan los marcadores? Si es un defecto del código, corrígelo; si es de la prueba, también. La e2e de cada vista afirma que el marcador (y las paradas, cuando las haya) está **dentro** del lienzo antes de capturar.
2. **Datos simulados coherentes.** «73 km/h · Detenido» y una ETA de ayer no pueden pasar en la API: las posiciones y ETA se calculan desde la hora de la prueba.
3. **Encabezado de la vista pública.** El chip dice «En curso» y la leyenda «En tiempo» para lo mismo. Usa el mismo texto que el marcador.
4. Cuando exista `listo-3c.md`, usa la prop `sinEstadoSinGps` de `MapaTracker`, quita el selector de CSS y repite las capturas con las paradas dibujadas.
5. Cuando exista `contrato-listo.md`, cambia todos los tipos locales por los generados (`mapa.ts` y `VistaPublica.tsx`).

Míralas antes de entregar. Informe: sección «Vuelta 4c» en `informe-4.md` y, al terminar, `listo-4c.md` con una línea.

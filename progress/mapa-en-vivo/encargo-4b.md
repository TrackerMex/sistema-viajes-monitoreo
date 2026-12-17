# Encargo: ajustes de las pantallas con mapa (20, parte 4, tracker-oc)

Mismas reglas. Prueba roja primero. La integración quedó bien repartida; esto salió al leerla.

1. **Kilómetros.** En México el decimal es punto: `184.2 km`, y miles con coma: `1,234.5 km`. Usa `Intl.NumberFormat("es-MX")` en `web/src/lib/dominio/`.
2. **Un solo estado en vivo.** Hoy Inicio y `SeccionMapaDelViaje` ponen «Detenido» antes que «Con retraso» y dicen «En curso»; `/seguimiento` hace lo contrario y dice «En tiempo». Crea una función pura en `web/src/lib/dominio/estadoEnVivo.ts` con esta prioridad: más de 30 minutos sin reporte o sin posición → «Sin GPS»; con retraso → «Con retraso»; detenido → «Detenido»; lo demás → «En tiempo». Recibe `ahora`, porque la pantalla envejece aunque no llegue otra respuesta. Úsala en Inicio, Despacho, Detalle y Mis viajes. `/seguimiento` es de tracker-agy: no lo toques; yo le paso la función.
3. **Posición vieja.** La tarjeta destacada y el cronograma no pintan velocidad, «Detenido» ni ETA de una posición con más de 30 minutos: dicen «Sin GPS» y cuándo fue el último reporte.
4. **ETA de otro día.** `ETA 09:15` engaña si es mañana. Si no es hoy en Ciudad de México, lleva la fecha, en todas las pantallas y en el enlace público.
5. **Un refresco fallido borra el mapa.** Con datos anteriores se conservan, con el aviso y «Reintentar»; el error a pantalla completa es solo para la primera carga.
6. **Columna ETA de `/viajes`.** Aparece de golpe cuando llega la respuesta y mueve la tabla. Está siempre, con «—» mientras carga, si falla o si no hay dato.
7. **Enlace público.** El marcador dice «En curso» con el ícono de retraso: debe decir «Con retraso» cuando lo hay y «En tiempo» cuando no. Ocultar el último `li` de la leyenda con un selector de CSS se rompe en cuanto cambie el orden: cuando exista `informe-3b.md`, agrega a `MapaTracker` la prop opcional `sinEstadoSinGps` y quita ese selector.
8. **Archivos.** `RedEnVivo` y `SeccionMapaDelViaje` van en su propio archivo de `web/src/lib/ui/`, con los `import` arriba; la vista pública no debe arrastrar los hooks de las pantallas con sesión.

`tracker-agy` corre Playwright en este mismo worktree y Vite bloquea su caché: comprueba con `pgrep -fa 'playwright test'` y espera tu turno. Guarda capturas a 1440 y 390 de Inicio, Despacho, Detalle, Mis viajes y el enlace público con el mapa dibujado, y míralas antes de entregar. Informe: sección «Vuelta 4b» en `informe-4.md` y, al terminar, el archivo `listo-4b.md` con una línea.

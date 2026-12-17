# Encargo: cierre de la conversación y tipos generados (23)

Mismas reglas que los encargos anteriores.

1. **Hueco que no se reintenta.** En `rellenarHueco`, si la petición falla, el comentario dice que el siguiente sondeo lo reintenta. No ocurre: la página nueva ya entró en `conocidos`, así que el siguiente sondeo se solapa y el hueco queda para siempre sin avisar. Recuerda el hueco pendiente y reintenta en cada sondeo hasta enlazar. Prueba roja primero: primer relleno con error de red, segundo sondeo sin mensajes nuevos, y deben verse todos en orden.
2. **Anuncio repetido.** Dos sondeos seguidos con un mensaje nuevo cada uno dejan el mismo texto y el lector de pantalla no anuncia el segundo. Haz que cada llegada se anuncie, con una prueba.
3. **Tipos generados.** Cuando exista `contrato-listo.md`, cambia los tipos locales de la conversación, del aviso y de `notificaciones-mensajes.ts` por los de `tipos.ts`, quita los casts y ajusta lo que la API haya fijado distinto. Revisa cada dos minutos, hasta 40.

Corre `typecheck`, `lint`, `pnpm --dir web test` completo y los dos e2e de mensajes (`E2E_PUERTO=4181`). Informe: `informe-cruce-arreglos-3.md`. Si el contrato no llega, entrega los puntos 1 y 2 y dilo.

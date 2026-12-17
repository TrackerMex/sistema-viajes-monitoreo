# Encargo: segunda vuelta de la conversación (23)

Mismas reglas que `encargo-cruce-arreglos.md`. Todo es de `ConversacionViaje.tsx` y sus pruebas.

1. **Se pierde un mensaje al recorrerse la página.** Con 120 mensajes se abre en 71–120 y se cargan los anteriores, 1–70. Llega el 121 y la página reciente pasa a ser 72–121: el 71 ya no está en ninguna de las dos listas. La prueba actual solo mira el 1 y el 121. Primero hazla fallar comprobando los 121, en orden y sin repetir; luego acumula lo ya visto por id en vez de juntar dos listas. Si entre dos sondeos llegan más de 50, no debe quedar un hueco sin avisar: pide lo que falta con `antes_de` hasta enlazar con lo conocido.
2. **No abre en lo más reciente (R10).** La lista crece sin límite y con 50 mensajes el último queda muy abajo. Dale alto máximo con desplazamiento propio, abre al final, sigue al final solo si la persona ya estaba ahí y, al agregar anteriores arriba, conserva lo que se está leyendo. El contenedor debe poder desplazarse con el teclado y tener nombre accesible. Si llega algo y la persona está leyendo arriba, ofrece un botón «1 mensaje nuevo» que lleva al final.
3. **Reintento incierto que recibe `solo_lectura`.** El primer envío pudo guardarse. Hoy la respuesta borra la clave y «Seguir editando» permite mandar el mismo texto con otra, lo que duplicaría el mensaje. La clave de un resultado incierto se conserva hasta que haya una respuesta que confirme o rechace ese mismo envío.

Añade a `mensajes-viaje.spec.ts` un caso con 60 mensajes a 1440 y 390 px: al abrir se ve el último, «Ver mensajes anteriores» no mueve lo leído, y axe pasa. Captura nueva de ese estado y mírala.

Corre `typecheck`, `lint`, `pnpm --dir web test` completo y los dos e2e de mensajes (`E2E_PUERTO=4181`). Informe: `informe-cruce-arreglos-2.md`. Si al terminar ya existe `contrato-listo.md`, cambia también los tipos locales por los generados.

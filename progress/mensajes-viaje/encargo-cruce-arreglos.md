# Encargo: corregir la revisión cruzada de la web de la 23

Mismas reglas que `encargo-comun.md`. Fuente: `cruce-web.md` y las enmiendas de R2 y R10 en `specs/mensajes-viaje/requirements.md`. Ahora eres dueño de **toda** la web de la 23: conversación, aviso al operador, campana y sus pruebas.

1. **H1.** Al cambiar de viaje o de sesión se descartan borrador, error, envío pendiente y clave; una respuesta que llega tarde no toca el viaje nuevo. Arréglalo en la causa (la identidad del componente), no campo por campo. Igual en `DialogoAvisoOperador`.
2. **H2.** La clave de idempotencia pertenece a un cuerpo. Si el cuerpo cambia, la clave cambia. Solo se conserva en un reintento idéntico tras un resultado incierto. Cancelar a medio envío del aviso es un resultado incierto: si la persona vuelve a abrir, el diálogo debe decirle que ese aviso pudo haberse registrado, con «Reintentar» idéntico o empezar otro.
3. **H3.** La lista usa el contrato nuevo (`limite`, `antes_de`, `hay_anteriores`): abre en lo más reciente, «Ver mensajes anteriores» agrega arriba sin mover lo que se lee, y el sondeo no borra los anteriores ya cargados ni duplica mensajes.
4. **H4.** Ninguna campana consulta sin sesión.
5. **H5.** No se marca error por salir de un campo que nadie tocó. Un solo elemento de estado anuncia los mensajes nuevos con un resumen; la lista queda fuera de toda región viva.
6. **H6.** La clave de la consulta de la conversación lleva la sesión.
7. **Pruebas que faltan:** M1, M3, M4, M8, M9 y M10 de `cruce-web.md`. Cada una debe fallar al repetir su rotura; compruébalo y revierte.

Prueba roja primero, con su R-id. Corre `typecheck`, `lint`, `pnpm --dir web test` completo y los dos e2e de mensajes (`E2E_PUERTO=4181`). Informe: `informe-cruce-arreglos.md`, con cada hallazgo, su causa, su arreglo y su prueba.

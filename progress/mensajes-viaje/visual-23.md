# Revisión visual — 23, mensajes del viaje (solo lectura)

Fecha: 2026-12-17. Capturas en
`mensajes-23/progress/mensajes-viaje/` (`mensajes-1440/390.png`,
`mensajes-60-1440/390.png`, `campana-1440/390.png`). No hay captura de
referencia para mensajes en `docs/referencia/capturas/` (la tabla del
README no asigna ninguna a esta feature), así que el contraste es contra
`docs/visual-direction.md` y la spec de la 23.

| Captura | Qué se ve | Veredicto | Archivo a corregir |
|---|---|---|---|
| `mensajes-1440.png` | Conversación con roles y fechas; el mensaje con `<img onerror>` se muestra como texto literal; el aviso del motor trae una cadena larguísima de `X` que envuelve sin salirse; contador `0/2000` y toast «Mensaje enviado». | Correcto | — |
| `mensajes-390.png` | La cadena de `X` envuelve en líneas sin desborde horizontal; el textarea y el botón quedan alcanzables bajando. | Correcto | — |
| `mensajes-60-1440.png` | 60 mensajes en orden (55–60 visibles al final); fechas iguales de prueba en todos (`15:30`), es dato del seed. | Correcto (la fecha repetida es artefacto del seed) | — |
| `mensajes-60-390.png` | La primera fila visible («Eva Editora») sale cortada a media altura arriba. | **Artefacto** de scroll al capturar (la captura quedó a mitad de una fila); en 1440 las filas respiran bien y no se enciman. | — |
| `campana-1440.png` | Solo el fragmento de la sección Mensajes: «Sin mensajes sin leer», botón «Marcar todas» habilitado sin nada que marcar y el aviso de escritorio bloqueado. | **Mejora**: «Marcar todas» debería deshabilitarse/ocultarse sin mensajes sin leer; y falta la captura con mensajes sin leer en la campana (el estado con contenido no está fotografiado). | `web/src/lib/ui/CampanaNotificaciones.tsx` (sección Mensajes) / su captura e2e en mensajes-23 |
| `campana-390.png` | El mismo fragmento a ancho completo; el texto del aviso de escritorio envuelve en dos líneas sin cortarse. | Correcto (salvo lo anterior) | — |

## Respuestas a las seis preguntas (solo lo que no cubre la tabla)

1. **Cortes y encimes.** Ninguno estructural: el texto larguísimo y el
   HTML literal envuelven o se quedan como texto, sin salir del panel.
   El corte de la primera fila en `mensajes-60-390.png` es posición de
   scroll de la captura.
2. **Color y texto.** Los mensajes no comunican estado por color: el
   rol va en texto («Monitoreo», «Cliente», «Aviso de monitoreo») junto
   a la fecha. Sin problema.
3. **Espacios y alturas.** Las filas respiran parejo en 1440 y 390; el
   textarea conserva su altura y el contador no se encima con el botón.
4. **Español claro.** Textos en español de México («Escribe un mensaje
   para este viaje…», «Mensaje enviado», «Sin mensajes sin leer»). El
   `<img onerror>` visible es el caso de prueba de texto literal, no un
   texto de la interfaz.
5. **Estados que faltan.** Solo hay vacío en campana. Faltan capturas
   de: conversación vacía, cargando, error al enviar/cargar, sin
   permiso y campana **con** mensajes sin leer (aviso de escritorio
   permitido incluido).
6. **Barra inferior a 390.** Las capturas de mensajes son fragmentos del
   panel (sin marco), así que no se juzga aquí; el contenido de la
   pantalla baja completa bajo la barra gracias a
   `relleno-barra-inferior` (`MarcoApp.tsx:188`, `tokens.css:184`): se
   alcanza todo bajando, y la barra a media página en las capturas
   completas es **artefacto** del stitch.

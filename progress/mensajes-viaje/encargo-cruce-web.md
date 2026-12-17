# Encargo: revisión cruzada de la web de la 23

Rol: revisor. **No cambias código**: solo escribes `progress/mensajes-viaje/cruce-web.md`. Otras personas trabajan a la vez en este worktree; para romper el código a propósito usa una copia en tu carpeta temporal, con su propio `node_modules` instalado (`pnpm install --frozen-lockfile --offline`), nunca enlazado al del worktree.

Lee R10 a R13 en `specs/mensajes-viaje/requirements.md`, `design.md`, `informe-2.md` e `informe-3.md`, y `docs/visual-direction.md`. Revisa `ConversacionViaje.tsx`, `DialogoAvisoOperador.tsx`, `CampanaMensajes.tsx`, `CampanaNotificaciones.tsx`, `notificaciones-mensajes.ts`, `marco.tsx` y sus pruebas.

Busca, reproduciéndolo con una prueba o en el navegador (`E2E_PUERTO=4183`):

1. **Pérdida de lo escrito:** sondeo cada 30 s, cambio de viaje, recarga fallida, 503, cambio de sesión o de cliente con un envío a medias.
2. **Mensajes duplicados o perdidos:** reintentos, doble Enter, respuesta que llega después de cerrar, dos pestañas, clave de idempotencia reutilizada con otro texto.
3. **Privacidad:** el cliente nunca ve el botón de WhatsApp, el teléfono ni las planificaciones de monitoreo; al cerrar sesión o cambiar de cuenta no queda nada del usuario anterior en pantalla ni en caché.
4. **Conversación larga:** más de 100 mensajes, orden, y si se ve el último al abrir.
5. **Accesibilidad:** foco al enviar, al fallar y al cerrar; anuncio de mensajes nuevos sin leer toda la lista; 44 × 44; contraste; 390 px.
6. **Campana:** conteo correcto al marcar mientras llega un sondeo, error de una sección sin tapar la otra, y que no pida nada con la sesión cerrada.
7. **Pruebas que no protegen:** rompe el código en 10 puntos y anota cuáles no detecta ninguna prueba.

Para cada hallazgo: gravedad (bloquea, medio o bajo), archivo y línea, cómo se reproduce y arreglo sugerido. Separa lo que ejecutaste de lo que solo leíste. No infles la lista: menos hallazgos y comprobados. Cumple `AGENTS.md` §4, incluida la de secretos. Sin commit. Responde solo `done`.

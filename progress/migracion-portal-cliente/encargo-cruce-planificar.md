# Encargo: intentar romper «Planificar viaje» y Mis viajes (15)

Rol: revisor. **No cambias código**: solo escribes `progress/migracion-portal-cliente/cruce-planificar.md`. Otras personas trabajan a la vez en este worktree. Rompe y reproduce en una copia en tu carpeta temporal con su propio `node_modules` (`pnpm install --frozen-lockfile --offline`).

Lee R48 a R67 en `specs/migracion-portal-cliente/requirements.md`, `progress/review_migracion-portal-cliente.md`, `informe-revision-planificar.md` e `informe-revision-menores.md`. Esos hallazgos ya se corrigieron (commits `bd75fd5` y `d42c0a4`): no los repitas, busca lo que quedó fuera.

1. **Lo que se envía es lo que se ve.** Crear, agregar tramo, corregir y duplicar, con uno, dos y tres tramos, regreso a origen, cruce de medianoche, cambio de mes y de año, y 29 de febrero. Compara el cuerpo del POST o PATCH con lo que muestra la pantalla.
2. **Secuencias raras.** Cambiar la fecha de inicio varias veces, borrarla, tocar una hora y luego la fecha, quitar y agregar tramos, elegir una ruta frecuente después de escribir a mano, volver atrás y adelante en el navegador.
3. **Fallos de red.** Sin respuesta, 409 de cada causa, 403 al perder el permiso, 503, y sesión vencida a medio envío. Nada se pierde, nada se envía dos veces.
4. **Disponibilidad.** Respuestas que llegan en desorden al cambiar rápido de unidad, operador y horario: nunca se muestra «disponible» de una combinación anterior.
5. **Permisos.** Un `cliente_lector` no ve ni puede abrir acciones de captura por URL. Un editor con dos clientes nunca mezcla unidades, operadores o rutas de uno en el otro.
6. **Accesibilidad y 390 px.** Orden del foco, errores asociados a su campo, y que se pueda crear un viaje completo solo con teclado.
7. Rompe el código en 10 puntos y anota cuáles no detecta ninguna prueba.

Para cada hallazgo: gravedad (bloquea, medio o bajo), archivo y línea, reproducción y arreglo sugerido. Separa lo ejecutado de lo leído. Menos hallazgos y comprobados. `E2E_PUERTO=4183`. Cumple `AGENTS.md` §4, incluida la de secretos. Sin commit. Responde solo `done`.

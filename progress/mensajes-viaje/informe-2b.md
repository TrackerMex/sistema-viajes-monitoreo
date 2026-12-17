# Informe breve — ajustes de la parte 2 (encargo-2b, puntos 1 a 3)

Sin commits. Solo worktree `mensajes-23`.

1. **Expectativas de las suites huésped.** `detalleViaje.test.tsx`,
   `misViajes.test.tsx` y `seleccionCliente.test.tsx` sumaron el
   `GET /api/v2/viajes/{id}/mensajes?limite=100` a sus listas exactas de
   peticiones (con las veces que cada pantalla lo pide: una al montar el
   panel y otra al refetch por foco en el detalle) y registraron la
   respuesta vacía en el entorno falso, como hizo la parte 3 con la campana.
   En `misViajes`, `peticionesPortal()` aparta esa ruta igual que la fase, y
   las dos aserciones ordenadas de R24 filtran también la campana (su orden
   contra el portal es una carrera entre consultas paralelas; el orden
   causal propio —lista antes que conversación del viaje seleccionado— se
   conserva exacto). Sin aflojar: las listas siguen siendo igualdad exacta.
2. **«Conversación» ya no está prohibida.** En `detalleViaje.test.tsx` esa
   palabra salió de la lista prohibida y la prueba ahora exige que la
   región «Mensajes del viaje» esté presente con su vacío («Aún no hay
   mensajes en este viaje.»). El resto de la lista prohibida se conserva.
3. **R11, respaldo.** Tras el 201 el diálogo ya no se cierra: muestra el
   `Aviso` «Aviso registrado en la bitácora» con el enlace «Abrir WhatsApp»
   (`target="_blank"`, `rel="noopener noreferrer"`, misma URL `wa.me`), por
   si el navegador bloqueó la pestaña automática. Usarlo no vuelve a
   registrar el aviso (probado contando peticiones en unitaria y en e2e) y
   el teléfono no aparece en ningún texto. Con 400 no hay respaldo.

Resultados: las tres suites huésped **54/54** (dos corridas);
`DialogoAvisoOperador` + `ConversacionViaje` **18/18**;
`pnpm lint` y `pnpm typecheck` en 0; `pnpm test` completo **1007/1007**;
e2e `mensajes-viaje.spec.ts` a 1440/390 **4 pasadas, 2 omitidas** con
`E2E_PUERTO=4181`.

Punto 4 (tipos generados): al llegar ahí se esperó el contrato hasta que el
leader pidió parar (minuto 8 de la espera, sin que apareciera
`contrato-listo.md`). Queda pendiente para cuando exista; el cambio va al
final del encargo de cruce, como se indicó después.

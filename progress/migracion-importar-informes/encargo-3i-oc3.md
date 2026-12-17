# Encargo 3i: cinco defectos de Informes (16, tracker-oc3)

Desde ahora `InformesPeriodo.tsx`, `TablaDeInforme.tsx` y sus pruebas son solo tuyos: tracker-oc ya entregó y tiene commit. `ImportarExcel.tsx` lo edita tracker-agy; no lo toques.

Primero la prueba en rojo, luego el arreglo:

1. **La tabla de escritorio repite la etiqueta en cada celda (regresión de tu última vuelta).** Mira `informes-1440.png`: «Salida de patio16/12/2026 08:40», «Tramo1», «RutaLeón». `celda-con-etiqueta` pone su `::before` en cualquier ancho; solo debe existir por debajo de 768 px. jsdom no ve estilos: la prueba va en Playwright, leyendo `getComputedStyle(celda, "::before").content` a 1440, 768 y 390.
2. **Encabezado y folio partidos a 1440:** «Económic/o» y «TN-/48340» con espacio de sobra. A 1440 caben en una línea; un folio largo sí se parte dentro de su celda (R37), como en `folio-largo-390.png`.
3. **«No hay tramos para estos filtros.» cuando no es cierto.** Con error en pantalla (tu prueba roja) y también **antes de consultar**, con las fechas vacías (`informes-sin-guardados-1440.png`). Sin consulta, el texto es «Elige un periodo y consulta.», sin botón. El vacío con «Cambiar filtros» solo sale tras una consulta correcta con cero tramos.
4. **«Volver» de «No hay informes guardados.»** lleva a `/informes`, que es la misma pantalla, y a un cliente lo manda a una ruta de monitoreo. Debe ir a `/inicio` en monitoreo y a `/mis-viajes` en el portal, como el botón del encabezado. Una prueba por rol.
5. **`bloqueadaLocal` nunca vuelve a `false`:** tras un 503, la pantalla sigue en solo lectura aunque la fase ya permita escribir, hasta recargar. El cliente real ya llama a `bloquearEscritura` (`con-clerk.tsx:107`), así que quita el estado local y el `useContext(QueryClientContext)`: la pantalla depende de la prop `soloLectura`. Las dos pruebas del 503 pasan a montar el cliente con `alResponderSoloLectura`, como en la aplicación. Agrega la de vuelta: 503, aviso, la fase responde que ya se puede escribir y los botones se habilitan sin recargar.

Al final: `pnpm --dir web test`, `typecheck`, `lint`, `build` y Playwright de informes e importar (`E2E_PUERTO=4186`, sin otra corrida activa en este worktree). **Abre todas las capturas de esta feature, a 1440 y a 390**, y di en el informe la hora de cada una y qué se ve. Restaura las de otras features.

Copias en `/home/pakotako/.cache/tracker-copias/`, no en `/tmp`. Sin commit. Informe: `informe-3i.md` y `listo-3i.md`.

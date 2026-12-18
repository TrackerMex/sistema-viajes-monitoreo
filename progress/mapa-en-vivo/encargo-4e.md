# Encargo: las tres pruebas de estilo en rojo (20, tracker-oc)

`pnpm --dir web test` debe quedar en **0 rojas**. Las tres que fallan nacieron en la parte 3 de esta misma feature, así que se cierran aquí. No cambies las pruebas guardianas, no agregues excepciones y no partas un nombre para que no lo encuentren.

1. **`valores-sueltos`.** Espaciados de la escala (0, 1, 2, 3, 4, 5, 6, 8). Medidas con nombre para la altura del mapa, las columnas de seguimiento y la lista: van en `web/src/styles/tokens.css`, anotadas en `docs/visual-direction.md`, o usa las que ya existen. `bg-fondo/95` pasa a `bg-fondo`.
2. **Colores del mapa.** Los de las líneas salen solo de los tokens, sin respaldo escrito (`#4f46e5` ni siquiera es el acento del proyecto). Si el token falta, es un error que debe verse en la prueba. La conversión a grises del estilo de OpenFreeMap va a un módulo propio y puro que devuelve siempre hexadecimal calculado, con sus pruebas: hex corto y largo, `rgb`, `hsl`, transparencia y los `stops` del estilo.
3. **`contraste`.** El blanco de los íconos va en el elemento que lleva el color del estado, no mezclado en el archivo con `fondo` o `tarjeta`. Lee qué combina la prueba y separa las clases por componente si hace falta.
4. **`texto-largo`.** Nada de `whitespace-nowrap`: folio, económico, operador y lugar largos se parten sin salirse. Compruébalo a 390 px con un económico de 20 caracteres y un lugar de 80.
5. **Captura pública.** `integracion-publico-390.png` dice «ETA 16/12/2026 19:10», ya pasada: la e2e trae una fecha fija (líneas 262 y 304). Que salga de la hora de la prueba.
6. **«0» en rojo junto a Incidencias** en `seguimiento-1440.png`. Mira de dónde sale el número. Con cero no debe haber insignia. Si el componente ya lo cubre y es dato de la prueba, dilo.

Al final: `pnpm --dir web test` completo, `typecheck`, `lint`, `build` (el paquete principal, por debajo de 495 000 bytes) y todo Playwright con `E2E_PUERTO=4189`. Restaura con `git restore` las capturas `.png` de otras features. Mira tus capturas antes de entregar. Sin commit. Informe: `informe-4e.md` y `listo-4e.md`.

Cuando exista `contrato-listo.md`, cambia además a los tipos generados en `mapa.ts` y `VistaPublica.tsx`.

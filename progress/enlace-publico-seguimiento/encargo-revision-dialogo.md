# Encargo: correcciones de la revisión de la 19, diálogo

Reglas: `encargo-comun.md` de esta carpeta. Fuente: hallazgos 3, 4, 8, 11, 14, 16 y 17 de `progress/review_enlace-publico-seguimiento.md` y las enmiendas del 2026-12-16 en `requirements.md` (R11, R16).
Tus archivos: `web/src/lib/ui/DialogoCompartir.tsx` y su prueba, `web/src/lib/api/enlaces.ts` y su prueba, `web/src/lib/ui/detalleViaje.test.tsx` (solo el punto 6) y el e2e del diálogo.

1. **R16.** Si al guardar o desactivar la API responde 404 o 409, se dice «Ese enlace ya no está activo.», se vuelve a consultar y deja de ofrecerse la URL anterior («Copiar enlace» incluido). La prueba simula el texto real de la API («No encontramos ese viaje.»), no uno inventado. Si el 404 es porque el viaje de verdad ya no existe, la consulta siguiente también falla: que el mensaje siga teniendo sentido.
2. **R12, R15.** Dos Enter seguidos en «Desactivar enlace» no lo desactivan: al mostrar la confirmación, el foco va a «Cancelar». Prueba unitaria y de navegador con teclado.
3. `useAhora()` sube antes del `return` condicional. Prueba: pasar `puedeCompartir` de falso a verdadero no truena.
4. «Copiar enlace» copia la URL completa con su dominio: la prueba exige el valor exacto, y debe fallar si se copia la ruta relativa.
5. **R11.** «Sin cambio» dice fecha y hora de vencimiento, en hora de la Ciudad de México.
6. `detalleViaje.test.tsx`: devuelve «Compartir ETA» al patrón prohibido.
7. Quita el comentario viejo de `DialogoCompartir.test.tsx:3`.

Prueba roja primero, con su R-id. Corre `typecheck`, `lint`, las pruebas unitarias de lo que toques y tu e2e con `E2E_PUERTO=4180`. Informe: `informe-revision-dialogo.md` en esta carpeta.

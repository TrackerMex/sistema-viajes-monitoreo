# Encargo: ajustes a las correcciones menores de la 15

Mismas reglas y archivos que `encargo-revision-menores.md`. Los puntos 2 (Mis viajes) y 3 (recarga tras 409) quedan aceptados, salvo lo que sigue.

1. **Quita el tope de 20 s de `web/src/lib/api/cliente.ts`** y su prueba. Ese cliente lo usan todas las escrituras de la app, también las de monitoreo, administración y la subida de archivos de la 16, que puede tardar más. El tope de Planificar lo pone quien corrige ese formulario. `cliente.ts` y `cliente.test.ts` quedan como en el último commit: deshaz tu cambio a mano, sin `git checkout`.
2. `DialogoOperador.tsx`: `const [bloqueadoPrevio] = [useRef(bloqueado)];` vuelve a ser `const bloqueadoPrevio = useRef(bloqueado);`. Si lo cambiaste por un aviso de lint, dime cuál.
3. `BuscadorRutaFrecuente.tsx`: hoy la lista entera queda dentro de `aria-live`, así que un lector de pantalla lee todas las rutas en cada búsqueda, y los `<output>` de dentro se anuncian dos veces. Deja **un solo** elemento de estado, siempre montado, que anuncie solo el resumen («Buscando rutas…», «3 rutas guardadas», «Sin coincidencias…» o el error). La lista y los textos visibles van fuera de él. Ajusta la prueba para que falle si la lista queda dentro de una región viva.

Corre `typecheck`, `lint`, las unitarias de lo que toques y el e2e de rutas con `E2E_PUERTO=4183`. Agrega el resultado al final de `informe-revision-menores.md`, en una sección «Ajustes», y corrige el punto 4 de ese informe. Escribe después `informe-revision-menores-2.md` con una línea que diga que terminaste.

# Encargo: revisión cruzada de la web del mapa (20) — solo lectura

Worktree `mapa-20`. No edites código ni hagas commit: otros agentes trabajan aquí. Busca defectos reales, no estilo.

Compara `specs/mapa-en-vivo/requirements.md` (R7–R13), `docs/DISENO.md` (Ficha de unidad, Mapa y marcadores, Segmentado) y las capturas 04 y 05 con `web/src/lib/ui/{MapaTracker,FichaUnidad,TablaUnidades,RedEnVivo,SeccionMapaDelViaje,VistaPublica}.tsx`, `web/src/routes/_monitoreo/seguimiento.tsx`, `web/src/lib/api/mapa.ts` y `web/src/lib/dominio/{estadoEnVivo,kilometros}.ts`.

1. **Teclado y lector de pantalla:** foco al abrir y cerrar la ficha, también si la unidad desaparece del filtro o de la respuesta; Esc con un diálogo abierto; lista equivalente; nombres accesibles.
2. **Sondeo:** qué pasa con una respuesta lenta, una fallida, una que llega al cambiar de pantalla y con la pestaña oculta. Nada debe mover el mapa ni perder la selección sin que la persona lo pida.
3. **Posiciones viejas, ETA nula, unidad sin viaje, sin operador o sin coordenadas.** Nunca un dato inventado.
4. **Enlace público:** qué datos del mapa llegan a la pantalla y si alguno sobra. Nunca «Sin GPS», velocidad, rumbo, «Detenido» ni trayecto. ¿La leyenda nombra estados que ahí no pueden salir?
5. **Limpieza:** mapas, marcadores y eventos que no se liberan al salir; trabajo repetido en cada consulta con 200 unidades.
6. **Pruebas que pasarían aunque el código estuviera mal.**

`encargo-4c.md` está en curso: no repitas lo que dice. Entrega `cruce-web.md` en esta carpeta: por hallazgo, gravedad, archivo y línea, cómo se reproduce y qué dice la spec. Si algo lo supones sin comprobarlo, dilo.

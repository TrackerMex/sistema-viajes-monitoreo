# Encargo: remate de la 19 tras la revisión

Reglas: `encargo-comun.md` de esta carpeta. Nadie más trabaja ahora en este worktree: son tuyos todos los archivos de la web de la 19 y los de la spec.

1. `DialogoCompartir.tsx`: el panel de confirmación de «Desactivar enlace» se cierra solo cuando el enlace deja de existir (tras el 404 o 409 y la nueva consulta); el aviso «Ese enlace ya no está activo.» sigue a la vista y el foco no se pierde en `body`. Prueba roja primero, con R15/R16.
2. `TablaProgramadoVsReal.tsx`: `Diferencia` repite la lógica de `ContenidoDiferencia`. Que la celda la reutilice, sin cambio visible.
3. `specs/enlace-publico-seguimiento/traceability.md`: agrega a R4, R7, R8, R9, R10, R11, R12, R15 y R16 las pruebas nuevas de los tres informes `informe-revision-*.md`, quita las que ya no existen o cambiaron de título y pon los commits `c2ce595`, `4624cb4` y el último de la vista (`git log --oneline -4`). Para el commit de tu punto 1 deja el hash en blanco.
4. `design.md`, `tasks.md` y `traceability.md`: `status` correcto y las casillas de `tasks.md` marcadas solo si compruebas que esa tarea está hecha. `design.md` debe describir `mostrar_mapa` y `tramo_en_curso` en la respuesta, el `no-referrer` del HTML y lo que hará la 20 con el mapa.

Corre `typecheck`, `lint`, `pnpm --dir web test` completo, `web/src/salida-del-build.test.ts` y el e2e del diálogo con `E2E_PUERTO=4180`. Informe: `informe-remate.md` en esta carpeta.

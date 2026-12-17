# Encargo: la suite web de la 16 en cero rojas (tracker-oc2)

`informe-3e.md` deja 9 pruebas rojas en `navegacion`, `pantallas-existentes`, `valores-sueltos`, `movimiento` y `texto-largo`. Estaban antes de tu vuelta, pero nacieron en esta feature: se cierran aquí.

1. Corrige el código, no las guardianas: sin excepciones ni nombres partidos. Las medidas con nombre van en `web/src/styles/tokens.css`, anotadas en `docs/visual-direction.md`. `navegacion` y `pantallas-existentes` se actualizan solo si la spec pide de verdad ese destino o pantalla nueva.
2. Regenera el contrato con `pnpm --dir web generar:api`: `nombre` ya es opcional al guardar una plantilla (R7). Si la API no compila en ese momento porque otro agente está escribiendo `api/src/excel/`, espera y repite; no toques su código.
3. Corre `pnpm --dir web test` completo, `typecheck`, `lint` y `build` (el paquete principal, por debajo de 495 000 bytes), y todo Playwright con `E2E_PUERTO=4186`. Restaura con `git restore` las capturas `.png` de otras features.

Sin commit. Informe: `informe-3f.md` y `listo-3f.md`.

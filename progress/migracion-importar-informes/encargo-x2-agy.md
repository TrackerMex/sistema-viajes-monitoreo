# Encargo: el diálogo se carga aparte (X2, en la 16, tracker-agy)

El paquete principal de la web mide 492 996 bytes en esta rama y el tope es 500 000. Al unirla con la 15, la 20 y la 23 pasaría de 495 000. Aplica **X2** de `progress/preparacion/paquete-web.md`: el contenido de `web/src/lib/ui/Dialogo.tsx` pasa a un archivo interno que se carga con `React.lazy`, y `Dialogo.tsx` queda como envoltorio con las mismas props. Ahorro medido: 38 760 bytes.

1. **Que no se note.** Precarga el archivo cuando el navegador quede libre tras montar el marco. La primera apertura, la animación, el foco inicial, Esc, el clic afuera y el regreso del foco al botón quedan igual que hoy.
2. **Si no llega.** Un fallo de red al cargarlo muestra un aviso con «Reintentar»; nunca un botón que no hace nada ni una pantalla en blanco. Cuida los diálogos que confirman una acción: nada se ejecuta sin confirmar.
3. **Enlace público y página de entrada:** no precargan lo que no usan.
4. **Pruebas.** Las que abren un diálogo lo esperan (`findBy…`) en vez de suponerlo inmediato. Cambia solo eso; no aflojes ninguna aserción. Agrega pruebas de: primera apertura lenta, fallo y reintento, foco al abrir y al cerrar, y que el principal no contenga el diálogo (`salida-del-build.test.ts`).
5. Nota en `docs/conventions.md`: los componentes nuevos usan `Dialogo`, nunca el archivo interno.

No toques la API ni `web/e2e/importar-informes.spec.ts` más que para esperar un diálogo. Al final: `pnpm --dir web test`, `typecheck`, `lint`, `build` con el tamaño antes y después, y **todo** Playwright con `E2E_PUERTO=4186`, sin otra corrida en este worktree. Restaura las capturas `.png` de otras features con `git restore`. Cinco mutaciones. Sin commit. Informe: `informe-x2.md` y `listo-x2.md`.

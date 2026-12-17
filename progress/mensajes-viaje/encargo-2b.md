# Encargo: ajustes de la parte 2 (conversación y aviso)

Mismas reglas que `encargo-2.md`. Además de tus archivos, ahora son tuyas las expectativas de peticiones de `web/src/lib/ui/detalleViaje.test.tsx`, `misViajes.test.tsx` y `seleccionCliente.test.tsx`.

1. Esas tres suites quedan rojas (4, 13 y 2 pruebas) solo por `GET /api/v2/viajes/{id}/mensajes`. Ajusta sus expectativas como hizo la parte 3 con la campana (`informe-3.md`, «Expectativas de suites del marco»), sin aflojar lo que protegen.
2. `detalleViaje.test.tsx` prohíbe la palabra «Conversación» en la pantalla de detalle. Ya no aplica: exige que la conversación esté y conserva el resto de la lista prohibida.
3. **R11, respaldo.** El navegador puede bloquear la pestaña de WhatsApp, porque se abre después de esperar a la API, y con `noopener` no se puede saber si se abrió. Tras el 201, el diálogo muestra «Aviso registrado en la bitácora» y un enlace «Abrir WhatsApp» (`target="_blank"`, `rel="noopener noreferrer"`) con esa misma URL, por si no se abrió. No vuelve a registrar el aviso. Prueba unitaria y de navegador. El teléfono no se ve en ningún texto.
4. Cuando exista `contrato-listo.md`, cambia tus tipos locales por los generados y usa el cliente tipado.

Corre `typecheck`, `lint`, `pnpm --dir web test` completo y tus e2e con `E2E_PUERTO=4181`. Informe: `informe-2b.md`.

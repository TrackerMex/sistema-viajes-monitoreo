Listo X2 (`tracker-agy`):
- Separado `Dialogo.tsx` (envoltorio con `React.lazy` a nivel de módulo, montaje persistente tras la primera apertura y respaldo accesible con trampa de foco y «Reintentar») y `DialogoInterno.tsx`.
- Precarga en reposo desde `MarcoApp.tsx` sin afectar `/s/$token` ni `/entrar`, y nota en `docs/conventions.md`.
- Paquete principal `vite build`: **492.99 kB → 456.70 kB** (**−36.29 kB**).
- `pnpm --dir web test` (98 archivos, 1026 pruebas), `typecheck`, `lint`, `build`, todo Playwright (`E2E_PUERTO=4186`: 446 pasaron, 38 omitidas, 0 fallaron) y 5/5 mutaciones muertas. Capturas de otras features restauradas.

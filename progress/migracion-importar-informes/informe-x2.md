# Informe X2 (`tracker-agy`) — Carga diferida de `Dialogo`

## Qué se implementó

1. **Separación de `Dialogo` (`web/src/lib/ui/Dialogo.tsx` y `web/src/lib/ui/DialogoInterno.tsx`)**:
   - `DialogoInterno.tsx` exporta por defecto el contenido con `Dialog`, `DialogClose`, `DialogContent`, `DialogTitle` (`./shadcn/dialog`) y `X` (`lucide-react`), manteniendo las mismas props (`PropsDeDialogo`), foco inicial (`focoInicial ?? true`) y retorno del foco (`devolverFoco`).
   - `Dialogo.tsx` carga `DialogoInterno` con un `React.lazy` a nivel de módulo (`DialogoDiferido = lazy(cargarDialogo)`), evitando que `useMemo` recree el wrapper al suspender y entre en ciclo infinito.
   - Antes de la primera apertura (`!haAbiertoRef.current`) devuelve `null` para no disparar la carga anticipada fuera del marco; tras abrir una vez, `DialogoInterno` permanece montado recibiendo `abierto={false}` al cerrar, conservando la animación de salida y `finalFocus`.

2. **Precarga en reposo solo en sesiones autenticadas (`web/src/lib/ui/MarcoApp.tsx`)**:
   - `MarcoApp` llama `precargarDialogo()` en `requestIdleCallback` (con respaldo `setTimeout(..., 150)`) tras montar el marco.
   - Las rutas públicas `/s/$token` (`VistaPublica.tsx`) y `/entrar` no montan `MarcoApp`, por lo que no precargan el chunk del diálogo.

3. **Respaldo accesible ante fallo de red (`AvisoFalloDialogo` en `web/src/lib/ui/Dialogo.tsx`)**:
   - Si falla la descarga del chunk, `LimiteErrorDialogo` muestra un `role="alertdialog"` con `aria-modal="true"` usando los tokens del sistema (`bg-velo`, `rounded-modal`, `border-borde`, `bg-tarjeta`, `shadow-modal`, `text-titulo-tarjeta`, `text-cuerpo`).
   - No monta `children` ni ejecuta acciones de confirmación sin confirmar.
   - Ofrece «Reintentar» (que limpia `promesaCarga`, reemplaza `DialogoDiferido` y reintenta la carga) y «Cerrar», atrapa `Tab` / `Shift+Tab` dentro del diálogo y devuelve el foco a `devolverFoco` al pulsar `Escape`, «Cerrar» o el fondo.

4. **Pruebas y documentación**:
   - `web/src/lib/ui/Dialogo.test.tsx`: 5 pruebas nuevas (primera apertura lenta, fallo y reintento sin ejecutar confirmación, trampa de foco `Tab` + retorno de foco con `Esc` y «Cerrar» en el aviso de fallo, foco inicial/retorno en el diálogo real, y 20 ciclos de abrir/cerrar montando `DialogoInterno` una sola vez).
   - `web/src/salida-del-build.test.ts`: nueva prueba `X2` comprobando que `bundlePrincipal(trozos)` no contiene `DialogoInterno` ni `shadcn/dialog` y que ambos van en un chunk aparte.
   - Esperas asíncronas (`findBy…`) en pruebas que abren diálogo por primera vez: `BitacoraViaje.test.tsx`, `ColaIncidencias.test.tsx`, `MisSolicitudes.test.tsx`, `RegistrarIncidencia.test.tsx`, `RevisarSolicitudes.test.tsx` y `guardarMonitoreo.test.tsx`.
   - `docs/conventions.md`: nota indicando que los componentes nuevos deben importar `Dialogo` y nunca `DialogoInterno.tsx`.

## Tamaño del paquete principal (`vite build`)

- **Antes de X2**: `dist/assets/index-C1WK707K.js` = **492.99 kB** (`gzip: 160.88 kB`)
- **Después de X2**: `dist/assets/index-BT91qKr7.js` = **456.70 kB** (`gzip: 149.46 kB`)
- **Ahorro en el principal**: **−36.29 kB** (`DialogoInterno` 7.90 kB + `useScrollLock` 29.83 kB en chunks aparte).

## Verificación ejecutada

- `timeout 600 pnpm --dir web test`: **98 archivos pasaron, 1026 pruebas pasaron, 0 fallaron**.
- `pnpm --dir web typecheck`: **0 errores**.
- `pnpm --dir web lint` (`oxlint --deny-warnings`): **0 advertencias, 0 errores**.
- `pnpm --dir web build`: **OK** (456.70 kB principal).
- `E2E_PUERTO=4186 timeout 1500 pnpm --dir web test:e2e`: **446 pasaron, 38 omitidas (`skipped`), 0 fallaron** (12.5m).
- Capturas `.png` de otras features restauradas con `git restore`.
- **5 mutaciones sobre `Dialogo.tsx` contra `Dialogo.test.tsx`**: **5/5 muertas** (`!abierto` al cerrar, no reemplazar `DialogoDiferido` en `reintentarDialogo`, ignorar `Escape`, quitar trampa de `Tab`, no devolver foco en `cerrarDesdeFallo`).

import { fileURLToPath } from "node:url";

import { defineConfig } from "vite";

import base from "../vite.config.ts";

// Configuración de Vite solo para las pruebas de navegador: misma aplicación
// que en desarrollo, pero con `@clerk/react` y `@clerk/localizations`
// sustituidos por los stubs de esta carpeta (sin red real a Clerk) y en el
// puerto configurable con `E2E_PUERTO` (4173 por omisión). La configuración de desarrollo no se toca.
const puerto = Number(process.env.E2E_PUERTO ?? 4173) || 4173;
const aliasBase = fileURLToPath(new URL("../src", import.meta.url));

export default defineConfig({
  ...base,
  cacheDir: "node_modules/.vite-e2e",
  // El router separa las pantallas en módulos. Descubrirlas desde el arranque
  // evita dos versiones de la caché de React al abrir rutas en paralelo.
  optimizeDeps: { entries: ["index.html", "src/routes/**/*.tsx"] },
  envDir: false,
  resolve: {
    alias: [
      {
        find: /^@clerk\/react$/,
        replacement: fileURLToPath(new URL("./clerk-stub.tsx", import.meta.url)),
      },
      {
        find: /^@clerk\/localizations$/,
        replacement: fileURLToPath(new URL("./localizaciones-stub.ts", import.meta.url)),
      },
      { find: /^@\//, replacement: `${aliasBase}/` },
      { find: "@", replacement: aliasBase },
    ],
  },
  server: {
    ...base.server,
    host: "127.0.0.1",
    port: puerto,
    strictPort: true,
    hmr: false,
  },
});

import { fileURLToPath } from "node:url";

import tailwindcss from "@tailwindcss/vite";
import { tanstackRouter } from "@tanstack/router-plugin/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  // El plugin del router va antes que el de React: genera src/routeTree.gen.ts.
  plugins: [tanstackRouter({ target: "react", autoCodeSplitting: true }), react(), tailwindcss()],
  // Marcador que el servidor en Rust reemplaza por el nonce de cada respuesta (R7, R10).
  html: { cspNonce: "__TRACKER_CSP_NONCE__" },
  // `@/` → src/: lo usan los componentes que copia el CLI de shadcn
  // (web/components.json). Vitest lo hereda.
  resolve: { alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) } },
  // Al navegador solo llega VITE_CLERK_PUBLISHABLE_KEY (migracion-auth-roles,
  // R35): con este prefijo, Vite no expone ninguna otra variable del entorno.
  // Una variable nueva para la web se agrega aquí a propósito.
  envPrefix: "VITE_CLERK_PUBLISHABLE_KEY",
  server: {
    port: 5173,
    strictPort: true,
    // La API (cargo run) escucha en API_ADDR, por defecto 127.0.0.1:8080.
    proxy: { "/api": "http://127.0.0.1:8080" },
  },
  test: {
    environment: "node",
    // Evita que los montajes simultáneos de happy-dom y las pruebas de la API
    // agoten el tiempo de espera del router cuando se verifican dos ramas.
    maxWorkers: 4,
    include: ["src/**/*.test.ts", "src/**/*.test.tsx"],
    // Vitest deja vacío todo CSS que no esté aquí, también con `?raw`.
    // lib/ui/tokens.ts lee tokens.css con `?raw` (sistema-de-diseno, R29).
    css: { include: [/\/styles\/tokens\.css/] },
  },
});

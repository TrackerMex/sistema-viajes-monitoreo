import { fileURLToPath } from "node:url";

import { defineConfig } from "vite";

import base from "../vite.config.ts";
import { identidadLocal } from "./identidad.ts";

const ruta = (archivo: string) => fileURLToPath(new URL(archivo, import.meta.url));

// Exclusivo de scripts/tracker-local. La configuración normal nunca importa
// el emisor de desarrollo y sigue incluyendo el SDK oficial de Clerk.
export default defineConfig(({ command }) => {
  if (command !== "serve") throw new Error("El entorno local no genera artefactos.");
  return {
    ...base,
    envDir: false,
    cacheDir: "node_modules/.vite-local",
    optimizeDeps: { entries: ["index.html", "src/routes/**/*.tsx"] },
    plugins: [identidadLocal(), ...(base.plugins ?? [])],
    resolve: {
      alias: {
        "@": ruta("../src"),
        "@clerk/react": ruta("./clerk-local.tsx"),
        "@clerk/localizations": ruta("./localizaciones.ts"),
      },
    },
    server: {
      host: "127.0.0.1",
      port: 5174,
      strictPort: true,
      cors: false,
      proxy: { "/api/v2": "http://127.0.0.1:8181" },
    },
  };
});

import { fileURLToPath } from "node:url";

import { defineConfig } from "vite";

import base from "../vite.config.ts";
import { identidadLocal } from "./identidad.ts";

const ruta = (archivo: string) => fileURLToPath(new URL(archivo, import.meta.url));

// Exclusivo de scripts/tracker-local. La configuración normal nunca importa
// el emisor de desarrollo y sigue incluyendo el SDK oficial de Clerk.
export default defineConfig(({ command, mode }) => {
  if (command !== "serve") throw new Error("El entorno local no genera artefactos.");
  const monitoreo = mode === "monitoreo";
  const puerto = monitoreo ? 5175 : 5174;
  const api = monitoreo ? 8182 : 8181;
  return {
    ...base,
    envDir: false,
    cacheDir: monitoreo ? "node_modules/.vite-monitoreo" : "node_modules/.vite-local",
    optimizeDeps: { entries: ["index.html", "src/routes/**/*.tsx"] },
    plugins: [identidadLocal(puerto), ...(base.plugins ?? [])],
    resolve: {
      alias: {
        "@": ruta("../src"),
        "@clerk/react": ruta("./clerk-local.tsx"),
        "@clerk/localizations": ruta("./localizaciones.ts"),
      },
    },
    server: {
      host: "127.0.0.1",
      port: puerto,
      strictPort: true,
      cors: false,
      proxy: { "/api/v2": "http://127.0.0.1:" + api },
    },
  };
});

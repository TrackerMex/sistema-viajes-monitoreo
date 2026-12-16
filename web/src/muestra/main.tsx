// La muestra del sistema visual (sistema-de-diseno, R35): solo con `pnpm dev`
// en /muestra.html. `vite build` construye solo index.html (R36).
import "@fontsource-variable/inter/wght.css";
import "../styles.css";

import { RouterProvider } from "@tanstack/react-router";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { crearRouterDeMuestra } from "./router";

const raiz = document.getElementById("muestra");
if (!raiz) {
  throw new Error("muestra.html no tiene el elemento #muestra");
}

createRoot(raiz).render(
  <StrictMode>
    <RouterProvider router={crearRouterDeMuestra()} />
  </StrictMode>,
);

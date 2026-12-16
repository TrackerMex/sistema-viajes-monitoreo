import { QueryClient } from "@tanstack/react-query";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { Aplicacion } from "./lib/auth/aplicacion";
import { crearRouter } from "./router";
// Inter (eje wght, 100–900) desde la salida del build (sistema-de-diseno, R5).
import "@fontsource-variable/inter/wght.css";
import "./styles.css";

const queryClient = new QueryClient();
const router = crearRouter(queryClient);

const raiz = document.getElementById("app");
if (!raiz) {
  throw new Error("index.html no tiene el elemento #app");
}

createRoot(raiz).render(
  <StrictMode>
    <Aplicacion
      clavePublicable={import.meta.env.VITE_CLERK_PUBLISHABLE_KEY ?? ""}
      router={router}
      queryClient={queryClient}
    />
  </StrictMode>,
);

import { QueryClient } from "@tanstack/react-query";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { Aplicacion } from "./lib/auth/aplicacion";
import { crearRouter } from "./router";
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

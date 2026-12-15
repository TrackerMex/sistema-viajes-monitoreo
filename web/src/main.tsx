import { esMX } from "@clerk/localizations";
import { ClerkProvider } from "@clerk/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { RouterProvider, createRouter } from "@tanstack/react-router";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { routeTree } from "./routeTree.gen";
import "./styles.css";

const queryClient = new QueryClient();
const router = createRouter({ routeTree, context: { queryClient } });

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router;
  }
}

const raiz = document.getElementById("app");
if (!raiz) {
  throw new Error("index.html no tiene el elemento #app");
}

const clavePublicable = import.meta.env.VITE_CLERK_PUBLISHABLE_KEY ?? "";

createRoot(raiz).render(
  <StrictMode>
    <ClerkProvider
      publishableKey={clavePublicable}
      localization={esMX}
      appearance={{ variables: { colorPrimary: "#5B41F2" } }}
    >
      <QueryClientProvider client={queryClient}>
        <RouterProvider router={router} />
      </QueryClientProvider>
    </ClerkProvider>
  </StrictMode>,
);

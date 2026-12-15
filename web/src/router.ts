import type { QueryClient } from "@tanstack/react-query";
import { createRouter, type RouterHistory } from "@tanstack/react-router";

import { SIN_SESION } from "./lib/auth/estado";
import { routeTree } from "./routeTree.gen";

/** El router de la web. `history` solo lo pasan las pruebas (en memoria). */
export function crearRouter(queryClient: QueryClient, history?: RouterHistory) {
  return createRouter({
    routeTree,
    // `Aplicacion` pone el estado real de la sesión al montar el router.
    context: { queryClient, auth: SIN_SESION },
    ...(history ? { history } : {}),
  });
}

declare module "@tanstack/react-router" {
  interface Register {
    router: ReturnType<typeof crearRouter>;
  }
}

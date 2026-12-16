import type { QueryClient } from "@tanstack/react-query";
import { createRouter, type RouterHistory } from "@tanstack/react-router";

import { SIN_SESION } from "./lib/auth/estado";
import { CargandoSesion } from "./lib/auth/pantallas";
import { routeTree } from "./routeTree.gen";

/** El router de la web. `history` solo lo pasan las pruebas (en memoria). */
export function crearRouter(queryClient: QueryClient, history?: RouterHistory) {
  // Al volver a la ventana o recuperar la conexión solo la fase se adelanta
  // a las guardas. Una copia distinta puede traer otros permisos (R24).
  const opciones = queryClient.getDefaultOptions();
  queryClient.setDefaultOptions({
    ...opciones,
    queries: { ...opciones.queries, refetchOnWindowFocus: false, refetchOnReconnect: false },
  });
  return createRouter({
    routeTree,
    // `Aplicacion` pone el estado real de la sesión al montar el router.
    context: { queryClient, auth: SIN_SESION },
    // Mientras una ruta espera su sesión se ve el espacio reservado, desde el
    // primer momento y sin mínimo (R32).
    defaultPendingComponent: CargandoSesion,
    defaultPendingMs: 0,
    defaultPendingMinMs: 0,
    ...(history ? { history } : {}),
  });
}

declare module "@tanstack/react-router" {
  interface Register {
    router: ReturnType<typeof crearRouter>;
  }
}

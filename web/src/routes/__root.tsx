import type { QueryClient } from "@tanstack/react-query";
import { Outlet, createRootRouteWithContext, redirect } from "@tanstack/react-router";

import type { EstadoDeAuth } from "../lib/auth/estado";

export interface ContextoDeRutas {
  queryClient: QueryClient;
  auth: EstadoDeAuth;
}

export const Route = createRootRouteWithContext<ContextoDeRutas>()({
  // Sin sesión de Clerk, toda ruta salvo /entrar lleva a /entrar (R26).
  beforeLoad: ({ context, location }) => {
    if (location.pathname !== "/entrar" && !context.auth.conSesion) {
      throw redirect({ to: "/entrar", search: { redirect: location.href } });
    }
  },
  component: Outlet,
});

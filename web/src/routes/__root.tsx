import type { QueryClient } from "@tanstack/react-query";
import { Outlet, createRootRouteWithContext, redirect } from "@tanstack/react-router";

import type { EstadoDeAuth } from "../lib/auth/estado";

export interface ContextoDeRutas {
  queryClient: QueryClient;
  auth: EstadoDeAuth;
}

export const Route = createRootRouteWithContext<ContextoDeRutas>()({
  // Sin sesión de Clerk, toda ruta salvo /entrar y el enlace público lleva
  // a /entrar (R26; /s/<token> es pública y no consulta Clerk, R18 de la 19).
  beforeLoad: ({ context, location }) => {
    if (
      location.pathname !== "/entrar" &&
      !location.pathname.startsWith("/s/") &&
      !context.auth.conSesion
    ) {
      throw redirect({ to: "/entrar", search: { redirect: location.href } });
    }
  },
  component: Outlet,
});

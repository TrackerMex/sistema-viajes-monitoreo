import type { QueryClient } from "@tanstack/react-query";
import { Outlet, createRootRouteWithContext } from "@tanstack/react-router";

export interface ContextoDeRutas {
  queryClient: QueryClient;
}

export const Route = createRootRouteWithContext<ContextoDeRutas>()({
  component: Outlet,
});

import { Outlet, createFileRoute } from "@tanstack/react-router";

// Layout de las rutas del centro de monitoreo (admin y monitorista).
export const Route = createFileRoute("/_monitoreo")({
  component: Outlet,
});

import { Outlet, createFileRoute } from "@tanstack/react-router";

import { cargarSesion } from "../lib/auth/sesion";

// Layout de las rutas del centro de monitoreo (admin y monitorista).
export const Route = createFileRoute("/_monitoreo")({
  beforeLoad: async ({ context }) => ({ sesion: await cargarSesion(context) }),
  component: Outlet,
});

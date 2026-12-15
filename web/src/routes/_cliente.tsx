import { Outlet, createFileRoute } from "@tanstack/react-router";

import { cargarSesion } from "../lib/auth/sesion";

// Layout de las rutas de los clientes (cliente_editor y cliente_lector).
export const Route = createFileRoute("/_cliente")({
  beforeLoad: async ({ context }) => ({ sesion: await cargarSesion(context) }),
  component: Outlet,
});

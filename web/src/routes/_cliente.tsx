import { Outlet, createFileRoute } from "@tanstack/react-router";

// Layout de las rutas de los clientes (cliente_editor y cliente_lector).
export const Route = createFileRoute("/_cliente")({
  component: Outlet,
});

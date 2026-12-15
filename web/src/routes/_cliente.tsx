import { Outlet, createFileRoute } from "@tanstack/react-router";

import { ErrorDeRuta, exigirGrupo } from "../lib/auth/guardas";

// Layout de las rutas de los clientes (cliente_editor y cliente_lector).
export const Route = createFileRoute("/_cliente")({
  beforeLoad: ({ context }) => exigirGrupo(context, "cliente"),
  component: Outlet,
  errorComponent: ErrorDeRuta,
});

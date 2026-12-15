import { Outlet, createFileRoute } from "@tanstack/react-router";

import { ErrorDeRuta, exigirGrupo } from "../lib/auth/guardas";

// Layout de las rutas del centro de monitoreo (admin y monitorista).
export const Route = createFileRoute("/_monitoreo")({
  beforeLoad: ({ context }) => exigirGrupo(context, "monitoreo"),
  component: Outlet,
  errorComponent: ErrorDeRuta,
});

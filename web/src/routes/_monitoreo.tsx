import { Outlet, createFileRoute, type ErrorComponentProps } from "@tanstack/react-router";

import { AvisoDeGrupo, SinPermiso, exigirGrupo } from "../lib/auth/guardas";

// Layout de las rutas del centro de monitoreo (admin y monitorista).
export const Route = createFileRoute("/_monitoreo")({
  beforeLoad: ({ context }) => exigirGrupo(context, "monitoreo"),
  component: Outlet,
  errorComponent: ErrorDelLayout,
});

function ErrorDelLayout({ error }: ErrorComponentProps) {
  if (error instanceof SinPermiso) return <AvisoDeGrupo grupo={error.grupo} />;
  throw error;
}

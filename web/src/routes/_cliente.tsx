import { Outlet, createFileRoute, type ErrorComponentProps } from "@tanstack/react-router";

import { AvisoDeGrupo, SinPermiso, exigirGrupo } from "../lib/auth/guardas";

// Layout de las rutas de los clientes (cliente_editor y cliente_lector).
export const Route = createFileRoute("/_cliente")({
  beforeLoad: ({ context }) => exigirGrupo(context, "cliente"),
  component: Outlet,
  errorComponent: ErrorDelLayout,
});

function ErrorDelLayout({ error }: ErrorComponentProps) {
  if (error instanceof SinPermiso) return <AvisoDeGrupo grupo={error.grupo} />;
  throw error;
}

// migracion-portal-cliente (15, parte D, R65–R66): ruta delgada de
// «Unidades» sobre `PantallaUnidades` (la composición vive en lib/ui/portal).
import { createFileRoute } from "@tanstack/react-router";

import { PantallaUnidades } from "../../lib/ui/portal/PantallaUnidades";

export const Route = createFileRoute("/_cliente/unidades")({
  component: Unidades,
});

function Unidades() {
  const {
    auth: { api },
    sesion,
  } = Route.useRouteContext();
  return <PantallaUnidades api={api} rol={sesion.rol} clientes={sesion.clientes} />;
}

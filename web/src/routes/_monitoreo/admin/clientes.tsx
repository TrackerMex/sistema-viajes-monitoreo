// migracion-administracion, R2, R20, R21 y R22: ruta delgada de Clientes.
// La vista vive en lib/ui/admin/VistaClientes para que este archivo solo
// exporte `Route` y el divisor saque Clientes del paquete principal (R32).
import { createFileRoute } from "@tanstack/react-router";

import { VistaClientesAdmin } from "../../../lib/ui/admin/VistaClientes";

export const Route = createFileRoute("/_monitoreo/admin/clientes")({
  component: ClientesRuta,
});

function ClientesRuta() {
  const {
    auth: { api },
  } = Route.useRouteContext();
  return <VistaClientesAdmin api={api} />;
}

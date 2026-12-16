// migracion-administracion, R4, R20 y R22: ruta delgada del resumen. La
// vista vive en lib/ui/admin/VistaResumen para que este archivo solo exporte
// `Route` y el divisor saque el resumen del paquete principal (R32).
import { createFileRoute } from "@tanstack/react-router";

import { VistaResumenAdmin } from "../../../lib/ui/admin/VistaResumen";

export const Route = createFileRoute("/_monitoreo/admin/")({
  component: ResumenAdminRuta,
});

function ResumenAdminRuta() {
  const {
    auth: { api },
  } = Route.useRouteContext();
  return <VistaResumenAdmin api={api} />;
}

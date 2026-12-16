// migracion-portal-cliente (15, parte D, R67): ruta delgada de «Contactos de
// monitoreo» sobre `PantallaContactos` (la composición vive en lib/ui/portal).
import { createFileRoute } from "@tanstack/react-router";

import { PantallaContactos } from "../../lib/ui/portal/PantallaContactos";

export const Route = createFileRoute("/_cliente/contactos")({
  component: Contactos,
});

function Contactos() {
  const {
    auth: { api },
    sesion,
  } = Route.useRouteContext();
  return <PantallaContactos api={api} rol={sesion.rol} clientes={sesion.clientes} />;
}

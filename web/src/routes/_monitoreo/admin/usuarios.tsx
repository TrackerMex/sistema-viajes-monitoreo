// migracion-administracion (14), R3, R7, R9, R11, R12, R20-R24: ruta
// delgada de Usuarios. La vista vive en lib/ui/admin/VistaUsuarios para que
// este archivo solo exporte `Route` y el divisor saque Usuarios del paquete
// principal (R32). La guarda de admin y el aviso de solo lectura del layout
// los pone _monitoreo/admin.tsx.
import { createFileRoute } from "@tanstack/react-router";

import { VistaUsuariosAdmin } from "../../../lib/ui/admin/VistaUsuarios";

export const Route = createFileRoute("/_monitoreo/admin/usuarios")({
  component: UsuariosRuta,
});

function UsuariosRuta() {
  const {
    sesion,
    auth: { api },
  } = Route.useRouteContext();
  return <VistaUsuariosAdmin api={api} correoActor={sesion.correo} />;
}

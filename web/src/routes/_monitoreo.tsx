import { Outlet, createFileRoute } from "@tanstack/react-router";

import { ErrorDeRuta, exigirGrupo } from "../lib/auth/guardas";
import { Confirmaciones } from "../lib/ui/Toast";
import { MarcoDeUsuario } from "../lib/auth/marco";

// Layout de las rutas del centro de monitoreo (admin y monitorista).
export const Route = createFileRoute("/_monitoreo")({
  beforeLoad: ({ context }) => exigirGrupo(context, "monitoreo"),
  component: Layout,
  errorComponent: ErrorDeRuta,
});

function Layout() {
  const { sesion, auth } = Route.useRouteContext();
  return (
    <Confirmaciones key={auth.idSesion}>
      <MarcoDeUsuario
        grupo="monitoreo"
        administrador={sesion.rol === "admin"}
        nombre={sesion.nombre}
        auth={auth}
      >
        <Outlet />
      </MarcoDeUsuario>
    </Confirmaciones>
  );
}

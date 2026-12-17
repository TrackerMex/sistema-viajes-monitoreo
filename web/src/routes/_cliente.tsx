import { Outlet, createFileRoute } from "@tanstack/react-router";

import { ErrorDeRuta, exigirGrupo } from "../lib/auth/guardas";
import { Confirmaciones } from "../lib/ui/Toast";
import { MarcoDeUsuario } from "../lib/auth/marco";

// Layout de las rutas de los clientes (cliente_editor y cliente_lector).
export const Route = createFileRoute("/_cliente")({
  beforeLoad: ({ context }) => exigirGrupo(context, "cliente"),
  component: Layout,
  errorComponent: ErrorDeRuta,
});

function Layout() {
  const { sesion, auth } = Route.useRouteContext();
  return (
    <MarcoDeUsuario
      grupo="cliente"
      esEditor={sesion.rol === "cliente_editor"}
      nombre={sesion.nombre}
      auth={auth}
    >
      <Confirmaciones key={auth.idSesion}>
        <Outlet />
      </Confirmaciones>
    </MarcoDeUsuario>
  );
}

import { createFileRoute } from "@tanstack/react-router";

import { Boton } from "../lib/ui/Boton";
import { PantallaDePaso } from "../lib/ui/PantallaDePaso";

// Sesión de Clerk sin rol en Tracker (R30): sin enlaces a otras rutas.
export const Route = createFileRoute("/sin-acceso")({
  component: SinAcceso,
});

function SinAcceso() {
  const { auth } = Route.useRouteContext();
  return (
    <PantallaDePaso>
      <div className="flex flex-col gap-3">
        <h1 className="text-titulo-pagina font-medium text-texto wrap-break-word">
          Tu cuenta no tiene acceso
        </h1>
        <p className="text-cuerpo text-texto-2">
          Iniciaste sesión, pero tu cuenta todavía no tiene un rol en Tracker. Pide a un
          administrador de monitoreo que la revise.
        </p>
      </div>
      <div className="flex flex-wrap gap-3">
        <Boton onClick={() => void auth.cerrarSesion()}>Cerrar sesión</Boton>
      </div>
    </PantallaDePaso>
  );
}

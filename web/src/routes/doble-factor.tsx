import { createFileRoute } from "@tanstack/react-router";

import { Boton } from "../lib/ui/Boton";
import { PantallaDePaso } from "../lib/ui/PantallaDePaso";

// Monitoreo sin segundo factor en su sesión (R31): la API responde 403
// doble_factor_requerido hasta que lo active y vuelva a entrar.
export const Route = createFileRoute("/doble-factor")({
  component: DobleFactor,
});

function DobleFactor() {
  const { auth } = Route.useRouteContext();
  return (
    <PantallaDePaso>
      <div className="flex flex-col gap-3">
        <h1 className="text-titulo-pagina font-medium text-texto wrap-break-word">
          Activa el doble factor
        </h1>
        <p className="text-cuerpo text-texto-2">
          Tu rol ve los viajes de todos los clientes, así que tu cuenta pide un segundo paso al
          iniciar sesión. Actívalo, cierra sesión y vuelve a entrar.
        </p>
      </div>
      <div className="flex flex-wrap gap-3">
        <Boton onClick={() => auth.abrirSeguridad()}>Activar doble factor</Boton>
        <Boton variante="borde" onClick={() => void auth.cerrarSesion()}>
          Volver a entrar
        </Boton>
      </div>
    </PantallaDePaso>
  );
}

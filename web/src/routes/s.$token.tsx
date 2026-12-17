// Vista pública del enlace de seguimiento (19, R7–R10, R15–R18): sin sesión,
// sin Clerk y sin consultar la fase. El título de la pestaña no lleva datos
// del viaje; `noindex` y `referrer` salen en el head que React 19 eleva.
// La vista vive en `lib/ui/VistaPublica`: esta ruta solo exporta `Route`
// para que el code-splitting la deje en su propio chunk.
import { createFileRoute } from "@tanstack/react-router";

import { VistaPublica } from "../lib/ui/VistaPublica";

export const Route = createFileRoute("/s/$token")({
  component: VistaDeRuta,
});

function VistaDeRuta() {
  const { token } = Route.useParams();
  return <VistaPublica token={token} />;
}

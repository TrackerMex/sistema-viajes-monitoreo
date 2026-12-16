import { createFileRoute } from "@tanstack/react-router";

import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";

// Ruta de paso: la pantalla llega con pantalla-mis-viajes.
export const Route = createFileRoute("/_cliente/mis-viajes")({
  component: MisViajes,
});

function MisViajes() {
  return <EncabezadoPagina titulo="Mis viajes" descripcion="En preparación." />;
}

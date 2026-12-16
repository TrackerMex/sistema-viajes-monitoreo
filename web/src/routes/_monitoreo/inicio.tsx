import { createFileRoute } from "@tanstack/react-router";

import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";

// Ruta de paso: la pantalla llega con pantalla-inicio.
export const Route = createFileRoute("/_monitoreo/inicio")({
  component: Inicio,
});

function Inicio() {
  return <EncabezadoPagina titulo="Inicio" descripcion="En preparación." />;
}

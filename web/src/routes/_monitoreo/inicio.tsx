import { createFileRoute } from "@tanstack/react-router";

// Ruta de paso: la pantalla llega con pantalla-inicio.
export const Route = createFileRoute("/_monitoreo/inicio")({
  component: Inicio,
});

function Inicio() {
  return (
    <main className="p-6">
      <h1 className="text-titulo-pagina font-normal">Inicio</h1>
      <p>En preparación.</p>
    </main>
  );
}

import { createFileRoute } from "@tanstack/react-router";

// Ruta de paso: la pantalla llega con pantalla-mis-viajes.
export const Route = createFileRoute("/_cliente/mis-viajes")({
  component: MisViajes,
});

function MisViajes() {
  return (
    <main className="p-6">
      <h1 className="text-titulo-pagina font-normal">Mis viajes</h1>
      <p>En preparación.</p>
    </main>
  );
}

import { createFileRoute } from "@tanstack/react-router";

export const Route = createFileRoute("/")({
  component: Inicio,
});

// Ruta técnica de migracion-preparacion: las pantallas llegan con sus
// features, sobre el sistema visual de sistema-de-diseno.
function Inicio() {
  return (
    <main>
      <h1>Tracker</h1>
      <p>La nueva versión está en preparación.</p>
    </main>
  );
}

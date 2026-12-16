import { createFileRoute } from "@tanstack/react-router";

// Sesión de Clerk sin rol en Tracker (R30): sin enlaces a otras rutas.
export const Route = createFileRoute("/sin-acceso")({
  component: SinAcceso,
});

function SinAcceso() {
  const { auth } = Route.useRouteContext();
  return (
    <main className="mx-auto max-w-prose p-6">
      <h1 className="text-titulo-pagina font-normal">Tu cuenta no tiene acceso</h1>
      <p className="mt-2">
        Iniciaste sesión, pero tu cuenta todavía no tiene un rol en Tracker. Pide a un administrador
        de monitoreo que la revise.
      </p>
      <button
        type="button"
        className="mt-4 min-h-11 rounded-pildora border px-4"
        onClick={() => void auth.cerrarSesion()}
      >
        Cerrar sesión
      </button>
    </main>
  );
}

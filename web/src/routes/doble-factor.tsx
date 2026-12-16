import { createFileRoute } from "@tanstack/react-router";

// Monitoreo sin segundo factor en su sesión (R31): la API responde 403
// doble_factor_requerido hasta que lo active y vuelva a entrar.
export const Route = createFileRoute("/doble-factor")({
  component: DobleFactor,
});

function DobleFactor() {
  const { auth } = Route.useRouteContext();
  return (
    <main className="mx-auto max-w-prose p-6">
      <h1 className="text-titulo-pagina font-normal">Activa el doble factor</h1>
      <p className="mt-2">
        Tu rol ve los viajes de todos los clientes, así que tu cuenta pide un segundo paso al
        iniciar sesión. Actívalo, cierra sesión y vuelve a entrar.
      </p>
      <div className="mt-4 flex flex-wrap gap-2">
        <button
          type="button"
          className="min-h-11 rounded-pildora border px-4 font-semibold"
          onClick={() => auth.abrirSeguridad()}
        >
          Activar doble factor
        </button>
        <button
          type="button"
          className="min-h-11 rounded-pildora border px-4"
          onClick={() => void auth.cerrarSesion()}
        >
          Volver a entrar
        </button>
      </div>
    </main>
  );
}

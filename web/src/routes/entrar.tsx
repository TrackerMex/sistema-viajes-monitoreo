import { SignIn } from "@clerk/react";
import { createFileRoute, redirect } from "@tanstack/react-router";

import { esRutaPropia } from "../lib/auth/redireccion";

interface BusquedaDeEntrar {
  /** La ruta pedida antes de iniciar sesión (R26). */
  redirect?: string | undefined;
}

export const Route = createFileRoute("/entrar")({
  validateSearch: (busqueda: Record<string, unknown>): BusquedaDeEntrar => {
    const pedida = busqueda["redirect"];
    // Explícito: si no, queda el valor crudo que pasa por la ruta raíz.
    return { redirect: typeof pedida === "string" && esRutaPropia(pedida) ? pedida : undefined };
  },
  // Con sesión, /entrar sobra: vuelve a la ruta pedida.
  beforeLoad: ({ context, search }) => {
    if (context.auth.conSesion) {
      throw redirect({ href: search.redirect ?? "/" });
    }
  },
  component: Entrar,
});

function Entrar() {
  const { redirect: pedida } = Route.useSearch();
  return (
    <main className="grid min-h-dvh place-items-center p-4">
      <h1 className="sr-only">Iniciar sesión</h1>
      <SignIn routing="hash" forceRedirectUrl={pedida ?? "/"} />
    </main>
  );
}

import { SignIn } from "@clerk/react";
import { createFileRoute, redirect } from "@tanstack/react-router";

import { esRutaPropia } from "../lib/auth/redireccion";

interface BusquedaDeEntrar {
  /** La ruta pedida antes de iniciar sesión (R26). */
  redirect?: string | undefined;
  /** La API respondió 401 y se cerró la sesión (R27). */
  aviso?: "sesion_vencida" | undefined;
}

export const Route = createFileRoute("/entrar")({
  validateSearch: (busqueda: Record<string, unknown>): BusquedaDeEntrar => {
    const pedida = busqueda["redirect"];
    // Explícito: si no, queda el valor crudo que pasa por la ruta raíz.
    return {
      redirect: typeof pedida === "string" && esRutaPropia(pedida) ? pedida : undefined,
      aviso: busqueda["aviso"] === "sesion_vencida" ? "sesion_vencida" : undefined,
    };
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
  const { redirect: pedida, aviso } = Route.useSearch();
  return (
    <main className="grid min-h-dvh place-items-center p-4">
      <h1 className="sr-only">Iniciar sesión</h1>
      {aviso === "sesion_vencida" && (
        <p role="alert">Tu sesión no es válida o ya venció. Vuelve a iniciar sesión.</p>
      )}
      <SignIn routing="hash" forceRedirectUrl={pedida ?? "/"} />
    </main>
  );
}

// La web con Clerk (migracion-auth-roles, R26–R34): el proveedor de Clerk, la
// caché de TanStack Query y el router, con el estado de la sesión en el
// contexto del router.
import { esMX } from "@clerk/localizations";
import { ClerkProvider, useAuth, useClerk } from "@clerk/react";
import { QueryClientProvider, type QueryClient } from "@tanstack/react-query";
import { RouterProvider } from "@tanstack/react-router";
import { useEffect, useMemo } from "react";

import type { crearRouter } from "../../router";
import { crearClienteApi } from "./api";
import type { EstadoDeAuth } from "./estado";
import { CargandoSesion } from "./pantallas";

type Router = ReturnType<typeof crearRouter>;

/** `--color-acento` de docs/visual-direction.md. */
export const COLOR_ACENTO = "#5B41F2";

export interface PropsDeAplicacion {
  /** `VITE_CLERK_PUBLISHABLE_KEY`. */
  clavePublicable: string;
  router: Router;
  queryClient: QueryClient;
  /** Recarga la página («Reintentar» cuando Clerk no carga). */
  recargar?: () => void;
}

export function Aplicacion({ clavePublicable, router, queryClient }: PropsDeAplicacion) {
  return (
    <ClerkProvider
      publishableKey={clavePublicable}
      localization={esMX}
      appearance={{ variables: { colorPrimary: COLOR_ACENTO } }}
      signInUrl="/entrar"
      afterSignOutUrl="/entrar"
      routerPush={(destino) => router.navigate({ href: destino })}
      routerReplace={(destino) => router.navigate({ href: destino, replace: true })}
    >
      <QueryClientProvider client={queryClient}>
        <ConSesion router={router} queryClient={queryClient} />
      </QueryClientProvider>
    </ClerkProvider>
  );
}

function ConSesion({ router, queryClient }: { router: Router; queryClient: QueryClient }) {
  const { isLoaded, isSignedIn, sessionId, getToken, signOut } = useAuth();
  const clerk = useClerk();
  // Un estado por sesión de Clerk: al cerrar o al entrar de nuevo se crea otro.
  const auth = useMemo<EstadoDeAuth>(() => {
    let cerrada = false;
    const cerrar = async (aviso?: "sesion_vencida") => {
      cerrada = true;
      queryClient.clear();
      await signOut();
      void router.navigate({ to: "/entrar", search: aviso ? { aviso } : {}, replace: true });
    };
    return {
      get conSesion() {
        return !cerrada && isSignedIn === true && sessionId !== null;
      },
      api: crearClienteApi({
        obtenerToken: () => getToken(),
        alPerderLaSesion: () => cerrar("sesion_vencida"),
      }),
      cerrarSesion: () => cerrar(),
      abrirSeguridad: () => clerk.openUserProfile({ __experimental_startPath: "/security" }),
    };
  }, [isSignedIn, sessionId, getToken, signOut, clerk, queryClient, router]);
  // Al entrar o salir, las rutas vuelven a decidir con la sesión nueva.
  useEffect(() => {
    void router.invalidate();
  }, [router, auth]);

  if (!isLoaded) return <CargandoSesion />;
  return <RouterProvider router={router} context={{ queryClient, auth }} />;
}

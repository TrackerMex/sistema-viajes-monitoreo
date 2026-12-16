// La web con Clerk (migracion-auth-roles, R26–R34): el proveedor de Clerk, la
// caché de TanStack Query y el router, con el estado de la sesión en el
// contexto del router.
import { esMX } from "@clerk/localizations";
import { ClerkProvider, useAuth, useClerk } from "@clerk/react";
import { QueryClientProvider, type QueryClient } from "@tanstack/react-query";
import { RouterProvider } from "@tanstack/react-router";
import { useEffect, useMemo, useState } from "react";

import type { crearRouter } from "../../router";
import { crearClienteApi } from "./api";
import { aparienciaDeClerk } from "./apariencia";
import type { EstadoDeAuth } from "./estado";
import { CargandoSesion, FallaDeClerk } from "./pantallas";

type Router = ReturnType<typeof crearRouter>;

/** Si Clerk no cargó en este tiempo, se avisa (R33). */
export const LIMITE_DE_CARGA_DE_CLERK = 10_000;

/** Los colores de Clerk salen de tokens.css (sistema-de-diseno, R29). */
const APARIENCIA = aparienciaDeClerk();

export interface PropsDeAplicacion {
  /** `VITE_CLERK_PUBLISHABLE_KEY`. */
  clavePublicable: string;
  router: Router;
  queryClient: QueryClient;
  /** Recarga la página («Reintentar» cuando Clerk no carga). */
  recargar?: () => void;
}

export function Aplicacion({
  clavePublicable,
  router,
  queryClient,
  recargar = () => window.location.reload(),
}: PropsDeAplicacion) {
  // Sin clave, ClerkProvider no puede montarse (R33).
  if (!clavePublicable) return <FallaDeClerk alReintentar={recargar} />;
  return (
    <ClerkProvider
      publishableKey={clavePublicable}
      localization={esMX}
      appearance={APARIENCIA}
      signInUrl="/entrar"
      afterSignOutUrl="/entrar"
      routerPush={(destino) => router.navigate({ href: destino })}
      routerReplace={(destino) => router.navigate({ href: destino, replace: true })}
    >
      <QueryClientProvider client={queryClient}>
        <ConSesion router={router} queryClient={queryClient} recargar={recargar} />
      </QueryClientProvider>
    </ClerkProvider>
  );
}

interface PropsDeConSesion {
  router: Router;
  queryClient: QueryClient;
  recargar: () => void;
}

function ConSesion({ router, queryClient, recargar }: PropsDeConSesion) {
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
      abrirMiCuenta: () => clerk.openUserProfile(),
      abrirSeguridad: () => clerk.openUserProfile({ __experimental_startPath: "/security" }),
    };
  }, [isSignedIn, sessionId, getToken, signOut, clerk, queryClient, router]);
  // Al entrar o salir, las rutas vuelven a decidir con la sesión nueva.
  useEffect(() => {
    void router.invalidate();
  }, [router, auth]);

  // Clerk que no termina de cargar (su script no responde): aviso a los 10 s.
  const [vencido, setVencido] = useState(false);
  useEffect(() => {
    if (isLoaded) return;
    const temporizador = setTimeout(() => setVencido(true), LIMITE_DE_CARGA_DE_CLERK);
    return () => clearTimeout(temporizador);
  }, [isLoaded]);

  if (clerk.status === "error" || (!isLoaded && vencido)) {
    return <FallaDeClerk alReintentar={recargar} />;
  }
  if (!isLoaded) return <CargandoSesion />;
  return <RouterProvider router={router} context={{ queryClient, auth }} />;
}

// Clerk en su chunk (sistema-de-diseno, R30): el único módulo de la app que
// importa @clerk/react y @clerk/localizations, además de la ruta /entrar.
// aplicacion.tsx lo carga con import(). La lógica de la sesión es la de
// migracion-auth-roles (R26–R34).
import { CSPProvider } from "@base-ui/react/csp-provider";
import { esMX } from "@clerk/localizations";
import { ClerkProvider, useAuth, useClerk } from "@clerk/react";
import { QueryClientProvider, type QueryClient } from "@tanstack/react-query";
import { RouterProvider } from "@tanstack/react-router";
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";

import type { crearRouter } from "../../router";
import { bloquearEscritura, CLAVE_FASE, ProveedorDeApi } from "../api/fase";
import { leerNonce } from "../csp";
import { crearClienteApi } from "./api";
import { aparienciaDeClerk } from "./apariencia";
import { SesionActiva, type EstadoDeAuth } from "./estado";
import { CargandoSesion, FallaDeClerk } from "./pantallas";

type Router = ReturnType<typeof crearRouter>;

/** Los colores de Clerk salen de tokens.css (sistema-de-diseno, R29). */
const APARIENCIA = aparienciaDeClerk();

export interface PropsDeConClerk {
  clavePublicable: string;
  router: Router;
  queryClient: QueryClient;
  recargar: () => void;
  /** Instante (`Date.now()`) en que se avisa si Clerk no cargó: 10 s desde el montaje (R31). */
  limite: number;
}

export function ConClerk({
  clavePublicable,
  router,
  queryClient,
  recargar,
  limite,
}: PropsDeConClerk) {
  const nonce = leerNonce();
  return (
    <ClerkProvider
      publishableKey={clavePublicable}
      localization={esMX}
      appearance={APARIENCIA}
      {...(nonce ? { nonce } : {})}
      telemetry={false}
      signInUrl="/entrar"
      afterSignOutUrl="/entrar"
      routerPush={(destino) => router.navigate({ href: destino })}
      routerReplace={(destino) => router.navigate({ href: destino, replace: true })}
    >
      <CSPProvider nonce={nonce}>
        <QueryClientProvider client={queryClient}>
          <ConSesion
            router={router}
            queryClient={queryClient}
            recargar={recargar}
            limite={limite}
          />
        </QueryClientProvider>
      </CSPProvider>
    </ClerkProvider>
  );
}

interface PropsDeConSesion {
  router: Router;
  queryClient: QueryClient;
  recargar: () => void;
  limite: number;
}

function ConSesion({ router, queryClient, recargar, limite }: PropsDeConSesion) {
  const { isLoaded, isSignedIn, sessionId, getToken, signOut } = useAuth();
  const clerk = useClerk();
  const idSesion = isSignedIn ? (sessionId ?? null) : null;
  const anterior = useRef(idSesion);
  // Un estado por sesión de Clerk: al cerrar o al entrar de nuevo se crea otro.
  const auth = useMemo<EstadoDeAuth>(() => {
    let cerrada = false;
    const cerrar = async (aviso?: "sesion_vencida") => {
      if (anterior.current !== idSesion) return;
      cerrada = true;
      queryClient.clear();
      await signOut();
      await router.navigate({ to: "/entrar", search: aviso ? { aviso } : {}, replace: true });
      queryClient.clear();
    };
    return {
      idSesion,
      get conSesion() {
        return !cerrada && isSignedIn === true && sessionId !== null;
      },
      obtenerToken: () => getToken(),
      api: crearClienteApi({
        obtenerToken: () => getToken(),
        alPerderLaSesion: () => cerrar("sesion_vencida"),
        alRevocarAcceso: (codigo) => {
          if (anterior.current !== idSesion || cerrada) return;
          queryClient.clear();
          void router.navigate({
            to: codigo === "sin_acceso" ? "/sin-acceso" : "/doble-factor",
            replace: true,
          });
        },
        alResponderSoloLectura: () => {
          if (anterior.current !== idSesion || cerrada) return;
          bloquearEscritura(queryClient);
        },
      }),
      cerrarSesion: () => cerrar(),
      abrirMiCuenta: () => clerk.openUserProfile(),
      abrirSeguridad: () => clerk.openUserProfile({ __experimental_startPath: "/security" }),
    };
  }, [idSesion, isSignedIn, sessionId, getToken, signOut, clerk, queryClient, router]);
  // Al cambiar de cuenta desde Clerk, MarcoDeUsuario deja de montar la vista
  // previa. Vaciar primero los datos y después volver a ejecutar las guardas.
  useLayoutEffect(() => {
    if (anterior.current !== idSesion) {
      anterior.current = idSesion;
      queryClient.clear();
    }
  }, [idSesion, queryClient]);

  useEffect(() => {
    void router.invalidate();
  }, [router, auth]);

  const [revision, revisar] = useState<string | null>(null);
  const revisandoSesion = revision !== null && revision === idSesion;
  useEffect(() => {
    if (!revisandoSesion) return;
    // El marco ya retiró las pantallas de la copia anterior. No conservar
    // consultas inactivas de otro rol o de clientes que ya no son suyos.
    queryClient.removeQueries({ predicate: (consulta) => consulta.queryKey[0] !== CLAVE_FASE[0] });
    let vigente = true;
    void router.invalidate({ sync: true }).finally(() => {
      if (vigente) revisar(null);
    });
    return () => {
      vigente = false;
    };
  }, [revisandoSesion, queryClient, router]);

  // Clerk que no termina de cargar (su script no responde): aviso en el límite
  // que fijó Aplicacion al montarse, con la descarga del chunk incluida.
  const [vencido, setVencido] = useState(false);
  useEffect(() => {
    if (isLoaded) return;
    const temporizador = setTimeout(() => setVencido(true), Math.max(0, limite - Date.now()));
    return () => clearTimeout(temporizador);
  }, [isLoaded, limite]);

  if (clerk.status === "error" || (!isLoaded && vencido)) {
    return <FallaDeClerk alReintentar={recargar} />;
  }
  if (!isLoaded) return <CargandoSesion />;
  return (
    <SesionActiva value={idSesion}>
      <ProveedorDeApi
        api={auth.api}
        revisandoSesion={revisandoSesion}
        alCambiarCopia={() => revisar(idSesion)}
      >
        <RouterProvider router={router} context={{ queryClient, auth }} />
      </ProveedorDeApi>
    </SesionActiva>
  );
}

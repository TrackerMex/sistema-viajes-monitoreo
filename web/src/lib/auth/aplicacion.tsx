// La web con Clerk (migracion-auth-roles, R26–R34): el proveedor de Clerk, la
// caché de TanStack Query y el router, con el estado de la sesión en el
// contexto del router. Clerk llega en un chunk aparte con import()
// (sistema-de-diseno, R30–R32): ver con-clerk.tsx.
import { QueryClientProvider, type QueryClient } from "@tanstack/react-query";
import { RouterProvider } from "@tanstack/react-router";
import { useEffect, useState } from "react";

import type { crearRouter } from "../../router";
import { esRutaDelEnlacePublico } from "../ruta-del-enlace";
import { SIN_SESION } from "./estado";
import { CargandoSesion, FallaDeClerk } from "./pantallas";

type Router = ReturnType<typeof crearRouter>;
type ModuloClerk = typeof import("./con-clerk");

/** Si Clerk no cargó en este tiempo desde el montaje, chunk incluido, se avisa (R33; R31). */
export const LIMITE_DE_CARGA_DE_CLERK = 10_000;

let promesaDeClerk: Promise<ModuloClerk> | null = null;
let clerkEnMemoria: ModuloClerk | null = null;

/** Pide el chunk de Clerk una sola vez; si falla, la siguiente llamada lo vuelve a pedir. */
export function cargarClerk(): Promise<ModuloClerk> {
  promesaDeClerk ??= import("./con-clerk").then(
    (modulo) => {
      clerkEnMemoria = modulo;
      return modulo;
    },
    (motivo: unknown) => {
      promesaDeClerk = null;
      throw motivo;
    },
  );
  return promesaDeClerk;
}

export interface PropsDeAplicacion {
  /** `VITE_CLERK_PUBLISHABLE_KEY`. */
  clavePublicable: string;
  router: Router;
  queryClient: QueryClient;
  /** Recarga la página («Reintentar» cuando Clerk no carga). */
  recargar?: () => void;
  /** Cómo llega el chunk de Clerk; las pruebas lo cambian (R30, R31). */
  cargarClerk?: () => Promise<ModuloClerk>;
}

/**
 * La ruta pública sin Clerk (19, correccion-4/H1, R18): el router monta con
 * la sesión vacía y nadie pide el chunk de Clerk ni la clave. Salir de
 * `/s/<token>` hacia otra pantalla recarga la página completa, para que el
 * arranque normal (con Clerk) tome el control desde el principio.
 */
function SinClerk({ router, queryClient }: { router: Router; queryClient: QueryClient }) {
  useEffect(
    () =>
      router.subscribe("onResolved", ({ toLocation }) => {
        if (!esRutaDelEnlacePublico(toLocation.pathname)) {
          window.location.assign(toLocation.href);
        }
      }),
    [router],
  );
  return (
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} context={{ queryClient, auth: SIN_SESION }} />
    </QueryClientProvider>
  );
}

export function Aplicacion({
  clavePublicable,
  router,
  queryClient,
  recargar = () => window.location.reload(),
  cargarClerk: cargar = cargarClerk,
}: PropsDeAplicacion) {
  // La separación se decide aquí, lo más arriba posible: en la ruta pública
  // no se pide Clerk aunque falte la clave (correccion-4/H1, R18); la misma
  // regla la usa la guarda raíz.
  const esPublica = esRutaDelEnlacePublico(router.history.location.pathname);
  // El límite de 10 s cuenta desde aquí, con la descarga del chunk (R31).
  const [limite] = useState(() => Date.now() + LIMITE_DE_CARGA_DE_CLERK);
  // Ya en memoria (p. ej. precargado), Clerk se monta en el mismo paso.
  const [modulo, setModulo] = useState(() => (cargar === cargarClerk ? clerkEnMemoria : null));
  const [falla, setFalla] = useState(false);

  useEffect(() => {
    if (esPublica || modulo || !clavePublicable) return;
    let vigente = true;
    cargar().then(
      (llegado) => vigente && setModulo(llegado),
      () => vigente && setFalla(true),
    );
    const temporizador = setTimeout(() => setFalla(true), Math.max(0, limite - Date.now()));
    return () => {
      vigente = false;
      clearTimeout(temporizador);
    };
  }, [modulo, clavePublicable, cargar, limite, esPublica]);

  if (esPublica) return <SinClerk router={router} queryClient={queryClient} />;
  // Sin clave, ClerkProvider no puede montarse y el chunk no se pide (R33; R30).
  if (!clavePublicable || falla) return <FallaDeClerk alReintentar={recargar} />;
  if (!modulo) return <CargandoSesion />;
  const { ConClerk } = modulo;
  return (
    <ConClerk
      clavePublicable={clavePublicable}
      router={router}
      queryClient={queryClient}
      recargar={recargar}
      limite={limite}
    />
  );
}

// Solo pruebas (migracion-auth-roles, R26–R34): un `@clerk/react` falso con su
// estado en memoria. Cada archivo de prueba lo usa con
//   vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);
import { useSyncExternalStore, type ReactNode } from "react";
import { vi } from "vitest";

export interface EstadoClerk {
  isLoaded: boolean;
  isSignedIn: boolean;
  sessionId: string | null;
  status: "loading" | "ready" | "degraded" | "error";
}

const INICIAL: EstadoClerk = {
  isLoaded: true,
  isSignedIn: true,
  sessionId: "sess_prueba_1",
  status: "ready",
};

let estado = INICIAL;
const oyentes = new Set<() => void>();

function poner(cambios: Partial<EstadoClerk>) {
  estado = { ...estado, ...cambios };
  for (const oyente of oyentes) oyente();
}

export const falso = {
  leer: () => estado,
  poner,
  reiniciar: () => {
    estado = INICIAL;
  },
  suscribir: (oyente: () => void) => {
    oyentes.add(oyente);
    return () => {
      oyentes.delete(oyente);
    };
  },
  getToken: vi.fn(async () => "token-de-prueba-1"),
  signOut: vi.fn(async () => {
    poner({ isSignedIn: false, sessionId: null });
  }),
  openUserProfile: vi.fn(),
  proveedor: null as null | Record<string, unknown>,
  signIn: null as null | Record<string, unknown>,
};

function useEstado() {
  return useSyncExternalStore(falso.suscribir, falso.leer);
}

export const moduloFalso = {
  ClerkProvider: (props: { children: ReactNode }) => {
    falso.proveedor = props;
    return props.children;
  },
  SignIn: (props: Record<string, unknown>) => {
    falso.signIn = props;
    return <p>Formulario de Clerk</p>;
  },
  useAuth: () => ({
    ...useEstado(),
    // Lo que diga Clerk del rol no cuenta (R28): solo GET /api/v2/auth/yo.
    sessionClaims: { metadata: { rol: "admin" } },
    getToken: falso.getToken,
    signOut: falso.signOut,
  }),
  useClerk: () => ({
    status: useEstado().status,
    openUserProfile: falso.openUserProfile,
    signOut: falso.signOut,
  }),
};

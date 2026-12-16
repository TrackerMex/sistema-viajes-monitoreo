// Stub de `@clerk/react` para las pruebas de navegador: sesión por defecto y
// cargada siempre, sin red. Espejo mínimo de
// `src/lib/auth/prueba/clerk-falso.ts` (la superficie que usa la app:
// ClerkProvider, useAuth, useClerk y SignIn). El token es sintético; la API
// de las pruebas es api-sintetica.ts, así que nunca llega a un servidor real.
import type { ReactNode } from "react";

type Props = Record<string, unknown> & { children?: ReactNode };

async function tokenE2e(): Promise<string> {
  return "token-e2e-sintetico";
}

async function sinNada(): Promise<void> {}

export function ClerkProvider(props: Props) {
  return <>{props.children}</>;
}

export function useAuth() {
  return {
    isLoaded: true,
    isSignedIn: sessionStorage.getItem("sinSesion") !== "1",
    sessionId: "sess_e2e_sintetica",
    userId: "user_e2e_sintetico",
    getToken: tokenE2e,
    signOut: sinNada,
  };
}

export function useClerk() {
  return {
    status: "ready" as const,
    openUserProfile: sinNada,
    signOut: sinNada,
  };
}

export function SignIn(_props: Record<string, unknown>) {
  return <p>Formulario de Clerk</p>;
}

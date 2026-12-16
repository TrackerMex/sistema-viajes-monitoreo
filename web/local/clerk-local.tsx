// Alias local de `@clerk/react` para desarrollo sin Clerk real
// (migracion-convivencia-lectura, R30): sesión por pestaña con perfiles
// sintéticos, elegidos en la propia pantalla. Solo guarda
// el perfil elegido en `sessionStorage`; el token vive solo en memoria (máx.
// 2 minutos) y se pide a `/__local/token` — nunca se registra ni se persiste.
// Sin estilos globales: solo clases de tokens del producto.
import { createContext, useCallback, useContext, useState, type ReactNode } from "react";

import { Dialog, DialogClose, DialogContent, DialogTitle } from "../src/lib/ui/shadcn/dialog";

export type PerfilLocal = "monitoreo" | "cliente" | "administracion" | "edicion";
const conEscritura = import.meta.env.MODE === "monitoreo";

const CLAVE_PERFIL = "tracker-local-perfil";
const VIGENCIA_TOKEN_MS = 2 * 60_000;
const MARGEN_REFRESCO_MS = 30_000;

type Props = Record<string, unknown> & { children?: ReactNode };

interface ContextoLocal {
  perfil: PerfilLocal | null;
  elegirPerfil: (perfil: PerfilLocal) => void;
  cerrarSesion: () => Promise<void>;
  abrirSelector: () => void;
}

const Contexto = createContext<ContextoLocal | null>(null);

function leerPerfil(): PerfilLocal | null {
  try {
    const guardado = window.sessionStorage.getItem(CLAVE_PERFIL);
    return guardado === "monitoreo" ||
      guardado === "cliente" ||
      (conEscritura && (guardado === "administracion" || guardado === "edicion"))
      ? guardado
      : null;
  } catch {
    return null;
  }
}

function guardarPerfil(perfil: PerfilLocal | null): boolean {
  try {
    if (perfil === null) {
      window.sessionStorage.removeItem(CLAVE_PERFIL);
    } else {
      window.sessionStorage.setItem(CLAVE_PERFIL, perfil);
    }
    return true;
  } catch {
    return false;
  }
}

// ── Token en memoria ────────────────────────────────────────────────────

interface TokenEnMemoria {
  perfil: PerfilLocal;
  token: string;
  expiraEn: number;
}

let enMemoria: TokenEnMemoria | null = null;
let peticionEnCurso: { perfil: PerfilLocal; promesa: Promise<string | null> } | null = null;

function olvidarToken(): void {
  enMemoria = null;
  peticionEnCurso = null;
}

async function pedirToken(perfil: PerfilLocal): Promise<string | null> {
  const respuesta = await fetch("/__local/token", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ perfil }),
  });
  if (!respuesta.ok) {
    throw new Error("No se pudo obtener el token local.");
  }
  const cuerpo = (await respuesta.json()) as { token?: unknown };
  if (typeof cuerpo.token !== "string" || cuerpo.token === "") {
    throw new Error("No se pudo obtener el token local.");
  }
  enMemoria = {
    perfil,
    token: cuerpo.token,
    expiraEn: Date.now() + VIGENCIA_TOKEN_MS,
  };
  return cuerpo.token;
}

async function tokenDe(perfil: PerfilLocal | null): Promise<string | null> {
  if (perfil === null) return null;
  if (
    enMemoria !== null &&
    enMemoria.perfil === perfil &&
    enMemoria.expiraEn - Date.now() > MARGEN_REFRESCO_MS
  ) {
    return enMemoria.token;
  }
  if (peticionEnCurso === null || peticionEnCurso.perfil !== perfil) {
    peticionEnCurso = {
      perfil,
      promesa: pedirToken(perfil).finally(() => {
        peticionEnCurso = null;
      }),
    };
  }
  return peticionEnCurso.promesa;
}

// ── Selector de perfil ──────────────────────────────────────────────────

const CLASE_PRINCIPAL =
  "min-h-11 rounded-pildora bg-acento px-5 py-2 text-cuerpo-chico font-semibold text-blanco hover:bg-acento-hover focus-visible:foco motion-reduce:transition-none";
const CLASE_BORDE =
  "min-h-11 rounded-pildora border border-borde-control bg-fondo px-5 py-2 text-cuerpo-chico font-semibold text-texto hover:bg-control focus-visible:foco motion-reduce:transition-none";

function SelectorDePerfil({ alElegir }: { alElegir: (perfil: PerfilLocal) => void }) {
  const [bloqueado, avisar] = useState(false);
  function elegir(perfil: PerfilLocal) {
    if (!guardarPerfil(perfil)) {
      avisar(true);
      return;
    }
    alElegir(perfil);
  }
  return (
    <div className="flex flex-col gap-3">
      <p className="text-cuerpo-chico text-texto-2">
        Elige un perfil para esta pestaña. Al cerrarla, la sesión se borra.
      </p>
      {bloqueado && (
        <p role="alert" className="text-cuerpo-chico text-retraso">
          Activa el almacenamiento de esta pestaña para entrar con el perfil de prueba.
        </p>
      )}
      <div className="flex flex-col gap-2">
        <button type="button" className={CLASE_PRINCIPAL} onClick={() => elegir("monitoreo")}>
          Entrar como monitorista
        </button>
        <button type="button" className={CLASE_BORDE} onClick={() => elegir("cliente")}>
          Entrar como cliente
        </button>
        {conEscritura && (
          <>
            <button type="button" className={CLASE_BORDE} onClick={() => elegir("edicion")}>
              Entrar como editor de cliente
            </button>
            <button type="button" className={CLASE_BORDE} onClick={() => elegir("administracion")}>
              Entrar como administrador
            </button>
          </>
        )}
      </div>
    </div>
  );
}

// ── Proveedor y hooks (superficie que usa la app) ───────────────────────

export function ClerkProvider(props: Props) {
  const [perfil, setPerfil] = useState<PerfilLocal | null>(leerPerfil);
  const [selectorAbierto, setSelectorAbierto] = useState(false);

  const elegirPerfil = useCallback((nuevo: PerfilLocal) => {
    olvidarToken();
    setPerfil(nuevo);
    setSelectorAbierto(false);
  }, []);

  const cerrarSesion = useCallback(async () => {
    olvidarToken();
    guardarPerfil(null);
    setPerfil(null);
    setSelectorAbierto(false);
  }, []);

  const abrirSelector = useCallback(() => {
    setSelectorAbierto(true);
  }, []);

  return (
    <Contexto.Provider value={{ perfil, elegirPerfil, cerrarSesion, abrirSelector }}>
      {props.children}
      <Dialog open={selectorAbierto && perfil !== null} onOpenChange={setSelectorAbierto}>
        <DialogContent>
          <DialogTitle>Cambiar perfil</DialogTitle>
          <SelectorDePerfil
            alElegir={(nuevo) => {
              elegirPerfil(nuevo);
              // La raíz elige el grupo a partir del nuevo rol verificado por Axum.
              window.location.replace("/");
            }}
          />
          <DialogClose className={CLASE_BORDE}>Cancelar</DialogClose>
        </DialogContent>
      </Dialog>
    </Contexto.Provider>
  );
}

function usarContexto(): ContextoLocal {
  const contexto = useContext(Contexto);
  if (contexto === null) {
    throw new Error("El alias local de Clerk se usa dentro de ClerkProvider.");
  }
  return contexto;
}

export function useAuth() {
  const { perfil, cerrarSesion } = usarContexto();
  return {
    isLoaded: true,
    isSignedIn: perfil !== null,
    sessionId: perfil === null ? null : `sess_local_${perfil}`,
    userId: perfil === null ? null : `user_local_${perfil}`,
    getToken: async () => tokenDe(perfil),
    signOut: cerrarSesion,
  };
}

export function useClerk() {
  const { cerrarSesion, abrirSelector } = usarContexto();
  return {
    status: "ready" as const,
    openUserProfile: async () => {
      abrirSelector();
    },
    signOut: cerrarSesion,
  };
}

export function SignIn(props: Record<string, unknown>) {
  const { elegirPerfil } = usarContexto();
  const destino = typeof props.forceRedirectUrl === "string" ? props.forceRedirectUrl : "/";
  const alElegir = (perfil: PerfilLocal) => {
    elegirPerfil(perfil);
    window.location.assign(destino);
  };
  return (
    <div className="flex flex-col gap-3 rounded-tarjeta border border-borde bg-fondo p-6 shadow-flotante">
      <h2 className="text-titulo-tarjeta">Entorno local</h2>
      <SelectorDePerfil alElegir={alElegir} />
    </div>
  );
}

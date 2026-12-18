// migracion-convivencia-lectura, R24: consulta compartida de GET /api/v2/fase.
// Es la única consulta de fase de la web: MarcoDeUsuario y las pantallas que
// escriben la comparten sin pedir la fase por su cuenta.
import { useQuery, useQueryClient, type QueryClient } from "@tanstack/react-query";
import {
  createContext,
  createElement,
  useContext,
  useEffect,
  useState,
  type ReactNode,
} from "react";

import type { ClienteApi } from "../auth/api";
import type { components } from "./tipos";

export const CLAVE_FASE = ["fase"] as const;

export type RespuestaFase = components["schemas"]["EstadoFase"];

// Conservamos la última fase confirmada para detectar cambios al revalidar.
// La marca local desaparece solo cuando llega otra respuesta válida.
type FaseEnCache = RespuestaFase & { bloqueada?: true };

export function bloquearEscritura(queryClient: QueryClient) {
  const filtro = { queryKey: CLAVE_FASE, exact: true };
  const anterior = queryClient.getQueryData<FaseEnCache>(CLAVE_FASE);
  if (anterior) {
    if (anterior.bloqueada && queryClient.isFetching(filtro)) return;
    // Un sondeo iniciado antes del 503 ya no puede habilitar los formularios.
    void queryClient.cancelQueries(filtro);
    queryClient.setQueryData<FaseEnCache>(CLAVE_FASE, { ...anterior, bloqueada: true });
  }
  void queryClient.invalidateQueries(filtro);
}

export type EstadoFase = "cargando" | "error" | "al_dia" | "atrasado" | "sin_copia";

export interface FaseDeLaApp {
  escrituraNativa: boolean;
  soloLectura: boolean;
  ultimoRefresco: string | null;
  atrasado: boolean;
  estado: EstadoFase;
  reintentar: () => void;
}

interface ContextoDeApi {
  api: ClienteApi;
  alCambiarCopia: () => void;
  revisandoSesion: boolean;
}

const ContextoClienteApi = createContext<ContextoDeApi | null>(null);

export function ProveedorDeApi({ children, ...contexto }: ContextoDeApi & { children: ReactNode }) {
  return createElement(ContextoClienteApi.Provider, { value: contexto }, children);
}

export function useRevisandoSesion() {
  return useContext(ContextoClienteApi)?.revisandoSesion ?? false;
}

function esRegistro(valor: unknown): valor is Record<string, unknown> {
  return typeof valor === "object" && valor !== null && !Array.isArray(valor);
}

function validarRespuestaFase(dato: unknown): RespuestaFase {
  if (!esRegistro(dato)) {
    throw new Error("La respuesta de /api/v2/fase no es un objeto.");
  }
  const { escritura_nativa, solo_lectura, ultimo_refresco, atrasado } = dato;
  if (
    typeof escritura_nativa !== "boolean" ||
    typeof solo_lectura !== "boolean" ||
    typeof atrasado !== "boolean"
  ) {
    throw new Error("La respuesta de /api/v2/fase tiene campos faltantes o de tipo inválido.");
  }
  if (solo_lectura !== !escritura_nativa || (escritura_nativa && atrasado)) {
    throw new Error("La respuesta de /api/v2/fase es incoherente.");
  }
  if (
    ultimo_refresco !== null &&
    (typeof ultimo_refresco !== "string" || Number.isNaN(Date.parse(ultimo_refresco)))
  ) {
    throw new Error("La respuesta de /api/v2/fase tiene ultimo_refresco inválido.");
  }
  return { escritura_nativa, solo_lectura, ultimo_refresco, atrasado };
}

export function useFase(apiExplicita?: ClienteApi): FaseDeLaApp {
  const apiDelContexto = useContext(ContextoClienteApi);
  const api = apiExplicita ?? apiDelContexto?.api;
  if (!api) {
    throw new Error("useFase requiere ProveedorDeApi o el cliente de API.");
  }

  const queryClient = useQueryClient();
  const query = useQuery<FaseEnCache>({
    queryKey: CLAVE_FASE,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/fase", { signal });
      const actual = validarRespuestaFase(data);
      // La consulta se ejecuta una vez aunque varias pantallas lean su resultado.
      // Invalidar desde cada consumidor duplicaría la recarga de los viajes.
      const anterior = queryClient.getQueryData<RespuestaFase>(CLAVE_FASE);
      if (
        !signal.aborted &&
        anterior &&
        (anterior.ultimo_refresco !== actual.ultimo_refresco ||
          anterior.escritura_nativa !== actual.escritura_nativa)
      ) {
        // Solo una copia nueva exige retirar la vista y revisar los permisos
        // antes de recargar. Un cambio de fase conserva el formulario abierto.
        if (apiDelContexto && anterior.ultimo_refresco !== actual.ultimo_refresco)
          apiDelContexto.alCambiarCopia();
        else
          void queryClient.invalidateQueries({
            predicate: (consulta) => consulta.queryKey[0] !== CLAVE_FASE[0],
          });
      }
      return actual;
    },
    refetchInterval: 60_000,
    refetchOnWindowFocus: "always",
    refetchOnReconnect: "always",
    // Al montar el primer consumidor, incluso con datos recientes.
    refetchOnMount: (consulta) => (consulta.getObserversCount() <= 1 ? "always" : false),
    staleTime: 30_000,
    retry: false,
  });

  useEffect(() => {
    // TanStack Query escucha visibilitychange. focus también se dispara
    // al volver desde otra ventana sin ocultar la pestaña. Si ya está en
    // curso, los consumidores comparten esa petición sin reiniciarla.
    const alVolver = () => {
      void queryClient.refetchQueries(
        { queryKey: CLAVE_FASE, type: "active" },
        { cancelRefetch: false },
      );
    };
    window.addEventListener("focus", alVolver);
    return () => window.removeEventListener("focus", alVolver);
  }, [queryClient]);

  const reintentar = () => {
    void query.refetch();
  };

  if (query.isPending) {
    return {
      escrituraNativa: false,
      soloLectura: true,
      ultimoRefresco: null,
      atrasado: false,
      estado: "cargando",
      reintentar,
    };
  }

  if (query.isError || !query.data) {
    return {
      escrituraNativa: false,
      soloLectura: true,
      ultimoRefresco: null,
      atrasado: false,
      estado: "error",
      reintentar,
    };
  }

  const { escritura_nativa, solo_lectura, ultimo_refresco, atrasado } = query.data;
  const estado: EstadoFase =
    escritura_nativa && !query.data.bloqueada
      ? "al_dia"
      : ultimo_refresco === null
        ? "sin_copia"
        : atrasado
          ? "atrasado"
          : "al_dia";

  return {
    escrituraNativa: escritura_nativa && !query.data.bloqueada,
    soloLectura: solo_lectura || !!query.data.bloqueada,
    ultimoRefresco: ultimo_refresco,
    atrasado,
    estado,
    reintentar,
  };
}

/** Reloj local que avanza cada minuto para recalcular la antigüedad sin pedir nada a la API. */
export function useAhora(intervaloMs = 60_000): Date {
  const [ahora, setAhora] = useState(() => new Date());
  useEffect(() => {
    const id = setInterval(() => setAhora(new Date()), intervaloMs);
    return () => clearInterval(id);
  }, [intervaloMs]);
  return ahora;
}

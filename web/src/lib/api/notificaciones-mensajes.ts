// Consulta, marcado y sondeo de mensajes sin leer (mensajes-viaje, R7, R12).
// Espejo del gancho de planificaciones de la 12 (misma disciplina: clave con
// la sesión, vistos junto al QueryClient, un solo estado de acción fallida
// derivado con dataUpdatedAt y cancelQueries en onMutate/onSuccess/onError).
//
// Los tipos son locales y copian la forma de R7 de la spec hasta que la
// parte 1 publique el contrato generado; entonces se cambian por los de
// tipos.ts sin tocar el resto del módulo.
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useEffect, useRef, useState } from "react";

import type { ClienteApi } from "../auth/api";
import { useConfirmacion } from "../ui/Toast";

export interface UltimoMensaje {
  id: number;
  autor_nombre: string;
  origen: string;
  cuerpo: string;
  created_at: string;
}

export interface ConversacionMensaje {
  viaje_id: number;
  folio: string;
  cliente: string;
  ultimo_mensaje: UltimoMensaje;
  no_leidos: number;
}

export interface RespuestaMensajes {
  conversaciones: ConversacionMensaje[];
  no_leidos: number;
  solo_lectura: boolean;
}

export type PermisoEscritorio = NotificationPermission | "unsupported";

export const INTERVALO_SONDEO_MENSAJES_MS = 30_000;

export function claveMensajes(idSesion: string | null) {
  return ["notificaciones", "mensajes", idSesion] as const;
}

export function leerPermisoEscritorio(): PermisoEscritorio {
  if (typeof Notification === "undefined") return "unsupported";
  return Notification.permission;
}

// Hasta que la parte 1 publique el contrato, estas rutas aún no están en
// los tipos generados y el cliente tipado no las acepta. Se pide el molde
// mínimo y se quita al cambiar a los generados.
function clienteDeMensajes(api: ClienteApi) {
  return api as unknown as {
    GET: (ruta: string, init?: { signal?: AbortSignal }) => Promise<{ data?: RespuestaMensajes }>;
    POST: (ruta: string, init?: { body?: unknown }) => Promise<{ data?: RespuestaMensajes }>;
  };
}

export async function obtenerMensajes(
  api: ClienteApi,
  signal?: AbortSignal,
): Promise<RespuestaMensajes> {
  const { data } = await clienteDeMensajes(api).GET(
    "/api/v2/notificaciones/mensajes",
    signal ? { signal } : undefined,
  );
  if (!data) throw new Error("Respuesta de mensajes incompleta.");
  return data;
}

export async function marcarMensajeLeido(
  api: ClienteApi,
  viajeId: number,
): Promise<RespuestaMensajes> {
  const { data } = await clienteDeMensajes(api).POST(
    "/api/v2/notificaciones/mensajes/marcar-leida",
    {
      body: { viaje_id: viajeId },
    },
  );
  if (!data) throw new Error("Respuesta de marcado incompleta.");
  return data;
}

export async function marcarTodosMensajesLeidos(api: ClienteApi): Promise<RespuestaMensajes> {
  const { data } = await clienteDeMensajes(api).POST(
    "/api/v2/notificaciones/mensajes/marcar-todas",
    {},
  );
  if (!data) throw new Error("Respuesta de marcado incompleta.");
  return data;
}

function resumenDeNuevas(nuevas: ConversacionMensaje[]): string {
  if (nuevas.length === 1) {
    return `Mensaje nuevo en el viaje ${nuevas[0]?.folio ?? ""}`.trim();
  }
  return `${nuevas.length} conversaciones con mensajes nuevos`;
}

function actualizarVistos(conversaciones: ConversacionMensaje[]): Map<number, number> {
  return new Map(conversaciones.map((c) => [c.viaje_id, c.ultimo_mensaje.id]));
}

interface VistosDeSesion {
  idSesion: string | null;
  vistos: Map<number, number> | null;
}

/** Lo ya visto vive junto al QueryClient y se reinicia al cambiar de sesión,
 * como en planificaciones (B1/B2): el marco desmonta la campana al revisar
 * la sesión y lo nuevo no debe tomarse por ya visto. */
const vistosPorCliente = new WeakMap<object, VistosDeSesion>();

function entradaVistos(queryClient: object, idSesion: string | null): VistosDeSesion {
  const existente = vistosPorCliente.get(queryClient);
  if (existente && existente.idSesion === idSesion) return existente;
  const nueva: VistosDeSesion = { idSesion, vistos: null };
  vistosPorCliente.set(queryClient, nueva);
  return nueva;
}

type AccionFallida =
  | { accion: "una"; viajeId: number; en: number }
  | { accion: "todas"; en: number };

export interface OpcionesMensajes {
  api: ClienteApi;
  idSesion: string | null;
  habilitado: boolean;
  confirmar?: (texto: string, esAviso?: boolean) => void;
}

export function useNotificacionesMensajes({
  api,
  idSesion,
  habilitado,
  confirmar,
}: OpcionesMensajes) {
  const confirmarDelContexto = useConfirmacion();
  const avisar = confirmar ?? confirmarDelContexto;
  const queryClient = useQueryClient();
  const queryKey = claveMensajes(idSesion);

  const [permisoEscritorio, setPermisoEscritorio] =
    useState<PermisoEscritorio>(leerPermisoEscritorio);
  const [accionFallida, setAccionFallida] = useState<AccionFallida | null>(null);
  const [ultimaSesion, setUltimaSesion] = useState(idSesion);
  if (idSesion !== ultimaSesion) {
    setUltimaSesion(idSesion);
    setAccionFallida(null);
  }
  // Si el gancho se desmonta (cambio de cuenta o cierre de sesión), una
  // respuesta tardía ya no escribe en la caché de la sesión nueva.
  const activoRef = useRef(false);
  useEffect(() => {
    activoRef.current = true;
    return () => {
      activoRef.current = false;
    };
  }, []);

  function avisarDeNuevas(nuevas: ConversacionMensaje[]) {
    if (nuevas.length === 0) return;
    const mensaje = resumenDeNuevas(nuevas);
    avisar?.(mensaje, true);
    if (
      typeof document !== "undefined" &&
      document.visibilityState === "hidden" &&
      typeof Notification !== "undefined" &&
      Notification.permission === "granted"
    ) {
      try {
        // El tag lleva viaje y último mensaje de cada conversación avisada:
        // la misma conversación con un mensaje más vuelve a avisar.
        new Notification("TrackerMex · Mensajes", {
          body: mensaje,
          tag: `mensajes-${nuevas.map((c) => `${c.viaje_id}-${c.ultimo_mensaje.id}`).join("-")}`,
        });
      } catch {
        // Algunos navegadores móviles lanzan TypeError al construir Notification; queda el toast.
      }
    }
  }

  const sincronizarPermisoEscritorio = useCallback(() => {
    setPermisoEscritorio(leerPermisoEscritorio());
  }, []);

  useEffect(() => {
    if (!habilitado || typeof window === "undefined") return;
    const alRecuperarFoco = () => sincronizarPermisoEscritorio();
    const alCambiarVisibilidad = () => {
      if (document.visibilityState === "visible") sincronizarPermisoEscritorio();
    };
    window.addEventListener("focus", alRecuperarFoco);
    document.addEventListener("visibilitychange", alCambiarVisibilidad);
    return () => {
      window.removeEventListener("focus", alRecuperarFoco);
      document.removeEventListener("visibilitychange", alCambiarVisibilidad);
    };
  }, [habilitado, sincronizarPermisoEscritorio]);

  const marcarLeidaMutation = useMutation({
    mutationFn: (viajeId: number) => marcarMensajeLeido(api, viajeId),
    onMutate: async () => {
      if (activoRef.current) setAccionFallida(null);
      await queryClient.cancelQueries({ queryKey, exact: true });
      return { idSesion };
    },
    onSuccess: async (respuesta, viajeId, contexto) => {
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      setAccionFallida(null);
      await queryClient.cancelQueries({ queryKey, exact: true });
      const entrada = entradaVistos(queryClient, idSesion);
      const previos = entrada.vistos;
      const nuevas =
        previos === null
          ? []
          : respuesta.conversaciones.filter(
              (c) =>
                c.viaje_id !== viajeId &&
                c.no_leidos > 0 &&
                c.ultimo_mensaje.id > (previos.get(c.viaje_id) ?? -1),
            );
      entrada.vistos = actualizarVistos(respuesta.conversaciones);
      queryClient.setQueryData(queryKey, respuesta);
      avisarDeNuevas(nuevas);
    },
    onError: async (_err, viajeId, contexto) => {
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      // N16: también aquí se cancela el sondeo en curso, para que su
      // respuesta tardía no retire el error que se acaba de mostrar.
      await queryClient.cancelQueries({ queryKey, exact: true });
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      setAccionFallida({ accion: "una", viajeId, en: Date.now() });
    },
  });

  const marcarTodasMutation = useMutation({
    mutationFn: () => marcarTodosMensajesLeidos(api),
    onMutate: async () => {
      if (activoRef.current) setAccionFallida(null);
      await queryClient.cancelQueries({ queryKey, exact: true });
      return { idSesion };
    },
    onSuccess: async (respuesta, _variables, contexto) => {
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      setAccionFallida(null);
      await queryClient.cancelQueries({ queryKey, exact: true });
      entradaVistos(queryClient, idSesion).vistos = actualizarVistos(respuesta.conversaciones);
      queryClient.setQueryData(queryKey, respuesta);
      avisar?.("Mensajes marcados como leídos.");
    },
    onError: async (_err, _variables, contexto) => {
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      await queryClient.cancelQueries({ queryKey, exact: true });
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      setAccionFallida({ accion: "todas", en: Date.now() });
    },
  });

  const marcando = marcarLeidaMutation.isPending || marcarTodasMutation.isPending;

  const query = useQuery<RespuestaMensajes>({
    queryKey,
    enabled: habilitado,
    retry: false,
    refetchInterval: marcando ? false : INTERVALO_SONDEO_MENSAJES_MS,
    refetchIntervalInBackground: permisoEscritorio === "granted",
    refetchOnWindowFocus: true,
    queryFn: ({ signal }) => obtenerMensajes(api, signal),
  });

  useEffect(() => {
    if (!query.data) return;
    const actuales = query.data.conversaciones;
    const entrada = entradaVistos(queryClient, idSesion);
    if (entrada.vistos === null) {
      entrada.vistos = actualizarVistos(actuales);
      return;
    }
    const previos = entrada.vistos;
    const nuevas = actuales.filter(
      (c) => c.no_leidos > 0 && c.ultimo_mensaje.id > (previos.get(c.viaje_id) ?? -1),
    );
    entrada.vistos = actualizarVistos(actuales);
    avisarDeNuevas(nuevas);
  }, [query.data, queryClient, idSesion, avisarDeNuevas]);

  // Al volver el foco, el GET sale de verdad si no hay uno en curso (mismo
  // patrón que planificaciones, B4).
  useEffect(() => {
    if (!habilitado) return;
    const alVolver = () => {
      void queryClient.refetchQueries(
        { queryKey: claveMensajes(idSesion), type: "active" },
        { cancelRefetch: false },
      );
    };
    window.addEventListener("focus", alVolver);
    return () => window.removeEventListener("focus", alVolver);
  }, [habilitado, queryClient, idSesion]);

  const solicitarPermisoEscritorio = useCallback(async () => {
    if (typeof Notification === "undefined") {
      setPermisoEscritorio("unsupported");
      return "unsupported" as const;
    }
    const resultado = await Notification.requestPermission();
    setPermisoEscritorio(resultado);
    return resultado;
  }, []);

  const { mutateAsync: ejecutarMarcarLeida } = marcarLeidaMutation;
  const { mutateAsync: ejecutarMarcarTodas } = marcarTodasMutation;
  const { refetch } = query;

  // Lo visible se deriva de un solo estado y dataUpdatedAt (que solo crece),
  // sin efectos intermedios que se desfasen entre acciones (B7/B9).
  const errorDeAccionVisible = accionFallida !== null && query.dataUpdatedAt <= accionFallida.en;
  const errorVisible = query.isError || errorDeAccionVisible;

  const reintentar = useCallback(async () => {
    if (errorDeAccionVisible && accionFallida?.accion === "una") {
      await ejecutarMarcarLeida(accionFallida.viajeId).catch(() => undefined);
      return;
    }
    if (errorDeAccionVisible && accionFallida?.accion === "todas") {
      await ejecutarMarcarTodas().catch(() => undefined);
      return;
    }
    await refetch();
  }, [errorDeAccionVisible, accionFallida, ejecutarMarcarLeida, ejecutarMarcarTodas, refetch]);

  return {
    conversaciones: query.data?.conversaciones ?? [],
    noLeidos: query.data?.no_leidos ?? 0,
    soloLectura: query.data?.solo_lectura ?? false,
    cargando: query.isLoading,
    error: errorVisible,
    marcandoLeida: marcarLeidaMutation.isPending,
    marcandoTodas: marcarTodasMutation.isPending,
    marcarLeida: ejecutarMarcarLeida,
    marcarTodas: ejecutarMarcarTodas,
    reintentar,
    permisoEscritorio,
    solicitarPermisoEscritorio,
    sincronizarPermisoEscritorio,
  };
}

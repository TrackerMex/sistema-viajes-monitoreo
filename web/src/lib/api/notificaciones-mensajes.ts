// Consulta, marcado y sondeo de mensajes sin leer (mensajes-viaje, R7, R12).
// Espejo del gancho de planificaciones de la 12 (misma disciplina: clave con
// la sesión, vistos junto al QueryClient, un solo estado de acción fallida
// derivado con dataUpdatedAt y cancelQueries en onMutate/onSuccess/onError).
//
// Los tipos son los del contrato generado (parte 1, `contrato-listo.md`).
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useEffect, useRef, useState } from "react";

import type { ClienteApi } from "../auth/api";
import { useConfirmacion } from "../ui/Toast";
import type { components } from "./tipos";

export type UltimoMensaje = components["schemas"]["UltimoMensaje"];
export type ConversacionMensaje = components["schemas"]["ConversacionSinLeer"];
export type RespuestaMensajes = components["schemas"]["MensajesSinLeer"];

export type PermisoEscritorio = NotificationPermission | "unsupported";

export const INTERVALO_SONDEO_MENSAJES_MS = 30_000;

export function claveMensajes(idSesion: string | null) {
  return ["notificaciones", "mensajes", idSesion] as const;
}

export function leerPermisoEscritorio(): PermisoEscritorio {
  if (typeof Notification === "undefined") return "unsupported";
  return Notification.permission;
}

export async function obtenerMensajes(
  api: ClienteApi,
  signal?: AbortSignal,
): Promise<RespuestaMensajes> {
  const { data } = await api.GET("/api/v2/notificaciones/mensajes", signal ? { signal } : {});
  if (!data) throw new Error("Respuesta de mensajes incompleta.");
  return data;
}

/** R8/R12: `hasta` es el id del último mensaje mostrado de la conversación;
 * la marca nunca pasa de ahí, así que un mensaje que llegó después del
 * sondeo (y aún no se vio) sigue sin leer. */
export async function marcarMensajeLeido(
  api: ClienteApi,
  viajeId: number,
  hasta: number,
): Promise<RespuestaMensajes> {
  const { data } = await api.POST("/api/v2/notificaciones/mensajes/marcar-leida", {
    body: { viaje_id: viajeId, hasta },
  });
  if (!data) throw new Error("Respuesta de marcado incompleta.");
  return data;
}

/** R8/R12: `hasta` es el último mensaje mostrado en el panel (el mayor
 * `ultimo_mensaje.id` de las conversaciones visibles); ninguna conversación
 * se marca más allá de lo que el panel alcanzó a mostrar. */
export async function marcarTodosMensajesLeidos(
  api: ClienteApi,
  hasta: number,
): Promise<RespuestaMensajes> {
  const { data } = await api.POST("/api/v2/notificaciones/mensajes/marcar-todas", {
    body: { hasta },
  });
  if (!data) throw new Error("Respuesta de marcado incompleta.");
  return data;
}

/** Lo que pide `marcarLeida`: el viaje y hasta dónde se vio (R12). */
export interface MarcaDeConversacion {
  viajeId: number;
  hasta: number;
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
  | { accion: "una"; viajeId: number; hasta: number; en: number }
  | { accion: "todas"; hasta: number; en: number };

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
    mutationFn: (marca: MarcaDeConversacion) => marcarMensajeLeido(api, marca.viajeId, marca.hasta),
    onMutate: async () => {
      if (activoRef.current) setAccionFallida(null);
      await queryClient.cancelQueries({ queryKey, exact: true });
      return { idSesion };
    },
    onSuccess: async (respuesta, marca, contexto) => {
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
                c.viaje_id !== marca.viajeId &&
                c.no_leidos > 0 &&
                c.ultimo_mensaje.id > (previos.get(c.viaje_id) ?? -1),
            );
      entrada.vistos = actualizarVistos(respuesta.conversaciones);
      queryClient.setQueryData(queryKey, respuesta);
      avisarDeNuevas(nuevas);
    },
    onError: async (_err, marca, contexto) => {
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      // N16: también aquí se cancela el sondeo en curso, para que su
      // respuesta tardía no retire el error que se acaba de mostrar.
      await queryClient.cancelQueries({ queryKey, exact: true });
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      setAccionFallida({
        accion: "una",
        viajeId: marca.viajeId,
        hasta: marca.hasta,
        en: Date.now(),
      });
    },
  });

  const marcarTodasMutation = useMutation({
    mutationFn: (hasta: number) => marcarTodosMensajesLeidos(api, hasta),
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
    onError: async (_err, hasta, contexto) => {
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      await queryClient.cancelQueries({ queryKey, exact: true });
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      setAccionFallida({ accion: "todas", hasta, en: Date.now() });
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
      await ejecutarMarcarLeida({
        viajeId: accionFallida.viajeId,
        hasta: accionFallida.hasta,
      }).catch(() => undefined);
      return;
    }
    if (errorDeAccionVisible && accionFallida?.accion === "todas") {
      await ejecutarMarcarTodas(accionFallida.hasta).catch(() => undefined);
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

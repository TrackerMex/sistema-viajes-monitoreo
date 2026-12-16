// Consulta, marcado y sondeo de planificaciones registradas por clientes (R4–R7, R13–R16).
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useEffect, useRef, useState } from "react";

import type { ClienteApi } from "../auth/api";
import { useConfirmacion } from "../ui/Toast";
import type { components } from "./tipos";

export type NotificacionPlanificacion = components["schemas"]["LotePlanificacion"];
export type RespuestaPlanificaciones = components["schemas"]["ListaPlanificaciones"];

export type PermisoEscritorio = NotificationPermission | "unsupported";

export const INTERVALO_SONDEO_MS = 30_000;

export function claveNotificaciones(idSesion: string | null) {
  return ["notificaciones", "planificaciones", idSesion] as const;
}

export function leerPermisoEscritorio(): PermisoEscritorio {
  if (typeof Notification === "undefined") return "unsupported";
  return Notification.permission;
}

export async function obtenerPlanificaciones(
  api: ClienteApi,
  signal?: AbortSignal,
): Promise<RespuestaPlanificaciones> {
  const { data } = await api.GET(
    "/api/v2/notificaciones/planificaciones",
    signal ? { signal } : undefined,
  );
  if (!data) throw new Error("Respuesta de planificaciones incompleta.");
  return data;
}

export async function marcarPlanificacionLeida(
  api: ClienteApi,
  id: number,
): Promise<RespuestaPlanificaciones> {
  const { data } = await api.POST("/api/v2/notificaciones/planificaciones/marcar-leida", {
    body: { id },
  });
  if (!data) throw new Error("Respuesta de marcado incompleta.");
  return data;
}

export async function marcarPlanificacionesLeidas(
  api: ClienteApi,
  ids: number[],
): Promise<RespuestaPlanificaciones> {
  const { data } = await api.POST("/api/v2/notificaciones/planificaciones/marcar-leidas", {
    body: { ids },
  });
  if (!data) throw new Error("Respuesta de marcado incompleta.");
  return data;
}

export async function marcarTodasPlanificacionesLeidas(
  api: ClienteApi,
): Promise<RespuestaPlanificaciones> {
  const { data } = await api.POST("/api/v2/notificaciones/planificaciones/marcar-todas");
  if (!data) throw new Error("Respuesta de marcado incompleta.");
  return data;
}

function resumenDeNuevas(nuevas: NotificacionPlanificacion[]): string {
  if (nuevas.length === 1) {
    const unica = nuevas[0];
    if (!unica) return "";
    const etiqueta = unica.viajes_nuevos === 1 ? "viaje nuevo" : "viajes nuevos";
    return `Planificación de ${unica.cliente}: ${unica.viajes_nuevos} ${etiqueta}`;
  }
  const total = nuevas.reduce((acc, item) => acc + item.viajes_nuevos, 0);
  const etiqueta = total === 1 ? "viaje nuevo" : "viajes nuevos";
  return `${nuevas.length} planificaciones nuevas (${total} ${etiqueta})`;
}

function actualizarVistos(notificaciones: NotificacionPlanificacion[]): Map<number, number> {
  return new Map(notificaciones.map((n) => [n.id, n.viajes_nuevos]));
}

export interface OpcionesNotificaciones {
  api: ClienteApi;
  idSesion: string | null;
  habilitado: boolean;
  confirmar?: (texto: string) => void;
}

export function useNotificacionesPlanificacion({
  api,
  idSesion,
  habilitado,
  confirmar,
}: OpcionesNotificaciones) {
  const confirmarDelContexto = useConfirmacion();
  const avisar = confirmar ?? confirmarDelContexto;
  const queryClient = useQueryClient();
  const queryKey = claveNotificaciones(idSesion);

  const [permisoEscritorio, setPermisoEscritorio] =
    useState<PermisoEscritorio>(leerPermisoEscritorio);
  const vistosRef = useRef<Map<number, number> | null>(null);
  const ultimaAccionFallidaRef = useRef<{ tipo: "lote"; id: number } | { tipo: "todas" } | null>(
    null,
  );

  const sincronizarPermisoEscritorio = useCallback(() => {
    setPermisoEscritorio(leerPermisoEscritorio());
  }, []);

  useEffect(() => {
    vistosRef.current = null;
    ultimaAccionFallidaRef.current = null;
  }, [idSesion]);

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
    mutationFn: (id: number) => marcarPlanificacionLeida(api, id),
    onMutate: async () => {
      await queryClient.cancelQueries({ queryKey, exact: true });
    },
    onSuccess: async (respuesta) => {
      ultimaAccionFallidaRef.current = null;
      await queryClient.cancelQueries({ queryKey, exact: true });
      vistosRef.current = actualizarVistos(respuesta.notificaciones);
      queryClient.setQueryData(queryKey, respuesta);
    },
    onError: (_err, id) => {
      ultimaAccionFallidaRef.current = { tipo: "lote", id };
    },
  });

  const marcarTodasMutation = useMutation({
    mutationFn: () => marcarTodasPlanificacionesLeidas(api),
    onMutate: async () => {
      await queryClient.cancelQueries({ queryKey, exact: true });
    },
    onSuccess: async (respuesta) => {
      ultimaAccionFallidaRef.current = null;
      await queryClient.cancelQueries({ queryKey, exact: true });
      vistosRef.current = actualizarVistos(respuesta.notificaciones);
      queryClient.setQueryData(queryKey, respuesta);
      avisar?.("Planificaciones marcadas como leídas.");
    },
    onError: () => {
      ultimaAccionFallidaRef.current = { tipo: "todas" };
    },
  });

  const marcando = marcarLeidaMutation.isPending || marcarTodasMutation.isPending;

  const query = useQuery<RespuestaPlanificaciones>({
    queryKey,
    enabled: habilitado,
    retry: false,
    refetchInterval: marcando ? false : INTERVALO_SONDEO_MS,
    refetchIntervalInBackground: permisoEscritorio === "granted",
    refetchOnWindowFocus: true,
    queryFn: ({ signal }) => obtenerPlanificaciones(api, signal),
  });

  useEffect(() => {
    if (!query.data) return;
    const actuales = query.data.notificaciones;
    if (vistosRef.current === null) {
      vistosRef.current = actualizarVistos(actuales);
      return;
    }

    const previos = vistosRef.current;
    const nuevas = actuales.filter(
      (n) => n.viajes_nuevos > 0 && n.viajes_nuevos > (previos.get(n.id) ?? 0),
    );
    vistosRef.current = actualizarVistos(actuales);

    if (nuevas.length === 0) return;

    const mensaje = resumenDeNuevas(nuevas);
    avisar?.(mensaje);

    if (
      typeof document !== "undefined" &&
      document.visibilityState === "hidden" &&
      typeof Notification !== "undefined" &&
      Notification.permission === "granted"
    ) {
      try {
        new Notification("TrackerMex · Planificaciones", { body: mensaje });
      } catch {
        // Algunos navegadores móviles lanzan TypeError al construir Notification; queda el toast.
      }
    }
  }, [query.data, avisar]);

  const solicitarPermisoEscritorio = useCallback(async () => {
    if (typeof Notification === "undefined") {
      setPermisoEscritorio("unsupported");
      return "unsupported" as const;
    }
    const resultado = await Notification.requestPermission();
    setPermisoEscritorio(resultado);
    return resultado;
  }, []);

  const { reset: resetearLeida, mutateAsync: ejecutarMarcarLeida } = marcarLeidaMutation;
  const { reset: resetearTodas, mutateAsync: ejecutarMarcarTodas } = marcarTodasMutation;
  const { refetch } = query;

  const reintentar = useCallback(async () => {
    const fallida = ultimaAccionFallidaRef.current;
    if (fallida?.tipo === "lote") {
      resetearTodas();
      await ejecutarMarcarLeida(fallida.id).catch(() => undefined);
      return;
    }
    if (fallida?.tipo === "todas") {
      resetearLeida();
      await ejecutarMarcarTodas().catch(() => undefined);
      return;
    }
    resetearLeida();
    resetearTodas();
    await refetch();
  }, [resetearLeida, resetearTodas, ejecutarMarcarLeida, ejecutarMarcarTodas, refetch]);

  const notificaciones = query.data?.notificaciones ?? [];
  const noLeidas = query.data?.no_leidas ?? 0;
  const soloLectura = query.data?.solo_lectura ?? false;

  return {
    notificaciones,
    noLeidas,
    soloLectura,
    cargando: query.isLoading,
    error: query.isError || marcarLeidaMutation.isError || marcarTodasMutation.isError,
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

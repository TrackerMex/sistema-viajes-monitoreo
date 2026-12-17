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

interface VistosDeSesion {
  idSesion: string | null;
  vistos: Map<number, number> | null;
}

/**
 * Lo ya visto vive junto al QueryClient (hay uno solo para toda la
 * aplicación), no en el componente: el marco desmonta la campana al cambiar
 * la copia y al volver los lotes nuevos no deben tomarse como ya vistos
 * (R16/B1). Por eso la entrada guarda el `idSesion` y se reinicia al cambiar
 * de cuenta.
 */
const vistosPorCliente = new WeakMap<object, VistosDeSesion>();

function entradaVistos(queryClient: object, idSesion: string | null): VistosDeSesion {
  const existente = vistosPorCliente.get(queryClient);
  if (existente && existente.idSesion === idSesion) return existente;
  const nueva: VistosDeSesion = { idSesion, vistos: null };
  vistosPorCliente.set(queryClient, nueva);
  return nueva;
}

type AccionFallida = { accion: "todas"; en: number } | { accion: "lote"; id: number; en: number };

export interface OpcionesNotificaciones {
  api: ClienteApi;
  idSesion: string | null;
  habilitado: boolean;
  confirmar?: (texto: string, esAviso?: boolean) => void;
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
  const [accionFallida, setAccionFallida] = useState<AccionFallida | null>(null);
  const [ultimaSesion, setUltimaSesion] = useState(idSesion);
  if (idSesion !== ultimaSesion) {
    setUltimaSesion(idSesion);
    setAccionFallida(null);
  }
  // B5: un hook desmontado (cambio de cuenta, cierre de sesión o remontaje del
  // marco) no escribe respuestas tardías en la caché que ya se vació.
  const activoRef = useRef(false);
  useEffect(() => {
    activoRef.current = true;
    return () => {
      activoRef.current = false;
    };
  }, []);

  function avisarDeNuevas(nuevas: NotificacionPlanificacion[]) {
    if (nuevas.length === 0) return;
    const mensaje = resumenDeNuevas(nuevas);
    // Aviso informativo, no éxito: el Toast lo distingue por su ícono (N5).
    avisar?.(mensaje, true);
    if (
      typeof document !== "undefined" &&
      document.visibilityState === "hidden" &&
      typeof Notification !== "undefined" &&
      Notification.permission === "granted"
    ) {
      try {
        // N10 + N15: el tag lleva id y total_viajes de cada lote avisado, así un
        // lote que crece vuelve a avisar y dos pestañas muestran el mismo aviso.
        new Notification("TrackerMex · Planificaciones", {
          body: mensaje,
          tag: `planificaciones-${nuevas.map((n) => `${n.id}-${n.total_viajes}`).join("-")}`,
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
    mutationFn: (id: number) => marcarPlanificacionLeida(api, id),
    onMutate: async () => {
      if (activoRef.current) setAccionFallida(null);
      // N14: cancela un sondeo en curso antes del clic para que no retire
      // el error si la marca falla justo antes de que responda el sondeo.
      await queryClient.cancelQueries({ queryKey, exact: true });
      // B8: la sesión se fija al pulsar, en el contexto de la mutación. El
      // `onSuccess` de un hook re-renderizado ya trae la sesión nueva en su
      // cierre, así que comparar contra la prop no basta al cambiar de cuenta.
      return { idSesion };
    },
    onSuccess: async (respuesta, id, contexto) => {
      if (!activoRef.current) return;
      // Si la cuenta cambió mientras la marca estaba pendiente, su respuesta
      // no pisa la caché ni los vistos de la sesión nueva (B5).
      if (contexto && contexto.idSesion !== idSesion) return;
      setAccionFallida(null);
      await queryClient.cancelQueries({ queryKey, exact: true });
      const entrada = entradaVistos(queryClient, idSesion);
      const previos = entrada.vistos;
      // Un lote que llega por primera vez en esta respuesta sí avisa; el que
      // se acaba de marcar, no (B2).
      const nuevas =
        previos === null
          ? []
          : respuesta.notificaciones.filter(
              (n) =>
                n.id !== id && n.viajes_nuevos > 0 && n.viajes_nuevos > (previos.get(n.id) ?? 0),
            );
      entrada.vistos = actualizarVistos(respuesta.notificaciones);
      queryClient.setQueryData(queryKey, respuesta);
      avisarDeNuevas(nuevas);
    },
    onError: async (_err, id, contexto) => {
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      // N16: también aquí se cancela el sondeo en curso, para que su
      // respuesta tardía no retire el error que se acaba de mostrar.
      await queryClient.cancelQueries({ queryKey, exact: true });
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      setAccionFallida({ accion: "lote", id, en: Date.now() });
    },
  });

  const marcarTodasMutation = useMutation({
    mutationFn: () => marcarTodasPlanificacionesLeidas(api),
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
      entradaVistos(queryClient, idSesion).vistos = actualizarVistos(respuesta.notificaciones);
      queryClient.setQueryData(queryKey, respuesta);
      avisar?.("Planificaciones marcadas como leídas.");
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

  const query = useQuery<RespuestaPlanificaciones>({
    queryKey,
    enabled: habilitado,
    retry: false,
    // Motor de reglas (18, R18): las planificaciones ya no sondean; las
    // refresca el flujo SSE (`useEventos`) y la recarga al (re)conectar.
    refetchInterval: false,
    refetchIntervalInBackground: permisoEscritorio === "granted",
    refetchOnWindowFocus: true,
    queryFn: ({ signal }) => obtenerPlanificaciones(api, signal),
  });

  useEffect(() => {
    if (!query.data) return;
    const actuales = query.data.notificaciones;
    const entrada = entradaVistos(queryClient, idSesion);
    if (entrada.vistos === null) {
      entrada.vistos = actualizarVistos(actuales);
      return;
    }

    const previos = entrada.vistos;
    const nuevas = actuales.filter(
      (n) => n.viajes_nuevos > 0 && n.viajes_nuevos > (previos.get(n.id) ?? 0),
    );
    entrada.vistos = actualizarVistos(actuales);
    avisarDeNuevas(nuevas);
  }, [query.data, queryClient, idSesion, avisarDeNuevas]);

  // B4: TanStack Query escucha visibilitychange; focus también se dispara al
  // volver desde otra ventana sin ocultar la pestaña. Si ya hay una petición
  // en curso, la comparten en vez de salir dos (mismo patrón que fase.ts).
  useEffect(() => {
    if (!habilitado) return;
    const alVolver = () => {
      void queryClient.refetchQueries(
        { queryKey: claveNotificaciones(idSesion), type: "active" },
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

  // B9: lo visible se deriva de un solo estado y dataUpdatedAt (que solo
  // crece), sin efectos intermedios que se desfasen entre acciones.
  const errorDeAccionVisible = accionFallida !== null && query.dataUpdatedAt <= accionFallida.en;
  const errorVisible = query.isError || errorDeAccionVisible;

  const reintentar = useCallback(async () => {
    if (errorDeAccionVisible && accionFallida?.accion === "lote") {
      await ejecutarMarcarLeida(accionFallida.id).catch(() => undefined);
      return;
    }
    if (errorDeAccionVisible && accionFallida?.accion === "todas") {
      await ejecutarMarcarTodas().catch(() => undefined);
      return;
    }
    await refetch();
  }, [errorDeAccionVisible, accionFallida, ejecutarMarcarLeida, ejecutarMarcarTodas, refetch]);

  const notificaciones = query.data?.notificaciones ?? [];
  const noLeidas = query.data?.no_leidas ?? 0;
  const soloLectura = query.data?.solo_lectura ?? false;

  return {
    notificaciones,
    noLeidas,
    soloLectura,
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

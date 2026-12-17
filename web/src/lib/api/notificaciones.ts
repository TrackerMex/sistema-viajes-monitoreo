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
  const ultimaAccionFallidaRef = useRef<{ tipo: "lote"; id: number } | { tipo: "todas" } | null>(
    null,
  );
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
        // N10: el tag lleva los ids de los lotes avisados. Un tag fijo
        // reemplazaría el aviso anterior sin volver a sonar; con los ids,
        // cada lote avisa una vez y dos pestañas muestran el mismo aviso.
        new Notification("TrackerMex · Planificaciones", {
          body: mensaje,
          tag: `planificaciones-${nuevas.map((n) => n.id).join("-")}`,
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
      ultimaAccionFallidaRef.current = null;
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
    onError: (_err, id) => {
      ultimaAccionFallidaRef.current = { tipo: "lote", id };
    },
  });

  const marcarTodasMutation = useMutation({
    mutationFn: () => marcarTodasPlanificacionesLeidas(api),
    onMutate: async () => {
      return { idSesion };
    },
    onSuccess: async (respuesta, _variables, contexto) => {
      if (!activoRef.current) return;
      if (contexto && contexto.idSesion !== idSesion) return;
      ultimaAccionFallidaRef.current = null;
      await queryClient.cancelQueries({ queryKey, exact: true });
      entradaVistos(queryClient, idSesion).vistos = actualizarVistos(respuesta.notificaciones);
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

  // N3: un error de marcado deja de mostrarse en cuanto un sondeo POSTERIOR
  // al fallo sale bien (el éxito que ya había no lo borra al aparecer). Las
  // marcas son instantes: el éxito debe ser estrictamente posterior al error.
  const hayErrorDeAccion = marcarLeidaMutation.isError || marcarTodasMutation.isError;
  const [exitoEn, setExitoEn] = useState(0);
  const [errorDeAccionEn, setErrorDeAccionEn] = useState<number | null>(null);
  useEffect(() => {
    if (query.isSuccess) setExitoEn(Date.now());
  }, [query.dataUpdatedAt, query.isSuccess]);
  useEffect(() => {
    if (hayErrorDeAccion && errorDeAccionEn === null) setErrorDeAccionEn(Date.now());
    if (!hayErrorDeAccion && errorDeAccionEn !== null) setErrorDeAccionEn(null);
  }, [hayErrorDeAccion, errorDeAccionEn]);
  const errorDeAccionVisible =
    hayErrorDeAccion && !(errorDeAccionEn !== null && exitoEn > errorDeAccionEn);
  // B7: la acción fallida se olvida en cuanto su error deja de mostrarse,
  // sea cual sea la causa (un sondeo bueno posterior, otra acción, el
  // cierre/reapertura del panel o el cambio de sesión, que ya limpia el
  // ref arriba). Así «Reintentar» solo repite lo que el error visible dice:
  // si solo queda el error de la consulta, vuelve a consultar.
  useEffect(() => {
    if (!errorDeAccionVisible) ultimaAccionFallidaRef.current = null;
  }, [errorDeAccionVisible]);
  const errorVisible = query.isError || errorDeAccionVisible;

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

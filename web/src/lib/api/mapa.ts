// Consultas y sondeo de mapa en vivo (mapa-en-vivo, R5, R7).
// Los tipos son locales de `contrato-previo.md` hasta que la parte 2
// publique `contrato-listo.md` con los esquemas generados en `tipos.ts`.
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback } from "react";

import type { ClienteApi } from "../auth/api";

export const INTERVALO_SONDEO_MAPA_MS = 30_000;

export interface PosicionGpsMapa {
  lat: number;
  lng: number;
  velocidad: number;
  rumbo: number;
  detenido: boolean;
  ts: string;
}

export interface UnidadSeguimientoVivo {
  unidad_id: number;
  economico: string;
  viaje_id: number | null;
  folio: string | null;
  cliente_id: number;
  cliente: string;
  operador: string | null;
  estado_viaje: string | null;
  con_retraso: boolean;
  gps: PosicionGpsMapa | null;
  eta: string | null;
  km_restantes: number | null;
  avance_pct: number | null;
}

export interface RespuestaSeguimientoVivo {
  unidades: UnidadSeguimientoVivo[];
  actualizado_at: string;
}

export interface ParadaMapaApi {
  tipo: "origen" | "destino" | "parada";
  etiqueta: string;
  lat: number;
  lng: number;
}

export interface RespuestaMapaViaje {
  viaje_id: number;
  folio: string;
  economico: string;
  estado_viaje: string;
  con_retraso: boolean;
  geocodificado: boolean;
  aviso_ruta: string | null;
  gps: PosicionGpsMapa | null;
  eta: string | null;
  km_restantes: number | null;
  avance_pct: number | null;
  paradas: ParadaMapaApi[];
  traza_real: [number, number][];
  tramo_programado: [number, number][];
}

function clienteDeMapa(api: ClienteApi) {
  return api as unknown as {
    GET: <T>(ruta: string, init?: { signal?: AbortSignal }) => Promise<{ data?: T }>;
  };
}

/**
 * Punto único de invalidación para mapa en vivo (R7): hoy respalda el sondeo
 * cada 30 s; cuando la 18 publique su flujo SSE autorizado, se enchufa aquí sin
 * tocar las pantallas.
 */
export function useActualizacionMapa() {
  const queryClient = useQueryClient();
  const invalidar = useCallback(
    () =>
      queryClient.invalidateQueries({
        predicate: (consulta) =>
          consulta.queryKey[0] === "seguimiento-vivo" || consulta.queryKey[0] === "viaje-mapa",
      }),
    [queryClient],
  );
  return { invalidar, intervaloMs: INTERVALO_SONDEO_MAPA_MS };
}

export function useSeguimientoVivo(api: ClienteApi, habilitado = true) {
  const { intervaloMs } = useActualizacionMapa();
  return useQuery<RespuestaSeguimientoVivo>({
    queryKey: ["seguimiento-vivo"],
    enabled: habilitado,
    retry: false,
    refetchInterval: intervaloMs,
    queryFn: async ({ signal }) => {
      const { data } = await clienteDeMapa(api).GET<RespuestaSeguimientoVivo>(
        "/api/v2/seguimiento-vivo",
        { signal },
      );
      if (!data) throw new Error("Respuesta de seguimiento en vivo incompleta.");
      return data;
    },
  });
}

export function useMapaDeViaje(api: ClienteApi, viajeId: number | null, habilitado = true) {
  const { intervaloMs } = useActualizacionMapa();
  return useQuery<RespuestaMapaViaje>({
    queryKey: ["viaje-mapa", viajeId],
    enabled: habilitado && viajeId !== null,
    retry: false,
    refetchInterval: intervaloMs,
    queryFn: async ({ signal }) => {
      const { data } = await clienteDeMapa(api).GET<RespuestaMapaViaje>(
        `/api/v2/viajes/${viajeId}/mapa`,
        { signal },
      );
      if (!data) throw new Error("Respuesta de mapa del viaje incompleta.");
      return data;
    },
  });
}

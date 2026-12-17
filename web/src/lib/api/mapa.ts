// Consultas y sondeo de mapa en vivo (mapa-en-vivo, R5, R7). Los tipos son
// los generados del contrato publicado (`contrato-listo.md`); las trazas del
// generador llegan como `number[][]` y aquí se convierten a tuplas.
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback } from "react";

import type { ClienteApi } from "../auth/api";
import type { components } from "./tipos";

export const INTERVALO_SONDEO_MAPA_MS = 30_000;

export type PosicionGpsMapa = components["schemas"]["PosicionGps"];
export type UnidadSeguimientoVivo = components["schemas"]["UnidadEnVivo"];
export type RespuestaSeguimientoVivo = components["schemas"]["SeguimientoEnVivo"];
export type ParadaMapaApi = components["schemas"]["ParadaDelMapa"];

/** Como el generado, pero con las trazas ya como pares `[lng, lat]`. */
export type RespuestaMapaViaje = Omit<
  components["schemas"]["MapaDelViaje"],
  "traza_real" | "tramo_programado"
> & {
  traza_real: [number, number][];
  tramo_programado: [number, number][];
};

function aPares(puntos: number[][]): [number, number][] {
  return puntos.flatMap((punto) =>
    punto.length >= 2 ? [[punto[0]!, punto[1]!] as [number, number]] : [],
  );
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
      const opciones = signal ? { signal } : {};
      const { data } = await api.GET("/api/v2/seguimiento-vivo", opciones);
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
      const opciones = signal
        ? { params: { path: { id: String(viajeId!) } }, signal }
        : { params: { path: { id: String(viajeId!) } } };
      const { data } = await api.GET("/api/v2/viajes/{id}/mapa", opciones);
      if (!data) throw new Error("Respuesta de mapa del viaje incompleta.");
      return {
        ...data,
        traza_real: aPares(data.traza_real),
        tramo_programado: aPares(data.tramo_programado),
      };
    },
  });
}

// Datos del motor de reglas (motor-reglas, R1–R17): reglas, alertas,
// acciones y resumen por viaje. Los tipos son los del contrato generado
// (parte 1). Las claves propias (`["acciones"]`, `["alertas"]`,
// `["alertas-resumen"]`, `["reglas"]`) cuelgan del prefijo que invalida
// `useEventos` (web-sse-plan §1).
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useRef } from "react";

import type { ClienteApi } from "../auth/api";
import { nuevaClave, versionConComillas } from "./importaciones";
import type { components } from "./tipos";

export type Regla = components["schemas"]["Regla"];
export type ListaReglas = components["schemas"]["ListaReglas"];
export type Accion = components["schemas"]["Accion"];
export type ListaAcciones = components["schemas"]["ListaAcciones"];
export type Alerta = components["schemas"]["Alerta"];
export type ListaAlertas = components["schemas"]["ListaAlertas"];
export type ResumenPorViaje = components["schemas"]["ResumenPorViaje"];
export type ResumenAlertas = Record<string, ResumenPorViaje>;

/** Rangos de umbral por regla (design de la 18; el dominio los valida igual). */
export const RANGOS_UMBRAL: Record<string, { minimo: number; maximo: number }> = {
  salida_tarde: { minimo: 5, maximo: 240 },
  retraso_acumulado: { minimo: 15, maximo: 480 },
  citas_empalmadas: { minimo: 5, maximo: 120 },
  monitorista_saturado: { minimo: 5, maximo: 200 },
};

export interface FiltrosDeAcciones {
  estado?: string | undefined;
  regla?: string | undefined;
  viaje?: number | undefined;
  limite?: number | undefined;
  pagina?: number | undefined;
}

export function claveAcciones(filtros: FiltrosDeAcciones) {
  return [
    "acciones",
    filtros.estado ?? "",
    filtros.regla ?? "",
    filtros.viaje ?? "",
    filtros.pagina ?? 1,
    filtros.limite ?? 50,
  ] as const;
}

export function claveAlertasResumen(ids: number[]) {
  return ["alertas-resumen", [...ids].sort((a, b) => a - b).join(",")] as const;
}

export const claveReglas = ["reglas"] as const;

export async function obtenerReglas(api: ClienteApi, signal?: AbortSignal): Promise<ListaReglas> {
  const { data } = await api.GET("/api/v2/reglas", signal ? { signal } : {});
  if (!data) throw new Error("Respuesta de reglas incompleta.");
  return data;
}

export async function obtenerAcciones(
  api: ClienteApi,
  filtros: FiltrosDeAcciones,
  signal?: AbortSignal,
): Promise<ListaAcciones> {
  const { data } = await api.GET("/api/v2/acciones", {
    params: {
      query: {
        ...(filtros.estado ? { estado: filtros.estado } : {}),
        ...(filtros.regla ? { regla: filtros.regla } : {}),
        ...(filtros.viaje !== undefined ? { viaje: filtros.viaje } : {}),
        limite: filtros.limite ?? 50,
        pagina: filtros.pagina ?? 1,
      },
    },
    ...(signal ? { signal } : {}),
  });
  if (!data) throw new Error("Respuesta de acciones incompleta.");
  return data;
}

export async function obtenerResumenAlertas(
  api: ClienteApi,
  ids: number[],
  signal?: AbortSignal,
): Promise<ResumenAlertas> {
  const { data } = await api.GET("/api/v2/alertas/resumen", {
    params: { query: { viajes: ids.join(",") } },
    ...(signal ? { signal } : {}),
  });
  if (!data) throw new Error("Respuesta de resumen incompleta.");
  return data as ResumenAlertas;
}

export async function aprobarAccion(api: ClienteApi, id: number, clave: string): Promise<Accion> {
  const { data } = await api.POST("/api/v2/acciones/{id}/aprobar", {
    params: { path: { id }, header: { "Idempotency-Key": clave } },
  });
  if (!data) throw new Error("Respuesta de aprobación incompleta.");
  return data;
}

export async function editarAccion(
  api: ClienteApi,
  id: number,
  version: number,
  parametros: Record<string, unknown>,
): Promise<Accion> {
  const { data } = await api.PATCH("/api/v2/acciones/{id}", {
    params: {
      path: { id },
      header: { "If-Match": versionConComillas(String(version)) },
    },
    body: { parametros },
  });
  if (!data) throw new Error("Respuesta de edición incompleta.");
  return data;
}

export async function descartarAccion(
  api: ClienteApi,
  id: number,
  version: number,
  motivo?: string | undefined,
): Promise<Accion> {
  const { data } = await api.POST("/api/v2/acciones/{id}/descartar", {
    params: {
      path: { id },
      header: { "If-Match": versionConComillas(String(version)) },
    },
    body: motivo ? { motivo } : {},
  });
  if (!data) throw new Error("Respuesta de descarte incompleta.");
  return data;
}

export async function actualizarRegla(
  api: ClienteApi,
  clave: string,
  edicion: { umbral?: number | undefined; activa?: boolean | undefined },
): Promise<Regla> {
  const { data } = await api.PUT("/api/v2/reglas/{clave}", {
    params: { path: { clave } },
    body: {
      ...(edicion.umbral !== undefined ? { umbral: edicion.umbral } : {}),
      ...(edicion.activa !== undefined ? { activa: edicion.activa } : {}),
    },
  });
  if (!data) throw new Error("Respuesta de regla incompleta.");
  return data;
}

export function useReglas(api: ClienteApi, habilitado = true) {
  const consulta = useQuery<ListaReglas>({
    queryKey: claveReglas,
    enabled: habilitado,
    retry: false,
    queryFn: ({ signal }) => obtenerReglas(api, signal),
  });
  return {
    reglas: consulta.data?.reglas ?? [],
    cargando: consulta.isPending,
    error: consulta.isError,
    reintentar: consulta.refetch,
  };
}

export function useAcciones(api: ClienteApi, filtros: FiltrosDeAcciones, habilitado = true) {
  const consulta = useQuery<ListaAcciones>({
    queryKey: claveAcciones(filtros),
    enabled: habilitado,
    retry: false,
    queryFn: ({ signal }) => obtenerAcciones(api, filtros, signal),
  });
  return {
    acciones: consulta.data?.acciones ?? [],
    total: consulta.data?.total ?? 0,
    cargando: consulta.isPending,
    error: consulta.isError,
    reintentar: consulta.refetch,
  };
}

export function useResumenAlertas(api: ClienteApi, ids: number[]) {
  const ordenados = [...ids].sort((a, b) => a - b);
  return useQuery<ResumenAlertas>({
    queryKey: claveAlertasResumen(ordenados),
    enabled: ordenados.length > 0,
    retry: false,
    queryFn: ({ signal }) => obtenerResumenAlertas(api, ordenados, signal),
  });
}

export function activasDe(resumen: ResumenAlertas | undefined, viajeId: number): number {
  return resumen?.[String(viajeId)]?.activas ?? 0;
}

function invalidarDelMotor(queryClient: ReturnType<typeof useQueryClient>, extra: string[][] = []) {
  for (const queryKey of [["acciones"], ["alertas"], ["alertas-resumen"], ...extra]) {
    void queryClient.invalidateQueries({ queryKey });
  }
}

/** Aprobar (encargo 3): una clave de idempotencia por acción y intento
 * confirmado; si la respuesta se pierde, reintentar reusa la misma clave. */
export function useAprobarAccion(api: ClienteApi) {
  const queryClient = useQueryClient();
  const claves = useRef(new Map<number, string>());
  return useMutation({
    mutationFn: ({ id }: { id: number }) => {
      let clave = claves.current.get(id);
      if (!clave) {
        clave = nuevaClave();
        claves.current.set(id, clave);
      }
      return aprobarAccion(api, id, clave);
    },
    onSuccess: (_datos, variables) => {
      claves.current.delete(variables.id);
      invalidarDelMotor(queryClient, [
        ["incidencias", "contador"],
        ["notificaciones", "mensajes"],
        ["viajes"],
      ]);
    },
  });
}

export function useEditarAccion(api: ClienteApi) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({
      id,
      version,
      parametros,
    }: {
      id: number;
      version: number;
      parametros: Record<string, unknown>;
    }) => editarAccion(api, id, version, parametros),
    onSuccess: () => invalidarDelMotor(queryClient),
  });
}

export function useDescartarAccion(api: ClienteApi) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({
      id,
      version,
      motivo,
    }: {
      id: number;
      version: number;
      motivo?: string | undefined;
    }) => descartarAccion(api, id, version, motivo),
    onSuccess: () => invalidarDelMotor(queryClient),
  });
}

export function useActualizarRegla(api: ClienteApi) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({
      clave,
      edicion,
    }: {
      clave: string;
      edicion: { umbral?: number | undefined; activa?: boolean | undefined };
    }) => actualizarRegla(api, clave, edicion),
    onSuccess: () => void queryClient.invalidateQueries({ queryKey: claveReglas }),
  });
}

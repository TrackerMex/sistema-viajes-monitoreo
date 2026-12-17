// Lecturas y escrituras de Planificar con el cliente tipado del contrato
// (`lib/api/tipos.ts`, generado; la pantalla no declara formas propias).
import { ErrorDeApi, type ClienteApi } from "../../../lib/auth/api";
import type { components } from "../../../lib/api/tipos";
import type { ViajeDetalle } from "./envio";

export type UnidadDePlanificar = components["schemas"]["Unidad"];
export type OperadorDePlanificar = components["schemas"]["Operador"];
export type RutaFrecuente = components["schemas"]["RutaFrecuente"];
export type Empalme = components["schemas"]["Empalme"];

export async function listarUnidades(api: ClienteApi, clienteId: number, signal?: AbortSignal) {
  const { data } = await api.GET("/api/v2/unidades", {
    params: { query: { cliente: clienteId } },
    ...(signal ? { signal } : {}),
  });
  return { unidades: data?.unidades ?? [] };
}

export async function listarOperadores(api: ClienteApi, clienteId: number, signal?: AbortSignal) {
  const { data } = await api.GET("/api/v2/operadores", {
    params: { query: { cliente: clienteId } },
    ...(signal ? { signal } : {}),
  });
  return { operadores: data?.operadores ?? [], total: data?.total ?? 0 };
}

export async function buscarRutasFrecuentes(
  api: ClienteApi,
  clienteId: number,
  q: string,
  signal?: AbortSignal,
) {
  const { data } = await api.GET("/api/v2/rutas-frecuentes", {
    params: {
      query: { cliente: clienteId, limite: 10, ...(q.trim() !== "" ? { q: q.trim() } : {}) },
    },
    ...(signal ? { signal } : {}),
  });
  return { rutas: data?.rutas ?? [], total: data?.total ?? 0 };
}

export async function consultarEmpalmes(
  api: ClienteApi,
  parametros: {
    unidad: number;
    operador?: number | undefined;
    inicio: string;
    fin: string;
    excluirViaje?: number | undefined;
  },
  signal?: AbortSignal,
) {
  const { data } = await api.GET("/api/v2/empalmes", {
    params: {
      query: {
        unidad: parametros.unidad,
        inicio: parametros.inicio,
        fin: parametros.fin,
        ...(parametros.operador ? { operador: parametros.operador } : {}),
        ...(parametros.excluirViaje ? { excluir_viaje: parametros.excluirViaje } : {}),
      },
    },
    ...(signal ? { signal } : {}),
  });
  return { empalmes: data?.empalmes ?? [] };
}

export async function obtenerViaje(api: ClienteApi, id: number, signal?: AbortSignal) {
  const { data } = await api.GET("/api/v2/viajes/{id}", {
    params: { path: { id: String(id) } },
    ...(signal ? { signal } : {}),
  });
  if (!data?.viaje) throw new ErrorDeApi(500, "desconocido", "Faltan los datos del viaje.");
  return { viaje: data.viaje as ViajeDetalle };
}

export async function ocultarRuta(
  api: ClienteApi,
  cuerpo: components["schemas"]["RutaPorOcultar"],
  claveIdempotencia: string,
) {
  await api.POST("/api/v2/rutas-frecuentes/ocultar", {
    params: { header: { "Idempotency-Key": claveIdempotencia } },
    body: cuerpo,
  });
}

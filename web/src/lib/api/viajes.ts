import { useInfiniteQuery } from "@tanstack/react-query";
import { ErrorDeApi, type ClienteApi } from "../auth/api";
import { parametrosViajes, type BusquedaViajes } from "../dominio/filtrosViajes";
import type { Viaje } from "../dominio/viajes";

function sinDuplicados(paginas: { viajes: Viaje[] }[]) {
  const porId = new Map<number, Viaje>();
  for (const pagina of paginas) {
    for (const viaje of pagina.viajes) porId.set(viaje.id, viaje);
  }
  return porId;
}

export function useViajesPaginados(api: ClienteApi, busqueda: BusquedaViajes) {
  const params = parametrosViajes(busqueda);
  const consulta = useInfiniteQuery({
    queryKey: ["viajes", "lista", params],
    initialPageParam: 1,
    retry: false,
    queryFn: async ({ pageParam, signal, client, queryKey }) => {
      try {
        const { data } = await api.GET("/api/v2/viajes", {
          params: { query: { ...params, con_tramos: true, limite: 50, pagina: pageParam } },
          signal,
        });
        if (!data) throw new Error("Respuesta de viajes incompleta.");
        return data;
      } catch (error) {
        // Vaciar la paginación al perder el permiso. Un fallo de red posterior
        // no debe restaurar filas de la copia anterior al reintentar.
        if (!signal.aborted && error instanceof ErrorDeApi && error.estado === 403)
          client.setQueryData(queryKey, { pages: [], pageParams: [] });
        throw error;
      }
    },
    getNextPageParam: (ultima, paginas, pagina) =>
      ultima.viajes.length && pagina < 10000 && sinDuplicados(paginas).size < ultima.total
        ? pagina + 1
        : undefined,
  });
  const paginas = consulta.data?.pages ?? [];
  return {
    consulta,
    viajes: Array.from(sinDuplicados(paginas).values()),
    total: paginas.at(-1)?.total,
    filtrado: Object.keys(params).length > 0,
  };
}

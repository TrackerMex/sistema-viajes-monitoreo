import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { useSeguimientoVivo } from "../../lib/api/mapa";
import { useAhora } from "../../lib/useAhora";
import { RedEnVivo } from "../../lib/ui/RedEnVivo";
import { clientesValidos } from "../../lib/dominio/filtrosViajes";
import type { ClienteApi } from "../../lib/auth/api";
import { encabezadoDeHoy, hoyEnCdmx, saludo } from "../../lib/dominio/fechas";
import { BuscadorViajes } from "../../lib/ui/BuscadorViajes";
import { CronogramaOperadores } from "../../lib/ui/CronogramaOperadores";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { EnlaceBoton } from "../../lib/ui/EnlaceBoton";
import { ErrorDeConsulta } from "../../lib/ui/ErrorDeConsulta";
import { Esqueleto } from "../../lib/ui/Esqueleto";
import { FilaKpis } from "../../lib/ui/FilaKpis";
import { PanelOperativo } from "../../lib/ui/PanelOperativo";
import { TarjetaViajeDestacado } from "../../lib/ui/TarjetaViajeDestacado";
import { Vacio } from "../../lib/ui/Vacio";

export const Route = createFileRoute("/_monitoreo/inicio")({
  component: Inicio,
  validateSearch: ({ clientes }: Record<string, unknown>): { clientes?: string | undefined } => ({
    clientes: clientesValidos(clientes),
  }),
});

async function viajesDeHoy(
  api: ClienteApi,
  hoy: string,
  clientes: string | undefined,
  consulta: "retrasados" | "activos" | "cronograma",
  signal: AbortSignal,
) {
  const filtro =
    consulta === "retrasados"
      ? { con_retraso: true }
      : consulta === "activos"
        ? { solo_activos: true }
        : {};
  const { data } = await api.GET("/api/v2/viajes", {
    params: {
      query: {
        ...(clientes ? { clientes } : {}),
        desde: hoy,
        hasta: hoy,
        ...filtro,
        orden: "salida_asc",
        limite: consulta === "cronograma" ? 3 : 1,
        con_tramos: true,
      },
    },
    signal,
  });
  if (!data) throw new Error("Respuesta de viajes incompleta.");
  return data;
}

function SinViajes({ sinProgramados }: { sinProgramados: boolean }) {
  return (
    <Vacio accion={<EnlaceBoton to="/despacho">Abrir despacho</EnlaceBoton>}>
      {sinProgramados
        ? "No hay viajes programados para hoy. Cuando un cliente registre uno, aparecerá aquí."
        : "No hay viajes activos para destacar."}
    </Vacio>
  );
}

function Inicio() {
  const {
    sesion,
    auth: { api },
  } = Route.useRouteContext();
  const { clientes } = Route.useSearch();
  const ahora = useAhora();
  const hoy = hoyEnCdmx(ahora);
  const kpis = useQuery({
    queryKey: ["kpis", hoy, clientes],
    retry: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/kpis/hoy", {
        params: { query: clientes ? { clientes } : {} },
        signal,
      });
      if (!data) throw new Error("Respuesta de indicadores incompleta.");
      return data;
    },
  });
  const destacado = useQuery({
    queryKey: ["viajes", "destacado", hoy, clientes],
    retry: false,
    queryFn: async ({ signal }) => {
      const retrasados = await viajesDeHoy(api, hoy, clientes, "retrasados", signal);
      if (retrasados.viajes[0]) return retrasados.viajes[0];
      const activos = await viajesDeHoy(api, hoy, clientes, "activos", signal);
      return activos.viajes[0] ?? null;
    },
  });
  const vivo = useSeguimientoVivo(api);
  const cronograma = useQuery({
    queryKey: ["viajes", "cronograma", hoy, clientes],
    retry: false,
    queryFn: ({ signal }) => viajesDeHoy(api, hoy, clientes, "cronograma", signal),
  });
  const errorViajes = "No se pudieron cargar los viajes de hoy.";
  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo={saludo(ahora) + ", " + sesion.nombre}
        miga={encabezadoDeHoy(ahora)}
        herramientas={<BuscadorViajes api={api} ahora={ahora} />}
      />
      {kpis.isPending ? (
        <Esqueleto etiqueta="Cargando indicadores" className="min-h-48 lg:min-h-22" />
      ) : kpis.isError ? (
        <ErrorDeConsulta
          mensaje="No se pudieron cargar los indicadores."
          error={kpis.error}
          reintentar={() => void kpis.refetch()}
        />
      ) : (
        <FilaKpis datos={kpis.data} clientes={clientes} />
      )}
      <div className="grid min-w-0 grid-cols-1 gap-5 lg:grid-cols-3">
        <div className="grid min-w-0 lg:col-span-2">
          {destacado.isPending || (destacado.data === null && cronograma.isPending) ? (
            <Esqueleto etiqueta="Cargando viaje destacado" className="min-h-156 sm:min-h-146" />
          ) : destacado.isError ? (
            <ErrorDeConsulta
              error={destacado.error}
              mensaje={errorViajes}
              reintentar={() => void destacado.refetch()}
            />
          ) : destacado.data ? (
            <TarjetaViajeDestacado
              viaje={destacado.data}
              ahora={ahora}
              folioComoEnlace
              enVivo={vivo.data?.unidades.find((u) => u.viaje_id === destacado.data?.id) ?? null}
            />
          ) : (
            <SinViajes sinProgramados={cronograma.data?.total === 0} />
          )}
        </div>
        {kpis.isPending ? (
          <Esqueleto etiqueta="Cargando resumen" className="min-h-96" />
        ) : kpis.isSuccess ? (
          <PanelOperativo datos={kpis.data} recibido={new Date(kpis.dataUpdatedAt)} />
        ) : null}
      </div>
      <RedEnVivo api={api} />
      {cronograma.isPending ? (
        <Esqueleto etiqueta="Cargando cronograma" className="min-h-148 md:min-h-100" />
      ) : cronograma.isError ? (
        <ErrorDeConsulta
          error={cronograma.error}
          mensaje={errorViajes}
          reintentar={() => void cronograma.refetch()}
        />
      ) : cronograma.data.total > 0 ? (
        <CronogramaOperadores
          titulo="Cronograma de viajes"
          enlace={{ a: "/despacho", texto: "Abrir despacho" }}
          viajes={cronograma.data.viajes}
          ahora={ahora}
          unidades={vivo.data?.unidades}
        />
      ) : destacado.data === null ? null : (
        <SinViajes sinProgramados />
      )}
    </div>
  );
}

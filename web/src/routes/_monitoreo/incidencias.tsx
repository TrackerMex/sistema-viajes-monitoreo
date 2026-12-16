// Incidencias de tracker (migracion-escritura-monitoreo, R21, R31 y R32): ruta
// delgada sobre ColaIncidencias. Lee la cola con el cliente existente y
// delega cada escritura en `useOperacion` (fase, errores, confirmación,
// reintento y recarga).
import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";

import type { components } from "../../lib/api/tipos";
import { useOperacion } from "../../lib/api/operacion";
import {
  ColaIncidencias,
  type FiltroEstadoIncidencia,
  type OrigenIncidencia,
} from "../../lib/ui/ColaIncidencias";
import { ElegirViajeIncidencia } from "../../lib/ui/ElegirViajeIncidencia";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { ErrorDeConsulta } from "../../lib/ui/ErrorDeConsulta";
import { Esqueleto } from "../../lib/ui/Esqueleto";

type RespuestaDeIncidencias = components["schemas"]["ListaIncidencias"];

interface BusquedaIncidencias {
  origen?: OrigenIncidencia | undefined;
  estado?: FiltroEstadoIncidencia | undefined;
  pagina?: number | undefined;
}

const ORIGENES: readonly OrigenIncidencia[] = ["viaje", "seguimiento"];
const FILTROS: readonly FiltroEstadoIncidencia[] = [
  "activas",
  "abiertas",
  "en_seguimiento",
  "resueltas",
  "todas",
];

function validarBusqueda(busqueda: Record<string, unknown>): BusquedaIncidencias {
  const origen = ORIGENES.find((valor) => valor === busqueda.origen);
  const estado = FILTROS.find((valor) => valor === busqueda.estado);
  const pagina =
    typeof busqueda.pagina === "number" &&
    Number.isSafeInteger(busqueda.pagina) &&
    busqueda.pagina > 0
      ? busqueda.pagina
      : undefined;
  return { origen, estado, pagina };
}

export const Route = createFileRoute("/_monitoreo/incidencias")({
  component: Incidencias,
  validateSearch: validarBusqueda,
});

function Incidencias() {
  const {
    auth: { api },
  } = Route.useRouteContext();
  const busqueda = Route.useSearch();
  const navegar = Route.useNavigate();
  const { enviar, aviso, deshabilitado, guardando } = useOperacion(api);

  const origen = busqueda.origen ?? "viaje";
  const filtro = busqueda.estado ?? "activas";
  const pagina = busqueda.pagina ?? 1;

  const consulta = useQuery({
    queryKey: ["incidencias", origen, filtro, pagina],
    retry: false,
    queryFn: ({ signal }) =>
      api<RespuestaDeIncidencias>(
        `/api/v2/incidencias?origen=${origen}&estado=${filtro}&pagina=${pagina}&limite=50`,
        { signal },
      ),
  });

  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="Incidencias"
        miga="OPERACIÓN / INCIDENCIAS"
        herramientas={<ElegirViajeIncidencia api={api} deshabilitado={deshabilitado} />}
      />
      {consulta.isPending ? (
        <div aria-busy="true">
          <Esqueleto etiqueta="Cargando incidencias" className="min-h-48" />
        </div>
      ) : consulta.isError ? (
        <ErrorDeConsulta
          error={consulta.error}
          mensaje="No se pudo cargar la lista."
          reintentar={() => void consulta.refetch()}
        />
      ) : (
        <ColaIncidencias
          datos={consulta.data}
          origen={origen}
          filtro={filtro}
          aviso={aviso}
          deshabilitado={deshabilitado}
          guardando={guardando}
          alCambiarOrigen={(siguiente) =>
            void navegar({
              search: (previa) => ({ ...previa, origen: siguiente, pagina: undefined }),
            })
          }
          alCambiarFiltro={(siguiente) =>
            void navegar({
              search: (previa) => ({ ...previa, estado: siguiente, pagina: undefined }),
            })
          }
          alPaginar={(siguiente) =>
            void navegar({ search: (previa) => ({ ...previa, pagina: siguiente }) })
          }
          alDarSeguimiento={(incidencia) =>
            enviar(
              "PUT",
              `/api/v2/incidencias/${incidencia.origen}/${incidencia.id}/estado`,
              incidencia.version,
              { estado: "en_seguimiento" },
              "Incidencia en seguimiento. Quedó registrada en la bitácora del viaje.",
            )
          }
          alResolver={(incidencia) =>
            enviar(
              "PUT",
              `/api/v2/incidencias/${incidencia.origen}/${incidencia.id}/estado`,
              incidencia.version,
              { estado: "resuelta" },
              "Incidencia resuelta. Quedó registrada en la bitácora del viaje.",
            )
          }
          alAnular={(incidencia, motivo) =>
            enviar(
              "POST",
              `/api/v2/incidencias/${incidencia.origen}/${incidencia.id}/anulaciones`,
              incidencia.version,
              { motivo },
              "Incidencia anulada. Quedó registrada en la bitácora del viaje.",
            )
          }
        />
      )}
    </div>
  );
}

// Mis solicitudes (cliente) de tracker
// (migracion-escritura-monitoreo, R25-R26 y R33): ruta delgada sobre
// MisSolicitudes. La lista propia sale del GET tipado de
// `/solicitudes-edicion/propias` y, solo para `cliente_editor`, los
// despachos de `GET /despachos` con su versión y su disponibilidad para
// solicitar, paginados con la página en la URL validada (`?pagina=`). Las
// mutaciones delegan en `useOperacion` (fase, errores, confirmación,
// reintento y recarga).
import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";

import { useOperacion } from "../../lib/api/operacion";
import type { components } from "../../lib/api/tipos";
import { Boton } from "../../lib/ui/Boton";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { ErrorDeConsulta } from "../../lib/ui/ErrorDeConsulta";
import { Esqueleto } from "../../lib/ui/Esqueleto";
import {
  MisSolicitudes,
  type DespachoSolicitable,
  type SolicitudPropia,
} from "../../lib/ui/MisSolicitudes";

const LIMITE_DESPACHOS = 50;

interface BusquedaMisSolicitudes {
  historial?: number | undefined;
  pagina?: number | undefined;
}

function validarBusqueda(busqueda: Record<string, unknown>): BusquedaMisSolicitudes {
  const numeroPagina = (valor: unknown) =>
    typeof valor === "number" && Number.isSafeInteger(valor) && valor >= 1 && valor <= 10000
      ? valor
      : undefined;
  return { pagina: numeroPagina(busqueda.pagina), historial: numeroPagina(busqueda.historial) };
}

function comoMapa(valor: unknown): Record<string, unknown> | null {
  return valor !== null && typeof valor === "object" && !Array.isArray(valor)
    ? (valor as Record<string, unknown>)
    : null;
}

function aSolicitudPropia(solicitud: components["schemas"]["SolicitudEdicion"]): SolicitudPropia {
  return {
    id: solicitud.id,
    estado: solicitud.estado,
    folio: solicitud.folio ?? null,
    tramo_numero: solicitud.tramo_numero ?? null,
    cliente: solicitud.cliente,
    unidad: solicitud.unidad ?? null,
    motivo: solicitud.motivo,
    campos_solicitados: comoMapa(solicitud.campos_solicitados) ?? {},
    valores_actuales: comoMapa(solicitud.valores_actuales),
    valores_aplicados: comoMapa(solicitud.valores_aplicados),
    comentario_admin: solicitud.comentario_admin ?? null,
    created_at: solicitud.created_at,
    reviewed_at: solicitud.reviewed_at ?? null,
    applied_at: solicitud.applied_at ?? null,
  };
}

export const Route = createFileRoute("/_cliente/mis-solicitudes")({
  component: MisSolicitudesDeCliente,
  validateSearch: validarBusqueda,
});

function MisSolicitudesDeCliente() {
  const {
    sesion,
    auth: { api },
  } = Route.useRouteContext();
  const busqueda = Route.useSearch();
  const navegar = Route.useNavigate();
  const { enviar, guardando, aviso, deshabilitado } = useOperacion(api);

  const esEditor = sesion.rol === "cliente_editor";
  const pagina = busqueda.pagina ?? 1;

  const historial = busqueda.historial ?? 1;
  const irAlHistorial = (valor: number) =>
    void navegar({ search: (previa) => ({ ...previa, historial: valor }) });
  const consulta = useQuery({
    queryKey: ["solicitudes-edicion", "propias", historial],
    retry: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/solicitudes-edicion/propias", {
        params: { query: { pagina: historial, limite: 50 } },
        signal,
      });
      if (!data) throw new Error("Respuesta de tus solicitudes incompleta.");
      return data;
    },
  });
  const despachos = useQuery({
    queryKey: ["despachos", "para-solicitar", pagina],
    enabled: esEditor,
    retry: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/despachos", {
        params: { query: { pagina, limite: LIMITE_DESPACHOS } },
        signal,
      });
      if (!data) throw new Error("Respuesta de despachos incompleta.");
      return data;
    },
  });

  const miga =
    sesion.clientes.length === 1 && sesion.clientes[0]
      ? sesion.clientes[0].nombre
      : "PORTAL DEL CLIENTE";

  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina titulo="Mis solicitudes" miga={miga} />
      {consulta.isPending ? (
        <div aria-busy="true">
          <Esqueleto etiqueta="Cargando tus solicitudes" className="min-h-48" />
        </div>
      ) : consulta.isError ? (
        <ErrorDeConsulta
          error={consulta.error}
          mensaje="No se pudo cargar la lista."
          reintentar={() => void consulta.refetch()}
        />
      ) : (
        <MisSolicitudes
          solicitudes={consulta.data.solicitudes.map(aSolicitudPropia)}
          aviso={aviso}
          deshabilitado={deshabilitado}
          guardando={guardando}
          esEditor={esEditor}
          despachos={
            esEditor && despachos.data
              ? despachos.data.despachos.map((despacho): DespachoSolicitable => ({
                  ...despacho,
                  version: despacho.version ?? "",
                  puede_solicitar_edicion: despacho.puede_solicitar_edicion ?? false,
                  motivo_no_disponible: despacho.motivo_no_disponible ?? null,
                  campos_solicitables: despacho.campos_solicitables ?? [],
                }))
              : undefined
          }
          errorDespachos={esEditor && despachos.isError}
          paginaDespachos={despachos.data?.pagina ?? pagina}
          totalDespachos={despachos.data?.total ?? 0}
          limiteDespachos={despachos.data?.limite ?? LIMITE_DESPACHOS}
          alReintentarDespachos={() => void despachos.refetch()}
          alPaginarDespachos={(siguiente) =>
            void navegar({
              search: (previa) => ({ ...previa, pagina: siguiente }),
            })
          }
          alProponer={(despacho, motivo, cambios) =>
            enviar(
              "POST",
              `/api/v2/despachos/${despacho.id}/solicitudes-edicion`,
              despacho.version,
              { motivo, cambios },
              "Solicitud enviada. Quedó en Mis solicitudes.",
            )
          }
          alVolver={() => void navegar({ to: "/mis-viajes" })}
        />
      )}
      {consulta.data && (historial > 1 || consulta.data.total > consulta.data.limite) ? (
        <nav aria-label="Historial de solicitudes" className="flex flex-wrap items-center gap-3">
          <Boton
            variante="borde"
            disabled={historial <= 1}
            onClick={() => irAlHistorial(historial - 1)}
          >
            Anterior
          </Boton>
          <span>
            Página {historial} de{" "}
            {Math.max(historial, Math.ceil(consulta.data.total / consulta.data.limite))}
          </span>
          <Boton
            variante="borde"
            disabled={historial * consulta.data.limite >= consulta.data.total || historial >= 10000}
            onClick={() => irAlHistorial(historial + 1)}
          >
            Siguiente
          </Boton>
        </nav>
      ) : null}
    </div>
  );
}

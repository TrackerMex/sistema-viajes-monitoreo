import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { useState, type ReactNode } from "react";
import { ErrorDeApi } from "../../lib/auth/api";
import { Aviso } from "../../lib/ui/Aviso";
import { BitacoraViaje } from "../../lib/ui/BitacoraViaje";
import { Boton } from "../../lib/ui/Boton";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { EnlaceBoton } from "../../lib/ui/EnlaceBoton";
import { ErrorDeConsulta } from "../../lib/ui/ErrorDeConsulta";
import { Esqueleto } from "../../lib/ui/Esqueleto";
import { TablaProgramadoVsReal } from "../../lib/ui/TablaProgramadoVsReal";
import { TarjetaViajeDestacado } from "../../lib/ui/TarjetaViajeDestacado";
import { Vacio } from "../../lib/ui/Vacio";
import { useAhora } from "../../lib/useAhora";

export const Route = createFileRoute("/_monitoreo/viajes/$viajeId")({
  component: DetalleViaje,
  validateSearch: ({ tramo }): { tramo?: number | undefined } => ({
    tramo:
      typeof tramo === "number" && Number.isSafeInteger(tramo) && tramo > 0 ? tramo : undefined,
  }),
});

function Distribucion({ principal, lateral }: { principal: ReactNode; lateral: ReactNode }) {
  return (
    <div className="grid min-w-0 items-start gap-5 lg:grid-cols-[minmax(0,1.8fr)_minmax(0,1fr)]">
      <div className="flex min-w-0 flex-col gap-5">{principal}</div>
      <aside className="min-w-0">{lateral}</aside>
    </div>
  );
}

function NoEncontrado() {
  return (
    <Vacio accion={<EnlaceBoton to="/viajes">Volver a Viajes</EnlaceBoton>}>
      No encontramos ese viaje.
    </Vacio>
  );
}

function DetalleViaje() {
  const { viajeId } = Route.useParams();
  const id = Number(viajeId);
  if (!/^[1-9]\d*$/.test(viajeId) || !Number.isSafeInteger(id)) return <NoEncontrado />;
  return <Consulta key={id} id={id} />;
}

function Consulta({ id }: { id: number }) {
  const {
    auth: { api },
  } = Route.useRouteContext();
  const { tramo } = Route.useSearch();
  const navegar = Route.useNavigate();
  const ahora = useAhora();
  // El aviso y su botón permanecen montados durante un reintento.
  const [reintentando, marcarReintento] = useState(false);
  const {
    data: viaje,
    error,
    isFetching,
    refetch,
  } = useQuery({
    queryKey: ["viaje", id],
    retry: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/viajes/{id}", {
        params: { path: { id: String(id) } },
        signal,
      });
      if (!data?.viaje || data.viaje.id !== id) throw new Error("Respuesta de viaje incompleta.");
      return data.viaje;
    },
  });
  if (error instanceof ErrorDeApi) {
    if (error.estado === 404) return <NoEncontrado />;
    if (error.estado === 401 || error.estado === 403)
      return (
        <ErrorDeConsulta
          error={error}
          mensaje="No se pudo cargar el viaje."
          reintentar={() => void refetch()}
        />
      );
  }
  if (error || reintentando)
    return (
      <Aviso
        tono="error"
        acciones={
          <Boton
            cargando={isFetching}
            onClick={() => {
              marcarReintento(true);
              void refetch().finally(() => marcarReintento(false));
            }}
          >
            Reintentar
          </Boton>
        }
      >
        No se pudo cargar el viaje. Revisa tu conexión y vuelve a intentarlo.
      </Aviso>
    );
  if (!viaje)
    return (
      <div className="flex flex-col gap-6">
        <Esqueleto etiqueta="Cargando el viaje" className="h-16" />
        <Distribucion
          principal={
            <>
              <Esqueleto etiqueta="Cargando la tarjeta" className="h-120" />
              <Esqueleto etiqueta="Cargando horarios" className="h-96" />
            </>
          }
          lateral={<Esqueleto etiqueta="Cargando incidencias" className="h-64" />}
        />
      </div>
    );
  const tramos = viaje.tramos ?? [];
  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo={"Viaje " + viaje.folio}
        miga={"VIAJES / " + viaje.cliente_nombre}
        volver={{ a: "/viajes", etiqueta: "Volver a Viajes" }}
        herramientas={null}
      />
      <Distribucion
        principal={
          <>
            <TarjetaViajeDestacado viaje={viaje} ahora={ahora} folioComoEnlace={false} />
            <TablaProgramadoVsReal
              tramos={tramos}
              tramo={tramo}
              ocultarMonitorista={false}
              alCambiar={(numero) =>
                void navegar({ search: { tramo: numero }, resetScroll: false })
              }
            />
          </>
        }
        lateral={<BitacoraViaje tramos={tramos} ocultarMonitorista={false} />}
      />
    </div>
  );
}

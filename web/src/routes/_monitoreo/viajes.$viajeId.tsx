import { useQuery } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { useState, type ReactNode } from "react";
import { ErrorDeApi } from "../../lib/auth/api";
import { useFase } from "../../lib/api/fase";
import { useGuardarMonitoreo } from "../../lib/api/guardarMonitoreo";
import { rutaDeTramo, tramoEnCurso } from "../../lib/dominio/viajes";
import { AccionesEstadoViaje } from "../../lib/ui/AccionesEstadoViaje";
import { DialogoCompartir } from "../../lib/ui/DialogoCompartir";
import { CapturaSeguimiento } from "../../lib/ui/CapturaSeguimiento";
import { ConversacionViaje } from "../../lib/ui/ConversacionViaje";
import { DialogoAvisoOperador } from "../../lib/ui/DialogoAvisoOperador";
import { BitacoraViaje } from "../../lib/ui/BitacoraViaje";
import { EnviarPapelera } from "../../lib/ui/EnviarPapelera";
import { RegistrarIncidencia } from "../../lib/ui/RegistrarIncidencia";
import { Aviso } from "../../lib/ui/Aviso";
import { IncidenciasDeViaje } from "../../lib/ui/IncidenciasDeViaje";
import { Boton } from "../../lib/ui/Boton";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { EnlaceBoton } from "../../lib/ui/EnlaceBoton";
import { ErrorDeConsulta } from "../../lib/ui/ErrorDeConsulta";
import { Esqueleto } from "../../lib/ui/Esqueleto";
import { SeccionMapaDelViaje } from "../../lib/ui/SeccionMapaDelViaje";
import { TablaProgramadoVsReal } from "../../lib/ui/TablaProgramadoVsReal";
import { TarjetaViajeDestacado } from "../../lib/ui/TarjetaViajeDestacado";
import { PanelReglas } from "../../lib/ui/PanelReglas";
import { activasDe, useResumenAlertas } from "../../lib/api/reglas";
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
    <div className="grid min-w-0 items-start gap-5 lg:grid-cols-14">
      <div className="flex min-w-0 flex-col gap-5 lg:col-span-9">{principal}</div>
      <aside className="min-w-0 lg:col-span-5">{lateral}</aside>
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
  const fase = useFase(api);
  const [pagina, paginar] = useState(1);
  // El aviso y su botón permanecen montados durante un reintento.
  const [reintentando, marcarReintento] = useState(false);
  const {
    data: viaje,
    error,
    isFetching,
    refetch,
  } = useQuery({
    queryKey: pagina === 1 ? ["viaje", id] : ["viaje", id, pagina],
    refetchOnWindowFocus: false,
    retry: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/viajes/{id}", {
        params: { path: { id: String(id) }, query: pagina > 1 ? { pagina_eventos: pagina } : {} },
        signal,
      });
      if (!data?.viaje || data.viaje.id !== id) throw new Error("Respuesta de viaje incompleta.");
      return data.viaje;
    },
  });
  const resumen = useResumenAlertas(api, fase.soloLectura ? [] : [id]);
  const tramos = viaje?.tramos ?? [];
  const elegido = tramos.find((t) => t.tramo_numero === tramo) ?? tramoEnCurso(tramos);
  const cambios = useGuardarMonitoreo(api, id, viaje?.version, elegido?.id);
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
  const abierto =
    elegido &&
    !["cancelado", "completado"].includes(elegido.estado) &&
    !["cancelado", "completado"].includes(viaje.estado);
  const deshabilitado =
    fase.soloLectura || !viaje.version || cambios.conflicto || !!cambios.reintentar;
  const aviso = cambios.error ? (
    <Aviso
      tono="error"
      acciones={
        cambios.conflicto ? (
          <Boton onClick={cambios.actualizar}>Actualizar</Boton>
        ) : cambios.reintentar && !fase.soloLectura ? (
          <Boton cargando={cambios.guardando} onClick={() => void cambios.reintentar?.()}>
            Reintentar
          </Boton>
        ) : null
      }
    >
      {cambios.error}
    </Aviso>
  ) : null;
  const acciones = { deshabilitado, guardando: cambios.guardando, enviar: cambios.guardar };
  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo={"Viaje " + viaje.folio}
        miga={"VIAJES / " + viaje.cliente_nombre}
        volver={{ a: "/viajes", etiqueta: "Volver a Viajes" }}
        herramientas={
          <>
            <DialogoCompartir
              api={api}
              viajeId={viaje.id}
              folio={viaje.folio}
              subtitulo={`${viaje.folio} · ${rutaDeTramo(elegido)}`}
            />
            <DialogoAvisoOperador api={api} viajeId={viaje.id} />
            {elegido && abierto && viaje.version ? (
              <RegistrarIncidencia
                key={elegido.id}
                api={api}
                viaje={viaje}
                tramo={elegido}
                version={viaje.version}
              />
            ) : null}
          </>
        }
      />
      {aviso}
      {cambios.exito && <Aviso tono="exito">{cambios.exito}</Aviso>}
      <Distribucion
        principal={
          <>
            <PanelReglas api={api} />
            <TarjetaViajeDestacado
              viaje={viaje}
              ahora={ahora}
              folioComoEnlace={false}
              alertasActivas={activasDe(resumen.data, viaje.id)}
            />
            <SeccionMapaDelViaje api={api} viajeId={viaje.id} />
            <TablaProgramadoVsReal
              tramos={tramos}
              tramo={tramo}
              ocultarMonitorista={false}
              alCambiar={(numero) =>
                void navegar({ search: { tramo: numero }, resetScroll: false })
              }
            />
            <ConversacionViaje api={api} viajeId={viaje.id} />
            {elegido && viaje.version && (
              <section
                key={elegido.id}
                className="flex min-w-0 flex-col gap-4"
                aria-label="Monitoreo del tramo"
                aria-busy={cambios.guardando}
              >
                {abierto && (
                  <CapturaSeguimiento tramo={elegido} folio={viaje.folio} {...acciones} />
                )}
                <AccionesEstadoViaje viaje={viaje} tramo={elegido} aviso={aviso} {...acciones} />
                <EnviarPapelera
                  api={api}
                  viaje={viaje}
                  tramo={elegido}
                  version={viaje.version}
                  alEliminar={() => void navegar({ to: "/viajes" })}
                />
              </section>
            )}
          </>
        }
        lateral={
          <div className="flex flex-col gap-5">
            {viaje.eventos && (
              <BitacoraViaje
                folio={viaje.folio}
                eventos={viaje.eventos}
                aviso={aviso}
                deshabilitado={deshabilitado}
                guardando={cambios.guardando}
                alGuardar={async (texto) => {
                  const ok = await cambios.guardar("notas", { texto });
                  if (ok) paginar(1);
                  return ok;
                }}
                alPaginar={paginar}
              />
            )}
            <IncidenciasDeViaje
              tramos={tramos}
              titulo={viaje.eventos ? "Incidencias del viaje" : "Bitácora del viaje"}
              ocultarMonitorista={false}
            />
          </div>
        }
      />
    </div>
  );
}

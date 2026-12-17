import { createFileRoute } from "@tanstack/react-router";
import type { ClienteApi } from "../../lib/auth/api";
import { useViajesPaginados } from "../../lib/api/viajes";
import { estadoViaje } from "../../lib/dominio/estados";
import { hora } from "../../lib/dominio/fechas";
import { alCambiarFiltro, filtrosCola, validarCola } from "../../lib/dominio/filtrosViajes";
import { rutaDeTramo, tramoEnCurso, type Viaje } from "../../lib/dominio/viajes";
import { Avatar } from "../../lib/ui/Avatar";
import { BuscadorViajes } from "../../lib/ui/BuscadorViajes";
import { ChipEstado } from "../../lib/ui/ChipEstado";
import { ColaViajes } from "../../lib/ui/ColaViajes";
import { CronogramaOperadores } from "../../lib/ui/CronogramaOperadores";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { EnlaceBoton } from "../../lib/ui/EnlaceBoton";
import { Esqueleto } from "../../lib/ui/Esqueleto";
import { Filtros } from "../../lib/ui/Filtros";
import { ListaViajesPaginada } from "../../lib/ui/ListaViajesPaginada";
import { SeccionMapaDelViaje } from "../../lib/ui/SeccionMapaDelViaje";
import { Tarjeta } from "../../lib/ui/Tarjeta";
import { Vacio } from "../../lib/ui/Vacio";
import { useAhora } from "../../lib/useAhora";

export const Route = createFileRoute("/_monitoreo/despacho")({
  component: Despacho,
  validateSearch: validarCola,
});

function Resumen({ viaje, ahora, api }: { viaje: Viaje; ahora: Date; api: ClienteApi }) {
  const tramo = tramoEnCurso(viaje.tramos);
  const estado = estadoViaje(viaje, tramo, ahora);
  const cita = tramo?.descarga_programada ?? viaje.ultima_descarga;
  return (
    <Tarjeta aria-label="Viaje seleccionado" className="wrap-break-word">
      <header className="flex flex-wrap items-center gap-3">
        <h2 className="min-w-0 text-titulo-tarjeta">{viaje.folio}</h2>
        <ChipEstado tono={estado.tono} icono={estado.icono}>
          {estado.texto}
        </ChipEstado>
        <EnlaceBoton className="ml-auto" variante="borde" to={"/viajes/" + viaje.id}>
          Ver viaje
        </EnlaceBoton>
      </header>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="min-w-0">
          <p className="text-titulo-tarjeta">{rutaDeTramo(tramo)}</p>
          <p className="text-cuerpo-chico text-texto-2">{viaje.cliente_nombre}</p>
        </div>
        <div className="flex items-center gap-2 sm:flex-col sm:items-end sm:gap-0">
          <span className="text-cuerpo-chico text-texto-2">Cita</span>
          <span className="text-hora tabular-nums">{cita ? hora(cita) : "—"}</span>
        </div>
      </div>
      <div className="flex min-w-0 items-center gap-2 text-cuerpo-chico">
        <Avatar decorativo nombre={viaje.operador ?? ""} />
        <span className="min-w-0 font-medium">{viaje.operador || "Sin operador asignado"}</span>
        <span className="min-w-0 text-texto-2">{viaje.economico}</span>
      </div>
      <SeccionMapaDelViaje api={api} viajeId={viaje.id} etiqueta="Mapa de despacho" />
    </Tarjeta>
  );
}

function Despacho() {
  const {
    auth: { api },
  } = Route.useRouteContext();
  const busqueda = Route.useSearch();
  const navegar = Route.useNavigate();
  const ahora = useAhora();
  const lista = useViajesPaginados(api, busqueda);
  const { viajes, total, consulta } = lista;
  const idSeleccionado = busqueda.viaje ?? viajes[0]?.id;
  const seleccionado = viajes.find((v) => v.id === idSeleccionado);
  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="Despacho"
        miga="OPERACIÓN / DESPACHO"
        herramientas={<BuscadorViajes api={api} ahora={ahora} />}
      />
      <div className="grid min-w-0 grid-cols-1 items-start gap-5 lg:grid-cols-12">
        <section
          aria-label="Cola de viajes"
          className="flex min-w-0 flex-col gap-4 lg:col-span-5 xl:col-span-3"
        >
          <h2 className="flex flex-wrap items-center gap-2 text-titulo-tarjeta">
            Cola de viajes
            {total !== undefined && (
              <span className="rounded-pildora bg-control px-2 text-cuerpo-chico tabular-nums">
                {total}
              </span>
            )}
          </h2>
          <Filtros
            opciones={filtrosCola}
            etiqueta="Filtrar cola de viajes"
            valor={busqueda.filtro ?? (busqueda.con_retraso ? "con_retraso" : "todos")}
            alCambiar={(valor) =>
              void navegar({ search: alCambiarFiltro(busqueda, valor), resetScroll: false })
            }
          />
          <div className="flex min-w-0 flex-col gap-4 md:max-h-screen md:overflow-y-auto md:p-1">
            <ListaViajesPaginada
              cola
              lista={lista}
              busqueda={busqueda}
              limpiar={() => void navegar({ search: {} })}
            >
              {idSeleccionado !== undefined && (
                <ColaViajes
                  viajes={viajes}
                  seleccionado={idSeleccionado}
                  alSeleccionar={(viaje) =>
                    void navegar({ search: { ...busqueda, viaje }, resetScroll: false })
                  }
                />
              )}
            </ListaViajesPaginada>
          </div>
        </section>
        <div className="flex min-w-0 flex-col gap-5 lg:col-span-7 xl:col-span-6">
          {consulta.isPending ? (
            <>
              <Esqueleto etiqueta="Cargando viaje seleccionado" className="min-h-96" />
              <Esqueleto etiqueta="Cargando turno de operadores" className="min-h-100" />
            </>
          ) : (
            viajes.length > 0 && (
              <>
                {seleccionado ? (
                  <Resumen viaje={seleccionado} ahora={ahora} api={api} />
                ) : (
                  <Vacio>
                    {consulta.hasNextPage
                      ? "El viaje seleccionado no está entre los viajes cargados. Usa «Mostrar más» en la cola para continuar."
                      : "El viaje seleccionado no está disponible en esta cola. Elige otro viaje."}
                  </Vacio>
                )}
                <CronogramaOperadores
                  viajes={viajes.slice(0, 3)}
                  ahora={ahora}
                  titulo="Turno de operadores"
                  enlace={{ a: "/viajes", texto: "Ver viajes" }}
                />
              </>
            )
          )}
        </div>
        <Tarjeta
          tono="acento"
          aria-label="Acciones propuestas"
          className="wrap-break-word lg:col-span-12 xl:col-span-3"
        >
          <h2 className="text-titulo-tarjeta">Acciones propuestas</h2>
          <Vacio>
            No hay acciones propuestas todavía. Las sugerencias automáticas llegarán con el motor de
            reglas.
          </Vacio>
        </Tarjeta>
      </div>
    </div>
  );
}

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { CalendarPlus } from "lucide-react";
import { useEffect } from "react";

import { useViajesPaginados } from "../../lib/api/viajes";
import { hoyEnCdmx } from "../../lib/dominio/fechas";
import { consultaPortal, filtrosCliente, validarPortal } from "../../lib/dominio/filtrosCliente";
import { rutaDeTramo, tramoEnCurso } from "../../lib/dominio/viajes";
import { Aviso } from "../../lib/ui/Aviso";
import { Boton } from "../../lib/ui/Boton";
import { Campo } from "../../lib/ui/Campo";
import { ColaViajes } from "../../lib/ui/ColaViajes";
import { ConversacionViaje } from "../../lib/ui/ConversacionViaje";
import { DialogoCompartir } from "../../lib/ui/DialogoCompartir";
import { EnlaceBoton } from "../../lib/ui/EnlaceBoton";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { Esqueleto } from "../../lib/ui/Esqueleto";
import { Filtros } from "../../lib/ui/Filtros";
import { ListaViajesPaginada } from "../../lib/ui/ListaViajesPaginada";
import { AvisoIncidenciasCliente, ResumenMisViajes } from "../../lib/ui/ResumenMisViajes";
import { SeccionMapaDelViaje } from "../../lib/ui/SeccionMapaDelViaje";
import { TablaProgramadoVsReal } from "../../lib/ui/TablaProgramadoVsReal";
import { useAhora } from "../../lib/useAhora";
import { matrizDeCorreccion } from "./-planificar/envio";

export const Route = createFileRoute("/_cliente/mis-viajes")({
  component: MisViajes,
  validateSearch: validarPortal,
});

// R22/R24 + R12: viajes que alguna vez trajo la lista de una consulta, por
// QueryClient (sobrevive al remontaje de la ruta cuando la copia se
// refresca) y por parámetros de la consulta. Si el viaje pedido estuvo en
// la lista y una copia nueva lo retira, no se resucita pidiendo el detalle;
// si nunca estuvo (p. ej. el aviso de la campana enlaza a la segunda
// página), sí se pide por su id.
const enListaPorCliente = new WeakMap<object, Map<string, Set<number>>>();

function idsEnLista(queryClient: object, claveLista: string): Set<number> {
  let porConsulta = enListaPorCliente.get(queryClient);
  if (!porConsulta) {
    porConsulta = new Map();
    enListaPorCliente.set(queryClient, porConsulta);
  }
  let ids = porConsulta.get(claveLista);
  if (!ids) {
    ids = new Set();
    porConsulta.set(claveLista, ids);
  }
  return ids;
}

function MisViajes() {
  const {
    auth: { api },
    sesion: { clientes, rol },
  } = Route.useRouteContext();
  const esEditor = rol === "cliente_editor";
  const busqueda = Route.useSearch();
  const navegar = Route.useNavigate();
  const ahora = useAhora();
  const parametros = consultaPortal(busqueda, ahora);
  const lista = useViajesPaginados(api, parametros);
  const { consulta, viajes, total } = lista;
  // Un enlace a otra página no debe presentar el primer viaje como si fuera el solicitado.
  const seleccionado = busqueda.viaje ?? viajes[0]?.id;
  const enLista = viajes.find((v) => v.id === seleccionado);
  // R12: el viaje de un aviso de la campana puede no estar entre los ya
  // cargados (primera página u otra consulta). Cuando la lista ya respondió
  // y no lo trae, se pide por su id y se muestra su detalle y su
  // conversación igual que si estuviera en la lista. Pero si el viaje sí
  // venía en la primera respuesta de esta consulta y una copia nueva lo
  // retira de la lista (R22/R24), no se resucita pidiendo el detalle: esas
  // primeras ids se recuerdan por consulta.
  const queryClient = useQueryClient();
  const claveLista = JSON.stringify(parametros);
  useEffect(() => {
    if (!consulta.isSuccess) return;
    const ids = idsEnLista(queryClient, claveLista);
    for (const pagina of consulta.data?.pages ?? []) {
      for (const v of pagina.viajes) ids.add(v.id);
    }
  }, [claveLista, consulta.data, consulta.isSuccess, queryClient]);
  const retiradoPorCopia =
    busqueda.viaje !== undefined &&
    (enListaPorCliente.get(queryClient)?.get(claveLista)?.has(busqueda.viaje) ?? false);
  const pideSolicitado =
    busqueda.viaje !== undefined &&
    !enLista &&
    !retiradoPorCopia &&
    !consulta.isPending &&
    consulta.isSuccess;
  const solicitado = useQuery({
    queryKey: ["viaje", "solicitado", busqueda.viaje],
    enabled: pideSolicitado,
    retry: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/viajes/{id}", {
        params: { path: { id: String(busqueda.viaje) } },
        signal,
      });
      if (!data?.viaje || data.viaje.id !== busqueda.viaje) {
        throw new Error("Respuesta de viaje incompleta.");
      }
      return data.viaje;
    },
  });
  const viaje = enLista ?? (solicitado.data?.id === seleccionado ? solicitado.data : undefined);
  const tramos = viaje?.tramos ?? [];
  const tramo = tramos.find((t) => t.tramo_numero === busqueda.tramo) ?? tramoEnCurso(tramos);
  const miga = clientes.length === 1 && clientes[0] ? clientes[0].nombre : "PORTAL DEL CLIENTE";
  // R61/R62: agregar tramo y corregir programación solo en viajes abiertos
  // (`planificado` o `en_curso`, igual que la API en agregar_tramo.rs y
  // corregir_programacion.rs).
  const viajeAbierto = viaje?.estado === "planificado" || viaje?.estado === "en_curso";
  const puedeAgregarTramo =
    esEditor && viajeAbierto && tramos.some((t) => t.estado !== "cancelado");
  const hoy = hoyEnCdmx(ahora);
  const algunoCorregible =
    esEditor &&
    viajeAbierto &&
    tramos.some(
      (t) =>
        matrizDeCorreccion(
          {
            estado: t.estado,
            dia_captura: t.dia_captura ?? null,
          },
          hoy,
        ).editable,
    );
  const filtrar = (filtro: string | undefined, q: unknown, replace = false) =>
    void navegar({
      search: validarPortal({ filtro, q }),
      replace,
      resetScroll: false,
    });
  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="Mis viajes"
        miga={miga}
        herramientas={
          <>
            <EnlaceBoton variante="borde" to="/mis-solicitudes">
              Ver mis solicitudes
            </EnlaceBoton>
            {esEditor ? (
              <EnlaceBoton variante="principal" icono={CalendarPlus} to="/planificar">
                Planificar viaje
              </EnlaceBoton>
            ) : null}
          </>
        }
      />
      <div className="grid min-w-0 grid-cols-1 items-start gap-5 md:grid-cols-12">
        <section
          aria-label="Viajes de la empresa"
          className="flex min-w-0 flex-col gap-4 md:col-span-5 lg:col-span-4 xl:col-span-3"
        >
          <div className="flex flex-wrap items-center gap-2">
            <h2 className="text-titulo-tarjeta">Viajes de la empresa</h2>
            {total !== undefined && (
              <output aria-label="Total de viajes" className="text-texto-tenue tabular-nums">
                {total} {total === 1 ? "viaje" : "viajes"}
              </output>
            )}
          </div>
          <Campo
            tipo="busqueda"
            etiqueta="Buscar por folio, unidad, operador o ruta"
            etiquetaOculta
            placeholder="Buscar viajes"
            name="q"
            maxLength={100}
            autoComplete="off"
            spellCheck={false}
            value={busqueda.q ?? ""}
            onChange={(e) => filtrar(busqueda.filtro, e.currentTarget.value, true)}
          />
          <Filtros
            opciones={filtrosCliente}
            valor={busqueda.filtro ?? "todos"}
            etiqueta="Filtrar viajes"
            alCambiar={(valor) => filtrar(valor, busqueda.q)}
          />
          <ListaViajesPaginada
            lista={lista}
            busqueda={parametros}
            cola
            portal
            limpiar={() => void navegar({ search: {} })}
          >
            {viajes.length > 0 && seleccionado !== undefined && (
              <ColaViajes
                viajes={viajes}
                seleccionado={seleccionado}
                alSeleccionar={(id) =>
                  void navegar({
                    search: validarPortal({ ...busqueda, viaje: id, tramo: undefined }),
                    resetScroll: false,
                  })
                }
              />
            )}
          </ListaViajesPaginada>
        </section>
        <div className="flex min-w-0 flex-col gap-5 md:col-span-7 lg:col-span-8 xl:col-span-9">
          {consulta.isPending || (pideSolicitado && solicitado.isPending) ? (
            <Esqueleto etiqueta="Cargando viaje seleccionado" className="min-h-144" />
          ) : viaje ? (
            <>
              <ResumenMisViajes
                viaje={viaje}
                ahora={ahora}
                acciones={
                  // R14: para un cliente_editor solo en viajes de sus clientes;
                  // comparado aquí, en la pantalla, no solo en el componente.
                  rol === "cliente_editor" &&
                  clientes.some((cliente) => cliente.id === viaje.cliente_id) ? (
                    <DialogoCompartir
                      api={api}
                      viajeId={viaje.id}
                      folio={viaje.folio}
                      subtitulo={`${viaje.folio} · ${rutaDeTramo(tramo)}`}
                    />
                  ) : undefined
                }
              />
              <ConversacionViaje api={api} viajeId={viaje.id} />
              <SeccionMapaDelViaje api={api} viajeId={viaje.id} />
              <TablaProgramadoVsReal
                tramos={tramos}
                tramo={busqueda.tramo}
                ocultarMonitorista
                alCambiar={(numero) =>
                  void navegar({
                    search: { ...busqueda, viaje: viaje.id, tramo: numero },
                    resetScroll: false,
                  })
                }
              />
              <AvisoIncidenciasCliente tramo={tramo} />
              {esEditor ? (
                <div
                  className="flex min-w-0 flex-wrap gap-3"
                  aria-label="Acciones del viaje seleccionado"
                >
                  <EnlaceBoton variante="borde" to="/planificar" search={{ duplicar: viaje.id }}>
                    Duplicar viaje
                  </EnlaceBoton>
                  {puedeAgregarTramo ? (
                    <EnlaceBoton
                      variante="borde"
                      to="/planificar"
                      search={{ viaje: viaje.id, modo: "agregar-tramo" }}
                    >
                      Agregar tramo
                    </EnlaceBoton>
                  ) : null}
                  {algunoCorregible ? (
                    <EnlaceBoton
                      variante="borde"
                      to="/planificar"
                      search={{ viaje: viaje.id, modo: "corregir" }}
                    >
                      Corregir programación
                    </EnlaceBoton>
                  ) : null}
                </div>
              ) : null}
            </>
          ) : (
            viajes.length > 0 && (
              <Aviso
                tono="info"
                acciones={
                  <Boton variante="borde" onClick={() => filtrar(busqueda.filtro, busqueda.q)}>
                    Volver al primero
                  </Boton>
                }
              >
                {solicitado.isError || !consulta.hasNextPage
                  ? "No encontramos ese viaje en esta lista."
                  : "El viaje seleccionado no está entre los viajes cargados. Usa «Mostrar más» para continuar."}
              </Aviso>
            )
          )}
        </div>
      </div>
    </div>
  );
}

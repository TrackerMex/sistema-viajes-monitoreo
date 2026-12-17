// Pantalla Seguimiento en vivo (mapa-en-vivo, R4, R7–R11, N40).
import { createFileRoute } from "@tanstack/react-router";
import { Search } from "lucide-react";
import { Suspense, lazy, useEffect, useMemo, useRef, useState } from "react";

import { useSeguimientoVivo, type UnidadSeguimientoVivo } from "../../lib/api/mapa";
import { estadoEnVivo, type TonoEstadoEnVivo } from "../../lib/dominio/estadoEnVivo";
import { antiguedadDeDatos, formatearFechaHora, hora } from "../../lib/dominio/fechas";
import { kilometros } from "../../lib/dominio/kilometros";
import { Aviso } from "../../lib/ui/Aviso";
import { Avatar } from "../../lib/ui/Avatar";
import { Boton } from "../../lib/ui/Boton";
import { ChipEstado } from "../../lib/ui/ChipEstado";
import { DialogoCompartir } from "../../lib/ui/DialogoCompartir";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { Esqueleto } from "../../lib/ui/Esqueleto";
import { FichaUnidad, type UnidadFicha } from "../../lib/ui/FichaUnidad";
import { Filtros, type OpcionDeFiltro } from "../../lib/ui/Filtros";
import { ICONO_ESTADO_MAPA, type MarcadorMapa } from "../../lib/ui/MapaTracker";
import { Segmentado, type OpcionDeSegmentado } from "../../lib/ui/Segmentado";
import { TablaUnidades, type FilaUnidadTabla } from "../../lib/ui/TablaUnidades";
import { Vacio } from "../../lib/ui/Vacio";
import { Input } from "../../lib/ui/shadcn/input";
import { useAhora } from "../../lib/useAhora";
import { cn } from "../../lib/utils";

const MapaTracker = lazy(() => import("../../lib/ui/MapaTracker"));

type ModoVista = "mapa" | "mixta" | "lista";
type FiltroEstado = "todas" | "en_ruta" | "alertas";

const OPCIONES_VISTA: readonly OpcionDeSegmentado<ModoVista>[] = [
  { valor: "mapa", texto: "Mapa" },
  { valor: "mixta", texto: "Mixta" },
  { valor: "lista", texto: "Lista" },
];

const OPCIONES_ESTADO: readonly OpcionDeFiltro[] = [
  { valor: "todas", texto: "Todas" },
  { valor: "en_ruta", texto: "En ruta" },
  { valor: "alertas", texto: "Alertas" },
];

const TONO_TABLA: Record<TonoEstadoEnVivo, "ok" | "riesgo" | "retraso" | "neutro"> = {
  ok: "ok",
  retraso: "retraso",
  detenido: "neutro",
  neutro: "neutro",
};

function describirGps(unidad: UnidadSeguimientoVivo, ahora: Date): string {
  if (!unidad.gps) return "Sin señal GPS";
  return `${hora(unidad.gps.ts)}, ${antiguedadDeDatos(unidad.gps.ts, ahora)}`;
}

function aUnidadFicha(unidad: UnidadSeguimientoVivo, ahora: Date): UnidadFicha {
  const estado = estadoEnVivo(unidad.gps, unidad.con_retraso, ahora);
  const kmTexto =
    unidad.km_restantes !== null ? ` · ${kilometros(unidad.km_restantes)} km rest.` : "";
  return {
    unidadId: unidad.unidad_id,
    economico: unidad.economico,
    viajeId: unidad.viaje_id,
    folio: unidad.folio,
    operador: unidad.operador,
    ruta: `${unidad.cliente}${kmTexto}`,
    estadoTexto: estado.texto,
    tono: estado.tono,
    velocidad: unidad.gps ? unidad.gps.velocidad : null,
    detenido: unidad.gps ? unidad.gps.detenido : false,
    ultimoGpsTexto: describirGps(unidad, ahora),
    avancePct: unidad.avance_pct,
    etaTexto: unidad.eta ? hora(unidad.eta) : "—",
  };
}

export const Route = createFileRoute("/_monitoreo/seguimiento")({
  component: SeguimientoEnVivo,
});

function SeguimientoEnVivo() {
  const {
    auth: { api },
  } = Route.useRouteContext();

  const ahora = useAhora();
  const [vista, setVista] = useState<ModoVista>("mixta");
  const [filtroEstado, setFiltroEstado] = useState<FiltroEstado>("todas");
  const [busqueda, setBusqueda] = useState("");
  const [seleccionadaId, setSeleccionadaId] = useState<number | null>(null);
  const devolverFocoRef = useRef<HTMLElement | null>(null);
  const buscadorRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    const alPulsar = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        buscadorRef.current?.focus();
      }
    };
    document.addEventListener("keydown", alPulsar);
    return () => document.removeEventListener("keydown", alPulsar);
  }, []);

  const consulta = useSeguimientoVivo(api);

  const unidadesFiltradas = useMemo(() => {
    const lista = consulta.data?.unidades ?? [];
    const termino = busqueda.trim().toLowerCase();

    return lista.filter((u) => {
      const estado = estadoEnVivo(u.gps, u.con_retraso, ahora);
      if (filtroEstado === "en_ruta") {
        if (u.viaje_id === null || estado.tono === "neutro") return false;
      } else if (filtroEstado === "alertas") {
        if (estado.tono !== "retraso" && estado.tono !== "detenido") {
          return false;
        }
      }

      if (!termino) return true;
      return (
        u.economico.toLowerCase().includes(termino) ||
        (u.folio ?? "").toLowerCase().includes(termino) ||
        (u.operador ?? "").toLowerCase().includes(termino)
      );
    });
  }, [consulta.data?.unidades, filtroEstado, busqueda, ahora]);

  const marcadores = useMemo<MarcadorMapa[]>(() => {
    return unidadesFiltradas
      .filter((u) => u.gps !== null)
      .map((u) => {
        const estado = estadoEnVivo(u.gps, u.con_retraso, ahora);
        return {
          id: u.unidad_id,
          unidadId: u.unidad_id,
          economico: u.economico,
          estadoTexto: estado.texto,
          tono: estado.tono,
          lat: u.gps!.lat,
          lng: u.gps!.lng,
          seleccionado: u.unidad_id === seleccionadaId,
        };
      });
  }, [unidadesFiltradas, seleccionadaId, ahora]);

  const filasTabla = useMemo<FilaUnidadTabla[]>(() => {
    return unidadesFiltradas.map((u) => {
      const estado = estadoEnVivo(u.gps, u.con_retraso, ahora);
      return {
        unidad: u,
        estadoTexto: estado.texto,
        tono: TONO_TABLA[estado.tono],
        iconoTono: estado.tono,
        ultimoGpsTexto: describirGps(u, ahora),
      };
    });
  }, [unidadesFiltradas, ahora]);

  const unidadSeleccionada = useMemo(() => {
    if (seleccionadaId === null) return null;
    return unidadesFiltradas.find((u) => u.unidad_id === seleccionadaId) ?? null;
  }, [unidadesFiltradas, seleccionadaId]);

  const seleccionarUnidad = (id: number | string) => {
    const numerico = Number(id);
    if (!Number.isFinite(numerico)) return;
    if (document.activeElement instanceof HTMLElement) {
      devolverFocoRef.current = document.activeElement;
    }
    setSeleccionadaId(numerico);
  };

  const herramientasEncabezado = (
    <div className="flex min-w-0 flex-wrap items-center gap-2">
      <div className="relative min-w-[220px] sm:w-72">
        <Search
          aria-hidden="true"
          className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-texto-tenue"
        />
        <Input
          ref={buscadorRef}
          type="search"
          value={busqueda}
          onChange={(e) => setBusqueda(e.target.value)}
          placeholder="Buscar unidad o folio…"
          aria-label="Buscar unidad, folio u operador"
          className="min-h-11 pl-9 sm:pr-14"
        />
        <kbd
          aria-hidden="true"
          className="pointer-events-none absolute top-1/2 right-2.5 hidden -translate-y-1/2 rounded-chip border border-borde bg-control px-1.5 py-0.5 text-etiqueta text-texto-2 sm:inline-flex"
        >
          Ctrl K
        </kbd>
      </div>

      <Segmentado<ModoVista>
        etiqueta="Modo de vista"
        opciones={OPCIONES_VISTA}
        valor={vista}
        alCambiar={setVista}
      />

      {unidadSeleccionada?.viaje_id ? (
        <DialogoCompartir
          api={api}
          viajeId={unidadSeleccionada.viaje_id}
          folio={unidadSeleccionada.folio ?? unidadSeleccionada.economico}
          subtitulo={
            unidadSeleccionada.folio
              ? `${unidadSeleccionada.folio} · ${unidadSeleccionada.economico}`
              : unidadSeleccionada.economico
          }
          puedeCompartir
        />
      ) : null}
    </div>
  );

  const columnaUnidades = (
    <aside
      aria-label="Lista de unidades"
      className="flex min-w-0 flex-col gap-3 rounded-tarjeta border border-borde bg-tarjeta p-3"
    >
      <div className="flex items-baseline justify-between gap-2">
        <h2 className="text-titulo-tarjeta text-texto">
          Unidades{" "}
          <span className="font-normal text-texto-2 tabular-nums">{unidadesFiltradas.length}</span>
        </h2>
        {consulta.data?.actualizado_at ? (
          <span className="text-etiqueta text-texto-2 tabular-nums">
            {hora(consulta.data.actualizado_at)}
          </span>
        ) : null}
      </div>

      <Filtros
        etiqueta="Estado"
        opciones={OPCIONES_ESTADO}
        valor={filtroEstado}
        alCambiar={(v) => setFiltroEstado((v as FiltroEstado) || "todas")}
      />

      {unidadesFiltradas.length === 0 ? (
        <Vacio
          accion={
            busqueda || filtroEstado !== "todas" ? (
              <Boton
                variante="borde"
                onClick={() => {
                  setBusqueda("");
                  setFiltroEstado("todas");
                }}
              >
                Limpiar filtros
              </Boton>
            ) : undefined
          }
        >
          Sin unidades que coincidan con los filtros.
        </Vacio>
      ) : (
        <ul className="flex max-h-[460px] flex-col gap-2 overflow-y-auto pr-0.5">
          {unidadesFiltradas.map((u) => {
            const estado = estadoEnVivo(u.gps, u.con_retraso, ahora);
            const seleccionada = u.unidad_id === seleccionadaId;
            const avance = u.avance_pct !== null ? Math.max(0, Math.min(100, u.avance_pct)) : null;
            return (
              <li key={u.unidad_id}>
                <button
                  type="button"
                  aria-current={seleccionada ? "true" : undefined}
                  onClick={() => seleccionarUnidad(u.unidad_id)}
                  className={cn(
                    "flex min-h-11 w-full cursor-pointer flex-col gap-2 rounded-chip border bg-fondo p-3 text-left transition-colors focus-visible:foco",
                    seleccionada
                      ? "border-2 border-acento"
                      : "border-borde hover:border-borde-control",
                  )}
                >
                  <div className="flex min-w-0 items-center justify-between gap-2">
                    <div className="flex min-w-0 items-center gap-2">
                      <Avatar nombre={u.operador ?? ""} decorativo />
                      <span className="truncate text-cuerpo-chico font-semibold text-texto">
                        {u.operador ?? "Sin operador"}
                      </span>
                    </div>
                    <span className="shrink-0 text-cuerpo-chico font-semibold text-texto tabular-nums whitespace-nowrap">
                      {u.gps ? `${u.gps.velocidad} km/h` : "—"}
                    </span>
                  </div>

                  <p className="truncate text-etiqueta text-texto-2 tabular-nums whitespace-nowrap">
                    {u.folio ? `${u.economico} · ${u.folio}` : u.economico}
                    {u.km_restantes !== null ? ` · ${kilometros(u.km_restantes)} km` : ""}
                  </p>

                  <div className="flex min-w-0 items-center justify-between gap-2">
                    <ChipEstado
                      tono={TONO_TABLA[estado.tono]}
                      icono={ICONO_ESTADO_MAPA[estado.tono]}
                      className="shrink-0 whitespace-nowrap"
                    >
                      {estado.texto}
                    </ChipEstado>
                    {avance !== null ? (
                      <span className="text-etiqueta font-medium text-texto-2 tabular-nums whitespace-nowrap">
                        {avance}%
                      </span>
                    ) : null}
                  </div>

                  {avance !== null ? (
                    <div className="h-1.5 w-full overflow-hidden rounded-pildora bg-control">
                      <div className="h-full bg-acento" style={{ width: `${avance}%` }} />
                    </div>
                  ) : null}
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </aside>
  );

  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="Seguimiento en vivo"
        miga="OPERACIÓN / SEGUIMIENTO EN VIVO"
        herramientas={herramientasEncabezado}
      />

      {consulta.error && consulta.data ? (
        <Aviso
          tono="error"
          titulo="No se pudo actualizar el seguimiento"
          acciones={
            <Boton variante="borde" onClick={() => void consulta.refetch()}>
              Reintentar
            </Boton>
          }
        >
          {`Mostrando la última posición recibida (${formatearFechaHora(consulta.data.actualizado_at)}).`}
        </Aviso>
      ) : null}

      {consulta.isPending && !consulta.data ? (
        <div className="flex flex-col gap-4" aria-busy="true">
          <Esqueleto
            etiqueta="Cargando seguimiento en vivo"
            className="h-[520px] w-full rounded-tarjeta"
          />
        </div>
      ) : consulta.error && !consulta.data ? (
        <Aviso
          tono="error"
          titulo="No se pudo cargar el seguimiento en vivo"
          acciones={
            <Boton variante="borde" onClick={() => void consulta.refetch()}>
              Reintentar
            </Boton>
          }
        >
          Ocurrió un problema al consultar las posiciones actuales. Intenta de nuevo en unos
          segundos.
        </Aviso>
      ) : vista === "lista" ? (
        <div className="flex min-w-0 flex-col gap-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <h2 className="text-titulo-tarjeta text-texto">
              Unidades{" "}
              <span className="font-normal text-texto-2 tabular-nums">
                {unidadesFiltradas.length}
              </span>
            </h2>
            <Filtros
              etiqueta="Estado"
              opciones={OPCIONES_ESTADO}
              valor={filtroEstado}
              alCambiar={(v) => setFiltroEstado((v as FiltroEstado) || "todas")}
            />
          </div>
          {unidadesFiltradas.length === 0 ? (
            <Vacio
              accion={
                busqueda || filtroEstado !== "todas" ? (
                  <Boton
                    variante="borde"
                    onClick={() => {
                      setBusqueda("");
                      setFiltroEstado("todas");
                    }}
                  >
                    Limpiar filtros
                  </Boton>
                ) : undefined
              }
            >
              Sin unidades que coincidan con los filtros o el término de búsqueda.
            </Vacio>
          ) : (
            <div
              className={
                unidadSeleccionada
                  ? "grid min-w-0 gap-4 lg:grid-cols-[minmax(0,1fr)_24rem]"
                  : "min-w-0"
              }
            >
              <TablaUnidades
                filas={filasTabla}
                alSeleccionar={(u) => seleccionarUnidad(u.unidad_id)}
              />
              {unidadSeleccionada ? (
                <div className="w-full">
                  <FichaUnidad
                    unidad={aUnidadFicha(unidadSeleccionada, ahora)}
                    api={api}
                    variante="fija"
                    devolverFoco={devolverFocoRef}
                    alCerrar={() => setSeleccionadaId(null)}
                  />
                </div>
              ) : null}
            </div>
          )}
        </div>
      ) : (
        <div className="grid min-w-0 gap-4 lg:grid-cols-[20rem_minmax(0,1fr)]">
          {columnaUnidades}

          <div
            className={cn(
              "min-w-0",
              vista === "mixta" && unidadSeleccionada
                ? "grid gap-4 xl:grid-cols-[minmax(0,1fr)_22rem]"
                : "relative",
            )}
          >
            <Suspense
              fallback={
                <Esqueleto etiqueta="Cargando mapa" className="h-[520px] w-full rounded-tarjeta" />
              }
            >
              <MapaTracker
                marcadores={marcadores}
                alSeleccionar={(m) => seleccionarUnidad(m.unidadId ?? m.id)}
                altura="520px"
                etiqueta="Mapa de seguimiento en vivo"
                controlesIzquierda={vista === "mapa" && Boolean(unidadSeleccionada)}
              />
            </Suspense>

            {unidadSeleccionada ? (
              vista === "mapa" ? (
                <div className="mt-3 lg:absolute lg:top-3 lg:right-3 lg:z-20 lg:mt-0 lg:w-96">
                  <FichaUnidad
                    unidad={aUnidadFicha(unidadSeleccionada, ahora)}
                    api={api}
                    variante="flotante"
                    devolverFoco={devolverFocoRef}
                    alCerrar={() => setSeleccionadaId(null)}
                  />
                </div>
              ) : (
                <div className="min-w-0">
                  <FichaUnidad
                    unidad={aUnidadFicha(unidadSeleccionada, ahora)}
                    api={api}
                    variante="fija"
                    devolverFoco={devolverFocoRef}
                    alCerrar={() => setSeleccionadaId(null)}
                  />
                </div>
              )
            ) : null}
          </div>
        </div>
      )}
    </div>
  );
}

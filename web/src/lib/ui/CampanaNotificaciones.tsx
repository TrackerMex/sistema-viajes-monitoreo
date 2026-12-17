// Campana y panel de notificaciones de planificaciones (R13–R16).
import { Popover } from "@base-ui/react/popover";
import { useNavigate } from "@tanstack/react-router";
import { Bell, BellRing } from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";

import { useAhora } from "../api/fase";
import {
  type NotificacionPlanificacion,
  useNotificacionesPlanificacion,
} from "../api/notificaciones";
import {
  type ConversacionMensaje,
  useNotificacionesMensajes,
} from "../api/notificaciones-mensajes";
import { ListaMensajes } from "./CampanaMensajes";
import type { ClienteApi } from "../auth/api";
import { antiguedadDeDatos, fechaDeInicio } from "../dominio/fechas";
import { cn } from "../utils";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Esqueleto } from "./Esqueleto";
import { Badge } from "./shadcn/badge";
import { Separator } from "./shadcn/separator";

export interface PropsDeCampanaNotificaciones {
  api: ClienteApi;
  idSesion: string | null;
}

function etiquetaCampana(noLeidas: number, mensajesSinLeer = 0): string {
  const base =
    noLeidas === 0
      ? "Planificaciones registradas por clientes"
      : `Planificaciones registradas por clientes: ${noLeidas} sin leer`;
  return mensajesSinLeer > 0 ? `${base}. Mensajes: ${mensajesSinLeer} sin leer` : base;
}

function textoContador(noLeidas: number): string {
  return noLeidas > 99 ? "99+" : String(noLeidas);
}

function rangoDeViajes(desde: string | null, hasta: string | null): string | null {
  if (desde && hasta) {
    const inicio = fechaDeInicio(desde);
    return desde === hasta ? inicio : `${inicio} – ${fechaDeInicio(hasta)}`;
  }
  if (desde) return fechaDeInicio(desde);
  if (hasta) return fechaDeInicio(hasta);
  return null;
}

export function CampanaNotificaciones({ api, idSesion }: PropsDeCampanaNotificaciones) {
  const [abierto, setAbierto] = useState(false);
  const abiertoRef = useRef(false);
  const idSesionRef = useRef(idSesion);
  idSesionRef.current = idSesion;
  // B5: si la campana se desmonta (cambio de cuenta o cierre de sesión), una
  // marca que responde después ya no navega ni cierra nada.
  const montadoRef = useRef(false);
  useEffect(() => {
    montadoRef.current = true;
    return () => {
      montadoRef.current = false;
    };
  }, []);
  const botonRef = useRef<HTMLButtonElement>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  const tituloId = useId();
  const navigate = useNavigate();
  const ahora = useAhora();

  const {
    notificaciones,
    noLeidas,
    soloLectura,
    cargando,
    error,
    marcandoLeida,
    marcandoTodas,
    marcarLeida,
    marcarTodas,
    reintentar,
    permisoEscritorio,
    solicitarPermisoEscritorio,
    sincronizarPermisoEscritorio,
  } = useNotificacionesPlanificacion({
    api,
    idSesion,
    habilitado: idSesion !== null,
  });

  // Segunda sección del mismo panel (mensajes-viaje, R12): mensajes con su
  // propio sondeo de 30 s en primer plano, nunca un canal SSE.
  const mensajes = useNotificacionesMensajes({ api, idSesion, habilitado: idSesion !== null });

  async function alAbrirLote(lote: NotificacionPlanificacion) {
    const sesionAlPulsar = idSesionRef.current;
    if (!soloLectura) {
      try {
        await marcarLeida(lote.id);
      } catch {
        // Si falla el marcado, se conservan los lotes y el contador y el aviso queda visible.
        return;
      }
    }
    // B5: si la persona cerró el panel, cambió de cuenta o la campana se
    // desmontó mientras la marca estaba pendiente, no se navega ni se cierra
    // lo que ya no pidió.
    if (!montadoRef.current || !abiertoRef.current || idSesionRef.current !== sesionAlPulsar)
      return;
    abiertoRef.current = false;
    setAbierto(false);
    void navigate({
      to: "/despacho",
      search: {
        cliente_id: lote.cliente_id,
        ...(lote.fecha_viaje_desde ? { desde: lote.fecha_viaje_desde } : {}),
        ...(lote.fecha_viaje_hasta ? { hasta: lote.fecha_viaje_hasta } : {}),
      },
    });
  }

  async function alAbrirConversacion(conversacion: ConversacionMensaje) {
    // R12: abrir el aviso solo navega al detalle. La conversación se marca
    // leída cuando se ve en pantalla (`ConversacionViaje` marca hasta el
    // último mensaje mostrado); si no se puede mostrar, no se marca.
    abiertoRef.current = false;
    setAbierto(false);
    try {
      await navigate({
        to: "/viajes/$viajeId",
        params: { viajeId: String(conversacion.viaje_id) },
      });
    } catch {
      // La navegación falló: el aviso sigue en el panel.
    }
  }

  async function alMarcarTodosMensajes() {
    // R12: hasta el último mensaje que esta sección alcanzó a mostrar.
    const hasta = Math.max(
      0,
      ...mensajes.conversaciones.map((conversacion) => conversacion.ultimo_mensaje.id),
    );
    if (hasta < 1) return;
    try {
      await mensajes.marcarTodas(hasta);
    } catch {
      // El estado de error se muestra en la sección conservando lo mostrado.
    }
  }

  async function alMarcarTodas() {
    try {
      await marcarTodas();
    } catch {
      // El estado de error se muestra en el panel conservando los lotes anteriores.
    }
  }

  function alCambiarAbierto(siguiente: boolean) {
    abiertoRef.current = siguiente;
    setAbierto(siguiente);
    if (siguiente) {
      sincronizarPermisoEscritorio();
    } else {
      queueMicrotask(() => botonRef.current?.focus());
    }
  }

  return (
    <Popover.Root open={abierto} onOpenChange={alCambiarAbierto}>
      <Popover.Trigger
        ref={botonRef}
        type="button"
        aria-label={etiquetaCampana(noLeidas, mensajes.noLeidos)}
        className="relative inline-flex min-h-11 min-w-11 shrink-0 items-center justify-center rounded-icono border border-borde-control bg-fondo text-texto-2 transition-colors outline-none hover:bg-control focus-visible:foco motion-reduce:transition-none"
      >
        <Bell aria-hidden="true" className="size-5" />
        {noLeidas + mensajes.noLeidos > 0 ? (
          <Badge
            variant="contador"
            aria-hidden="true"
            className="absolute -top-1 -right-1 min-w-5 px-1 py-0"
          >
            {textoContador(noLeidas + mensajes.noLeidos)}
          </Badge>
        ) : null}
      </Popover.Trigger>

      <Popover.Portal>
        <Popover.Positioner
          side="bottom"
          align="end"
          sideOffset={8}
          collisionPadding={{ top: 16, right: 16, left: 16, bottom: 80 }}
          className="isolate z-50"
        >
          <Popover.Popup
            ref={panelRef}
            tabIndex={-1}
            initialFocus={panelRef}
            finalFocus={botonRef}
            aria-labelledby={tituloId}
            className="flex max-h-(--available-height) w-96 max-w-(--available-width) flex-col overflow-hidden rounded-chip border border-borde bg-fondo text-texto shadow-flotante transition-opacity outline-none focus-visible:foco motion-reduce:transition-none data-[ending-style]:opacity-0 data-[starting-style]:opacity-0"
          >
            <div className="flex items-center justify-between gap-3 px-4 py-3">
              <h2 id={tituloId} className="min-w-0 text-seccion font-semibold text-texto">
                Planificaciones
              </h2>
              <Boton
                variante="texto"
                disabled={noLeidas === 0 || soloLectura || marcandoLeida}
                cargando={marcandoTodas}
                onClick={() => void alMarcarTodas()}
              >
                Marcar todas
              </Boton>
            </div>

            <Separator />

            <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-4">
              {soloLectura ? (
                <Aviso tono="info">
                  Modo solo lectura: las notificaciones se actualizan con la sincronización y aún no
                  se pueden marcar como leídas.
                </Aviso>
              ) : null}

              {error ? (
                <Aviso
                  tono="error"
                  acciones={
                    <Boton variante="borde" onClick={() => void reintentar()}>
                      Reintentar
                    </Boton>
                  }
                >
                  No se pudieron cargar las planificaciones. Reintenta en un momento.
                </Aviso>
              ) : null}

              {cargando && notificaciones.length === 0 ? (
                <div aria-busy="true" className="flex flex-col gap-2">
                  <Esqueleto
                    etiqueta="Cargando planificaciones"
                    className="h-16 w-full rounded-chip"
                  />
                  <Esqueleto etiqueta="" className="h-16 w-full rounded-chip" />
                  <Esqueleto etiqueta="" className="h-16 w-full rounded-chip" />
                </div>
              ) : null}

              {!cargando && !error && notificaciones.length === 0 ? (
                <p className="py-4 text-center text-cuerpo-chico text-texto-tenue">
                  Sin planificaciones registradas en los últimos 14 días.
                </p>
              ) : null}

              {notificaciones.length > 0 ? (
                <ul className="flex flex-col gap-2">
                  {notificaciones.map((lote) => {
                    const viajesTexto = lote.total_viajes === 1 ? "viaje" : "viajes";
                    const nuevosTexto = lote.viajes_nuevos === 1 ? "nuevo" : "nuevos";
                    const mostrarChipNuevos =
                      lote.viajes_nuevos > 0 && lote.viajes_nuevos < lote.total_viajes;
                    return (
                      <li key={lote.id}>
                        {/* El texto visible y el sr-only «Sin leer» forman el nombre del botón. */}
                        {/* oxlint-disable-next-line jsx-a11y/control-has-associated-label */}
                        <button
                          type="button"
                          disabled={marcandoLeida || marcandoTodas}
                          onClick={() => void alAbrirLote(lote)}
                          className={cn(
                            "flex min-h-11 w-full items-start gap-3 rounded-chip border border-borde px-3 py-3 text-left transition-colors outline-none hover:bg-control focus-visible:foco motion-reduce:transition-none",
                            lote.leida ? "bg-fondo" : "bg-tarjeta",
                          )}
                        >
                          <span
                            aria-hidden="true"
                            className={cn(
                              "mt-2 size-2 shrink-0 rounded-pildora",
                              lote.leida ? "bg-transparent" : "bg-acento",
                            )}
                          />
                          <span className="flex min-w-0 flex-1 flex-col gap-1">
                            <span className="flex min-w-0 items-center justify-between gap-2">
                              <span
                                className={cn(
                                  "min-w-0 flex-1 text-cuerpo-chico text-texto wrap-break-word",
                                  !lote.leida && "font-semibold",
                                )}
                              >
                                {lote.cliente}
                              </span>
                              <span className="shrink-0 text-etiqueta text-texto-tenue">
                                {antiguedadDeDatos(lote.registrado_at, ahora)}
                              </span>
                            </span>

                            <span className="flex flex-wrap items-center gap-2 text-cuerpo-chico text-texto-2">
                              <span>
                                {lote.total_viajes} {viajesTexto}
                              </span>
                              {mostrarChipNuevos ? (
                                <Badge variant="programado">
                                  <BellRing aria-hidden="true" className="size-3.5" />
                                  {lote.viajes_nuevos} {nuevosTexto}
                                </Badge>
                              ) : null}
                              {!lote.leida ? <span className="sr-only">Sin leer</span> : null}
                            </span>

                            <span className="flex min-w-0 items-center justify-between gap-2 text-etiqueta text-texto-tenue">
                              {lote.creador ? (
                                <span className="min-w-0 wrap-break-word">{lote.creador}</span>
                              ) : null}
                              <span className="shrink-0 tabular-nums">
                                {rangoDeViajes(lote.fecha_viaje_desde, lote.fecha_viaje_hasta) ??
                                  fechaDeInicio(lote.lote_fecha)}
                              </span>
                            </span>
                          </span>
                        </button>
                      </li>
                    );
                  })}
                </ul>
              ) : null}

              <Separator />

              <div className="flex items-center justify-between gap-3">
                <h3 className="min-w-0 text-seccion font-semibold text-texto">Mensajes</h3>
                <Boton
                  variante="texto"
                  disabled={
                    mensajes.noLeidos === 0 || mensajes.soloLectura || mensajes.marcandoLeida
                  }
                  cargando={mensajes.marcandoTodas}
                  onClick={() => void alMarcarTodosMensajes()}
                >
                  Marcar mensajes
                </Boton>
              </div>

              {mensajes.soloLectura ? (
                <Aviso tono="info">
                  Modo solo lectura: los mensajes se actualizan con la sincronización y aún no se
                  pueden marcar como leídos.
                </Aviso>
              ) : null}

              {mensajes.error ? (
                <Aviso
                  tono="error"
                  acciones={
                    <Boton variante="borde" onClick={() => void mensajes.reintentar()}>
                      Reintentar mensajes
                    </Boton>
                  }
                >
                  No se pudieron cargar los mensajes. Reintenta en un momento.
                </Aviso>
              ) : null}

              {mensajes.cargando && mensajes.conversaciones.length === 0 ? (
                <div aria-busy="true" className="flex flex-col gap-2">
                  <Esqueleto etiqueta="Cargando mensajes" className="h-16 w-full rounded-chip" />
                </div>
              ) : null}

              {!mensajes.cargando && !mensajes.error && mensajes.conversaciones.length === 0 ? (
                <p className="py-4 text-center text-cuerpo-chico text-texto-tenue">
                  Sin mensajes sin leer.
                </p>
              ) : null}

              {mensajes.conversaciones.length > 0 ? (
                <ListaMensajes
                  conversaciones={mensajes.conversaciones}
                  ahora={ahora}
                  deshabilitado={mensajes.marcandoLeida || mensajes.marcandoTodas}
                  alAbrir={(conversacion) => void alAbrirConversacion(conversacion)}
                />
              ) : null}
            </div>

            <Separator />

            <div className="px-4 py-2">
              {permisoEscritorio === "granted" ? (
                <p className="flex min-h-11 items-center gap-2 text-cuerpo-chico text-texto-tenue">
                  <BellRing aria-hidden="true" className="size-4 shrink-0" />
                  <span>Avisos de escritorio activados</span>
                </p>
              ) : permisoEscritorio === "denied" ? (
                <p className="flex min-h-11 items-center gap-2 text-cuerpo-chico text-texto-tenue">
                  <Bell aria-hidden="true" className="size-4 shrink-0" />
                  <span>Avisos de escritorio bloqueados en el navegador</span>
                </p>
              ) : permisoEscritorio === "unsupported" ? (
                <p className="flex min-h-11 items-center gap-2 text-cuerpo-chico text-texto-tenue">
                  <Bell aria-hidden="true" className="size-4 shrink-0" />
                  <span>Avisos de escritorio no disponibles</span>
                </p>
              ) : (
                <Boton
                  variante="texto"
                  icono={BellRing}
                  className="w-full justify-start"
                  onClick={() => void solicitarPermisoEscritorio()}
                >
                  Activar avisos de escritorio
                </Boton>
              )}
            </div>
          </Popover.Popup>
        </Popover.Positioner>
      </Popover.Portal>
    </Popover.Root>
  );
}

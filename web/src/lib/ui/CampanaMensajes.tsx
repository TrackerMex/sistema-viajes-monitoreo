// Campana de mensajes del portal de cliente (mensajes-viaje, R12/R13):
// solo mensajes, sondeo cada 30 s en primer plano (nunca el SSE interno de
// monitoreo, que llega con la 18). La misma lista de conversaciones se
// reutiliza como segunda sección «Mensajes» del panel de monitoreo de la 12
// en `CampanaNotificaciones`.
import { Popover } from "@base-ui/react/popover";
import { useNavigate } from "@tanstack/react-router";
import { Bell, BellRing } from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";

import { useAhora } from "../api/fase";
import {
  type ConversacionMensaje,
  useNotificacionesMensajes,
} from "../api/notificaciones-mensajes";
import type { ClienteApi } from "../auth/api";
import { antiguedadDeDatos } from "../dominio/fechas";
import { cn } from "../utils";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Esqueleto } from "./Esqueleto";
import { Badge } from "./shadcn/badge";
import { Separator } from "./shadcn/separator";
import { Vacio } from "./Vacio";

export interface PropsDeCampanaMensajes {
  api: ClienteApi;
  idSesion: string | null;
}

export interface PropsDeListaMensajes {
  conversaciones: ConversacionMensaje[];
  ahora: Date;
  deshabilitado: boolean;
  alAbrir: (conversacion: ConversacionMensaje) => void;
}

/** Las conversaciones sin leer, tal como las manda la API («otra parte» lo
 * decide el servidor, R7): aquí no se filtra ni se recalcula nada. */
export function ListaMensajes({
  conversaciones,
  ahora,
  deshabilitado,
  alAbrir,
}: PropsDeListaMensajes) {
  return (
    <ul className="flex flex-col gap-2">
      {conversaciones.map((conversacion) => (
        <li key={conversacion.viaje_id}>
          {/* El folio y el cuerpo visibles forman el nombre del botón. */}
          {/* oxlint-disable-next-line jsx-a11y/control-has-associated-label */}
          <button
            type="button"
            disabled={deshabilitado}
            onClick={() => alAbrir(conversacion)}
            className={cn(
              "flex min-h-11 w-full items-start gap-3 rounded-chip border border-borde px-3 py-3 text-left transition-colors outline-none hover:bg-control focus-visible:foco motion-reduce:transition-none",
              conversacion.no_leidos > 0 ? "bg-tarjeta" : "bg-fondo",
            )}
          >
            <span
              aria-hidden="true"
              className={cn(
                "mt-2 size-2 shrink-0 rounded-pildora",
                conversacion.no_leidos > 0 ? "bg-acento" : "bg-transparent",
              )}
            />
            <span className="flex min-w-0 flex-1 flex-col gap-1">
              <span className="flex min-w-0 items-center justify-between gap-2">
                <span
                  className={cn(
                    "min-w-0 flex-1 text-cuerpo-chico text-texto-2 wrap-break-word",
                    conversacion.no_leidos > 0 && "font-semibold text-texto",
                  )}
                >
                  {conversacion.folio} · {conversacion.cliente}
                </span>
                <span className="shrink-0 text-etiqueta text-texto-tenue">
                  {antiguedadDeDatos(conversacion.ultimo_mensaje.created_at, ahora)}
                </span>
              </span>
              <span className="min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
                <span className="font-medium text-texto">
                  {conversacion.ultimo_mensaje.autor_nombre}
                </span>{" "}
                {conversacion.ultimo_mensaje.cuerpo}
              </span>
              {conversacion.no_leidos > 0 ? (
                <span className="text-etiqueta text-texto-tenue">
                  {conversacion.no_leidos === 1
                    ? "1 sin leer"
                    : `${conversacion.no_leidos} sin leer`}
                </span>
              ) : null}
            </span>
          </button>
        </li>
      ))}
    </ul>
  );
}

function etiquetaCampana(noLeidos: number): string {
  if (noLeidos === 0) return "Mensajes";
  return `Mensajes: ${noLeidos} sin leer`;
}

function textoContador(noLeidos: number): string {
  return noLeidos > 99 ? "99+" : String(noLeidos);
}

export function CampanaMensajes({ api, idSesion }: PropsDeCampanaMensajes) {
  const [abierto, setAbierto] = useState(false);
  const abiertoRef = useRef(false);
  const idSesionRef = useRef(idSesion);
  idSesionRef.current = idSesion;
  // Si la campana se desmonta (cambio de cuenta o cierre de sesión), una
  // marca que responde después ya no navega ni repinta nada.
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
    conversaciones,
    noLeidos,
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
  } = useNotificacionesMensajes({ api, idSesion, habilitado: idSesion !== null });

  async function alAbrirConversacion(conversacion: ConversacionMensaje) {
    const sesionAlPulsar = idSesionRef.current;
    // Primero se navega al viaje; la marca va después, sin bloquearla. Si
    // falla (p. ej. solo lectura), la conversación sigue visible como no
    // leída en el siguiente sondeo y la navegación no se rompe.
    abiertoRef.current = false;
    setAbierto(false);
    try {
      await navigate({ to: "/mis-viajes", search: { viaje: conversacion.viaje_id } });
    } catch {
      return;
    }
    if (!montadoRef.current || idSesionRef.current !== sesionAlPulsar) return;
    if (soloLectura) return;
    try {
      await marcarLeida(conversacion.viaje_id);
    } catch {
      // El error de la marca queda en el gancho y se ve al reabrir la campana.
    }
  }

  async function alMarcarTodas() {
    try {
      await marcarTodas();
    } catch {
      // El estado de error se muestra en el panel conservando lo ya mostrado.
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
        aria-label={etiquetaCampana(noLeidos)}
        className="relative inline-flex min-h-11 min-w-11 shrink-0 items-center justify-center rounded-icono border border-borde-control bg-fondo text-texto-2 transition-colors outline-none hover:bg-control focus-visible:foco motion-reduce:transition-none"
      >
        <Bell aria-hidden="true" className="size-5" />
        {noLeidos > 0 ? (
          <Badge
            variant="contador"
            aria-hidden="true"
            className="absolute -top-1 -right-1 min-w-5 px-1 py-0"
          >
            {textoContador(noLeidos)}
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
                Mensajes
              </h2>
              <Boton
                variante="texto"
                disabled={noLeidos === 0 || soloLectura || marcandoLeida}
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
                  Modo solo lectura: los mensajes se actualizan con la sincronización y aún no se
                  pueden marcar como leídos.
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
                  No se pudieron cargar los mensajes. Reintenta en un momento.
                </Aviso>
              ) : null}

              {cargando && conversaciones.length === 0 ? (
                <div aria-busy="true" className="flex flex-col gap-2">
                  <Esqueleto etiqueta="Cargando mensajes" className="h-16 w-full rounded-chip" />
                  <Esqueleto etiqueta="" className="h-16 w-full rounded-chip" />
                </div>
              ) : null}

              {!cargando && !error && conversaciones.length === 0 ? (
                <Vacio>Sin mensajes sin leer.</Vacio>
              ) : null}

              {conversaciones.length > 0 ? (
                <ListaMensajes
                  conversaciones={conversaciones}
                  ahora={ahora}
                  deshabilitado={marcandoLeida || marcandoTodas}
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

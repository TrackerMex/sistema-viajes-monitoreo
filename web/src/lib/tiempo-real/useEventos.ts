// Eventos en tiempo real del motor (motor-reglas, R17–R19): flujo SSE con
// `fetch` y `ReadableStream` (EventSource no admite la cabecera
// Authorization: Bearer). Sin reenvío: al (re)conectar se recargan las
// consultas y cada evento solo invalida claves (web-sse-plan §1). La fase
// nunca viaja por aquí: la web la lee de `useFase()` (11).
import { useEffect, useRef } from "react";
import { useQueryClient } from "@tanstack/react-query";

import type { components } from "../api/tipos";

export type EventoMotor = components["schemas"]["EventoMotor"];

export interface OpcionesUseEventos {
  obtenerToken: () => Promise<string | null>;
  habilitado: boolean;
  idSesion: string | null;
  /** 401 una sola vez: la sesión ya no es válida. */
  alSinSesion?: (() => void) | undefined;
  /** Revalidación de sesión/rol en cada (re)conexión y latido: si deja de
   * ser monitoreo, el flujo se cierra (decisión 3 de dudas.md). */
  vigente?: (() => boolean) | undefined;
}

/**
 * Claves a invalidar por evento, por prefijo (web-sse-plan §1). `viaje` y
 * `viaje-mapa` se acotan al viaje del evento. `accion` invalida además el
 * contador de incidencias y la campana de mensajes: el evento no distingue
 * el tipo de acción, y sobre-invalidar solo recarga esas dos consultas.
 * `["fase"]` nunca va por SSE.
 */
export function clavesDeEvento(evento: EventoMotor, idSesion: string | null): unknown[][] {
  const delViaje: unknown[][] = evento.viaje_id
    ? [
        ["viaje", evento.viaje_id],
        ["viaje-mapa", evento.viaje_id],
      ]
    : [];
  switch (evento.tipo) {
    case "alerta":
    case "accion":
      return [
        ["viajes"],
        ["kpis"],
        ["bitacora"],
        ["alertas"],
        ["acciones"],
        ["alertas-resumen"],
        ...delViaje,
        ...(evento.tipo === "accion"
          ? [
              ["incidencias", "contador", idSesion],
              ["notificaciones", "mensajes", idSesion],
            ]
          : []),
      ];
    case "planificacion":
      return [["notificaciones", "planificaciones", idSesion]];
    default:
      return [];
  }
}

interface EventoCrudo {
  tipo: string;
  datos: EventoMotor;
}

function leerBloque(bloque: string): EventoCrudo | null {
  let tipo = "";
  let datos: unknown = null;
  for (const linea of bloque.split("\n")) {
    if (linea.startsWith("event:")) tipo = linea.slice(6).trim();
    else if (linea.startsWith("data:")) {
      try {
        datos = JSON.parse(linea.slice(5).trim());
      } catch {
        return null;
      }
    } else if (linea.startsWith(":")) {
      // Comentario (latido): si nombra un tipo, vale como ese evento vacío.
      const latido = linea.slice(1).trim();
      if (latido) tipo = latido;
    }
  }
  if (!tipo) return null;
  const cuerpo = (datos ?? {}) as Partial<EventoMotor>;
  return {
    tipo,
    datos: {
      tipo,
      alerta_id: cuerpo.alerta_id ?? null,
      accion_id: cuerpo.accion_id ?? null,
      viaje_id: cuerpo.viaje_id ?? null,
      lote_id: cuerpo.lote_id ?? null,
    },
  };
}

const ESPERA_MAXIMA_MS = 15_000;

export function useEventos(opciones: OpcionesUseEventos) {
  const queryClient = useQueryClient();
  const opcionesRef = useRef(opciones);
  opcionesRef.current = opciones;
  const perdidaRef = useRef(false);

  useEffect(() => {
    if (!opciones.habilitado) return;
    let cancelado = false;
    let controlador: AbortController | null = null;
    let temporizador: ReturnType<typeof setTimeout> | null = null;
    let intentos = 0;

    const invalidar = (evento: EventoMotor) => {
      for (const queryKey of clavesDeEvento(evento, opcionesRef.current.idSesion)) {
        void queryClient.invalidateQueries({ queryKey });
      }
    };

    const programarReintento = () => {
      if (cancelado) return;
      const espera = Math.min(1000 * 2 ** intentos, ESPERA_MAXIMA_MS);
      intentos += 1;
      temporizador = setTimeout(() => void conectar(), espera);
    };

    const conectar = async () => {
      if (cancelado) return;
      const vigente = opcionesRef.current.vigente;
      if (vigente && !vigente()) return;
      let token: string | null = null;
      try {
        token = await opcionesRef.current.obtenerToken();
      } catch {
        token = null;
      }
      if (cancelado) return;
      if (!token) {
        programarReintento();
        return;
      }
      controlador = new AbortController();
      let respuesta: Response;
      try {
        respuesta = await fetch("/api/v2/eventos", {
          headers: { Authorization: `Bearer ${token}` },
          signal: controlador.signal,
        });
      } catch {
        if (!cancelado) programarReintento();
        return;
      }
      if (cancelado) return;
      if (respuesta.status === 401) {
        if (!perdidaRef.current) {
          perdidaRef.current = true;
          opcionesRef.current.alSinSesion?.();
        }
        return;
      }
      if (!respuesta.ok || !respuesta.body) {
        programarReintento();
        return;
      }
      intentos = 0;
      // Al (re)conectar se recarga lo que el flujo mueve (sin reenvío).
      invalidar({
        tipo: "alerta",
        alerta_id: null,
        accion_id: null,
        viaje_id: null,
        lote_id: null,
      });
      invalidar({
        tipo: "planificacion",
        alerta_id: null,
        accion_id: null,
        viaje_id: null,
        lote_id: null,
      });

      const lector = respuesta.body.getReader();
      const decodificador = new TextDecoder();
      let resto = "";
      try {
        for (;;) {
          const { done, value } = await lector.read();
          if (done) break;
          resto += decodificador.decode(value, { stream: true });
          let corte = resto.indexOf("\n\n");
          while (corte >= 0) {
            const bloque = resto.slice(0, corte);
            resto = resto.slice(corte + 2);
            const crudo = leerBloque(bloque);
            if (crudo) {
              if (vigente && !vigente()) {
                controlador?.abort();
                return;
              }
              if (crudo.tipo !== "ping") invalidar(crudo.datos);
            }
            corte = resto.indexOf("\n\n");
          }
        }
      } catch {
        // Corte de red o abort manual: abajo se decide si reintenta.
      }
      if (!cancelado) programarReintento();
    };

    void conectar();
    return () => {
      cancelado = true;
      controlador?.abort();
      if (temporizador) clearTimeout(temporizador);
    };
    // Solo cambian el ciclo la habilitación y la sesión; el resto de opciones
    // se leen de la referencia para no reconectar en cada render.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [opciones.habilitado, opciones.idSesion, queryClient]);
}

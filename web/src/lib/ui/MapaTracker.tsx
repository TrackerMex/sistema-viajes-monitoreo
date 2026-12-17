// Mapa interactivo con MapLibre GL JS y OpenFreeMap (mapa-en-vivo, R7–R9, R13).
// Instancia y marcadores viven fuera del estado de React (`useRef`);
// `maplibre-gl` se carga dinámicamente dentro de `useEffect` para no entrar
// al paquete principal.
import {
  Check,
  Clock3,
  LocateFixed,
  Minus,
  PauseCircle,
  Plus,
  TriangleAlert,
  WifiOff,
  type LucideIcon,
} from "lucide-react";
import workerUrl from "maplibre-gl/dist/maplibre-gl-worker.mjs?url";
import { useCallback, useEffect, useRef, useState } from "react";

import { cn } from "../utils";
import { grisesDeCapas } from "./grisesDelEstiloMapa";
import { elegirLado, ORDEN_LADOS, type LadoEtiqueta, type Rect } from "./colocacionEtiquetas";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Vacio } from "./Vacio";

export type EstadoTonoMapa = "ok" | "riesgo" | "retraso" | "detenido" | "neutro";

export interface MarcadorMapa {
  id: number | string;
  unidadId?: number | undefined;
  economico: string;
  estadoTexto: string;
  tono: EstadoTonoMapa;
  lat: number;
  lng: number;
  seleccionado?: boolean | undefined;
}

export interface ParadaMapa {
  tipo: "origen" | "destino" | "parada";
  etiqueta: string;
  lat: number;
  lng: number;
}

export interface PropsDeMapaTracker {
  marcadores?: readonly MarcadorMapa[] | undefined;
  paradas?: readonly ParadaMapa[] | undefined;
  trazaReal?: readonly [number, number][] | undefined;
  tramoProgramado?: readonly [number, number][] | undefined;
  geocodificado?: boolean | undefined;
  conRetraso?: boolean | undefined;
  alSeleccionar?: ((marcador: MarcadorMapa) => void) | undefined;
  altura?: string | undefined;
  etiqueta?: string | undefined;
  controlesIzquierda?: boolean | undefined;
  /**
   * Tonos que este mapa puede mostrar en su leyenda (4d/3). Por omisión, los
   * que la web produce hoy; «riesgo» llegará con la 18.
   */
  estados?: readonly EstadoTonoMapa[] | undefined;
  /** Aviso sobre el mapa base cuando no hay ningún punto que dibujar (4d/5). */
  mensajeSinPuntos?: string | undefined;
}

export const ESTILO_OPENFREEMAP = "https://tiles.openfreemap.org/styles/positron";

export const ICONO_ESTADO_MAPA: Record<EstadoTonoMapa, LucideIcon> = {
  ok: Check,
  riesgo: TriangleAlert,
  retraso: Clock3,
  detenido: PauseCircle,
  neutro: WifiOff,
};

export const LEYENDA_MAPA: ReadonlyArray<{
  tono: EstadoTonoMapa;
  texto: string;
  fondo: string;
  Icono: LucideIcon;
}> = [
  { tono: "ok", texto: "En tiempo", fondo: "bg-ok text-blanco", Icono: ICONO_ESTADO_MAPA.ok },
  {
    tono: "riesgo",
    texto: "En riesgo",
    fondo: "bg-riesgo text-blanco",
    Icono: ICONO_ESTADO_MAPA.riesgo,
  },
  {
    tono: "retraso",
    texto: "Con retraso",
    fondo: "bg-retraso text-blanco",
    Icono: ICONO_ESTADO_MAPA.retraso,
  },
  {
    tono: "detenido",
    texto: "Detenido",
    fondo: "bg-texto-2 text-blanco",
    Icono: ICONO_ESTADO_MAPA.detenido,
  },
  {
    tono: "neutro",
    texto: "Sin GPS",
    fondo: "bg-texto-tenue text-blanco",
    Icono: ICONO_ESTADO_MAPA.neutro,
  },
];

const COLOR_CIRCULO: Record<EstadoTonoMapa, string> = {
  ok: "bg-ok text-blanco",
  riesgo: "bg-riesgo text-blanco",
  retraso: "bg-retraso text-blanco",
  detenido: "bg-texto-2 text-blanco",
  neutro: "bg-texto-tenue text-blanco",
};

const ICONO_SVG: Record<EstadoTonoMapa, string> = {
  ok: '<path d="M20 6 9 17l-5-5"/>',
  riesgo:
    '<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z"/><path d="M12 9v4"/><path d="M12 17h.01"/>',
  retraso: '<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>',
  detenido:
    '<circle cx="12" cy="12" r="10"/><line x1="10" x2="10" y1="15" y2="9"/><line x1="14" x2="14" y1="15" y2="9"/>',
  neutro:
    '<path d="M12 20h.01"/><path d="M8.5 16.429a5 5 0 0 1 7 0"/><path d="M5 12.859a10 10 0 0 1 5.17-2.69"/><path d="M2 2 22 22"/>',
};

function prefiereMovimientoReducido(): boolean {
  return (
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches
  );
}

function resolverAlturaCss(altura: string): string {
  if (altura.startsWith("h-[") && altura.endsWith("]")) {
    return altura.slice(3, -1);
  }
  return altura;
}

/**
 * Color de una línea desde su token de `tokens.css`, sin respaldo escrito:
 * si el token falta, es un error visible (la prueba de tokens lo cubre).
 */
function leerTokenColor(variable: string): string {
  const valor =
    typeof window !== "undefined" && typeof getComputedStyle === "function"
      ? getComputedStyle(document.documentElement).getPropertyValue(variable).trim()
      : "";
  if (!valor) throw new Error(`Falta el token ${variable} en tokens.css.`);
  return valor;
}

function crearSvgIcono(tono: EstadoTonoMapa): string {
  return `<svg aria-hidden="true" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${ICONO_SVG[tono]}</svg>`;
}

type InstanciaMapa = {
  zoomIn: (opts?: { animate?: boolean }) => void;
  zoomOut: (opts?: { animate?: boolean }) => void;
  fitBounds: (
    bounds: [[number, number], [number, number]],
    opts?: {
      padding?: number | { top: number; bottom: number; left: number; right: number };
      maxZoom?: number;
      animate?: boolean;
      duration?: number;
    },
  ) => void;
  flyTo?: (opts: { center: [number, number]; zoom?: number; animate?: boolean }) => void;
  project?: (coords: [number, number]) => { x: number; y: number };
  off?: (evento: string, cb: () => void) => void;
  getContainer?: () => HTMLElement;
  getZoom?: () => number;
  getStyle?: () => { layers?: Array<{ id: string; type?: string }> } | undefined;
  getPaintProperty?: (layerId: string, name: string) => unknown;
  setPaintProperty?: (layerId: string, name: string, value: unknown) => void;
  getSource: (id: string) => { setData?: (d: unknown) => void } | undefined;
  addSource: (id: string, def: unknown) => void;
  addLayer: (def: unknown, beforeId?: string) => void;
  on: (ev: string, cb: (e?: unknown) => void) => void;
  remove: () => void;
};

type InstanciaMarcador = {
  setLngLat: (coords: [number, number]) => InstanciaMarcador;
  remove: () => void;
};

type RegistroMarcador = {
  marker: InstanciaMarcador;
  boton: HTMLButtonElement;
  circulo: HTMLSpanElement;
  tono: EstadoTonoMapa;
  lat: number;
  lng: number;
  economico: string;
  estadoTexto: string;
  claseCirculo: string;
};

type RegistroParada = {
  marker: InstanciaMarcador;
  clave: string;
  parada: ParadaMapa;
  texto: HTMLSpanElement;
};

const BASE_ETIQUETA =
  "w-max rounded-chip bg-fondo px-2 py-1 text-etiqueta font-medium text-texto shadow-flotante wrap-anywhere max-w-48";
const CLASE_POR_LADO: Record<LadoEtiqueta, string> = {
  derecha: `absolute top-1/2 left-full ml-1 -translate-y-1/2 ${BASE_ETIQUETA}`,
  izquierda: `absolute top-1/2 right-full mr-1 -translate-y-1/2 ${BASE_ETIQUETA}`,
  abajo: `absolute top-full left-1/2 mt-1 -translate-x-1/2 ${BASE_ETIQUETA}`,
  arriba: `absolute bottom-full left-1/2 mb-1 -translate-x-1/2 ${BASE_ETIQUETA}`,
};

function claveParada(parada: ParadaMapa): string {
  return `${parada.tipo}|${parada.etiqueta}|${parada.lat}|${parada.lng}`;
}

export function MapaTracker({
  marcadores = [],
  paradas = [],
  trazaReal = [],
  tramoProgramado = [],
  geocodificado = true,
  conRetraso = false,
  alSeleccionar,
  altura = "460px",
  etiqueta = "Mapa de seguimiento en vivo",
  controlesIzquierda = false,
  estados,
  mensajeSinPuntos,
}: PropsDeMapaTracker) {
  const contenedorRef = useRef<HTMLDivElement | null>(null);
  const mapaRef = useRef<InstanciaMapa | null>(null);
  const marcadoresRef = useRef<Map<string, RegistroMarcador>>(new Map());
  const paradasRef = useRef<Map<string, RegistroParada>>(new Map());
  const alMoverRef = useRef<(() => void) | null>(null);
  const alSeleccionarRef = useRef(alSeleccionar);
  alSeleccionarRef.current = alSeleccionar;

  const listoRef = useRef(false);
  const yaEncuadroRef = useRef(false);
  const ultimoSeleccionadoRef = useRef<string | null>(null);

  const [listo, setListo] = useState(false);
  const [sinMapa, setSinMapa] = useState(false);
  const [intento, setIntento] = useState(0);

  const encuadrar = useCallback(
    (mapa: InstanciaMapa) => {
      const puntos: [number, number][] = [
        ...marcadores.map((m): [number, number] => [m.lng, m.lat]),
        ...paradas.map((p): [number, number] => [p.lng, p.lat]),
        ...trazaReal,
        ...tramoProgramado,
      ];
      if (puntos.length === 0) return;
      let minLng = puntos[0]![0];
      let maxLng = puntos[0]![0];
      let minLat = puntos[0]![1];
      let maxLat = puntos[0]![1];
      for (const [lng, lat] of puntos) {
        if (lng < minLng) minLng = lng;
        if (lng > maxLng) maxLng = lng;
        if (lat < minLat) minLat = lat;
        if (lat > maxLat) maxLat = lat;
      }
      const reducido = prefiereMovimientoReducido();
      mapa.fitBounds(
        [
          [minLng, minLat],
          [maxLng, maxLat],
        ],
        {
          padding: { top: 64, bottom: 88, left: 48, right: 64 },
          maxZoom: 13,
          animate: !reducido,
          duration: reducido ? 0 : 400,
        },
      );
    },
    [marcadores, paradas, trazaReal, tramoProgramado],
  );

  useEffect(() => {
    if (!geocodificado || sinMapa) return;
    let cancelado = false;
    listoRef.current = false;
    yaEncuadroRef.current = false;
    ultimoSeleccionadoRef.current = null;

    void (async () => {
      try {
        const maplibregl = await import("maplibre-gl");
        await import("maplibre-gl/dist/maplibre-gl.css");
        if (cancelado || !contenedorRef.current) return;
        const modulo = maplibregl as unknown as {
          default?: { Map?: new (o: unknown) => InstanciaMapa; setWorkerUrl?: (u: string) => void };
          Map?: new (o: unknown) => InstanciaMapa;
          setWorkerUrl?: (u: string) => void;
        };
        const setWorkerUrl = modulo.default?.setWorkerUrl ?? modulo.setWorkerUrl;
        if (setWorkerUrl && workerUrl) {
          setWorkerUrl(workerUrl);
        }
        const MapConstructor = modulo.default?.Map ?? modulo.Map;
        if (!MapConstructor) throw new Error("MapLibre no disponible");

        const mapa = new MapConstructor({
          container: contenedorRef.current,
          style: ESTILO_OPENFREEMAP,
          center: [-101.6821, 21.1236],
          zoom: 5,
          attributionControl: false,
        });
        mapaRef.current = mapa;
        mapa.on("load", () => {
          if (cancelado) return;
          const capas = mapa.getStyle?.()?.layers ?? [];
          for (const capa of capas) {
            if (capa.type === "raster") {
              mapa.setPaintProperty?.(capa.id, "raster-saturation", -1);
            }
          }
          for (const cambio of grisesDeCapas(capas, (capaId, propiedad) => {
            try {
              return mapa.getPaintProperty?.(capaId, propiedad);
            } catch {
              return undefined;
            }
          })) {
            mapa.setPaintProperty?.(cambio.capaId, cambio.propiedad, cambio.valor);
          }
          listoRef.current = true;
          setListo(true);
        });
        mapa.on("error", (ev) => {
          if (cancelado) return;
          const esErrorMosaico = Boolean(ev && typeof ev === "object" && "tile" in ev);
          if (!listoRef.current && !esErrorMosaico) {
            setSinMapa(true);
          }
        });
      } catch {
        if (!cancelado) setSinMapa(true);
      }
    })();

    return () => {
      cancelado = true;
      for (const reg of marcadoresRef.current.values()) reg.marker.remove();
      marcadoresRef.current.clear();
      for (const p of paradasRef.current.values()) p.marker.remove();
      paradasRef.current = new Map();
      mapaRef.current?.remove();
      mapaRef.current = null;
      listoRef.current = false;
      setListo(false);
    };
  }, [geocodificado, sinMapa, intento]);

  useEffect(() => {
    const mapa = mapaRef.current;
    if (!mapa || !listo || sinMapa || !geocodificado) return;
    let cancelado = false;

    void (async () => {
      const maplibregl = await import("maplibre-gl");
      if (cancelado || mapaRef.current !== mapa) return;
      const modulo = maplibregl as unknown as {
        default?: {
          Marker?: new (o: unknown) => {
            setLngLat: (c: [number, number]) => { addTo: (m: unknown) => InstanciaMarcador };
          };
        };
        Marker?: new (o: unknown) => {
          setLngLat: (c: [number, number]) => { addTo: (m: unknown) => InstanciaMarcador };
        };
      };
      const MarkerConstructor = modulo.default?.Marker ?? modulo.Marker;
      if (!MarkerConstructor) return;

      const colorTexto = leerTokenColor("--color-texto");
      const colorRetraso = leerTokenColor("--color-retraso");
      const colorAcento = leerTokenColor("--color-acento");

      const actualizarLinea = (
        id: string,
        coords: readonly [number, number][],
        color: string,
        punteada: boolean,
      ) => {
        const geojson = {
          type: "Feature" as const,
          geometry: { type: "LineString" as const, coordinates: coords },
          properties: {},
        };
        const fuente = mapa.getSource(id);
        if (fuente?.setData) {
          fuente.setData(geojson);
          mapa.setPaintProperty?.(`${id}-capa`, "line-color", color);
        } else if (coords.length >= 2) {
          mapa.addSource(id, { type: "geojson", data: geojson });
          // La programada va debajo del recorrido: si este ya existe, la
          // programada se inserta antes que su capa aunque llegue tarde (4i/2).
          const antesDe =
            id === "tramo-programado" &&
            (mapa.getStyle?.()?.layers ?? []).some((capa) => capa.id === "traza-real-capa")
              ? "traza-real-capa"
              : undefined;
          mapa.addLayer(
            {
              id: `${id}-capa`,
              type: "line",
              source: id,
              paint: {
                "line-color": color,
                "line-width": 3,
                ...(punteada ? { "line-dasharray": [2, 2] } : {}),
              },
            },
            antesDe,
          );
        }
      };

      // Primero la programada y encima el recorrido real (4i/2).
      actualizarLinea("tramo-programado", tramoProgramado, colorAcento, true);
      actualizarLinea("traza-real", trazaReal, conRetraso ? colorRetraso : colorTexto, false);

      const clavesParadas = new Set(paradas.map(claveParada));
      for (const [claveParadaActual, previo] of paradasRef.current.entries()) {
        if (!clavesParadas.has(claveParadaActual)) {
          previo.marker.remove();
          paradasRef.current.delete(claveParadaActual);
        }
      }
      // El ancla es el círculo: el elemento del marcador mide solo el círculo
      // y la etiqueta cuelga absoluta a un lado, sin contar para el ancla (4g/1).
      // Sin `relative` propio: MapLibre ya posiciona el elemento (4h/2).
      for (const parada of paradas) {
        const clave = claveParada(parada);
        if (paradasRef.current.has(clave)) continue;
        const nodo = document.createElement("div");
        nodo.setAttribute("aria-label", `${parada.tipo}: ${parada.etiqueta}`);
        nodo.className = "pointer-events-none z-0 size-3";
        const punto = document.createElement("span");
        punto.setAttribute("aria-hidden", "true");
        punto.className = "block size-3 rounded-pildora border-2 border-texto bg-fondo";
        const texto = document.createElement("span");
        texto.className = CLASE_POR_LADO.derecha;
        texto.textContent = parada.etiqueta;
        nodo.appendChild(punto);
        nodo.appendChild(texto);
        const instancia = new MarkerConstructor({ element: nodo, anchor: "center" })
          .setLngLat([parada.lng, parada.lat])
          .addTo(mapa);
        paradasRef.current.set(clave, { marker: instancia, clave, parada, texto });
      }

      const idsVigentes = new Set(marcadores.map((m) => String(m.id)));
      for (const [clave, reg] of marcadoresRef.current.entries()) {
        if (!idsVigentes.has(clave)) {
          reg.marker.remove();
          marcadoresRef.current.delete(clave);
        }
      }

      let elegido: MarcadorMapa | undefined;
      for (const item of marcadores) {
        if (item.seleccionado) elegido = item;
        const clave = String(item.id);
        const previo = marcadoresRef.current.get(clave);
        const claseCirculo = cn(
          "flex size-8 items-center justify-center rounded-pildora ring-2 ring-blanco shadow-flotante transition-transform motion-reduce:transition-none",
          COLOR_CIRCULO[item.tono],
          item.seleccionado && "scale-110 ring-acento",
        );

        if (previo) {
          // Solo se escribe lo que cambió: un sondeo idéntico no toca nada (4d/6).
          const cambio =
            previo.lat !== item.lat ||
            previo.lng !== item.lng ||
            previo.economico !== item.economico ||
            previo.estadoTexto !== item.estadoTexto ||
            previo.claseCirculo !== claseCirculo;
          if (!cambio) continue;
          if (previo.lat !== item.lat || previo.lng !== item.lng) {
            previo.marker.setLngLat([item.lng, item.lat]);
            previo.lat = item.lat;
            previo.lng = item.lng;
          }
          if (previo.economico !== item.economico || previo.estadoTexto !== item.estadoTexto) {
            previo.boton.setAttribute("aria-label", `${item.economico}, ${item.estadoTexto}`);
            previo.economico = item.economico;
            previo.estadoTexto = item.estadoTexto;
          }
          if (previo.claseCirculo !== claseCirculo) {
            previo.circulo.className = claseCirculo;
            previo.claseCirculo = claseCirculo;
          }
          if (previo.tono !== item.tono) {
            previo.circulo.innerHTML = crearSvgIcono(item.tono);
            previo.tono = item.tono;
          }
          previo.boton.onclick = () => alSeleccionarRef.current?.(item);
        } else {
          const boton = document.createElement("button");
          boton.type = "button";
          boton.setAttribute("aria-label", `${item.economico}, ${item.estadoTexto}`);
          boton.className =
            "flex min-h-11 min-w-11 cursor-pointer items-center justify-center rounded-pildora focus-visible:foco";
          const circulo = document.createElement("span");
          circulo.className = claseCirculo;
          circulo.innerHTML = crearSvgIcono(item.tono);
          boton.appendChild(circulo);
          boton.onclick = () => alSeleccionarRef.current?.(item);

          const instancia = new MarkerConstructor({ element: boton })
            .setLngLat([item.lng, item.lat])
            .addTo(mapa);
          marcadoresRef.current.set(clave, {
            marker: instancia,
            boton,
            circulo,
            tono: item.tono,
            lat: item.lat,
            lng: item.lng,
            economico: item.economico,
            estadoTexto: item.estadoTexto,
            claseCirculo,
          });
        }
      }

      if (!yaEncuadroRef.current) {
        const hayPuntos =
          marcadores.length > 0 ||
          paradas.length > 0 ||
          trazaReal.length > 0 ||
          tramoProgramado.length > 0;
        if (hayPuntos) {
          yaEncuadroRef.current = true;
          encuadrar(mapa);
        }
      }

      if (elegido) {
        const idElegido = String(elegido.id);
        if (ultimoSeleccionadoRef.current !== idElegido) {
          ultimoSeleccionadoRef.current = idElegido;
          const reducido = prefiereMovimientoReducido();
          mapa.flyTo?.({
            center: [elegido.lng, elegido.lat],
            zoom: Math.max(mapa.getZoom?.() ?? 6, 10),
            animate: !reducido,
          });
        }
      } else {
        ultimoSeleccionadoRef.current = null;
      }

      // Una sola pasada de colocación (4h/1): mide cada candidatura con su
      // tamaño real y elige el primer lado donde la etiqueta cabe entera en
      // el lienzo sin tocar marcador, otras etiquetas, controles, leyenda ni
      // atribución. Se corre al crearlas y al terminar cada movimiento o
      // cambio de tamaño del mapa, ya con la vista asentada.
      const colocarEtiquetas = () => {
        const lienzo = contenedorRef.current?.parentElement;
        if (!lienzo) return;
        const rectLienzo = lienzo.getBoundingClientRect();
        if (rectLienzo.width === 0) return;
        const aRect = (el: Element): Rect => {
          const r = el.getBoundingClientRect();
          return { x: r.x, y: r.y, width: r.width, height: r.height };
        };
        const ocupados: Rect[] = [];
        for (const reg of marcadoresRef.current.values()) ocupados.push(aRect(reg.circulo));
        for (const boton of lienzo.querySelectorAll("button")) {
          const nombre = boton.getAttribute("aria-label") ?? "";
          if (nombre === "Acercar" || nombre === "Alejar" || nombre === "Centrar mapa") {
            ocupados.push(aRect(boton));
          }
        }
        const leyenda = lienzo.querySelector("[aria-label='Leyenda del mapa']");
        if (leyenda) ocupados.push(aRect(leyenda));
        const atribucion = lienzo.querySelector("[aria-label='Atribución del mapa']");
        if (atribucion) ocupados.push(aRect(atribucion));
        for (const registro of paradasRef.current.values()) {
          const candidatos = new Map<LadoEtiqueta, Rect>();
          for (const lado of ORDEN_LADOS) {
            registro.texto.className = CLASE_POR_LADO[lado];
            void registro.texto.offsetWidth;
            candidatos.set(lado, aRect(registro.texto));
          }
          const elegido = elegirLado(candidatos, rectLienzo, ocupados);
          registro.texto.className = CLASE_POR_LADO[elegido];
          const rectElegido = candidatos.get(elegido);
          if (rectElegido) ocupados.push(rectElegido);
        }
      };
      if (alMoverRef.current) {
        mapa.off?.("moveend", alMoverRef.current);
        mapa.off?.("resize", alMoverRef.current);
      }
      alMoverRef.current = colocarEtiquetas;
      mapa.on("moveend", colocarEtiquetas);
      mapa.on("resize", colocarEtiquetas);
      colocarEtiquetas();
    })();

    return () => {
      cancelado = true;
      if (alMoverRef.current) {
        mapaRef.current?.off?.("moveend", alMoverRef.current);
        mapaRef.current?.off?.("resize", alMoverRef.current);
        alMoverRef.current = null;
      }
    };
  }, [
    listo,
    sinMapa,
    geocodificado,
    marcadores,
    paradas,
    trazaReal,
    tramoProgramado,
    conRetraso,
    encuadrar,
  ]);

  const zoom = (delta: 1 | -1) => {
    const mapa = mapaRef.current;
    if (!mapa) return;
    const reducido = prefiereMovimientoReducido();
    if (delta > 0) mapa.zoomIn({ animate: !reducido });
    else mapa.zoomOut({ animate: !reducido });
  };

  const elementosLeyenda = LEYENDA_MAPA.filter((item) =>
    estados ? estados.includes(item.tono) : item.tono !== "riesgo",
  );
  const sinPuntos =
    marcadores.length === 0 &&
    paradas.length === 0 &&
    trazaReal.length === 0 &&
    tramoProgramado.length === 0;

  const leyendaLista = (
    <ul
      aria-label="Leyenda del mapa"
      className={cn(
        "flex min-w-0 flex-wrap items-center gap-x-3 gap-y-2 text-etiqueta text-texto-2",
        geocodificado && !sinMapa
          ? "pointer-events-auto absolute right-3 bottom-12 left-3 z-10 rounded-chip bg-fondo px-3 py-2 shadow-flotante xl:right-auto xl:bottom-3 xl:max-w-leyenda-mapa"
          : "border-t border-borde pt-2",
      )}
    >
      {elementosLeyenda.map(({ tono, texto, fondo, Icono }) => (
        <li key={tono} className="flex items-center gap-2">
          <span
            aria-hidden="true"
            className={cn("inline-flex size-5 items-center justify-center rounded-pildora", fondo)}
          >
            <Icono className="size-3" />
          </span>
          <span>{texto}</span>
        </li>
      ))}
    </ul>
  );

  return (
    <section
      aria-label={etiqueta}
      className="flex min-w-0 flex-col gap-3 rounded-tarjeta border border-borde bg-tarjeta p-3"
    >
      {!geocodificado ? (
        <>
          <Vacio>Falta georreferenciar esta ruta personalizada.</Vacio>
          {leyendaLista}
        </>
      ) : sinMapa ? (
        <div className="flex min-w-0 flex-col gap-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <p className="text-cuerpo-chico text-texto-2">
              No se pudo mostrar el mapa interactivo. Unidades en seguimiento:
            </p>
            <Boton
              variante="borde"
              onClick={() => {
                setSinMapa(false);
                setIntento((n) => n + 1);
              }}
            >
              Reintentar
            </Boton>
          </div>
          {marcadores.length === 0 ? (
            <Vacio>No hay unidades con posición disponible.</Vacio>
          ) : (
            <ul className="flex min-w-0 flex-col gap-2" aria-label="Lista equivalente del mapa">
              {marcadores.map((item) => (
                <li key={item.id}>
                  <button
                    type="button"
                    onClick={() => alSeleccionar?.(item)}
                    className="flex min-h-11 w-full items-center justify-between gap-2 rounded-chip border border-borde bg-fondo px-3 py-2 text-left text-cuerpo-chico text-texto hover:bg-control focus-visible:foco"
                  >
                    <span className="min-w-0 font-semibold wrap-anywhere">{item.economico}</span>
                    <span className="min-w-0 text-texto-2 wrap-anywhere">{item.estadoTexto}</span>
                  </button>
                </li>
              ))}
            </ul>
          )}
          {leyendaLista}
        </div>
      ) : (
        <div
          data-testid="lienzo-mapa"
          style={{ height: resolverAlturaCss(altura) }}
          className="relative w-full overflow-hidden rounded-chip bg-control"
        >
          <div ref={contenedorRef} className="h-full w-full" />
          <div
            className={cn(
              "absolute top-3 z-10 flex flex-col gap-2",
              controlesIzquierda ? "left-3" : "right-3",
            )}
          >
            <Boton
              variante="borde"
              icono={Plus}
              etiqueta="Acercar"
              className="size-11 bg-fondo shadow-flotante"
              onClick={() => zoom(1)}
            />
            <Boton
              variante="borde"
              icono={Minus}
              etiqueta="Alejar"
              className="size-11 bg-fondo shadow-flotante"
              onClick={() => zoom(-1)}
            />
            <Boton
              variante="borde"
              icono={LocateFixed}
              etiqueta="Centrar mapa"
              className="size-11 bg-fondo shadow-flotante"
              onClick={() => mapaRef.current && encuadrar(mapaRef.current)}
            />
          </div>
          {sinPuntos ? (
            <div className="absolute inset-x-3 top-3 z-10 sm:right-16">
              <Aviso tono="info">
                {mensajeSinPuntos ?? "Ninguna unidad tiene posición ahora."}
              </Aviso>
            </div>
          ) : null}
          {leyendaLista}
          <div
            aria-label="Atribución del mapa"
            className="pointer-events-auto absolute right-3 bottom-3 z-10 rounded-chip bg-fondo px-2 py-1 text-etiqueta text-texto-2 shadow-flotante"
          >
            © OpenStreetMap · OpenFreeMap
          </div>
        </div>
      )}
    </section>
  );
}

export default MapaTracker;

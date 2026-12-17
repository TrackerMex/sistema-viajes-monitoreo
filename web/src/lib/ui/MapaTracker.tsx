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
  sinEstadoSinGps?: boolean | undefined;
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
  { tono: "ok", texto: "En tiempo", fondo: "bg-ok", Icono: ICONO_ESTADO_MAPA.ok },
  { tono: "riesgo", texto: "En riesgo", fondo: "bg-riesgo", Icono: ICONO_ESTADO_MAPA.riesgo },
  { tono: "retraso", texto: "Con retraso", fondo: "bg-retraso", Icono: ICONO_ESTADO_MAPA.retraso },
  { tono: "detenido", texto: "Detenido", fondo: "bg-texto-2", Icono: ICONO_ESTADO_MAPA.detenido },
  { tono: "neutro", texto: "Sin GPS", fondo: "bg-texto-tenue", Icono: ICONO_ESTADO_MAPA.neutro },
];

const COLOR_CIRCULO: Record<EstadoTonoMapa, string> = {
  ok: "bg-ok",
  riesgo: "bg-riesgo",
  retraso: "bg-retraso",
  detenido: "bg-texto-2",
  neutro: "bg-texto-tenue",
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

function leerTokenColor(variable: string, respaldo: string): string {
  if (typeof window === "undefined" || typeof getComputedStyle !== "function") return respaldo;
  const valor = getComputedStyle(document.documentElement).getPropertyValue(variable).trim();
  return valor || respaldo;
}

function aGrisRgb(r: number, g: number, b: number): number {
  return Math.max(0, Math.min(255, Math.round(0.2126 * r + 0.7152 * g + 0.0722 * b)));
}

function hexAGris(texto: string): string | null {
  const m3 = /^#([0-9a-f]{3})$/i.exec(texto);
  if (m3) {
    const [r, g, b] = Array.from(m3[1]!).map((c) => parseInt(c + c, 16));
    const l = aGrisRgb(r!, g!, b!).toString(16).padStart(2, "0");
    return `#${l}${l}${l}`;
  }
  const m6 = /^#([0-9a-f]{6})([0-9a-f]{2})?$/i.exec(texto);
  if (m6) {
    const h = m6[1]!;
    const r = parseInt(h.slice(0, 2), 16);
    const g = parseInt(h.slice(2, 4), 16);
    const b = parseInt(h.slice(4, 6), 16);
    if (r === g && g === b) return null;
    const l = aGrisRgb(r, g, b).toString(16).padStart(2, "0");
    return `#${l}${l}${l}${m6[2] ?? ""}`;
  }
  return null;
}

function desaturarColor(valor: unknown): unknown {
  if (typeof valor === "string") {
    const limpio = valor.trim();
    const grisHex = hexAGris(limpio);
    if (grisHex) return grisHex;
    const mRgb =
      /^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)(?:\s*,\s*([\d.]+))?\s*\)$/i.exec(limpio);
    if (mRgb) {
      const r = Number(mRgb[1]);
      const g = Number(mRgb[2]);
      const b = Number(mRgb[3]);
      if (r === g && g === b) return valor;
      const l = aGrisRgb(r, g, b);
      return mRgb[4] !== undefined ? `rgba(${l}, ${l}, ${l}, ${mRgb[4]})` : `rgb(${l}, ${l}, ${l})`;
    }
    const mHsl =
      /^hsla?\(\s*[\d.]+\s*,\s*([\d.]+)%\s*,\s*([\d.]+)%(?:\s*,\s*([\d.]+))?\s*\)$/i.exec(limpio);
    if (mHsl && Number(mHsl[1]) > 0) {
      return mHsl[3] !== undefined
        ? `hsla(0, 0%, ${mHsl[2]}%, ${mHsl[3]})`
        : `hsl(0, 0%, ${mHsl[2]}%)`;
    }
    return valor;
  }
  if (Array.isArray(valor)) {
    let cambio = false;
    const siguiente = valor.map((item) => {
      const convertido = desaturarColor(item);
      if (convertido !== item) cambio = true;
      return convertido;
    });
    return cambio ? siguiente : valor;
  }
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
  getZoom?: () => number;
  getStyle?: () => { layers?: Array<{ id: string; type?: string }> } | undefined;
  getPaintProperty?: (layerId: string, name: string) => unknown;
  setPaintProperty?: (layerId: string, name: string, value: unknown) => void;
  getSource: (id: string) => { setData?: (d: unknown) => void } | undefined;
  addSource: (id: string, def: unknown) => void;
  addLayer: (def: unknown) => void;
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
};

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
  sinEstadoSinGps = false,
}: PropsDeMapaTracker) {
  const contenedorRef = useRef<HTMLDivElement | null>(null);
  const mapaRef = useRef<InstanciaMapa | null>(null);
  const marcadoresRef = useRef<Map<string, RegistroMarcador>>(new Map());
  const paradasRef = useRef<InstanciaMarcador[]>([]);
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
          const propsPorTipo: Record<string, readonly string[]> = {
            background: ["background-color"],
            fill: ["fill-color", "fill-outline-color"],
            line: ["line-color"],
            symbol: ["text-color", "icon-color", "text-halo-color"],
          };
          for (const capa of capas) {
            if (capa.id === "traza-real-capa" || capa.id === "tramo-programado-capa") continue;
            if (capa.type === "raster") {
              mapa.setPaintProperty?.(capa.id, "raster-saturation", -1);
            } else if (capa.type && capa.type in propsPorTipo) {
              for (const prop of propsPorTipo[capa.type]!) {
                try {
                  const actual = mapa.getPaintProperty?.(capa.id, prop);
                  if (actual !== undefined) {
                    const gris = desaturarColor(actual);
                    if (gris !== actual) mapa.setPaintProperty?.(capa.id, prop, gris);
                  }
                } catch {
                  // Propiedad no definida en esta capa del estilo
                }
              }
            }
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
      for (const p of paradasRef.current) p.remove();
      paradasRef.current = [];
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

      const colorTexto = leerTokenColor("--color-texto", "#18181b");
      const colorRetraso = leerTokenColor("--color-retraso", "#b91c1c");
      const colorAcento = leerTokenColor("--color-acento", "#4f46e5");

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
          mapa.addLayer({
            id: `${id}-capa`,
            type: "line",
            source: id,
            paint: {
              "line-color": color,
              "line-width": 3,
              ...(punteada ? { "line-dasharray": [2, 2] } : {}),
            },
          });
        }
      };

      actualizarLinea("traza-real", trazaReal, conRetraso ? colorRetraso : colorTexto, false);
      actualizarLinea("tramo-programado", tramoProgramado, colorAcento, true);

      for (const previo of paradasRef.current) previo.remove();
      paradasRef.current = [];
      for (const parada of paradas) {
        const nodo = document.createElement("div");
        nodo.setAttribute("aria-label", `${parada.tipo}: ${parada.etiqueta}`);
        nodo.className = "pointer-events-none z-0 flex items-center gap-1.5";
        const punto = document.createElement("span");
        punto.setAttribute("aria-hidden", "true");
        punto.className = "size-3 shrink-0 rounded-pildora border-2 border-texto bg-fondo";
        const texto = document.createElement("span");
        texto.className =
          "rounded-chip bg-fondo/95 px-1.5 py-0.5 text-etiqueta font-medium text-texto shadow-flotante whitespace-nowrap";
        texto.textContent = parada.etiqueta;
        nodo.appendChild(punto);
        nodo.appendChild(texto);
        const instancia = new MarkerConstructor({ element: nodo })
          .setLngLat([parada.lng, parada.lat])
          .addTo(mapa);
        paradasRef.current.push(instancia);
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
          "flex size-8 items-center justify-center rounded-pildora text-blanco ring-2 ring-blanco shadow-flotante transition-transform",
          COLOR_CIRCULO[item.tono],
          item.seleccionado && "scale-110 ring-acento",
        );

        if (previo) {
          previo.marker.setLngLat([item.lng, item.lat]);
          previo.boton.setAttribute("aria-label", `${item.economico}, ${item.estadoTexto}`);
          previo.circulo.className = claseCirculo;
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
    })();

    return () => {
      cancelado = true;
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

  const elementosLeyenda = sinEstadoSinGps
    ? LEYENDA_MAPA.filter((item) => item.tono !== "neutro")
    : LEYENDA_MAPA;

  const leyendaLista = (
    <ul
      aria-label="Leyenda del mapa"
      className={cn(
        "flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1.5 text-etiqueta text-texto-2",
        geocodificado && !sinMapa
          ? "pointer-events-auto absolute right-3 bottom-12 left-3 z-10 rounded-chip bg-fondo/95 px-3 py-1.5 shadow-flotante xl:right-auto xl:bottom-3 xl:max-w-[calc(100%-16rem)]"
          : "border-t border-borde pt-2",
      )}
    >
      {elementosLeyenda.map(({ tono, texto, fondo, Icono }) => (
        <li key={tono} className="flex items-center gap-1.5 whitespace-nowrap">
          <span
            aria-hidden="true"
            className={cn(
              "inline-flex size-5 items-center justify-center rounded-pildora text-blanco",
              fondo,
            )}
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
                    <span className="font-semibold whitespace-nowrap">{item.economico}</span>
                    <span className="text-texto-2 whitespace-nowrap">{item.estadoTexto}</span>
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
          {leyendaLista}
          <div
            aria-label="Atribución del mapa"
            className="pointer-events-auto absolute right-3 bottom-3 z-10 rounded-chip bg-fondo/95 px-2.5 py-1 text-etiqueta text-texto-2 shadow-flotante"
          >
            © OpenStreetMap · OpenFreeMap
          </div>
        </div>
      )}
    </section>
  );
}

export default MapaTracker;

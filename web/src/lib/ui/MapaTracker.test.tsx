// @vitest-environment happy-dom
// mapa-en-vivo (20), R8–R9: MapaTracker con MapLibre fuera del estado de
// React, marcadores y controles de 44×44, leyenda siempre visible, sin
// coordenadas y respaldo en lista accesible sin WebGL/red.
import { Check, Clock3, PauseCircle, TriangleAlert, WifiOff } from "lucide-react";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ICONO_ESTADO_MAPA, MapaTracker, type MarcadorMapa } from "./MapaTracker";

const zoomInMock = vi.fn();
const zoomOutMock = vi.fn();
const fitBoundsMock = vi.fn();
const addSourceMock = vi.fn();
const addLayerMock = vi.fn();
const removeMock = vi.fn();
const markerRemoveMock = vi.fn();
const setLngLatMock = vi.fn();
const flyToMock = vi.fn();
const getZoomMock = vi.fn(() => 6);
const setPaintPropertyMock = vi.fn();
let capasEstiloMock: Array<{ id: string; type?: string }> = [];
let propiedadesPinturaMock: Record<string, Record<string, unknown>> = {};
let simularFalloMapa = false;
let anchoContenedorMock = 1000;
let simularErrorMosaico = false;
let ultimoEstiloRecibido: unknown = null;

vi.mock("maplibre-gl", () => {
  class MockMap {
    constructor(opts?: { style?: unknown }) {
      ultimoEstiloRecibido = opts?.style ?? null;
    }
    on(evento: string, cb: (ev?: unknown) => void) {
      if (evento === "load" && !simularFalloMapa) queueMicrotask(() => cb());
      if (evento === "error" && simularFalloMapa) queueMicrotask(() => cb(new Error("sin red")));
      if (evento === "error" && simularErrorMosaico) {
        queueMicrotask(() => cb({ tile: { id: "t1" }, error: new Error("tile 404") }));
      }
    }
    zoomIn(opts?: unknown) {
      zoomInMock(opts);
    }
    zoomOut(opts?: unknown) {
      zoomOutMock(opts);
    }
    fitBounds(bounds: unknown, opts?: unknown) {
      fitBoundsMock(bounds, opts);
    }
    flyTo(opts?: unknown) {
      flyToMock(opts);
    }
    getZoom() {
      return getZoomMock();
    }
    project(coords: [number, number]) {
      return { x: (coords[0] + 180) * 2, y: (90 - coords[1]) * 2 };
    }
    getContainer() {
      const contenedor = document.createElement("div");
      Object.defineProperty(contenedor, "clientWidth", { value: anchoContenedorMock });
      return contenedor;
    }
    getStyle() {
      return { layers: capasEstiloMock };
    }
    getPaintProperty(layerId: string, prop: string) {
      return propiedadesPinturaMock[layerId]?.[prop];
    }
    setPaintProperty(layerId: string, prop: string, val: unknown) {
      setPaintPropertyMock(layerId, prop, val);
    }
    getSource() {
      return undefined;
    }
    addSource(id: string, def: unknown) {
      addSourceMock(id, def);
    }
    addLayer(def: unknown) {
      addLayerMock(def);
    }
    remove() {
      removeMock();
    }
  }
  class MockMarker {
    private el: HTMLElement;
    constructor(opts?: { element?: HTMLElement }) {
      this.el = opts?.element ?? document.createElement("div");
    }
    setLngLat(coords: [number, number]) {
      setLngLatMock(coords);
      return this;
    }
    addTo(mapa: { _container?: HTMLElement } | unknown) {
      void mapa;
      document.body.appendChild(this.el);
      return this;
    }
    remove() {
      markerRemoveMock();
      this.el.remove();
    }
  }
  return {
    default: { Map: MockMap, Marker: MockMarker, setWorkerUrl: vi.fn() },
    Map: MockMap,
    Marker: MockMarker,
    setWorkerUrl: vi.fn(),
  };
});

vi.mock("maplibre-gl/dist/maplibre-gl.css", () => ({}));
vi.mock("maplibre-gl/dist/maplibre-gl-worker.mjs?url", () => ({ default: "" }));

const MARCADORES: MarcadorMapa[] = [
  {
    id: 1,
    economico: "TN-101",
    estadoTexto: "En tiempo",
    tono: "ok",
    lat: 21.1236,
    lng: -101.6821,
  },
  {
    id: 2,
    economico: "TN-202",
    estadoTexto: "Con retraso",
    tono: "retraso",
    lat: 20.5888,
    lng: -100.3899,
  },
];

beforeEach(() => {
  anchoContenedorMock = 1000;
  // Sin CSS cargado en happy-dom, los tokens del proyecto se siembran a mano:
  // leerTokenColor exige el token y falla visible si falta (4e/2).
  document.documentElement.style.setProperty("--color-texto", "#141417");
  document.documentElement.style.setProperty("--color-retraso", "#b42318");
  document.documentElement.style.setProperty("--color-acento", "#5b41f2");
  simularFalloMapa = false;
  capasEstiloMock = [];
  propiedadesPinturaMock = {};
  vi.clearAllMocks();
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe("R8–R9: MapaTracker", () => {
  it("R8/R9: dibuja marcadores 44×44 con aria-label, controles 44×44 y leyenda siempre visible", async () => {
    const alSeleccionar = vi.fn();
    render(
      <MapaTracker
        marcadores={MARCADORES}
        trazaReal={[
          [-101.6821, 21.1236],
          [-101.5, 21.0],
        ]}
        tramoProgramado={[
          [-101.5, 21.0],
          [-100.3899, 20.5888],
        ]}
        alSeleccionar={alSeleccionar}
      />,
    );

    const marcador = await screen.findByRole("button", { name: "TN-101, En tiempo" });
    expect(marcador.className).toContain("min-h-11");
    expect(marcador.className).toContain("min-w-11");
    fireEvent.click(marcador);
    expect(alSeleccionar).toHaveBeenCalledWith(MARCADORES[0]);

    for (const nombre of ["Acercar", "Alejar", "Centrar mapa"]) {
      const boton = screen.getByRole("button", { name: nombre });
      expect(boton.className).toContain("size-11");
    }
    fireEvent.click(screen.getByRole("button", { name: "Acercar" }));
    expect(zoomInMock).toHaveBeenCalledTimes(1);

    const leyenda = screen.getByRole("list", { name: "Leyenda del mapa" });
    expect(leyenda.textContent).toContain("En tiempo");
    expect(leyenda.textContent).toContain("Con retraso");
    expect(leyenda.textContent).toContain("Sin GPS");
  });

  it("R9: sin coordenadas muestra «Falta georreferenciar esta ruta personalizada.» y la leyenda", () => {
    render(<MapaTracker marcadores={[]} geocodificado={false} />);
    expect(screen.getByText("Falta georreferenciar esta ruta personalizada.")).toBeTruthy();
    expect(screen.getByRole("list", { name: "Leyenda del mapa" })).toBeTruthy();
  });

  it("R8/R13: si falla el mapa/red muestra la lista equivalente accesible", async () => {
    simularFalloMapa = true;
    const alSeleccionar = vi.fn();
    render(<MapaTracker marcadores={MARCADORES} alSeleccionar={alSeleccionar} />);

    const botonLista = await screen.findByRole("button", { name: /TN-202.*Con retraso/ });
    fireEvent.click(botonLista);
    expect(alSeleccionar).toHaveBeenCalledWith(MARCADORES[1]);
  });

  it("R13: con prefers-reduced-motion desactiva animaciones de cámara", async () => {
    vi.stubGlobal("matchMedia", () => ({
      matches: true,
      media: "(prefers-reduced-motion: reduce)",
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
    }));
    render(<MapaTracker marcadores={MARCADORES} />);
    await screen.findByRole("button", { name: "TN-101, En tiempo" });
    fireEvent.click(screen.getByRole("button", { name: "Acercar" }));
    await waitFor(() =>
      expect(zoomInMock).toHaveBeenCalledWith(expect.objectContaining({ animate: false })),
    );
  });

  it("R8: usa estilo OpenFreeMap positron, altura explícita en style y atribución en español", async () => {
    render(<MapaTracker marcadores={MARCADORES} altura="520px" />);
    await screen.findByRole("button", { name: "TN-101, En tiempo" });
    expect(ultimoEstiloRecibido).toBe("https://tiles.openfreemap.org/styles/positron");
    const contenedor = screen.getByRole("region", { name: "Mapa de seguimiento en vivo" });
    const cajaMapa = contenedor.querySelector("[data-testid='lienzo-mapa']") as HTMLElement | null;
    expect(cajaMapa?.style.height).toBe("520px");
    expect(screen.getByText(/OpenStreetMap/)).toBeTruthy();
    expect(screen.getByText(/OpenFreeMap/)).toBeTruthy();
  });

  it("R7/R8/R13: conserva foco en marcadores al actualizar, no re-encuadra solo y tolera error de mosaico", async () => {
    simularErrorMosaico = true;
    const { rerender } = render(<MapaTracker marcadores={MARCADORES} />);
    const boton1 = await screen.findByRole("button", { name: "TN-101, En tiempo" });
    boton1.focus();
    expect(document.activeElement).toBe(boton1);
    const encuadresIniciales = fitBoundsMock.mock.calls.length;

    const actualizados: MarcadorMapa[] = [
      { ...MARCADORES[0]!, lat: 21.2, lng: -101.7, estadoTexto: "En riesgo", tono: "riesgo" },
      MARCADORES[1]!,
    ];
    rerender(<MapaTracker marcadores={actualizados} />);
    await waitFor(() =>
      expect(screen.getByRole("button", { name: "TN-101, En riesgo" })).toBe(boton1),
    );
    expect(document.activeElement).toBe(boton1);
    expect(fitBoundsMock.mock.calls.length).toBe(encuadresIniciales);
    simularErrorMosaico = false;
  });

  it("R5/R9 (4b/3): dibuja paradas y la leyenda solo trae los estados pedidos", async () => {
    render(
      <MapaTracker
        marcadores={MARCADORES}
        paradas={[{ tipo: "origen", etiqueta: "León", lat: 21.12, lng: -101.68 }]}
        estados={["ok", "retraso"]}
      />,
    );
    const parada = await screen.findByLabelText("origen: León");
    expect(parada.textContent).toContain("León");
    const leyenda = screen.getByRole("list", { name: "Leyenda del mapa" });
    expect(leyenda.textContent).toContain("En tiempo");
    expect(leyenda.textContent).toContain("Con retraso");
    expect(leyenda.textContent).not.toContain("Sin GPS");
    expect(leyenda.textContent).not.toContain("Detenido");
    expect(leyenda.textContent).not.toContain("En riesgo");
  });

  it("R9 (4d/3): por omisión la leyenda no nombra «En riesgo» (llega con la 18)", async () => {
    render(<MapaTracker marcadores={MARCADORES} />);
    const leyenda = screen.getByRole("list", { name: "Leyenda del mapa" });
    expect(leyenda.textContent).toContain("Sin GPS");
    expect(leyenda.textContent).toContain("Detenido");
    expect(leyenda.textContent).not.toContain("En riesgo");
  });

  it("R13 (4d/5): sin puntos el mapa base lleva el aviso de vacío encima", async () => {
    render(<MapaTracker marcadores={[]} />);
    expect(await screen.findByText("Ninguna unidad tiene posición ahora.")).toBeTruthy();
    expect(screen.getByRole("list", { name: "Leyenda del mapa" })).toBeTruthy();
  });

  it("R13 (4d/5): el mensaje de vacío de un viaje es configurable", async () => {
    render(
      <MapaTracker marcadores={[]} mensajeSinPuntos="Este viaje todavía no tiene posición." />,
    );
    expect(await screen.findByText("Este viaje todavía no tiene posición.")).toBeTruthy();
  });

  it("R7 (4d/6): con 200 unidades y la misma respuesta no reescribe marcadores ni paradas", async () => {
    const muchos: MarcadorMapa[] = Array.from({ length: 200 }, (_, i) => ({
      id: i + 1,
      economico: `TN-${100 + i}`,
      estadoTexto: "En tiempo",
      tono: "ok" as const,
      lat: 21 + i * 0.001,
      lng: -101 - i * 0.001,
    }));
    const paradas = [{ tipo: "origen" as const, etiqueta: "León", lat: 21.12, lng: -101.68 }];
    const { rerender } = render(<MapaTracker marcadores={muchos} paradas={paradas} />);
    await screen.findByRole("button", { name: /TN-100, En tiempo/ });
    const posicionesTrasPrimera = setLngLatMock.mock.calls.length;
    const remocionesParadas = markerRemoveMock.mock.calls.length;
    rerender(
      <MapaTracker
        marcadores={muchos.map((m) => ({ ...m }))}
        paradas={paradas.map((parada) => ({ ...parada }))}
      />,
    );
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 50));
    });
    // Segundo ciclo con valores idénticos: ni un setLngLat ni una parada recreada.
    expect(setLngLatMock.mock.calls.length).toBe(posicionesTrasPrimera);
    expect(markerRemoveMock.mock.calls.length).toBe(remocionesParadas);
  });

  it("R8: desatura capas vectoriales fill/line/symbol al cargar y unifica íconos de estado", async () => {
    expect(ICONO_ESTADO_MAPA.ok).toBe(Check);
    expect(ICONO_ESTADO_MAPA.retraso).toBe(Clock3);
    expect(ICONO_ESTADO_MAPA.neutro).toBe(WifiOff);
    expect(ICONO_ESTADO_MAPA.detenido).toBe(PauseCircle);
    expect(ICONO_ESTADO_MAPA.riesgo).toBe(TriangleAlert);

    capasEstiloMock = [{ id: "water", type: "fill" }];
    propiedadesPinturaMock = { water: { "fill-color": "#495e91" } };

    render(<MapaTracker marcadores={MARCADORES} />);
    await screen.findByRole("button", { name: "TN-101, En tiempo" });

    expect(setPaintPropertyMock).toHaveBeenCalledWith("water", "fill-color", "#5d5d5d");
  });
  it("R5 (4g/1-2, 4h/2): el círculo de la parada es el elemento anclado, sin `relative` propio, y la etiqueta cuelga absoluta", async () => {
    render(
      <MapaTracker
        marcadores={[
          {
            id: 1,
            economico: "TN-101",
            estadoTexto: "En tiempo",
            tono: "ok",
            lat: 21.12,
            lng: -101.6,
          },
        ]}
        paradas={[{ tipo: "origen", etiqueta: "León", lat: 21.12, lng: -101.68 }]}
      />,
    );
    const parada = await screen.findByLabelText("origen: León");
    expect(parada.className).not.toContain("relative");
    const [punto, texto] = Array.from(parada.children) as HTMLElement[];
    expect(punto?.className).toContain("size-3");
    expect(texto?.className).toContain("absolute");
  });

  it("R9 (4g/4): el centro del círculo del marcador coincide con el centro del botón anclado", async () => {
    render(<MapaTracker marcadores={MARCADORES} />);
    const boton = await screen.findByRole("button", { name: "TN-101, En tiempo" });
    const circulo = boton.firstElementChild as HTMLElement;
    // El botón ancla por su centro y el círculo va centrado en él (flex).
    expect(boton.className).toContain("items-center");
    expect(boton.className).toContain("justify-center");
    expect(circulo.className).toContain("size-8");
  });
});

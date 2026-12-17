// @vitest-environment happy-dom
// mapa-en-vivo (20), R8–R9 (huecos de la revisión cruzada, encargo 11):
// las líneas leídas de lo que se pasa a `addLayer` (color del token y trazo
// continuo o punteado, orden de capas) y los marcadores fuera de React
// (50 actualizaciones no los recrean ni redibujan el árbol).
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { MapaTracker, type MarcadorMapa } from "./MapaTracker";

interface DefCapa {
  id: string;
  type?: string;
  source?: string;
  paint?: Record<string, unknown>;
}

const capasAgregadas: DefCapa[] = [];
const fuentes = new Map<string, { setData: ReturnType<typeof vi.fn> }>();
let marcadoresCreados = 0;
let marcadoresQuitados = 0;
const movidos = vi.fn();

vi.mock("maplibre-gl", () => {
  class MockMap {
    on(evento: string, cb: (ev?: unknown) => void) {
      if (evento === "load") queueMicrotask(() => cb());
    }
    zoomIn() {}
    zoomOut() {}
    fitBounds() {}
    flyTo() {}
    getZoom() {
      return 6;
    }
    project(coords: [number, number]) {
      return { x: (coords[0] + 180) * 2, y: (90 - coords[1]) * 2 };
    }
    getContainer() {
      const contenedor = document.createElement("div");
      Object.defineProperty(contenedor, "clientWidth", { value: 1000 });
      return contenedor;
    }
    getStyle() {
      return { layers: capasAgregadas };
    }
    getPaintProperty() {
      return undefined;
    }
    setPaintProperty() {}
    getSource(id: string) {
      return fuentes.get(id);
    }
    addSource(id: string) {
      fuentes.set(id, { setData: vi.fn() });
    }
    addLayer(def: DefCapa, beforeId?: string) {
      const indice = beforeId ? capasAgregadas.findIndex((c) => c.id === beforeId) : -1;
      if (indice >= 0) capasAgregadas.splice(indice, 0, def);
      else capasAgregadas.push(def);
    }
    remove() {}
  }
  class MockMarker {
    private el: HTMLElement;
    constructor(opts?: { element?: HTMLElement }) {
      marcadoresCreados += 1;
      this.el = opts?.element ?? document.createElement("div");
    }
    setLngLat(coords: [number, number]) {
      movidos(coords);
      return this;
    }
    addTo() {
      document.body.appendChild(this.el);
      return this;
    }
    remove() {
      marcadoresQuitados += 1;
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

const TRAZA: [number, number][] = [
  [-101.6821, 21.1236],
  [-101.5, 21.0],
];
const PROGRAMADO: [number, number][] = [
  [-101.5, 21.0],
  [-100.3899, 20.5888],
];

beforeEach(() => {
  capasAgregadas.length = 0;
  fuentes.clear();
  marcadoresCreados = 0;
  marcadoresQuitados = 0;
  movidos.mockClear();
  document.documentElement.style.setProperty("--color-texto", "#141417");
  document.documentElement.style.setProperty("--color-retraso", "#b42318");
  document.documentElement.style.setProperty("--color-acento", "#5b41f2");
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe("R9: líneas del mapa tal como se agregan", () => {
  it("R9: recorrido en texto continuo, programado punteado en acento y recorrido encima", async () => {
    render(
      <MapaTracker
        marcadores={MARCADORES}
        trazaReal={TRAZA}
        tramoProgramado={PROGRAMADO}
        alSeleccionar={vi.fn()}
      />,
    );
    await screen.findByRole("button", { name: "TN-101, En tiempo" });

    const traza = capasAgregadas.find((c) => c.id === "traza-real-capa");
    const programada = capasAgregadas.find((c) => c.id === "tramo-programado-capa");
    expect(traza?.paint?.["line-color"], "la traza real va en el token texto").toBe("#141417");
    expect(traza?.paint?.["line-dasharray"], "la traza real es continua").toBeUndefined();
    expect(programada?.paint?.["line-color"], "la programada va en el token acento").toBe(
      "#5b41f2",
    );
    expect(programada?.paint?.["line-dasharray"], "la programada es punteada").toEqual([2, 2]);

    const orden = capasAgregadas.map((c) => c.id);
    expect(orden.indexOf("tramo-programado-capa")).toBeLessThan(orden.indexOf("traza-real-capa"));
  });

  it("R9 (4i/2): si la programada llega después, se inserta debajo del recorrido ya dibujado", async () => {
    const { rerender } = render(<MapaTracker marcadores={MARCADORES} trazaReal={TRAZA} />);
    await screen.findByRole("button", { name: "TN-101, En tiempo" });
    rerender(
      <MapaTracker marcadores={MARCADORES} trazaReal={TRAZA} tramoProgramado={PROGRAMADO} />,
    );
    await waitFor(() => expect(capasAgregadas.map((c) => c.id)).toContain("tramo-programado-capa"));
    const orden = capasAgregadas.map((c) => c.id);
    expect(orden.indexOf("tramo-programado-capa")).toBeLessThan(orden.indexOf("traza-real-capa"));
  });

  it("R9: con retraso, la traza real va en el token de retraso", async () => {
    render(
      <MapaTracker
        marcadores={MARCADORES}
        trazaReal={TRAZA}
        tramoProgramado={PROGRAMADO}
        conRetraso
        alSeleccionar={vi.fn()}
      />,
    );
    await screen.findByRole("button", { name: "TN-101, En tiempo" });
    const traza = capasAgregadas.find((c) => c.id === "traza-real-capa");
    expect(traza?.paint?.["line-color"]).toBe("#b42318");
  });
});

describe("R8: marcadores fuera del estado de React", () => {
  it("R8: 50 actualizaciones mueven los marcadores sin recrearlos ni redesdibujar el árbol", async () => {
    // Cada actualización se deja terminar (el efecto sincroniza tras un
    // import asíncrono) antes de la siguiente, como en el sondeo real.
    const alSeleccionar = vi.fn();
    const { rerender } = render(
      <MapaTracker marcadores={MARCADORES} alSeleccionar={alSeleccionar} />,
    );
    const botonInicial = await screen.findByRole("button", { name: "TN-101, En tiempo" });
    const leyendaInicial = screen.getByRole("list", { name: "Leyenda del mapa" });
    const creadosAlMontar = marcadoresCreados;
    expect(creadosAlMontar).toBeGreaterThanOrEqual(2);

    for (let i = 1; i <= 50; i++) {
      const movidosMarcadores = MARCADORES.map((m, j) => ({
        ...m,
        lat: m.lat + i * 0.0001,
        lng: m.lng + i * (j === 0 ? 0.0001 : -0.0001),
      }));
      rerender(<MapaTracker marcadores={movidosMarcadores} alSeleccionar={alSeleccionar} />);
      await new Promise((resolve) => setTimeout(resolve, 0));
    }

    expect(marcadoresCreados, "ningún marcador nuevo en 50 actualizaciones").toBe(creadosAlMontar);
    expect(marcadoresQuitados, "ningún marcador quitado").toBe(0);
    expect(movidos.mock.calls.length).toBeGreaterThanOrEqual(100);
    expect(screen.getByRole("button", { name: "TN-101, En tiempo" })).toBe(botonInicial);
    expect(screen.getByRole("list", { name: "Leyenda del mapa" })).toBe(leyendaInicial);
  });
});

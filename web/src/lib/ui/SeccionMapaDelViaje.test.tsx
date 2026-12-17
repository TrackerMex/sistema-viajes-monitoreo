// @vitest-environment happy-dom
// mapa-en-vivo (20, 4b/2, 4b/4, 4b/5): la sección de mapa del trayecto usa el
// estado en vivo único, la ETA de otro día lleva fecha y un refresco fallido
// conserva el mapa anterior con aviso y «Reintentar».
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import type { ClienteApi } from "../auth/api";
import type { RespuestaMapaViaje } from "../api/mapa";
import { SeccionMapaDelViaje } from "./SeccionMapaDelViaje";

vi.mock("./MapaTracker", async () => {
  const { createElement: h } = await import("react");
  interface MarcadorStub {
    id: string | number;
    economico: string;
    estadoTexto: string;
  }
  const Mapa = (props: {
    marcadores?: MarcadorStub[] | undefined;
    etiqueta?: string | undefined;
  }) =>
    h(
      "section",
      { "aria-label": props.etiqueta ?? "Mapa" },
      h(
        "ul",
        null,
        (props.marcadores ?? []).map((m) =>
          h("li", { key: String(m.id) }, `${m.economico} · ${m.estadoTexto}`),
        ),
      ),
    );
  return { default: Mapa, MapaTracker: Mapa, LEYENDA_MAPA: [] };
});

const respuestaMapa = vi.fn();
vi.mock("../api/mapa", async (importOriginal) => {
  const original = await importOriginal<typeof import("../api/mapa")>();
  return {
    ...original,
    useMapaDeViaje: () => respuestaMapa(),
  };
});

const DATOS: RespuestaMapaViaje = {
  viaje_id: 101,
  folio: "TN-48291",
  economico: "TN-101",
  estado_viaje: "en_curso",
  con_retraso: true,
  geocodificado: true,
  aviso_ruta: null,
  gps: {
    lat: 21.1236,
    lng: -101.6821,
    velocidad: 72.5,
    rumbo: 135,
    detenido: true,
    ts: "2026-12-16T17:55:00-06:00",
  },
  eta: "2026-12-17T09:15:00-06:00",
  km_restantes: 184.2,
  avance_pct: 64,
  paradas: [],
  traza_real: [],
  tramo_programado: [],
};

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe("SeccionMapaDelViaje", () => {
  it("el marcador usa la prioridad única y la ETA de mañana lleva fecha", async () => {
    vi.setSystemTime(new Date("2026-12-16T18:00:00-06:00"));
    respuestaMapa.mockReturnValue({
      data: DATOS,
      error: null,
      isPending: false,
      isError: false,
      refetch: vi.fn(),
    });
    render(<SeccionMapaDelViaje api={{} as ClienteApi} viajeId={101} />);
    // Con retraso manda sobre detenido («Con retraso», no «Detenido» ni «En curso»).
    expect(await screen.findByText(/TN-101 · Con retraso/)).toBeTruthy();
    expect(screen.getByText(/ETA 17\/12\/2026 09:15/)).toBeTruthy();
    expect(screen.getByText(/184\.2 km restantes/)).toBeTruthy();
  });

  it("un refresco fallido conserva el mapa anterior con aviso y «Reintentar»", async () => {
    vi.setSystemTime(new Date("2026-12-16T18:00:00-06:00"));
    const refetch = vi.fn();
    respuestaMapa.mockReturnValue({
      data: DATOS,
      error: new Error("red caída"),
      isPending: false,
      isError: true,
      refetch,
    });
    render(<SeccionMapaDelViaje api={{} as ClienteApi} viajeId={101} />);
    expect(screen.getByRole("region", { name: "Mapa del viaje" })).toBeTruthy();
    expect(await screen.findByText(/TN-101 · Con retraso/)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    expect(refetch).toHaveBeenCalled();
  });

  it("sin datos anteriores el error ocupa la sección (primera carga)", () => {
    respuestaMapa.mockReturnValue({
      data: undefined,
      error: new Error("red caída"),
      isPending: false,
      isError: true,
      refetch: vi.fn(),
    });
    render(<SeccionMapaDelViaje api={{} as ClienteApi} viajeId={101} />);
    expect(screen.queryByText(/TN-101/)).toBeNull();
    expect(screen.getByRole("button", { name: "Reintentar" })).toBeTruthy();
  });
});

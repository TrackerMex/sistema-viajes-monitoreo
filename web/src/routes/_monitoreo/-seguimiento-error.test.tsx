// @vitest-environment happy-dom
// mapa-en-vivo (20), R13 (hueco de la revisión cruzada, encargo 11): el
// Aviso de error con «Reintentar» aparece, pide una sola vez, al recuperarse
// desaparece sin perder la unidad elegida; y con datos viejos en pantalla,
// los datos siguen visibles y se dice de cuándo son.
import { act, cleanup, fireEvent, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import {
  YO,
  error,
  montar,
  respuestas,
  rutasPedidas,
  usarEntornoDePrueba,
  yo,
} from "../../lib/auth/prueba/entorno";
import { RUTA_FASE as fase, responderPlanificacionesVacias } from "../../lib/ui/prueba/marco";

vi.mock(
  "@clerk/react",
  async () => (await import("../../lib/auth/prueba/clerk-falso")).moduloFalso,
);
vi.mock("../../lib/ui/MapaTracker", async () => {
  const { createElement: h } = await import("react");
  interface MarcadorStub {
    id: string | number;
    economico: string;
    estadoTexto: string;
  }
  const IconoVacio = () => null;
  const Mapa = (props: {
    marcadores?: MarcadorStub[] | undefined;
    etiqueta?: string | undefined;
    alSeleccionar?: ((m: MarcadorStub) => void) | undefined;
  }) =>
    h(
      "section",
      { "aria-label": props.etiqueta ?? "Mapa" },
      (props.marcadores ?? []).map((m) =>
        h(
          "button",
          {
            key: String(m.id),
            type: "button",
            "aria-label": `${m.economico}, ${m.estadoTexto}`,
            onClick: () => props.alSeleccionar?.(m),
          },
          m.economico,
        ),
      ),
    );
  return {
    default: Mapa,
    MapaTracker: Mapa,
    LEYENDA_MAPA: [],
    ICONO_ESTADO_MAPA: {
      ok: IconoVacio,
      riesgo: IconoVacio,
      retraso: IconoVacio,
      detenido: IconoVacio,
      neutro: IconoVacio,
    },
  };
});

usarEntornoDePrueba();

const VIVO = "/api/v2/seguimiento-vivo";
const ahoraIso = "2026-12-16T18:00:00-06:00";

function cuerpoVivo(unidades: unknown[]) {
  return { estado: 200, cuerpo: { unidades, actualizado_at: ahoraIso } };
}

const UNIDAD = {
  unidad_id: 11,
  economico: "TN-101",
  viaje_id: 101,
  folio: "TN-48291",
  cliente_id: 1,
  cliente: "Transportes del Norte",
  operador: "Juan Pérez",
  estado_viaje: "en_curso",
  con_retraso: false,
  gps: {
    lat: 21.1236,
    lng: -101.6821,
    velocidad: 72.5,
    rumbo: 135,
    detenido: false,
    ts: "2026-12-16T17:55:00-06:00",
  },
  eta: "2026-12-16T19:10:00-06:00",
  km_restantes: 184.2,
  avance_pct: 64,
};

const pedidosVivo = () => rutasPedidas().filter((r) => r === VIVO).length;

beforeEach(() => {
  vi.setSystemTime(new Date(ahoraIso));
  respuestas.set(YO, yo("monitorista"));
  respuestas.set(fase, {
    estado: 200,
    cuerpo: {
      escritura_nativa: false,
      solo_lectura: true,
      ultimo_refresco: "2026-12-16T17:57:00-06:00",
      atrasado: false,
    },
  });
  responderPlanificacionesVacias();
  respuestas.set(VIVO, cuerpoVivo([UNIDAD]));
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe("R13: error y reintento en Seguimiento en vivo", () => {
  it("R13: con datos viejos el aviso dice de cuándo son, Reintentar pide una vez y la ficha elegida se conserva", async () => {
    vi.useFakeTimers();
    montar("/seguimiento");
    await vi.waitFor(() => {
      expect(screen.getAllByText(/TN-101/).length).toBeGreaterThanOrEqual(1);
    });
    fireEvent.click(screen.getByRole("button", { name: /Juan Pérez/ }));
    await vi.waitFor(() => {
      expect(screen.getByRole("region", { name: "Ficha de unidad TN-101" })).toBeTruthy();
    });

    // El siguiente sondeo falla: los datos viejos siguen y el aviso lo dice.
    respuestas.set(VIVO, error(500, "interno"));
    const pedidosAntes = pedidosVivo();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(30_000);
    });
    await vi.waitFor(() => {
      expect(screen.getByText(/No se pudo actualizar el seguimiento/)).toBeTruthy();
    });
    expect(screen.getByText(/Mostrando la última posición recibida/)).toBeTruthy();
    expect(screen.getAllByText(/TN-101/).length).toBeGreaterThanOrEqual(1);
    expect(screen.getByRole("region", { name: "Ficha de unidad TN-101" })).toBeTruthy();

    // Reintentar pide exactamente una vez.
    respuestas.set(VIVO, cuerpoVivo([UNIDAD]));
    const pedidosAntesDeReintentar = pedidosVivo();
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    await vi.waitFor(() => {
      expect(screen.queryByText(/No se pudo actualizar el seguimiento/)).toBeNull();
    });
    expect(pedidosVivo()).toBe(pedidosAntesDeReintentar + 1);
    expect(screen.getByRole("region", { name: "Ficha de unidad TN-101" })).toBeTruthy();
    expect(pedidosAntes).toBeGreaterThan(0);
  });

  it("R13: sin datos, el aviso de error ofrece Reintentar y al recuperarse carga las unidades", async () => {
    vi.useFakeTimers();
    respuestas.set(VIVO, error(503, "no disponible"));
    montar("/seguimiento");
    await vi.waitFor(() => {
      expect(screen.getByText(/No se pudo cargar el seguimiento en vivo/)).toBeTruthy();
    });
    expect(screen.queryByText(/TN-101/)).toBeNull();

    respuestas.set(VIVO, cuerpoVivo([UNIDAD]));
    const pedidosAntes = pedidosVivo();
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    await vi.waitFor(() => {
      expect(screen.getAllByText(/TN-101/).length).toBeGreaterThanOrEqual(1);
    });
    expect(pedidosVivo()).toBe(pedidosAntes + 1);
    await vi.waitFor(() => {
      expect(screen.queryByText(/No se pudo cargar el seguimiento en vivo/)).toBeNull();
    });
  });
});

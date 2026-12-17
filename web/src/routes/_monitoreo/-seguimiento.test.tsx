// @vitest-environment happy-dom
// mapa-en-vivo (20, 4d/1, 4d/2, 4d/7): foco al abrir y al cerrar la ficha,
// anuncio cuando la unidad sale del filtro, sondeo de 30 s y respuesta
// fallida que conserva los datos.
import { act, cleanup, fireEvent, screen, waitFor } from "@testing-library/react";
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
    unidadId?: number | undefined;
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
  return {
    estado: 200,
    cuerpo: { unidades, actualizado_at: ahoraIso },
  };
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

async function abrirFicha() {
  montar("/seguimiento");
  const tarjeta = await screen.findByRole("button", { name: /Juan Pérez/ });
  tarjeta.focus();
  fireEvent.click(tarjeta);
  const ficha = await screen.findByRole("region", { name: "Ficha de unidad TN-101" });
  return { tarjeta, ficha };
}

describe("Seguimiento en vivo (20, 4d)", () => {
  it("R10/R13 (4d/2): al abrir la ficha el foco va a su título y al cerrar con Esc vuelve a la tarjeta", async () => {
    const { tarjeta } = await abrirFicha();
    expect(document.activeElement?.textContent).toContain("TN-101");
    expect(document.activeElement).not.toBe(tarjeta);
    fireEvent.keyDown(document, { key: "Escape" });
    await waitFor(() =>
      expect(screen.queryByRole("region", { name: "Ficha de unidad TN-101" })).toBeNull(),
    );
    expect(document.activeElement).toBe(tarjeta);
  });

  it("R10/R13 (4d/1): si la unidad sale del filtro, se anuncia y el foco va al encabezado «Unidades»", async () => {
    await abrirFicha();
    const buscador = screen.getByRole("searchbox", { name: /Buscar unidad/ });
    fireEvent.change(buscador, { target: { value: "zzz" } });
    expect(await screen.findByText("TN-101 ya no está en la lista.")).toBeTruthy();
    await waitFor(() => expect(document.activeElement?.tagName).toBe("H2"));
    expect(document.activeElement?.textContent).toContain("Unidades");
  });

  it("R7 (4d/7): sondea a los 30 s y una respuesta fallida conserva las unidades con aviso", async () => {
    vi.useFakeTimers();
    montar("/seguimiento");
    await vi.waitFor(() => {
      expect(screen.getAllByText(/TN-101/).length).toBeGreaterThanOrEqual(1);
    });
    const llamadasIniciales = rutasPedidas().filter((r) => r === VIVO).length;
    respuestas.set(VIVO, error(500, "interno"));
    await act(async () => {
      await vi.advanceTimersByTimeAsync(30_000);
    });
    await vi.waitFor(() => {
      expect(rutasPedidas().filter((r) => r === VIVO).length).toBeGreaterThan(llamadasIniciales);
      expect(screen.getByText(/No se pudo actualizar el seguimiento/)).toBeTruthy();
    });
    expect(screen.getAllByText(/TN-101/).length).toBeGreaterThanOrEqual(1);
    expect(screen.getByRole("button", { name: "Reintentar" })).toBeTruthy();
    vi.useRealTimers();
  });

  it("R10: elegir desde el marcador del mapa abre la ficha", async () => {
    montar("/seguimiento");
    const marcador = await screen.findByRole("button", { name: "TN-101, En tiempo" });
    fireEvent.click(marcador);
    expect(await screen.findByRole("region", { name: "Ficha de unidad TN-101" })).toBeTruthy();
    expect(document.activeElement?.textContent).toContain("TN-101");
  });
});

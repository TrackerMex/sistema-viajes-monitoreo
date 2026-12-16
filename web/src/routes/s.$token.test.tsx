// @vitest-environment happy-dom
// R7–R10, R15 y R16 (vista pública): sin sesión, con el mapa todavía
// ausente («Vacio» de R10) y cada estado diciendo qué pasó.
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

import { VistaPublica } from "../lib/ui/VistaPublica";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const TOKEN = "aBcD0123".repeat(5) + "xYz";

const VIAJE = {
  folio: "TN-48340",
  economico: "101",
  estado: "en_curso",
  con_retraso: true,
  operador: null,
  tramos: [
    {
      tramo_numero: 1,
      ruta: "León → Querétaro",
      origen: "Patio León",
      lugar_carga: "Planta Silao",
      destino: "Patio Querétaro",
      horarios: {
        salida_patio: "2026-12-16T08:40:00-06:00",
        cita_carga: "2026-12-16T09:00:00-06:00",
        salida_carga: "2026-12-16T10:00:00-06:00",
        descarga_programada: "2026-12-16T18:00:00-06:00",
        salida_patio_real: "2026-12-16T08:52:00-06:00",
        cita_carga_real: null,
        salida_carga_real: null,
        descarga_real: null,
        requiere_regreso_origen: false,
        regreso_origen_programado: null,
        diferencia_descarga_minutos: null,
      },
    },
  ],
};

function respuesta(estado: number, cuerpo: unknown, cabeceras: Record<string, string> = {}) {
  return new Response(JSON.stringify(cuerpo), {
    status: estado,
    headers: { "Content-Type": "application/json", ...cabeceras },
  });
}

describe("R7–R10: vista pública del enlace", () => {
  it("R7/R10: con horarios muestra folio, económico, estado, el Vacio del mapa y la tabla programado vs. real", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(200, VIAJE)),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText(/TN-48340/)).toBeTruthy();
    expect(screen.getByText(/101/)).toBeTruthy();
    expect(screen.getByText("El mapa en vivo todavía no está disponible.")).toBeTruthy();
    expect(await screen.findByText("Programado vs. real")).toBeTruthy();
    expect(screen.getByText(/09:00/)).toBeTruthy();
    expect(document.body.textContent).not.toContain("Patio León → Patio Querétaro · 101");
    expect(document.title).toBe("Seguimiento del viaje");
    expect(document.querySelector('meta[name="robots"]')?.getAttribute("content")).toBe(
      "noindex, nofollow",
    );
    expect(document.querySelector('meta[name="referrer"]')?.getAttribute("content")).toBe(
      "no-referrer",
    );
  });

  it("R7: sin permiso de horarios no hay tabla y el operador no se muestra", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () =>
        respuesta(200, {
          ...VIAJE,
          operador: null,
          tramos: VIAJE.tramos.map(({ horarios: _h, ...tramo }) => tramo),
        }),
      ),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText(/TN-48340/)).toBeTruthy();
    expect(screen.queryByText("Programado vs. real")).toBeNull();
    expect(screen.queryByText("Juan Pérez")).toBeNull();
    expect((await screen.findAllByText(/Patio León → Patio Querétaro/)).length).toBeGreaterThan(0);
  });

  it("R16: el 404 muestra el Vacio de enlace vencido sin prometer otro", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () =>
        respuesta(404, {
          error: { code: "no_encontrado", message: "Este enlace venció o no está disponible." },
        }),
      ),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText("Este enlace venció o no está disponible.")).toBeTruthy();
  });

  it("R9/R16: el 429 dice cuánto esperar y el error de red ofrece reintentar", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(429, {}, { "Retry-After": "42" })),
    );
    const { unmount } = render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText(/Espera un minuto y vuelve a intentarlo\./i)).toBeTruthy();
    expect(screen.getByText(/42 segundos/)).toBeTruthy();
    unmount();

    vi.stubGlobal(
      "fetch",
      vi.fn(async () => {
        throw new TypeError("red caída");
      }),
    );
    render(<VistaPublica token={TOKEN} />);
    expect(await screen.findByText(/No se pudo cargar el seguimiento/)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Reintentar" }));
    await waitFor(() => {
      expect(screen.getByText(/No se pudo cargar el seguimiento/)).toBeTruthy();
    });
  });
});

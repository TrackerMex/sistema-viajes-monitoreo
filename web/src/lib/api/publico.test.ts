// @vitest-environment happy-dom
// R7–R9 (cliente sin sesión): la forma es la del DTO real de la API pública
// (`VistaDelEnlace` con el objeto `horarios` anidado) y nunca sale un Bearer.
import { afterEach, describe, expect, it, vi } from "vitest";

import { obtenerSeguimiento, rutaPublica, TOKEN_DE_ENLACE } from "./publico";

afterEach(() => {
  vi.unstubAllGlobals();
});

const TOKEN = "aBcD0123".repeat(5) + "xYz"; // 43 caracteres

function respuesta(estado: number, cuerpo: unknown, cabeceras: Record<string, string> = {}) {
  return new Response(JSON.stringify(cuerpo), {
    status: estado,
    headers: { "Content-Type": "application/json", ...cabeceras },
  });
}

describe("R18: cliente sin sesión del enlace público", () => {
  it("R7: pide solo la ruta pública, sin Authorization y con credentials omit", async () => {
    const pedir = vi.fn(async () =>
      respuesta(200, {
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
              salida_carga: null,
              descarga_programada: null,
              salida_patio_real: null,
              cita_carga_real: null,
              salida_carga_real: null,
              descarga_real: null,
              requiere_regreso_origen: false,
              regreso_origen_programado: null,
              diferencia_descarga_minutos: null,
            },
          },
        ],
      }),
    );
    vi.stubGlobal("fetch", pedir);
    const resultado = await obtenerSeguimiento(TOKEN);
    expect(resultado.estado).toBe("listo");
    if (resultado.estado === "listo") {
      expect(resultado.viaje.folio).toBe("TN-48340");
      expect(resultado.viaje.tramos[0]?.horarios?.cita_carga).toBe("2026-12-16T09:00:00-06:00");
      expect(resultado.viaje.operador).toBeNull();
    }
    const [url, init] = pedir.mock.calls[0] as unknown as [string, RequestInit];
    expect(url).toBe(rutaPublica(TOKEN));
    expect(init.credentials).toBe("omit");
    expect(new Headers(init.headers).has("Authorization")).toBe(false);
    expect(TOKEN_DE_ENLACE.test(TOKEN)).toBe(true);
  });

  it("R8/R9: el 404 es «no_encontrado» y el 429 trae su espera del Retry-After", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn(async () =>
        respuesta(404, {
          error: { code: "no_encontrado", message: "Este enlace venció o no está disponible." },
        }),
      ),
    );
    expect(await obtenerSeguimiento(TOKEN)).toEqual({ estado: "no_encontrado" });

    vi.stubGlobal(
      "fetch",
      vi.fn(async () => respuesta(429, {}, { "Retry-After": "42" })),
    );
    expect(await obtenerSeguimiento(TOKEN)).toEqual({ estado: "limite", espera: 42 });

    vi.stubGlobal(
      "fetch",
      vi.fn(async () => {
        throw new TypeError("red caída");
      }),
    );
    expect(await obtenerSeguimiento(TOKEN)).toEqual({ estado: "error" });
  });

  it("correccion-4/H3: un token con formato inválido es «no_encontrado» sin llamar a la API", async () => {
    const pedir = vi.fn(async () => respuesta(200, { folio: "TN-1", tramos: [] }));
    vi.stubGlobal("fetch", pedir);
    expect(await obtenerSeguimiento("abc")).toEqual({ estado: "no_encontrado" });
    expect(await obtenerSeguimiento(`${TOKEN}/extra`)).toEqual({ estado: "no_encontrado" });
    expect(pedir).not.toHaveBeenCalled();
  });
});

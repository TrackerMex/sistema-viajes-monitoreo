// mapa-en-vivo (20, 4b/2 y 4b/4): prioridad única del estado en vivo y la
// ETA de otro día con su fecha.
import { describe, expect, it } from "vitest";

import { estadoEnVivo } from "./estadoEnVivo";
import { textoEta } from "./fechas";

const ahora = new Date("2026-12-16T18:00:00-06:00");
const reciente = { ts: "2026-12-16T17:55:00-06:00", detenido: false };

describe("estadoEnVivo", () => {
  it("sin posición o con más de 30 minutos es «Sin GPS» por encima de todo", () => {
    expect(estadoEnVivo(null, true, ahora).texto).toBe("Sin GPS");
    expect(estadoEnVivo({ ts: "2026-12-16T17:29:00-06:00", detenido: true }, true, ahora)).toEqual({
      texto: "Sin GPS",
      tono: "neutro",
    });
    // Justo a los 30 minutos todavía cuenta como reciente.
    expect(
      estadoEnVivo({ ts: "2026-12-16T17:30:00-06:00", detenido: false }, false, ahora).texto,
    ).toBe("En tiempo");
  });

  it("con retraso manda sobre detenido; detenido sobre el resto", () => {
    expect(estadoEnVivo({ ...reciente, detenido: true }, true, ahora)).toEqual({
      texto: "Con retraso",
      tono: "retraso",
    });
    expect(estadoEnVivo({ ...reciente, detenido: true }, false, ahora)).toEqual({
      texto: "Detenido",
      tono: "detenido",
    });
    expect(estadoEnVivo(reciente, false, ahora)).toEqual({ texto: "En tiempo", tono: "ok" });
  });

  it("la pantalla envejece: el mismo reporte deja de ser reciente sin respuesta nueva", () => {
    const tarde = new Date("2026-12-16T18:31:00-06:00");
    expect(estadoEnVivo(reciente, false, tarde).texto).toBe("Sin GPS");
  });
});

describe("textoEta", () => {
  it("hoy solo lleva la hora; otro día lleva la fecha de Ciudad de México", () => {
    expect(textoEta("2026-12-16T19:15:00-06:00", ahora)).toBe("19:15");
    expect(textoEta("2026-12-17T09:15:00-06:00", ahora)).toBe("17/12/2026 09:15");
  });
});
